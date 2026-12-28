#!/usr/bin/env python3
"""
Build the four ScaleHLS comparison designs per benchmark group, reproducing the
methodology of vitis_synth/encoder/hls_files/ for the rest of the REAL set.

    <group>_base              baseline designs, no DSE
    <group>_base_scale_dse    baseline designs, ScaleHLS DSE
    <group>_arch              Lemonade shared-module design, no DSE
    <group>_arch_scale_dse    Lemonade shared-module design, DSE on the shared fn

The point of the four is the Pareto story: sharing (arch) cuts area but costs
delay; running DSE on the shared function recovers the delay and lands a new
Pareto-optimal point. Encoder reference:

    arch            area  0.44  cycles 48898
    base            area  2.25  cycles 20749
    arch_scale_dse  area 15.66  cycles  7123
    base_scale_dse  area 33.80  cycles  1070

Inputs are the C sources in vitis_synth/MICRO_SYNTH/hls_files/REAL/, NOT the
pre-baked DATASET MLIR: that MLIR retains scf.if which segfaults ScaleHLS
FuncPreprocess, and the HLS_DATASET C++ is ap_int-typed which cgeist cannot
lower (it dies inside Vitis ap_private.h). The REAL sources are int-typed and
self-contained, so cgeist raises them to clean affine MLIR.

    ./build_scale_v2.py --dry-run
    ./build_scale_v2.py --groups gemm
"""

from __future__ import annotations

import argparse
import re
import shutil
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent


import os

# Artifact repository root (scripts/scalehls_flow/ -> repo).
REPO = HERE.parent.parent
SRC_ROOT = REPO / "benchmarks"
OUT_ROOT = REPO / "runs" / "synth" / "perf"
# ScaleHLS / Polygeist binaries: LEMONADE_TOOL_DIRS (os.pathsep-separated),
# else whatever is already on PATH.
TOOL_DIRS = [Path(d) for d in os.environ.get("LEMONADE_TOOL_DIRS", "").split(os.pathsep) if d]
# cgeist ships no builtin headers; point CLANG_RESOURCE_DIR at a clang
# resource include dir (`clang -print-resource-dir`/include) if needed.
CLANG_RESOURCE = Path(os.environ.get("CLANG_RESOURCE_DIR", "/nonexistent"))

GROUPS = ["encoder", "mlp_activations", "poly_datamining",
          "flow_gnn_linear", "poly_gemm", "poly_matrix_vector"]
VARIANTS = ["base", "base_scale_dse", "arch", "arch_scale_dse"]

PART = "xczu9eg-ffvb1156-2-e"
CLOCK_NS = 10

# arch_scale_dse: DSE only the shared module (encoder reference) or every
# eligible function. See build_arch() for why this changes the conclusion.
DSE_ALL = False

# Re-inject `inline off` / `unroll off=true` on the shared modules, which the
# cgeist round-trip discards and ScaleHLS cannot re-emit. See
# inject_module_pragmas(). Note the two reference sets disagree:
# vitis_synth/encoder/hls_files (the scale_hls reference) uses NEITHER, while
# MICRO_SYNTH/hls_files/REAL (the area experiment) uses both -- so this changes
# which reference the output matches.
PRESERVE_PRAGMAS = True

# The first two mirror the head of -scalehls-dse-pipeline. Without
# materialize-reduction, a loop-carried reduction (affine.for with iter_args,
# e.g. the max in encoder's relu) is emitted as `bool v47 = v46 > ap_int<32> v48;`
# -- the iter_arg is never declared and the C++ does not compile.
NON_DSE_OPT_ARGS = [
    "--scalehls-materialize-reduction",
    "--affine-simplify-structures",
    "--scalehls-simplify-affine-if",
    "--scalehls-affine-store-forward",
    "--canonicalize",
    "--cse",
    "--affine-scalrep",
]

RUN_HLS_TCL = f"""\
open_project project_1
set_top top
add_files top.cpp
open_solution "solution1"
set_part {{{PART}}}
create_clock -period {CLOCK_NS} -name default
csynth_design
exit
"""

TOP_H = """\
#ifndef TOP_H
#define TOP_H
#include <ap_int.h>
#endif
"""


class BuildError(RuntimeError):
    pass


