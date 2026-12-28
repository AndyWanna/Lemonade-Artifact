#!/usr/bin/env python3
"""
Make a DSE'd shared module's memory interface agree with its call sites, so
Vitis keeps sharing it.

ScaleHLS's DSE optimises each function in isolation: it partitions the shared
module's *parameters* (`fn_252`'s `v1` comes back wanting `cyclic factor=16
dim=1`) with no notion of a cross-call interface contract, and never touches the
callers, which keep passing plain `ram_t2p_bram` arrays.  Vitis reconciles the
mismatch by specialising the callee per call site, then drops the sharing
directive because the calls now reach different clones:

    WARNING: [HLS 214-300] Ignoring ALLOCATION pragma, because the corresponding
    function is cloned and results in calls to multiple clones

Restricting DSE to only the shared function does not avoid this -- the shared
function is the one whose interface changed.  The alternative to giving the
partitioning up (`build_gt.strip_shared_interface_partitioning`) is to push it
outward, which keeps the parallelism DSE found.

Two things make that work:

* **One spec per *class* of parameters, not per module.**  Vitis clones on any
  actual/formal mismatch, so the module's own parameters must agree wherever one
  array reaches two of them (gemm's `v43` goes in as both `v0` and `v2`).  But
  they only need to agree *there*.  Parameters are unioned into classes by the
  actuals they share, and each class takes the max factor per (type, dim) over
  its members.

  Unifying across the whole module instead is what killed the first attempt:
  encoder has 12 caller arrays of which only 2 are passed at two positions, yet
  a module-wide max pushed all 48 reachable arrays to `cyclic 8 dim1 + 8 dim2`
  -- 64 banks apiece -- and Vitis died with `ERROR: [HLS 200-103] Out of
  Memory`.  By class, `v0` keeps 8x4 and `v2 u v5` take 4x8: half the banks, and
  `v0` is not over-partitioned at all.

  The conflicts are mostly subset relations anyway -- gemm's `v2` spec already
  contains `v0`'s and `v1`'s -- and where they are not, a larger cyclic factor
  still serves a smaller access pattern.

* **Propagation is transitive.**  Partitioning `top_p1`'s arrays is useless if
  `top` hands it unpartitioned ones -- Vitis would just clone `top_p1` instead.
  So the requirement flows up call edges to a fixpoint, ending at the design
  interface.

The cost is over-partitioning: parameters that DSE wanted split 4 ways get split
8, which spends BRAM and some LUT.  That is the trade being made -- area for
keeping one instance of the module the experiment is about.
"""

from __future__ import annotations

import re

_DEF_RE = re.compile(r"^void\s+([A-Za-z0-9_]+)\s*\(", re.M)
_PART_RE = re.compile(
    r"^\s*#pragma HLS array_partition variable=(?P<var>v\d+) "
    r"(?P<type>\w+) factor=(?P<factor>\d+) dim=(?P<dim>\d+)\s*$")


class Func:
    __slots__ = ("name", "params", "arrays", "body_start", "body_end", "indent")

    def __init__(self, name, params, arrays, body_start, body_end, indent):
        self.name, self.params, self.arrays = name, params, arrays
        self.body_start, self.body_end, self.indent = body_start, body_end, indent


def parse_functions(cpp: str) -> list[Func]:
    out = []
    for m in _DEF_RE.finditer(cpp):
        sig_end = cpp.find(")", m.end())
        if sig_end < 0:
            continue
        raw = [p.strip() for p in cpp[m.end():sig_end].split(",")]
        params, arrays = [], []
        for p in raw:
            n = re.search(r"(v\d+)", p)
            if not n:
                continue
            params.append(n.group(1))
            if "[" in p:
                arrays.append(n.group(1))
        bs = cpp.find("{", sig_end)
        depth, i = 0, bs
        while i < len(cpp):
            if cpp[i] == "{":
                depth += 1
            elif cpp[i] == "}":
                depth -= 1
                if depth == 0:
                    break
            i += 1
        out.append(Func(m.group(1), params, arrays, bs, i, "  "))
    return out


def unify(specs: list[set]) -> set:
    """Max factor per (type, dim) across the given partition specs."""
    best: dict[tuple[str, str], int] = {}
    for s in specs:
        for typ, factor, dim in s:
            k = (typ, dim)
            best[k] = max(best.get(k, 0), int(factor))
    return {(typ, str(f), dim) for (typ, dim), f in best.items()}


