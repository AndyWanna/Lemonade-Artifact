#!/usr/bin/env python3
"""
Prep pass for the Lemonade arch MLIR: collapse signature variants into one
shared function by padding buffers, matching the encoder ground truth.

Why this exists
---------------
The fixer emits one function per distinct call signature -- `fn_2948`,
`fn_2948_v1`, `fn_2948_v2` -- whose bodies are *identical apart from the
extents of their memrefs*.  Vitis then instantiates three modules and the
sharing the experiment is meant to measure disappears (encoder drops from
6 call sites on one module to 2, flow_gnn from 2 to none at all).

`vitis_synth/encoder/hls_files/encoder_arch` -- the validated April ground
truth -- solves this by widening every buffer that reaches the shared function
to the per-dimension maximum, so one signature serves all six call sites.  The
user's own note in `DATASET/encoder/arch_opt_mlir/encoder_arch.mlir` calls it
"the scaling up trick".  It is sound here because the shared function is
already offset-parameterised: `fn_2948(%buf, %off_k, %buf2, %off_j, %off_i, ..)`
loops over a fixed 8x8 tile and indexes `%buf[%off_i + i][%off_j + j]`, so a
larger buffer changes nothing about which elements a given call touches.

What it does NOT do: pad globally.  Widening every rank-2 memref to the module
maximum would take DNN_Blocks from 16x512 to 512x2048, a 128x blowup of
buffers that never reach a shared function.  Padding is propagated only along
call edges, so groups that need no collapsing (gemm) come out untouched.

    ./prep_arch.py IN.mlir -o OUT.mlir [--report] [--dry-run]
"""

from __future__ import annotations

import argparse
import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

from mlir_module import (  # noqa: E402
    Func,
    Module,
    ParseError,
    make_memref,
    memref_shape,
    normalize_shapes,
    parse_module,
    split_types,
)

VARIANT_RE = re.compile(r"^(?P<base>.+?)_v(?P<n>\d+)$")

LOAD_RE = re.compile(r"\bmemref\.load\s+(?P<buf>%[A-Za-z0-9_]+)\[")
STORE_RE = re.compile(r"\bmemref\.store\s+%[A-Za-z0-9_]+\s*,\s*(?P<buf>%[A-Za-z0-9_]+)\[")
ALLOC_RE = re.compile(r"\bmemref\.alloc\(")  # heap alloc; alloca is handled
TRAILING_TYPE_RE = re.compile(r":\s*(?P<ty>memref<[^>]*>)\s*$")


class PrepError(RuntimeError):
    pass


class Union:
    def __init__(self) -> None:
        self.parent: dict[object, object] = {}

    def find(self, x: object) -> object:
        self.parent.setdefault(x, x)
        while self.parent[x] != x:
            self.parent[x] = self.parent[self.parent[x]]
            x = self.parent[x]
        return x

    def union(self, a: object, b: object) -> None:
        ra, rb = self.find(a), self.find(b)
        if ra != rb:
            self.parent[rb] = ra

    def classes(self) -> dict[object, list[object]]:
        out: dict[object, list[object]] = {}
        for x in list(self.parent):
            out.setdefault(self.find(x), []).append(x)
        return out


def find_families(mod: Module) -> dict[str, list[str]]:
    """base name -> [base, base_v1, ...] for variants that really are the same
    function modulo buffer extents.  A `_vN` whose body differs structurally is
    left alone: it is a genuinely different specialisation, not a shape variant."""
    families: dict[str, list[str]] = {}
    for f in mod.funcs:
        m = VARIANT_RE.match(f.name)
        if m is None:
            continue
        base = m.group("base")
        if mod.by_name(base) is None:
            continue
        families.setdefault(base, [base]).append(f.name)

    real: dict[str, list[str]] = {}
    for base, members in families.items():
        ref = mod.by_name(base)
        assert ref is not None
        ref_body = normalize_shapes("\n".join(ref.body))
        ref_sig = normalize_shapes(",".join(ref.param_types()))
        keep = [base]
        for name in members[1:]:
            f = mod.by_name(name)
            assert f is not None
            if (
                normalize_shapes("\n".join(f.body)) == ref_body
                and normalize_shapes(",".join(f.param_types())) == ref_sig
            ):
                keep.append(name)
        if len(keep) > 1:
            real[base] = keep
    return real