def setup_path() -> None:
    import os
    extra = [str(d) for d in TOOL_DIRS if d.is_dir()]
    os.environ["PATH"] = os.pathsep.join(extra + [os.environ.get("PATH", "")])


def run(cmd: list[str], *, stdin: bytes | None = None,
        log: Path | None = None, timeout: int = 3600) -> bytes:
    p = subprocess.run(cmd, input=stdin, capture_output=True, timeout=timeout)
    if log is not None:
        log.parent.mkdir(parents=True, exist_ok=True)
        log.write_bytes(p.stderr)
    if p.returncode != 0:
        tail = p.stderr.decode(errors="replace").strip().splitlines()[-20:]
        raise BuildError(f"{cmd[0]} failed:\n  " + "\n  ".join(tail))
    return p.stdout


# --------------------------------------------------------------------------
# front end
# --------------------------------------------------------------------------


def cgeist(src: Path, out: Path, logs: Path) -> str:
    """C/C++ -> affine MLIR.  -raise-scf-to-affine here (not as a separate
    polygeist-opt pass) is what leaves the IR free of the scf.if that crashes
    ScaleHLS FuncPreprocess."""
    cmd = ["cgeist", str(src), "-function=*", "-S", "-O0",
           "-memref-fullrank", "-raise-scf-to-affine"]
    if CLANG_RESOURCE.is_dir():
        cmd.append(f"-I{CLANG_RESOURCE}")
    text = run(cmd, log=logs / f"cgeist_{src.stem}.stderr.txt").decode(errors="replace")
    if "func.func" not in text:
        raise BuildError(f"cgeist produced no functions for {src.name}")
    out.write_text(text)
    return text


# --------------------------------------------------------------------------
# MLIR surgery
# --------------------------------------------------------------------------

_FUNC_RE = re.compile(r"func\.func\s+(private\s+)?@([A-Za-z0-9_$.]+)")
_CALL_RE = re.compile(r"\bcall\s+@([A-Za-z0-9_$.]+)")
_ALIAS_RE = re.compile(r"^#[A-Za-z_][\w]*\s*=\s*.*$", re.MULTILINE)
_LINKAGE_RE = re.compile(r"\s+attributes\s+\{llvm\.linkage\s*=\s*#llvm\.linkage<external>\}")


def demangle(sym: str) -> str:
    """Itanium `_Z<len><name>...` -> `<name>`; leave plain names alone."""
    m = re.match(r"_Z(\d+)", sym)
    if m:
        n = int(m.group(1))
        base = sym[m.end():m.end() + n]
        if len(base) == n:
            return re.sub(r"\W", "_", base)
    return re.sub(r"\W", "_", sym)


def demangle_module(text: str) -> str:
    """Rewrite every mangled symbol to its clean C name, so the emitted C++
    reads like the reference (fn_2948(...)) and the allocation pragma can name
    the function."""
    for sym in sorted(set(_FUNC_RE.findall(text) and
                          [m.group(2) for m in _FUNC_RE.finditer(text)]),
                      key=len, reverse=True):
        clean = demangle(sym)
        if clean != sym:
            text = re.sub(rf"@{re.escape(sym)}\b", f"@{clean}", text)
    return text


def module_aliases(text: str) -> list[str]:
    """Top-level `#set0 = affine_set<...>` / `#map = affine_map<...>` lines.
    A standalone extraction that omits these will not parse."""
    body = text[:text.index("module")] if "module" in text else text
    return _ALIAS_RE.findall(body)


def _body_brace(text: str, start: int) -> int:
    paren = text.find("(", start)
    depth, i = 0, paren
    while i < len(text):
        if text[i] == "(":
            depth += 1
        elif text[i] == ")":
            depth -= 1
            if depth == 0:
                nxt = text.find("{", i + 1)
                if nxt == -1:
                    return -1
                if "attributes" in text[i + 1:nxt]:
                    d, j = 0, nxt
                    while j < len(text):
                        if text[j] == "{":
                            d += 1
                        elif text[j] == "}":
                            d -= 1
                            if d == 0:
                                nl = text.find("\n", j + 1)
                                b = text.find("{", j + 1)
                                return -1 if b == -1 or (nl != -1 and b > nl) else b
                        j += 1
                return nxt
        i += 1
    raise BuildError("unclosed '(' in func signature")


