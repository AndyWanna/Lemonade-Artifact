#!/usr/bin/env python3
"""
Split a function at its top-level call boundaries so ScaleHLS DSE can take the
pieces.

DSE accepts a function only if it has at least one loop band and **no**
`func.call` (a loop-free top aborts in `combLoopDesignSpaces`,
DesignSpaceExplore.cpp:438; sub-functions are an explicit "TODO: Support to
contain sub-functions" at DesignSpaceExplore.cpp:895).  A baseline design like
`single_head_attn_1` is

    <matmul loop nest>
    call @softmax_1(%arg3, %c32)
    <matmul loop nest>

which DSE skips wholesale, taking the entire compute with it.  The validated
`vitis_synth/encoder/hls_files/encoder_base_scale_dse` handles this by splitting
at the softmax call into `attn1_pre_softmax` / `fn_0` / `attn1_post_softmax`,
DSE'ing each call-free half, and splicing the results back.  This does that
transformation automatically.

The alternative -- `polygeist-opt --inline` to fold the callee in, which
`build_scale_v2.py` does -- gives DSE strictly more scope and so a *stronger*
baseline (encoder came out at 771 cycles against the reference's 1070).
Splitting is what the reference did, and it keeps the module structure, so the
base stays structurally comparable to the arch it is being measured against.

Only *top-level* calls are split points.  A call nested inside a loop (the arch
side's `fn_2948` call sites) cannot be hoisted out this way, and those functions
are left alone -- on the arch side DSE targets the shared module directly.
"""

from __future__ import annotations

import re

from mlir_module import CALL_RE, Func, Module

CONST_RE = re.compile(r"^\s*(?P<ssa>%[A-Za-z0-9_]+)\s*=\s*arith\.constant\b")
SSA_RE = re.compile(r"%[A-Za-z0-9_]+")
RETURN_RE = re.compile(r"^\s*return\s*$")


class SplitError(RuntimeError):
    pass


def top_level_stmts(body: list[str]) -> list[tuple[int, int]]:
    """[(start, end)) spans of statements at depth 0 of a function body."""
    spans, depth, start = [], 0, None
    for i, line in enumerate(body):
        if depth == 0:
            start = i
        depth += line.count("{") - line.count("}")
        if depth == 0 and start is not None:
            spans.append((start, i + 1))
            start = None
    if depth != 0:
        raise SplitError("unbalanced braces in function body")
    return spans


def refs(lines: list[str]) -> set[str]:
    out: set[str] = set()
    for line in lines:
        out.update(SSA_RE.findall(line))
    return out


def defs(lines: list[str]) -> set[str]:
    """SSA values a run of lines defines (`%x = ...`, and loop induction vars)."""
    out: set[str] = set()
    for line in lines:
        m = re.match(r"\s*(%[A-Za-z0-9_]+)\s*=", line)
        if m:
            out.add(m.group(1))
        for m2 in re.finditer(r"\b(?:scf|affine)\.(?:for|parallel)\s+(%[A-Za-z0-9_]+)", line):
            out.add(m2.group(1))
    return out


def escaping_defs(seg: list[str]) -> set[str]:
    """Values a segment defines that are visible *after* it.

    Only depth-0 definitions escape.  Everything inside a loop region is scoped
    to that region, and MLIR freely reuses names across sibling regions -- both
    halves of `single_head_attn_1` name their loop induction variables
    `%arg5/%arg6/%arg7` and their loads `%0..%4`.  Treating that reuse as a
    cross-segment dependency would refuse every split there is.
    """
    out: set[str] = set()
    for a, _ in top_level_stmts(seg):
        m = re.match(r"\s*(%[A-Za-z0-9_]+)\s*=", seg[a])
        if m:
            out.add(m.group(1))
    return out