ALLOCA_DEF_RE = re.compile(r"^\s*(?P<ssa>%[A-Za-z0-9_]+)\s*=\s*memref\.alloca\(\)\s*:\s*(?P<ty>memref<[^>]*>)")


def alloca_type(f: Func | None, ssa: str) -> str | None:
    if f is None:
        return None
    for line in f.body:
        m = ALLOCA_DEF_RE.match(line)
        if m and m.group("ssa") == ssa:
            return m.group("ty")
    return None


def build_classes(mod: Module, families: dict[str, list[str]]) -> Union:
    uf = Union()

    # every memref-typed parameter is a node, so singletons get a class too
    for f in mod.funcs:
        for i, ty in enumerate(f.param_types()):
            if memref_shape(ty) is not None:
                uf.find(("p", f.name, i))

    # a call ties the callee's parameter to whatever buffer the caller passed
    for caller in mod.funcs:
        for m in caller.calls():
            callee = mod.by_name(m.group("callee"))
            if callee is None:
                raise PrepError(f"@{caller.name} calls unknown @{m.group('callee')}")
            actuals = [a.strip() for a in m.group("args").split(",") if a.strip()]
            formals = callee.param_types()
            if len(actuals) != len(formals):
                raise PrepError(
                    f"@{caller.name} -> @{callee.name}: {len(actuals)} args vs "
                    f"{len(formals)} params"
                )
            for i, (actual, formal) in enumerate(zip(actuals, formals)):
                if memref_shape(formal) is None:
                    continue
                j = caller.param_index(actual)
                if j is None and alloca_type(caller, actual) is not None:
                    # a local buffer (e.g. the fixer's transposed copy) joins the
                    # callee parameter's class like a parameter would
                    uf.union(("a", caller.name, actual), ("p", callee.name, i))
                    continue
                if j is None:
                    raise PrepError(
                        f"@{caller.name} passes {actual} to @{callee.name} param {i}, "
                        "which is not one of its own parameters (an alloca?). "
                        "Padding cannot be propagated through it."
                    )
                uf.union(("p", caller.name, j), ("p", callee.name, i))

    # members of a variant family must end up with one shared signature
    for members in families.values():
        base = members[0]
        nparams = len(mod.by_name(base).param_types())  # type: ignore[union-attr]
        for other in members[1:]:
            for i in range(nparams):
                if memref_shape(mod.by_name(base).param_types()[i]) is not None:  # type: ignore[union-attr]
                    uf.union(("p", base, i), ("p", other, i))

    return uf


def padded_types(mod: Module, uf: Union) -> dict[tuple[str, str, int], str]:
    """node -> padded memref type."""
    out: dict[tuple[str, str, int], str] = {}
    for _, members in uf.classes().items():
        shapes = []
        for node in members:
            kind, fname, idx = node  # type: ignore[misc]
            if kind == "a":
                ty = alloca_type(mod.by_name(fname), idx)  # type: ignore[arg-type]
            else:
                ty = mod.by_name(fname).param_types()[idx]  # type: ignore[union-attr]
            got = memref_shape(ty)
            if got is None:
                raise PrepError(f"@{fname} param {idx} is not a ranked memref: {ty}")
            shapes.append(got)

        ranks = {len(dims) for dims, _ in shapes}
        elems = {elem for _, elem in shapes}
        if len(ranks) != 1 or len(elems) != 1:
            names = ", ".join(f"@{n}[{i}]" for _, n, i in members)  # type: ignore[misc]
            raise PrepError(
                f"buffers tied together disagree on rank/element type: {names} "
                f"-> ranks {sorted(ranks)}, elems {sorted(elems)}"
            )
        rank = ranks.pop()
        elem = elems.pop()
        dims = tuple(max(s[0][d] for s in shapes) for d in range(rank))
        ty = make_memref(dims, elem)
        for node in members:
            out[node] = ty  # type: ignore[index]
    return out