def param_specs(cpp: str, f: Func) -> dict[str, set]:
    """Per-parameter partition spec, as DSE left it."""
    body = cpp[f.body_start:f.body_end]
    per_param: dict[str, set] = {a: set() for a in f.arrays}
    for ln in body.split("\n"):
        m = _PART_RE.match(ln)
        if m and m.group("var") in per_param:
            per_param[m.group("var")].add(
                (m.group("type"), m.group("factor"), m.group("dim")))
    return per_param


def class_specs(cpp: str, f: Func, funcs: list[Func]) -> dict[str, set]:
    """Per-parameter spec after unioning parameters that share an actual array.

    Union-find over the module's array parameters: two join a class when some
    call site passes the same array to both.  Only those have to agree, so only
    those pay for over-partitioning.
    """
    per_param = param_specs(cpp, f)
    parent = {a: a for a in f.arrays}

    def find(x):
        while parent[x] != x:
            parent[x] = parent[parent[x]]
            x = parent[x]
        return x

    # `seen` spans every call site, not one line: an array reaching two formals
    # within a single call never happens, while reaching two *across* calls is
    # the whole problem (gemm's `v43` is `v2` in one call and `v0` in another).
    # Scoping this per call site silently produced zero unions, left every formal
    # on its own DSE spec, and so caused exactly the cloning it exists to prevent
    # -- gemm went from SHARED to CLONED x2, encoder to CLONED x4.
    seen: dict[str, str] = {}
    for g in funcs:
        for args in call_sites(cpp, g, f.name):
            for pos, actual in enumerate(args):
                if pos >= len(f.params):
                    continue
                formal = f.params[pos]
                if formal not in per_param:
                    continue
                if actual in seen:
                    ra, rb = find(seen[actual]), find(formal)
                    if ra != rb:
                        parent[ra] = rb
                else:
                    seen[actual] = formal

    merged: dict[str, set] = {}
    for a in f.arrays:
        merged[find(a)] = unify([merged.get(find(a), set()), per_param[a]])
    return {a: merged[find(a)] for a in f.arrays}


def call_sites(cpp: str, f: Func, callee: str) -> list[list[str]]:
    body = cpp[f.body_start:f.body_end]
    out = []
    for ln in body.split("\n"):
        if re.match(rf"\s*{re.escape(callee)}\s*\(", ln):
            out.append(re.findall(r"v\d+", ln))
    return out