def func_span(text: str, sym: str) -> tuple[int, int]:
    m = re.search(rf"func\.func\s+(?:private\s+)?@{re.escape(sym)}\b", text)
    if m is None:
        raise BuildError(f"no @{sym} in module")
    i = _body_brace(text, m.start())
    if i == -1:
        eol = text.find("\n", m.start())
        return m.start(), (len(text) if eol == -1 else eol)
    d = 0
    while i < len(text):
        if text[i] == "{":
            d += 1
        elif text[i] == "}":
            d -= 1
            if d == 0:
                return m.start(), i + 1
        i += 1
    raise BuildError(f"unclosed body @{sym}")


def func_text(text: str, sym: str) -> str:
    a, b = func_span(text, sym)
    return _LINKAGE_RE.sub("", text[a:b])


def funcs(text: str) -> list[str]:
    return [m.group(2) for m in _FUNC_RE.finditer(text)]


def call_counts(text: str) -> dict[str, int]:
    c: dict[str, int] = {}
    for x in _CALL_RE.findall(text):
        c[x] = c.get(x, 0) + 1
    return c


def loop_count(text: str, sym: str) -> int:
    return len(re.findall(r"\baffine\.for\b", func_text(text, sym)))


def write_module(aliases: list[str], bodies: list[str], out: Path) -> None:
    head = "\n".join(aliases) + ("\n" if aliases else "")
    out.write_text(head + "module {\n" + "\n\n".join(bodies) + "\n}\n")


def rename_sym(text: str, old: str, new: str) -> str:
    return re.sub(rf"@{re.escape(old)}\b", f"@{new}", text)


# --------------------------------------------------------------------------
# ScaleHLS
# --------------------------------------------------------------------------


def plain_cpp(src: Path, logs: Path, tag: str, top: str) -> str:
    opt = run(["scalehls-opt", f"--scalehls-func-preprocess=top-func={top}",
               *NON_DSE_OPT_ARGS, str(src)],
              log=logs / f"plain_opt_{tag}.stderr.txt")
    return run(["scalehls-translate", "--scalehls-emit-hlscpp"], stdin=opt,
               log=logs / f"plain_tr_{tag}.stderr.txt").decode(errors="replace")


def dse_cpp(src: Path, top: str, config: Path, logs: Path, tag: str) -> str:
    opt = run(["scalehls-opt",
               f"-scalehls-dse-pipeline=top-func={top} target-spec={config}",
               str(src)], log=logs / f"dse_opt_{tag}.stderr.txt")
    return run(["scalehls-translate", "--scalehls-emit-hlscpp"], stdin=opt,
               log=logs / f"dse_tr_{tag}.stderr.txt").decode(errors="replace")


# --------------------------------------------------------------------------
# C++ surgery
# --------------------------------------------------------------------------


def cpp_span(text: str, name: str) -> tuple[int, int]:
    m = re.search(rf"^void\s+{re.escape(name)}\s*\(", text, re.MULTILINE)
    if m is None:
        raise BuildError(f"no C++ definition of {name}()")
    i = text.index("{", m.end() - 1)
    d = 0
    while i < len(text):
        if text[i] == "{":
            d += 1
        elif text[i] == "}":
            d -= 1
            if d == 0:
                return m.start(), i + 1
        i += 1
    raise BuildError(f"unclosed C++ body {name}")


def cpp_text(text: str, name: str) -> str:
    a, b = cpp_span(text, name)
    return text[a:b]


class Param:
    def __init__(self, raw: str):
        self.raw = raw.strip()
        m = re.match(r"^(.*?)([A-Za-z_]\w*)\s*((?:\[[^\]]*\])*)$", self.raw)
        if not m:
            raise BuildError(f"unparsed param {raw!r}")
        self.type, self.name, self.dims = m.group(1).strip(), m.group(2), m.group(3)

    def decl(self, new: str) -> str:
        return f"{self.type} {new}{self.dims}"

    def key(self) -> tuple[str, str]:
        """Call-site compatibility: type and dimensions only. The parameter NAME
        must be excluded -- a standalone DSE run renumbers SSA values (v21 ->
        v0), so comparing raw text would report a signature change on every
        function and block every splice."""
        return (self.type, self.dims)


