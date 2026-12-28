#!/usr/bin/env python3
"""Make the fixer's transposed-copy buffers ports of `top` (synthesis only).

When learning applies a shared library to `x^T`, the fixer copies `x` into a
local buffer (`%trN = memref.alloca()`) with `@transpose_RxC` and passes that
buffer to the shared module. Vitis builds the shared module once per kind of
actual it receives: calls passing only interface arrays share one instance,
and calls passing a local buffer get a second one (poly-mtx-vec: two 192-DSP
GEMV instances despite `allocation limit=1`). The April designs had these
buffers as extra `top` ports, which keeps one instance.

This pass does the same, on the synthesis build only (the equivalence check
uses the design as emitted). Each such alloca in a function that `top` calls
becomes a new trailing parameter of that function, and `top` gets a matching
new trailing port `%hoistN` to pass down. Area here is mean(LUT%, DSP%), so
moving the buffer's storage out of the kernel does not change it.
"""
from __future__ import annotations

import re

_ALLOCA = re.compile(r"^\s*(%[\w.]+)\s*=\s*memref\.alloca\(\)\s*:\s*(memref<[^>]*>)\s*$")
_FUNC = re.compile(r"^(\s*func\.func\s+(?:private\s+)?@([\w.]+)\()(.*?)(\)\s*(?:->[^{]*)?(?:attributes\s*\{.*\})?\s*\{\s*)$")
_CALL = re.compile(r"^(\s*func\.call\s+@([\w.]+)\()(.*?)(\)\s*:\s*\()(.*?)(\)\s*->.*)$")
_ADAPTER_CALL = re.compile(r"func\.call\s+@transpose_\d+x\d+\(([^)]*)\)")


def _split_funcs(lines: list[str]) -> list[tuple[int, int, str]]:
    """(start, end, name) line spans of each func.func (end inclusive)."""
    spans, i = [], 0
    while i < len(lines):
        m = _FUNC.match(lines[i])
        if not m:
            i += 1
            continue
        depth, j = 0, i
        while True:
            depth += lines[j].count("{") - lines[j].count("}")
            if depth == 0:
                break
            j += 1
        spans.append((i, j, m.group(2)))
        i = j + 1
    return spans


def hoist(text: str, top: str = "top") -> tuple[str, list[str]]:
    lines = text.splitlines()
    spans = _split_funcs(lines)
    notes: list[str] = []
    added: dict[str, list[str]] = {}          # function -> types of new params
    n_hoist = 0
    for start, end, name in spans:
        if name == top:
            continue
        body = "\n".join(lines[start:end + 1])
        fed = {a.strip() for m in _ADAPTER_CALL.finditer(body) for a in m.group(1).split(",")}
        for k in range(start + 1, end):
            m = _ALLOCA.match(lines[k])
            if not m or m.group(1) not in fed:
                continue
            ssa, ty = m.group(1), m.group(2)
            lines[k] = ""                     # the buffer becomes a parameter
            fm = _FUNC.match(lines[start])
            params = fm.group(3)
            lines[start] = fm.group(1) + (params + ", " if params else "") + \
                f"{ssa}: {ty}" + fm.group(4)
            added.setdefault(name, []).append(ty)
            notes.append(f"[hoist] @{name} {ssa} -> top port")
    if not added:
        return text, notes

    # every call of a changed function must pass the new buffers; only `top`
    # may call them (each new buffer becomes a port of top)
    top_new: list[tuple[str, str]] = []
    for start, end, name in _split_funcs(lines):
        for k in range(start + 1, end):
            m = _CALL.match(lines[k])
            if not m or m.group(2) not in added:
                continue
            if name != top:
                raise ValueError(f"@{m.group(2)} gets a hoisted buffer but is called "
                                 f"from @{name}, not @{top}")
            new_args, new_tys = [], []
            for ty in added[m.group(2)]:
                port = f"%hoist{n_hoist}"
                n_hoist += 1
                top_new.append((port, ty))
                new_args.append(port)
                new_tys.append(ty)
            args = m.group(3) + (", " if m.group(3) else "") + ", ".join(new_args)
            tys = m.group(5) + (", " if m.group(5) else "") + ", ".join(new_tys)
            lines[k] = m.group(1) + args + m.group(4) + tys + m.group(6)
    for start, _end, name in _split_funcs(lines):
        if name == top:
            fm = _FUNC.match(lines[start])
            params = fm.group(3)
            extra = ", ".join(f"{p}: {t}" for p, t in top_new)
            lines[start] = fm.group(1) + (params + ", " if params else "") + extra + fm.group(4)
    out = "\n".join(ln for ln in lines if ln != "") + "\n"
    return out, notes