def propagate(cpp: str, shared: list[str]) -> tuple[str, dict]:
    funcs = parse_functions(cpp)
    byname = {f.name: f for f in funcs}
    # per shared module: parameter -> its class's spec
    pspecs = {s: class_specs(cpp, byname[s], funcs) for s in shared if s in byname}
    pspecs = {k: v for k, v in pspecs.items() if any(v.values())}
    if not pspecs:
        return cpp, {}

    # (function, array) -> required spec
    need: dict[tuple[str, str], set] = {}
    for s, per in pspecs.items():
        for a, sp in per.items():
            if sp:
                need[(s, a)] = set(sp)

    for _ in range(len(funcs) + 2):          # fixpoint, bounded
        changed = False
        for f in funcs:
            for callee, per in pspecs.items():
                for args in call_sites(cpp, f, callee):
                    for pos, actual in enumerate(args):
                        if pos >= len(byname[callee].params):
                            continue
                        sp = per.get(byname[callee].params[pos])
                        if not sp:
                            continue
                        # the actual takes its formal's *class* spec, not the
                        # module-wide max -- that distinction is what keeps
                        # encoder inside Vitis's memory budget
                        k = (f.name, actual)
                        merged = unify([need.get(k, set()), sp])
                        if merged != need.get(k):
                            need[k] = merged
                            changed = True
            # ...and down into a *shared* callee.  One instance serves every
            # call site, so its formals must match the actuals handed to it.
            # Without this rule a shared module DSE could not optimise keeps a
            # flat interface while its callers pass it a partitioned array:
            # matrix_vector's `transpose` has a triangular loop bound, which
            # asserts inside scalehls-opt (BufferViewFlowAnalysis: "Invalid
            # entry region without an attached successor region"), so DSE gives
            # up on it -- and it then sat next to a 16x8-partitioned fn_503
            # declaring nothing at all for the same array.
            for callee in shared:
                g = byname.get(callee)
                if g is None:
                    continue
                for args in call_sites(cpp, f, callee):
                    for pos, actual in enumerate(args):
                        if pos >= len(g.params):
                            continue
                        req = need.get((f.name, actual))
                        if not req:
                            continue
                        k = (callee, g.params[pos])
                        merged = unify([need.get(k, set()), req])
                        if merged != need.get(k):
                            need[k] = merged
                            changed = True

            # a requirement on f's own parameter flows to whoever calls f
            for g in funcs:
                for args in call_sites(cpp, g, f.name):
                    for pos, actual in enumerate(args):
                        if pos >= len(f.params):
                            continue
                        req = need.get((f.name, f.params[pos]))
                        if not req:
                            continue
                        k = (g.name, actual)
                        merged = unify([need.get(k, set()), req])
                        if merged != need.get(k):
                            need[k] = merged
                            changed = True
        if not changed:
            break

    # rewrite: drop existing array_partition for governed arrays, insert the spec
    for f in sorted(funcs, key=lambda x: -x.body_start):
        governed = {a: sp for (fn, a), sp in need.items() if fn == f.name and sp}
        if not governed:
            continue
        body = cpp[f.body_start:f.body_end]
        lines = body.split("\n")
        kept = [ln for ln in lines
                if not (_PART_RE.match(ln) and _PART_RE.match(ln).group("var") in governed)]
        # A governed array is not always a parameter.  Encoder's fn_3/fn_4/fn_5
        # thread local buffers between their two fn_2948 calls, and those
        # locals are declared partway down the body -- emitting their pragma at
        # the top gives "[HLS 207-3776] use of undeclared identifier 'v47'" and
        # csynth dies in three seconds.  Parameters go at the top; locals go
        # directly after their declaration.
        params = set(f.arrays)
        top_ins: list[str] = []
        local_ins: dict[str, list[str]] = {}
        for a in sorted(governed, key=lambda x: int(x[1:])):
            prags = [f"  #pragma HLS array_partition variable={a} "
                     f"{typ} factor={factor} dim={dim}"
                     for typ, factor, dim in sorted(governed[a], key=lambda t: t[2])]
            (top_ins.extend(prags) if a in params
             else local_ins.__setitem__(a, prags))

        cut = 1  # after the line holding '{'
        merged = kept[:cut] + top_ins + kept[cut:]
        if local_ins:
            out: list[str] = []
            for ln in merged:
                out.append(ln)
                for a in [x for x in local_ins
                          if re.match(rf"\s*[A-Za-z_][\w:<>,\s]*?\s{re.escape(x)}\s*\[", ln)
                          and ";" in ln]:
                    out.extend(local_ins.pop(a))
            # anything whose declaration was not found is dropped rather than
            # emitted into a scope where it does not resolve
            merged = out
        cpp = cpp[:f.body_start] + "\n".join(merged) + cpp[f.body_end:]

    return cpp, {k: sorted(v) for k, v in need.items()}


_FOR_RE = re.compile(r"^(\s*)for \(int (v\d+) = ", re.M)


def unroll_matched(cpp: str, shared: list[str], need: dict) -> tuple[str, list[str]]:
    """Give a shared module that DSE could not touch the parallelism its
    partitioning now allows.

    `propagate` makes the interfaces agree; it does not make the body use them.
    matrix_vector's `transpose` is the case -- DSE asserts on its triangular
    bound, so it stayed a flat serial 64x64 loop beside a 16x8-wide fn_503.

    The unroll factor is min(factor) over the governing array's dims.  Both
    `A[i][j]` and `A[j][i]` have to stay conflict-free: under
    `cyclic k1 dim=1, k2 dim=2`, unrolling the inner loop by u spreads the first
    access across u distinct dim-2 banks and the second across u distinct dim-1
    banks, so u <= min(k1, k2).  For fn_503's 16x8 that is 8: 2016 swaps become
    252.  Skipped where DSE already left a pipeline/unroll directive -- that
    body has a schedule and this would fight it.
    """
    notes: list[str] = []
    for s in shared:
        funcs = {f.name: f for f in parse_functions(cpp)}
        f = funcs.get(s)
        if f is None:
            continue
        body = cpp[f.body_start:f.body_end]
        if "#pragma HLS pipeline" in body or "#pragma HLS unroll" in body:
            continue
        factors = [int(fac) for (fn, _a), sp in need.items() if fn == s
                   for _t, fac, _d in sp]
        if not factors:
            continue
        u = min(factors)
        if u < 2:
            continue
        fors = [(m.start(), m.group(1)) for m in _FOR_RE.finditer(body)]
        if not fors:
            continue
        pos, indent = fors[-1]                      # innermost
        nl = body.index("\n", pos) + 1
        prag = f"{indent}  #pragma HLS unroll factor={u}\n"
        cpp = cpp[:f.body_start] + body[:nl] + prag + body[nl:] + cpp[f.body_end:]
        notes.append(f"[unroll] {s} inner loop x{u} (DSE left it serial)")
    return cpp, notes