def cpp_params(text: str, name: str) -> list[Param]:
    a, _ = cpp_span(text, name)
    o = text.index("(", a)
    d, i = 0, o
    while i < len(text):
        if text[i] == "(":
            d += 1
        elif text[i] == ")":
            d -= 1
            if d == 0:
                break
        i += 1
    inner = text[o + 1:i]
    return [Param(p) for p in inner.split(",") if p.strip()]


def emit_top(entries: list[tuple[str, list[Param]]]) -> str:
    decls, calls = [], []
    for idx, (fn, ps) in enumerate(entries):
        names = []
        for p in ps:
            nm = f"a{idx}_{p.name}"
            decls.append("  " + p.decl(nm))
            names.append(nm)
        calls.append(f"  {fn}({', '.join(names)});")
    return ("void top(\n" + ",\n".join(decls) + "\n) {\n" + "\n".join(calls) + "\n}\n")


def inject_module_pragmas(cpp: str, shared: list[str], *, roll_loops: bool) -> str:
    """Re-add `#pragma HLS inline off` (and optionally `unroll off=true`) to the
    shared modules.

    HAND-MAINTAINED. cgeist discards every `#pragma HLS` on the way into MLIR and
    ScaleHLS cannot re-emit these: EmitHLSCpp only ever writes `#pragma HLS
    inline` / `unroll` in their positive form, with no "off" code path at all.
    So the directives the REAL/ arch sources rely on are lost by the round-trip.

    Measured on flow_gnn: the original arch source has `inline off` on fn_33 and
    `unroll off=true` on its loop and synthesizes to LUT 753 / DSP 6; the
    round-trip without them gives LUT 3122 / DSP 15.

    `inline off` matters for correctness of the experiment, not just size --
    `#pragma HLS allocation ... limit=1` constrains *function instances*, so if
    Vitis inlines the shared module there are no instances left to constrain and
    the sharing being measured silently disappears.

    roll_loops=False for the _scale_dse variants: `unroll off` there would undo
    exactly the unrolling DSE just chose.
    """
    for fn in shared:
        try:
            a, b = cpp_span(cpp, fn)
        except BuildError:
            continue
        body = cpp[a:b]
        cut = body.index("\n", body.index("{")) + 1
        body = body[:cut] + "  #pragma HLS inline off\n" + body[cut:]
        if roll_loops:
            # ScaleHLS writes `for (...) {\t// L5`, so the `{` is not followed
            # directly by a newline -- allow trailing comment text after it.
            #
            # EVERY loop level, not just the outermost.  `\s*` for the indent was
            # greedy across newlines, so a two-level nest got a single pragma
            # that bound the OUTER loop and left the inner one free -- and Vitis
            # then unrolled the inner loop, which is the opposite of what
            # roll_loops is for.  datamining's fn_138 came out at 118 cycles
            # against the reference arch's 8064 (inner loop unrolled 48x), for
            # +31% LUT.  `[ \t]*` cannot cross a line, so each `for` is matched.
            body = re.sub(r"^([ \t]*)(for \([^\n]*\{[^\n]*)$",
                          r"\1\2\n\1  #pragma HLS unroll off=true",
                          body, flags=re.M)
        cpp = cpp[:a] + body + cpp[b:]
    return cpp


def inject_allocation(cpp: str, shared: list[str]) -> str:
    """Re-add the sharing directive.  ScaleHLS never emits it, and without it
    Vitis instantiates the shared module once per call site -- the arch would
    then measure LARGER than the baseline and invert the result."""
    if not shared:
        return cpp
    a, b = cpp_span(cpp, "top")
    body = cpp[a:b]
    # insert after the end of the line holding the body's '{' so the pragma does
    # not share a line with ScaleHLS's trailing "// L<n>" comment
    cut = body.index("\n", body.index("{")) + 1
    prag = "".join(
        f"#pragma HLS allocation function instances = {s} limit = 1\n" for s in shared)
    return cpp[:a] + body[:cut] + prag + body[cut:] + cpp[b:]


HEADER = """\
//===------------------------------------------------------------*- C++ -*-===//
//
// Automatically generated file for High-level Synthesis (HLS).
//
//===----------------------------------------------------------------------===//

#include <algorithm>
#include <ap_axi_sdata.h>
#include <ap_fixed.h>
#include <ap_int.h>
#include <hls_math.h>
#include <hls_stream.h>
#include <math.h>
#include <stdint.h>
#include <string.h>

using namespace std;

"""


