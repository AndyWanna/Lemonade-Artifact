#!/usr/bin/env python3
"""
Restore implementations that library learning abstracted away but never emitted.

Lemonade abstracts a function into a lib, rewrites the call sites to it, and --
when the lib's body does not survive learning -- emits the lib as an *empty*
`func.func`.  Encoder's three softmaxes are the case that matters: the arch's
`fn_0`/`fn_1`/`fn_2` come out with no body at all, while the validated
`vitis_synth/encoder/hls_files/encoder_arch` has 21 statement lines in each.
Everything else in that module already matches the reference line for line
(`fn_3`/`fn_4` 13, `fn_5` 3, `fn_6..8` 8, `top` 6), so this is the whole gap.

Leaving them empty biases the measurement the wrong way: the arch is synthesised
without three softmax bodies -- divisions included -- and so measures *smaller*
than the baseline it is being compared against, flattering the sharing result.

The call-site constant identifies which baseline function each empty lib stands
for.  `prep_arch` pads every variant to a common shape, so all three arch libs
have the same `memref<32x32xi32>` signature and cannot be told apart by type;
their call sites cannot be confused:

    fn_0(%arg1, %c32) -> softmax_1  (memref<32x32xi32>)
    fn_1(%arg1, %c16) -> softmax_2  (memref<16x16xi32>)
    fn_2(%arg1, %c8)  -> softmax_3  (memref<8x8xi32>)

which is exactly the mapping the reference shows (`fn_0(v62, (ap_int<32>)32)` in
`encoder_base_scale_dse/top.cpp`).  Copying a narrower body into a padded buffer
is sound for the same reason the padding was: `softmax_2`'s loops run 0..16, so
widening its buffer to 32x32 cannot change which elements it touches.

Two adaptations on the way in: memref types widen to the arch parameter's shape,
and the scalar argument is `index` in the arch against `i32` in the baseline, so
it is cast.
"""

from __future__ import annotations

import re

from mlir_module import Func, Module, memref_shape

_CONST_RE = re.compile(r"^\s*(%[A-Za-z0-9_]+)\s*=\s*arith\.constant\s+(-?\d+)\s*:")
_OP_RE = re.compile(r"^\s*(?:%[A-Za-z0-9_]+\s*(?:,\s*%[A-Za-z0-9_]+\s*)*=\s*)?([a-z_]+\.[a-z_0-9]+)")


def is_empty(f: Func) -> bool:
    """A body holding nothing but constants and `return` does no work."""
    for line in f.body:
        m = _OP_RE.match(line)
        if not m:
            continue
        if m.group(1) not in ("arith.constant", "func.return"):
            return False
    return True


def const_args(mod: Module, callee: str) -> list[int]:
    """Integer constants passed to `callee`, resolved through the caller's defs."""
    out: list[int] = []
    for f in mod.funcs:
        consts = {}
        for line in f.body:
            m = _CONST_RE.match(line)
            if m:
                consts[m.group(1)] = int(m.group(2))
        for m in f.calls():
            if m.group("callee") != callee:
                continue
            for a in [x.strip() for x in m.group("args").split(",")]:
                if a in consts:
                    out.append(consts[a])
    return out


def adapt(body: list[str], src_ty: str, dst_ty: str,
          scalar_arg: str, cast_name: str) -> list[str]:
    out = []
    for line in body:
        line = line.replace(src_ty, dst_ty)
        line = re.sub(rf"(?<![A-Za-z0-9_]){re.escape(scalar_arg)}(?![A-Za-z0-9_])",
                      cast_name, line)
        out.append(line)
    return out


def fill(arch: Module, base: Module) -> list[str]:
    notes: list[str] = []
    for f in arch.funcs:
        if not is_empty(f) or not f.params:
            continue
        ks = set(const_args(arch, f.name))
        if len(ks) != 1:
            if ks:
                notes.append(f"[fill] @{f.name}: ambiguous call constants {sorted(ks)}")
            continue
        k = ks.pop()

        arch_mem = next((t for _, t in f.params if t.startswith("memref<")), None)
        if arch_mem is None:
            continue

        def shape_of(fn):
            """(#memref params, #scalar params) -- the arity signature."""
            mem = sum(1 for _, t in fn.params if t.startswith("memref<"))
            return mem, len(fn.params) - mem

        cands = []
        for g in base.funcs:
            if is_empty(g) or shape_of(g) != shape_of(f):
                continue
            gm = next((t for _, t in g.params if t.startswith("memref<")), None)
            if not gm:
                continue
            sh = memref_shape(gm)
            # memref_shape returns ((dims...), elem_type), so the leading extent
            # is [0][0]. Comparing the whole tuple silently matched nothing.
            if sh and sh[0] and sh[0][0] == k:
                cands.append((g, gm))
        if len(cands) != 1:
            notes.append(f"[fill] @{f.name}: {len(cands)} candidates for d={k}"
                         f"{' (' + ', '.join('@'+c[0].name for c in cands) + ')' if cands else ''}"
                         f", skipped")
            continue
        g, gm = cands[0]

        scalar = next((n for n, t in g.params if not t.startswith("memref<")), None)
        arch_scalar = next((n for n, t in f.params if not t.startswith("memref<")), None)
        arch_scalar_ty = next((t for n, t in f.params if not t.startswith("memref<")), "")
        base_scalar_ty = next((t for n, t in g.params if not t.startswith("memref<")), "")

        prologue: list[str] = []
        cast = arch_scalar
        if scalar and arch_scalar and arch_scalar_ty != base_scalar_ty:
            cast = f"{arch_scalar}_cast"
            prologue.append(
                f"    {cast} = arith.index_cast {arch_scalar} : "
                f"{arch_scalar_ty} to {base_scalar_ty}")

        # the baseline names its memref parameter differently; align it first
        base_mem = next((n for n, t in g.params if t.startswith("memref<")), None)
        arch_mem_name = next((n for n, t in f.params if t.startswith("memref<")), None)
        body = list(g.body)
        if base_mem and arch_mem_name and base_mem != arch_mem_name:
            body = [re.sub(rf"(?<![A-Za-z0-9_]){re.escape(base_mem)}(?![A-Za-z0-9_])",
                           arch_mem_name, ln) for ln in body]
        body = adapt(body, gm, arch_mem, scalar or "", cast or "")

        f.body = prologue + body
        notes.append(f"[fill] @{f.name} <- @{g.name} (d={k}, {gm} -> {arch_mem})")
    return notes