def split_function(
    mod: Module, f: Func, name_for: "callable[[int], str]"
) -> list[Func]:
    """Rewrite `f` in place into <seg0>, <call>, <seg1>, ... returning the new
    functions.  Returns [] when `f` has no top-level call to split at."""
    spans = top_level_stmts(f.body)

    consts: list[str] = []          # hoisted constant definitions
    segments: list[list[str]] = []  # runs of compute between top-level calls
    layout: list[tuple[str, object]] = []  # rebuilt body, in order
    cur: list[str] = []

    for a, b in spans:
        stmt = f.body[a:b]
        text = "\n".join(stmt)
        if len(stmt) == 1 and CONST_RE.match(stmt[0]):
            consts.append(stmt[0])
            continue
        if len(stmt) == 1 and RETURN_RE.match(stmt[0]):
            continue
        if len(stmt) == 1 and CALL_RE.match(stmt[0]):
            if cur:
                segments.append(cur)
                layout.append(("seg", len(segments) - 1))
                cur = []
            layout.append(("call", stmt[0]))
            continue
        cur.extend(stmt)

    if cur:
        segments.append(cur)
        layout.append(("seg", len(segments) - 1))

    if not any(kind == "call" for kind, _ in layout):
        return []
    if len(segments) < 1:
        return []

    # A value defined in one segment and used in another cannot be split apart.
    for i, seg in enumerate(segments):
        produced = escaping_defs(seg)
        for j, other in enumerate(segments):
            if i != j and produced & refs(other):
                raise SplitError(
                    f"@{f.name}: segments {i} and {j} share SSA values; not split"
                )

    const_def = {CONST_RE.match(c).group("ssa"): c for c in consts}  # type: ignore[union-attr]
    param_names = [n for n, _ in f.params]

    new_funcs: list[Func] = []
    seg_funcs: dict[int, tuple[str, list[str]]] = {}

    for i, seg in enumerate(segments):
        used = refs(seg)
        params = [(n, t) for n, t in f.params if n in used]
        # constants the segment reads but does not define itself
        needed = [const_def[s] for s in const_def if s in used and s not in defs(seg)]  # noqa: E501
        body = [*needed, *seg, f.indent + "  return"]
        name = name_for(i)
        new_funcs.append(
            Func(
                name=name,
                private=True,
                params=params,
                attrs="",
                body=body,
                indent=f.indent,
            )
        )
        seg_funcs[i] = (name, [n for n, _ in params])

    # rebuild f as a sequence of calls
    body: list[str] = []
    emitted_consts: set[str] = set()
    inner = f.indent + "  "

    call_lines = [c for kind, c in layout if kind == "call"]
    for line in call_lines:
        for s in refs([line]):
            if s in const_def and s not in param_names and s not in emitted_consts:
                body.append(const_def[s])
                emitted_consts.add(s)

    for kind, payload in layout:
        if kind == "call":
            body.append(payload)  # type: ignore[arg-type]
        else:
            name, args = seg_funcs[payload]  # type: ignore[index]
            fn = next(g for g in new_funcs if g.name == name)
            tys = ", ".join(t for _, t in fn.params)
            body.append(
                f"{inner}func.call @{name}({', '.join(args)}) : ({tys}) -> ()"
            )
    body.append(inner + "return")

    f.body = body

    idx = mod.funcs.index(f)
    mod.funcs[idx:idx] = new_funcs
    return new_funcs


def split_module(mod: Module, roots: list[str] | None = None) -> list[str]:
    """Split every function with compute on both sides of a top-level call.

    `roots` defaults to every function in the module.  Restricting it to the
    design entry points would miss the real targets: encoder's `top` is a pure
    call sequence with no compute of its own (nothing to split, correctly left
    alone), while `single_head_attn_N` -- matmul, softmax call, matmul -- is
    what DSE cannot take and what the reference split.
    """
    notes: list[str] = []
    if roots is None:
        roots = [f.name for f in mod.funcs]
    for name in list(roots):
        f = mod.by_name(name)
        if f is None:
            continue
        n = [0]

        def name_for(i: int, _f: Func = f) -> str:
            n[0] += 1
            return f"{_f.name}_part{i}"

        try:
            made = split_function(mod, f, name_for)
        except SplitError as e:
            notes.append(f"[nosplit] {e}")
            continue
        if made:
            notes.append(
                f"[split] @{f.name} -> {', '.join('@' + g.name for g in made)}"
            )
    return notes