# --------------------------------------------------------------------------
# plan
# --------------------------------------------------------------------------


class Plan:
    def __init__(self, group: str):
        d = SRC_ROOT / group
        if not d.is_dir():
            raise BuildError(f"no sources for {group}: {d}")
        self.group = group
        self.arch = d / f"{group}_arch.cpp"
        if not self.arch.is_file():
            raise BuildError(f"missing {self.arch}")
        self.bases = sorted(
            [p for p in d.iterdir()
             if p.suffix in (".c", ".cpp")
             and not p.stem.endswith("_arch") and not p.stem.endswith("_func")],
            key=lambda p: p.name)
        if not self.bases:
            raise BuildError(f"no baseline designs in {d}")


def arch_shared(text: str) -> list[str]:
    """Shared modules = called more than once. Those are what the allocation
    pragma and the DSE target."""
    counts = call_counts(text)
    return [f for f in funcs(text) if counts.get(f, 0) > 1]


# --------------------------------------------------------------------------
# builders
# --------------------------------------------------------------------------


def polygeist_inline(src: Path, dst: Path, logs: Path, tag: str) -> str:
    out = run(["polygeist-opt", "--inline", str(src)],
              log=logs / f"inline_{tag}.stderr.txt")
    dst.write_bytes(out)
    return out.decode(errors="replace")


def make_dse_able(mod_text: str, fn: str, aliases: list[str], work: Path,
                  logs: Path) -> str | None:
    """Fold `fn`'s callees into it so DSE will accept it, or None if that fails.

    ScaleHLS cannot explore across a call, so a function containing one is
    otherwise skipped -- and for encoder that skipped all three
    single_head_attn_* blocks, i.e. the entire compute. The reference
    run_scalehls_dse.py handles exactly this in its "attention" mode by
    extracting {softmax_N, single_head_attn_N} and running polygeist --inline
    before DSE. Same idea, applied generically."""
    wanted = [*callees(mod_text, fn), fn]
    pre = work / f"pre_inline_{fn}.mlir"
    write_module(aliases, [func_text(mod_text, s) for s in wanted], pre)
    try:
        inlined = polygeist_inline(pre, work / f"inlined_{fn}.mlir", logs, fn)
    except (BuildError, subprocess.TimeoutExpired) as e:
        print(f"    {fn}: inline failed ({str(e).splitlines()[0][:60]})", flush=True)
        return None
    body = func_text(inlined, fn)
    if _CALL_RE.findall(body):
        print(f"    {fn}: still has calls after inlining, skipping", flush=True)
        return None
    return body


def dse_leaves(mod_text: str, skeleton: str, candidates: list[str],
               aliases: list[str], work: Path, logs: Path, config: Path,
               tag: str) -> str:
    """DSE every function ScaleHLS can take as a top-func, splicing each result
    back into `skeleton`.

    ScaleHLS accepts a function only if it has >=1 loop band and no call: a
    loop-free top aborts in combLoopDesignSpaces (DesignSpaceExplore.cpp:438),
    and DesignSpaceExplore.cpp:895 says "TODO: Support to contain sub-functions",
    so anything with a call is out. Failures are non-fatal -- the plain body
    stays and coverage is reported."""
    # Prepare each leaf in order, run the (independent, stdin/stdout-only)
    # ScaleHLS DSE calls concurrently, then splice in candidate order, so the
    # result is the same as running them one after another.
    leaves = []
    for fn in candidates:
        body = func_text(mod_text, fn)
        loops = len(re.findall(r"\baffine\.for\b", body))
        calls = len(_CALL_RE.findall(body))
        if calls:
            # inline rather than skip: skipping cost encoder all three
            # single_head_attn_* blocks, so base_scale_dse came out with
            # 126 DSPs against the reference's 1152.
            folded = make_dse_able(mod_text, fn, aliases, work, logs)
            if folded is None:
                continue
            body = folded
            loops = len(re.findall(r"\baffine\.for\b", body))
            print(f"    inlined callees into {fn} ({loops} loop bands)", flush=True)
        if loops == 0:
            print(f"    skip {fn}: no loop bands", flush=True)
            continue
        kern = work / f"leaf_{fn}.mlir"
        write_module(aliases, [body], kern)
        leaves.append((fn, kern))

    def one(leaf):
        fn, kern = leaf
        try:
            return dse_cpp(kern, fn, config, logs, f"leaf_{fn}"), None
        except (BuildError, subprocess.TimeoutExpired) as e:
            return None, e

    import concurrent.futures as cf
    jobs = max(1, int(os.environ.get("LEMONADE_DSE_JOBS", "4")))
    with cf.ThreadPoolExecutor(max_workers=jobs) as ex:
        results = list(ex.map(one, leaves))

    for (fn, _), (dsed, err) in zip(leaves, results):
        if err is not None:
            print(f"    DSE FAILED on {fn}, keeping plain body: "
                  f"{str(err).splitlines()[0][:80]}", flush=True)
            continue
        try:
            before = [p.key() for p in cpp_params(skeleton, fn)]
            after = [p.key() for p in cpp_params(dsed, fn)]
        except BuildError:
            continue
        if before != after:
            print(f"    {fn}: DSE changed the signature; not splicing "
                  f"(call sites would break)", flush=True)
            continue
        a, b = cpp_span(skeleton, fn)
        skeleton = skeleton[:a] + cpp_text(dsed, fn) + skeleton[b:]
        print(f"    DSE'd {fn}", flush=True)
    return skeleton