def rewrite_func(mod: Module, f: Func, types: dict[tuple[str, str, int], str]) -> None:
    """Retype f's parameters and every use of them inside its body."""
    for i, (name, ty) in enumerate(list(f.params)):
        new = types.get(("p", f.name, i))
        if new is not None and new != ty:
            f.params[i] = (name, new)

    ssa_type = {
        name: types[("p", f.name, i)]
        for i, (name, _) in enumerate(f.params)
        if ("p", f.name, i) in types
    }
    for (kind, fname, ssa), ty in types.items():
        if kind == "a" and fname == f.name:
            ssa_type[ssa] = ty
            for li, line in enumerate(f.body):
                m = ALLOCA_DEF_RE.match(line)
                if m and m.group("ssa") == ssa:
                    f.body[li] = line[: m.start("ty")] + ty + line[m.end("ty"):]

    for li, line in enumerate(f.body):
        if ALLOC_RE.search(line):
            raise PrepError(f"@{f.name}: memref.alloc is not handled: {line.strip()}")

        # call type lists are rebuilt from the callee signature in rewrite_calls
        hit = LOAD_RE.search(line) or STORE_RE.search(line)
        if hit is None or hit.group("buf") not in ssa_type:
            continue
        tm = TRAILING_TYPE_RE.search(line)
        if tm is None:
            raise PrepError(f"@{f.name}: no trailing memref type: {line.strip()}")
        f.body[li] = line[: tm.start("ty")] + ssa_type[hit.group("buf")] + line[tm.end("ty") :]


def rewrite_calls(mod: Module, renames: dict[str, str]) -> None:
    """Retype every call's type list from the callee's (already padded) signature
    and apply variant->base renames."""
    from mlir_module import CALL_RE

    for caller in mod.funcs:
        for li, line in enumerate(caller.body):
            m = CALL_RE.match(line)
            if m is None:
                continue
            callee_name = renames.get(m.group("callee"), m.group("callee"))
            callee = mod.by_name(callee_name)
            if callee is None:
                raise PrepError(f"call to unknown @{callee_name}")
            old_types = split_types(m.group("types"))
            new_types = callee.param_types()
            if len(old_types) != len(new_types):
                raise PrepError(f"@{callee_name}: arity changed under padding")
            caller.body[li] = (
                f"{m.group('lead')}{m.group('res') or ''}func.call @{callee_name}"
                f"({m.group('args')}) : ({', '.join(new_types)}) -> {m.group('ret')}"
            )


def prep(mod: Module, report: bool = False) -> list[str]:
    notes: list[str] = []
    families = find_families(mod)
    uf = build_classes(mod, families)
    types = padded_types(mod, uf)

    before = {f.name: list(f.param_types()) for f in mod.funcs}

    for f in mod.funcs:
        rewrite_func(mod, f, types)

    # a family is only mergeable if padding actually made the members identical
    renames: dict[str, str] = {}
    for base, members in families.items():
        ref = mod.by_name(base)
        assert ref is not None
        ref_key = ("\n".join(ref.body), tuple(ref.param_types()))
        merged = []
        for name in members[1:]:
            f = mod.by_name(name)
            assert f is not None
            if ("\n".join(f.body), tuple(f.param_types())) == ref_key:
                renames[name] = base
                merged.append(name)
            else:
                notes.append(
                    f"[keep] @{name} still differs from @{base} after padding; "
                    "left as a separate module"
                )
        if merged:
            notes.append(f"[merge] {', '.join('@' + m for m in merged)} -> @{base}")

    rewrite_calls(mod, renames)
    mod.funcs = [f for f in mod.funcs if f.name not in renames]

    if report:
        for f in mod.funcs:
            old, new = before.get(f.name, []), f.param_types()
            for i, (o, n) in enumerate(zip(old, new)):
                if o != n:
                    notes.append(f"[pad]   @{f.name} param {i}: {o} -> {n}")

    counts: dict[str, int] = {}
    for caller in mod.funcs:
        for m in caller.calls():
            counts[m.group("callee")] = counts.get(m.group("callee"), 0) + 1
    for name, n in sorted(counts.items()):
        if n >= 2:
            notes.append(f"[share] @{name} called {n}x")
    return notes


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[1])
    ap.add_argument("input", type=Path)
    ap.add_argument("-o", "--out", type=Path)
    ap.add_argument("--report", action="store_true", help="list every padded parameter")
    ap.add_argument("--dry-run", action="store_true", help="report only, write nothing")
    args = ap.parse_args()

    try:
        mod = parse_module(args.input.read_text())
        notes = prep(mod, report=args.report)
    except (ParseError, PrepError) as e:
        print(f"{args.input}: {e}", file=sys.stderr)
        return 1

    for n in notes:
        print(n)

    if args.dry_run:
        return 0
    if args.out is None:
        sys.stdout.write(mod.render())
    else:
        args.out.parent.mkdir(parents=True, exist_ok=True)
        args.out.write_text(mod.render())
        print(f"wrote {args.out}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
