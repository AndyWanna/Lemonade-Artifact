#!/usr/bin/env python3
"""Compare the HLS structure of two emitted C++ designs (ScaleHLS top.cpp).

    compare_structure.py A/top.cpp B/top.cpp

Structure = for every function, its loop nests (trip counts, in order) and its
calls; the call graph from `top`; and which functions are shared (called from
more than one site). Function names are ignored: Lemonade's names are library
ids that change between runs, so each function is identified by a signature
(loop nests + the signatures of what it calls), computed bottom-up.

Prints both summaries and exits 0 when the shared modules, their call counts
and top's call sequence agree.
"""
import re
import sys
from collections import Counter
from pathlib import Path

FUNC = re.compile(r"^void\s+(\w+)\s*\(", re.M)
FOR = re.compile(r"for\s*\(\s*int\s+\w+\s*=\s*(-?\w+)\s*;\s*\w+\s*<\s*(-?\w+)\s*;\s*\w+\s*\+=\s*(\w+)\s*\)")
CALL = re.compile(r"^\s*(\w+)\s*\(([^;]*)\)\s*;", re.M)
KEYWORDS = {"for", "if", "while", "switch", "return"}


def functions(text: str) -> dict[str, str]:
    out = {}
    for m in FUNC.finditer(text):
        start = text.index("{", m.end())
        depth, i = 0, start
        while True:
            if text[i] == "{":
                depth += 1
            elif text[i] == "}":
                depth -= 1
                if depth == 0:
                    break
            i += 1
        out[m.group(1)] = text[start + 1:i]
    return out


def loops(body: str) -> tuple:
    """Trip counts of every for-loop, as (depth, trips) in source order."""
    out, depth = [], 0
    pos = 0
    for tok in re.finditer(r"for\s*\([^)]*\)|\{|\}", body):
        t = tok.group(0)
        if t == "{":
            depth += 1
        elif t == "}":
            depth -= 1
        else:
            m = FOR.search(t)
            if m:
                lo, hi, st = m.groups()
                try:
                    trips = (int(hi) - int(lo) + int(st) - 1) // int(st)
                except ValueError:
                    trips = "?"
                out.append((depth, trips))
    return tuple(out)


def calls(body: str, names: set[str]) -> list[str]:
    return [m.group(1) for m in CALL.finditer(body) if m.group(1) in names]


def summarise(path: Path):
    text = path.read_text()
    fns = functions(text)
    names = set(fns)
    cg = {f: calls(b, names) for f, b in fns.items()}
    sig: dict[str, str] = {}

    def s(f, stack=()):
        if f in sig:
            return sig[f]
        if f in stack:
            return f"rec({f})"
        sub = ",".join(s(c, stack + (f,)) for c in cg[f])
        lp = loops(fns[f])
        sig[f] = f"L{lp}" + (f"[{sub}]" if sub else "")
        return sig[f]

    for f in fns:
        s(f)
    sites = Counter(c for f in fns for c in cg[f])
    shared = {f: n for f, n in sites.items() if n > 1}
    top = "top" if "top" in fns else next(iter(fns))
    return fns, cg, sig, shared, top


def describe(label, path):
    fns, cg, sig, shared, top = summarise(path)
    print(f"== {label}: {path}")
    print(f"   functions: {len(fns)}; shared: " +
          (", ".join(f"{f} x{n}" for f, n in sorted(shared.items())) or "none"))
    for f in fns:
        lp = loops(fns[f])
        print(f"   {f:<14} loops {list(t for _, t in lp)}  calls {cg[f]}")
    shared_sigs = Counter({sig[f]: n for f, n in shared.items()})
    top_seq = [sig[c] for c in cg[top]]
    return shared_sigs, top_seq, len(fns)


def main():
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    a, b = Path(sys.argv[1]), Path(sys.argv[2])
    sa, ta, na = describe("A", a)
    sb, tb, nb = describe("B", b)
    ok = True
    if sa != sb:
        print("DIFFER shared modules (signature -> call sites):")
        print(f"   A: {dict(sa)}\n   B: {dict(sb)}")
        ok = False
    if ta != tb:
        print("DIFFER top call sequence")
        ok = False
    if na != nb:
        print(f"NOTE function count {na} vs {nb}")
    print("SAME structure (shared modules and top call graph)" if ok else "")
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