def callees(text: str, sym: str) -> list[str]:
    """Transitive callees of `sym`, callee-first (definition order for C++)."""
    seen, order, stack = set(), [], [sym]
    while stack:
        cur = stack.pop()
        for c in _CALL_RE.findall(func_text(text, cur)):
            if c not in seen and c in funcs(text):
                seen.add(c)
                order.append(c)
                stack.append(c)
    return list(reversed(order))


def build_base(plan: Plan, work: Path, logs: Path, config: Path, *, dse: bool) -> str:
    """Each root function is one baseline design. A single file may hold several
    (DNN_Blocks_1.cpp defines both dnn_chain_1 and dnn_chain_2). Every symbol is
    prefixed per design so helpers with identical names in different files
    (l1_batchnorm, polybench_isqrt) cannot collide when concatenated."""
    bodies: list[str] = []
    entries: list[tuple[str, list[Param]]] = []
    idx = 0
    for src in plan.bases:
        raw = cgeist(src, work / f"{src.stem}.mlir", logs)
        text = demangle_module(raw)
        aliases = module_aliases(text)
        counts = call_counts(text)
        roots = [f for f in funcs(text) if counts.get(f, 0) == 0]
        if not roots:
            raise BuildError(f"{src.name}: no uncalled root function")
        for root in roots:
            wanted = [*callees(text, root), root]
            mod = text
            renames = {s: f"d{idx}_{s}" for s in wanted}
            for old, new in renames.items():
                mod = rename_sym(mod, old, new)
            label = renames[root]
            kern = work / f"{label}.mlir"
            write_module(aliases, [func_text(mod, renames[s]) for s in wanted], kern)

            cpp = plain_cpp(kern, logs, label, label)
            if dse:
                # Do NOT run DSE on the design root: it is usually call-only
                # (encoder's top just calls softmax_*/attn_*/relu_*) and ScaleHLS
                # aborts on an empty loop-band list. DSE each leaf instead and
                # splice -- the same thing the encoder reference did when it
                # produced attn1_pre_softmax.
                kern_text = kern.read_text()
                cpp = dse_leaves(kern_text, cpp, [renames[s] for s in wanted],
                                 aliases, work, logs, config, f"base/{label}")

            for s in wanted:                     # callees first, then the root
                bodies.append(cpp_text(cpp, renames[s]))
            entries.append((label, cpp_params(cpp, label)))
            idx += 1
    return HEADER + "\n\n".join(bodies) + "\n\n" + emit_top(entries)


