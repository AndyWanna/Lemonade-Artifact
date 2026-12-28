#!/usr/bin/env python3
"""
Put real bodies back into the placeholder functions of a Lemonade design.

Some benchmarks contain functions whose bodies Lemonade should not learn from:
non-linear activations, normalisation and softmax. They are hardware Lemonade
is not trying to share, and their arithmetic (division, compare-select chains)
only enlarges the e-graph. Those benchmarks are therefore learned from a copy
of the C source in which each such function is a small *placeholder* that
keeps its signature and its dataflow (it reads its inputs and writes its
outputs) and does nothing else. After learning, this step replaces each
placeholder body in the emitted design with the original body, taken from the
frontend output of the original C (the baseline design).

The placeholder list lives next to the learning input, in `placeholders.json`
(a JSON list of plain function names).

Which emitted function is which placeholder: the frontend gives function i of
the k-th pre_opt file the library id `offset_k + i` (`mlir_module_to_expr` in
`src/babble/src/bin/hls_mlir/mlir_lang.rs`; each file's ids follow the
previous file's), and the fixer emits library l<id> as `@fn_<id>`.

Which parameter is which: Lemonade re-numbers a library's binders, so the
emitted parameter order need not be the source order. Each parameter's role --
memref rank or scalar, read or not, written or not -- is computed in the
placeholder as learned and in the emitted function, and the two are matched.
Placeholders are written so the roles are distinct; an ambiguous match is an
error rather than a guess.
"""
from __future__ import annotations

import json
import re
from pathlib import Path

from mlir_module import Func, Module, memref_shape, parse_module
import prep_base

_LOAD = r"(?:memref|affine)\.load\s+{p}\["
_STORE = r"(?:memref|affine)\.store\s+[^,]+,\s*{p}\["


class FillError(RuntimeError):
    pass


def _word(name: str) -> str:
    return rf"(?<![A-Za-z0-9_]){re.escape(name)}(?![A-Za-z0-9_])"


def role(f: Func, idx: int) -> tuple:
    name, ty = f.params[idx]
    text = "\n".join(f.body)
    if ty.startswith("memref<"):
        dims, _ = memref_shape(ty)
        rank = len(dims)
        read = re.search(_LOAD.format(p=re.escape(name)), text) is not None
        written = re.search(_STORE.format(p=re.escape(name)), text) is not None
        return ("mem", rank, read, written)
    used = re.search(_word(name), text) is not None
    return ("scalar", used)


def lib_ids(learn_dir: Path) -> dict[str, list[int]]:
    """plain function name -> library ids it received (one per file).

    Mirrors the frontend: function i of a file gets LibId(i), and the next
    file's ids start after this file's extent, which counts every function
    including the entry (`count_lib_id_extent` in mlir_lang.rs sees the
    entry's FDef). Learned outputs from before the artifact (the April
    DATASET) used an extent without the entry; for single-file groups and
    groups without function libraries the two agree.
    """
    out: dict[str, list[int]] = {}
    offset = 0
    for path in prep_base.design_files(learn_dir):
        mod = parse_module(path.read_text())
        entry = prep_base.entry_point(mod)
        for i, f in enumerate(mod.funcs):
            if f.name != entry:
                out.setdefault(prep_base.demangle(f.name), []).append(offset + i)
        offset += len(mod.funcs)
    return out


def learned_placeholder(learn_dir: Path, name: str) -> Func:
    for path in prep_base.design_files(learn_dir):
        for f in parse_module(path.read_text()).funcs:
            if prep_base.demangle(f.name) == name:
                return f
    raise FillError(f"placeholder {name} not found in {learn_dir}/pre_opt_mlir")


def base_function(base: Module, name: str) -> Func:
    hits = [f for f in base.funcs
            if f.name == name or re.fullmatch(rf"d\d+_{re.escape(name)}", f.name)]
    if not hits:
        raise FillError(f"baseline has no function {name}")
    # one baseline body per name: the designs share the source of a helper
    return hits[0]


def param_map(emitted: Func, learned: Func) -> list[int]:
    """emitted param k <- learned/source param m[k]."""
    if len(emitted.params) != len(learned.params):
        raise FillError(f"@{emitted.name}: {len(emitted.params)} params, "
                        f"placeholder has {len(learned.params)}")
    lr = [role(learned, j) for j in range(len(learned.params))]
    m = []
    for k in range(len(emitted.params)):
        r = role(emitted, k)
        js = [j for j, x in enumerate(lr) if x == r]
        if len(js) != 1:
            raise FillError(f"@{emitted.name} param {k} role {r}: "
                            f"{len(js)} placeholder params match {lr}")
        m.append(js[0])
    if sorted(m) != list(range(len(m))):
        raise FillError(f"@{emitted.name}: param roles do not form a bijection {m}")
    return m


def fill(arch: Module, base: Module, learn_dir: Path) -> list[str]:
    spec = learn_dir / "placeholders.json"
    if not spec.is_file():
        return []
    names = json.loads(spec.read_text())
    ids = lib_ids(learn_dir)
    notes: list[str] = []
    for name in names:
        learned = learned_placeholder(learn_dir, name)
        src = base_function(base, name)
        if len(src.params) != len(learned.params):
            raise FillError(f"{name}: original has {len(src.params)} params, "
                            f"placeholder {len(learned.params)}")
        emitted_any = False
        for lid in ids.get(name, []):
            f = arch.by_name(f"fn_{lid}")
            if f is None:
                continue
            emitted_any = True
            m = param_map(f, learned)
            body = list(src.body)
            prologue: list[str] = []
            # two-phase rename so %arg0<->%arg1 swaps cannot collide
            for j, (sname, _) in enumerate(src.params):
                body = [re.sub(_word(sname), f"__P{j}__", ln) for ln in body]
            for k, (aname, aty) in enumerate(f.params):
                j = m[k]
                sty = src.params[j][1]
                target = aname
                if aty != sty and not (aty.startswith("memref<") and sty.startswith("memref<")):
                    target = f"{aname}_cast"
                    prologue.append(f"    {target} = arith.index_cast {aname} : {aty} to {sty}")
                out = []
                for ln in body:
                    if f"__P{j}__" in ln:
                        ln = ln.replace(f"__P{j}__", target)
                        if aty != sty and aty.startswith("memref<"):
                            ln = ln.replace(sty, aty)  # padded buffer
                    out.append(ln)
                body = out
            leftover = [ln for ln in body if "__P" in ln]
            if leftover:
                raise FillError(f"@{f.name}: unmapped parameter in {leftover[0].strip()}")
            if any(re.search(r"\bcall @", ln) for ln in body):
                raise FillError(f"@{f.name}: original {name} calls other functions; "
                                "copying callees is not supported")
            f.body = prologue + body
            notes.append(f"[placeholder] @{f.name} <- {name} (params {m})")
        if not emitted_any:
            raise FillError(f"placeholder {name}: no @fn_<id> for ids {ids.get(name)} "
                            "in the emitted design (inlined?)")
    return notes