def build_arch(plan: Plan, work: Path, logs: Path, config: Path, *, dse: bool) -> str:
    raw = cgeist(plan.arch, work / f"{plan.group}_arch.mlir", logs)
    text = demangle_module(raw)
    aliases = module_aliases(text)
    shared = arch_shared(text)

    whole = work / f"{plan.group}_arch_clean.mlir"
    write_module(aliases, [func_text(text, f) for f in funcs(text)], whole)
    skeleton = plain_cpp(whole, logs, f"{plan.group}_arch", "top")

    if dse:
        # Which functions to DSE is the whole experiment.
        #
        # shared-only (the encoder reference): DSE just the shared module. The
        # rest of the design stays small, so the area won from sharing survives
        # and the point lands BELOW base_scale_dse on the area axis -- that is
        # the new Pareto-optimal point the paper claims.
        #
        # all: DSE every eligible function. Fairer against a fully-DSE'd
        # baseline, but it unrolls the whole design and throws the area
        # advantage away -- measured on gemm, arch_scale_dse went to 54.07 area
        # vs base_scale_dse 44.50, i.e. dominated.
        targets = funcs(text) if DSE_ALL else shared
        skeleton = dse_leaves(whole.read_text(), skeleton, targets,
                              aliases, work, logs, config, f"arch/{plan.group}")

    body = skeleton if skeleton.lstrip().startswith("//===") else HEADER + skeleton
    if PRESERVE_PRAGMAS:
        body = inject_module_pragmas(body, shared, roll_loops=not dse)
    return inject_allocation(body, shared)


def write_project(out: Path, cpp: str) -> None:
    out.mkdir(parents=True, exist_ok=True)
    (out / "top.cpp").write_text(cpp)
    (out / "top.h").write_text(TOP_H)
    (out / "run_hls.tcl").write_text(RUN_HLS_TCL)


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__,
                                 formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--groups", nargs="+", default=GROUPS, choices=GROUPS, metavar="G")
    ap.add_argument("--variants", nargs="+", default=VARIANTS, choices=VARIANTS, metavar="V")
    ap.add_argument("--config", type=Path, default=HERE / "config.json")
    ap.add_argument("--out", type=Path, default=OUT_ROOT)
    ap.add_argument("--no-preserve-pragmas", dest="preserve", action="store_false",
                    help="do NOT re-inject inline off / unroll off on shared modules\n"
                         "(matches vitis_synth/encoder, which uses neither)")
    ap.add_argument("--dse-all", action="store_true",
                    help="arch_scale_dse: DSE every eligible function instead of "
                         "only the shared module (changes the conclusion -- see build_arch)")
    ap.add_argument("--dry-run", action="store_true")
    ap.add_argument("--keep-work", action="store_true")
    args = ap.parse_args()
    global DSE_ALL, PRESERVE_PRAGMAS
    DSE_ALL = args.dse_all
    PRESERVE_PRAGMAS = args.preserve
    setup_path()

    if args.dry_run:
        for g in args.groups:
            try:
                p = Plan(g)
            except BuildError as e:
                print(f"[{g}] {e}")
                continue
            print(f"[{g}] arch={p.arch.name} bases={[b.name for b in p.bases]}")
        return 0

    work_root = args.out.parent / "_work_v2"
    built, failed = 0, []
    for g in args.groups:
        try:
            plan = Plan(g)
        except BuildError as e:
            print(f"[{g}] PLAN ERROR: {e}", file=sys.stderr)
            continue
        for v in args.variants:
            work = work_root / g / v
            work.mkdir(parents=True, exist_ok=True)
            logs = work / "logs"
            out = args.out / g / f"{g}_{v}"
            print(f"[{g}/{v}] building", flush=True)
            try:
                fn = build_base if v.startswith("base") else build_arch
                cpp = fn(plan, work, logs, args.config.resolve(),
                         dse=v.endswith("_scale_dse"))
                write_project(out, cpp)
                built += 1
                print(f"[{g}/{v}] ok ({len(cpp.splitlines())} lines)", flush=True)
            except (BuildError, subprocess.TimeoutExpired) as e:
                print(f"[{g}/{v}] FAILED: {str(e).splitlines()[0][:150]}",
                      file=sys.stderr, flush=True)
                failed.append((g, v, str(e).splitlines()[0][:120]))

    if not args.keep_work:
        for g in args.groups:
            shutil.rmtree(work_root / g, ignore_errors=True)

    print(f"\nBuilt {built} project(s).")
    for g, v, m in failed:
        print(f"  FAILED {g}/{v}: {m}")
    return 2 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
