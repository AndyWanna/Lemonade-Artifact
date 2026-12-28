#!/usr/bin/env python3
"""Functional equivalence by C simulation: original C, baseline and Lemonade's
design, on many random input vectors.

    csim_check.py [--root DIR] [--runner vitis|gxx] [--vectors N] [-j J] [TEST ...]

For each test case, DIR/<test>/ must hold base/base.mlir and arch/arch.mlir
(as seeded by scripts/perf_flow.sh --skip-synth; scripts/check_equivalence.sh
does both). Placeholder benchmarks are also checked at the placeholder level
(base_placeholder.mlir, arch_placeholder.mlir, against the learning input in
benchmarks/<test>/2_learning_input) as test "<test>@placeholder".

One harness per test case holds three versions of the same computation:

  orig  the C program(s) in benchmarks/<test>/1_input_c, unchanged, each file's
        entry chosen as the flow does (first function whose name contains
        "top", else the last one; scripts/scalehls_flow/gt/prep_base.py), then
        any extra entries (benchmarks/<test>/extra_entries.json);
  base  base.mlir: the frontend's lowering of those programs, emitted as HLS
        C++ by ScaleHLS exactly as the synthesis flow does (no DSE);
  arch  arch.mlir: Lemonade's design, emitted the same way. Its buffers may be
        padded (shared functions are widened to one shape); logical data goes
        in the leading corner and the padding is filled with random values, so
        a design that reads padding shows up as a difference.

Each version is its own translation unit, in its own namespace. The testbench
draws a vector of inputs, runs all three on identical copies, and compares the
arguments afterwards in three legs: orig vs base (the frontend), orig vs arch
(the end-to-end claim) and base vs arch (Lemonade alone).

Inputs are drawn per regime (benchmarks/csim.csv picks the regimes and vector
count per test case):

  small   [2, 17]
  signed  [-1024, 1024]
  full    the whole int32 range, with 1 draw in 16 taken from
          {0, 1, -1, INT_MIN, INT_MAX}
  pos     [1, 1024]

Everything is compiled with -fwrapv: signed overflow wraps, as in the
generated hardware and in ap_int<32>, rather than being undefined. Because
+, - and * agree modulo 2^32, any regime is a valid test for a design built
from them. Test cases that divide take only regimes in which the original
program never divides by zero (benchmarks/csim.csv says why).

Runners: `vitis` runs `csim_design -O` in Vitis HLS (vitis_hls on PATH);
`gxx` compiles the same files with g++ and the open-source ap_int headers
(AP_INCLUDE) for reviewers without Vitis. Results: DIR/<test>/csim/result.txt
and DIR/csim_results.csv. Exit status 0 only if every leg of every test
matched on every vector.
"""
from __future__ import annotations

import argparse
import csv
import json
import os
import re
import shutil
import subprocess
import sys
import time
from concurrent.futures import ThreadPoolExecutor
from dataclasses import dataclass
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(REPO / "scripts" / "scalehls_flow" / "gt"))
from build_gt import name_constant_returns  # noqa: E402  same fix-up the build applies

# build_scale_v2.plain_cpp: the passes the synthesis flow's non-DSE build uses
OPT_PASSES = ["--scalehls-materialize-reduction", "--affine-simplify-structures",
              "--scalehls-simplify-affine-if", "--scalehls-affine-store-forward",
              "--canonicalize", "--cse", "--affine-scalrep"]


def _run(cmd, **kw):
    r = subprocess.run(cmd, capture_output=True, text=True, **kw)
    if r.returncode != 0:
        raise SystemExit(f"{cmd[0]} failed: {r.stderr.strip().splitlines()[-1:]}")
    return r.stdout


def emit_cpp(mlir_path: Path, out: Path, top: str) -> None:
    """MLIR -> HLS C++ without DSE, as the synthesis flow builds `base`/`arch`."""
    raised = _run(["polygeist-opt", "--raise-scf-to-affine", str(mlir_path)])
    lowered = _run(["scalehls-opt", f"--scalehls-func-preprocess=top-func={top}", *OPT_PASSES],
                   input=raised)
    out.write_text(_run(["scalehls-translate", "--scalehls-emit-hlscpp"],
                        input=name_constant_returns(lowered)))

REGIMES = {  # name -> (lo, hi, edge values mixed in)
    "small": (2, 17, 0),
    "signed": (-1024, 1024, 0),
    "full": (-(1 << 31), (1 << 31) - 1, 1),
    "pos": (1, 1024, 0),
}
DEFAULT_REGIMES = ["small", "signed", "full"]
DEFAULT_VECTORS = 1000
# Some originals index past the end of an array along its leading dimension.
# Every version gets the same extra rows after the logical extent, filled with
# the same values, so such a read gives the same answer on all three sides.
SLACK, SLACK_MAX_ELEMS = 8, 1 << 20
BUILT = ["base", "base_scale_dse", "arch", "arch_scale_dse", "arch_dse_shared"]  # synthesis projects


@dataclass
class Arg:
    name: str
    dims: list[int]  # [] = scalar
    ctype: str

    @property
    def scalar(self) -> bool:
        return not self.dims


# ---------------------------------------------------------------- C parsing

def _strip_comments(t: str) -> str:
    t = re.sub(r"/\*.*?\*/", lambda m: "\n" * m.group(0).count("\n"), t, flags=re.S)
    return re.sub(r"//[^\n]*", "", t)


def _defines(path: Path, seen=None) -> dict[str, str]:
    """#define NAME VALUE from the file and the local headers it includes."""
    seen = seen if seen is not None else set()
    if path in seen or not path.is_file():
        return {}
    seen.add(path)
    text = _strip_comments(path.read_text())
    out: dict[str, str] = {}
    for line in text.splitlines():
        m = re.match(r'\s*#\s*include\s+"([^"]+)"', line)
        if m:
            out.update(_defines(path.parent / m.group(1), seen))
        m = (re.match(r"\s*#\s*define\s+(\w+)\s+(\S+)\s*$", line) or
             re.match(r"\s*(?:static\s+)?(?:constexpr|const)\s+int\s+(\w+)\s*=\s*(\w+)\s*;", line))
        if m:
            out[m.group(1)] = m.group(2)
    return out


def _int_value(tok: str, defs: dict[str, str]) -> int:
    for _ in range(10):
        if re.fullmatch(r"\d+", tok):
            return int(tok)
        if tok not in defs:
            break
        tok = defs[tok].strip("()")
    raise SystemExit(f"unresolved array dimension {tok!r}")


def _base_type(tok: str, defs: dict[str, str], typedefs: dict[str, str]) -> str:
    for _ in range(10):
        if tok in ("int", "int32_t") or re.fullmatch(r"ap_int<32>", tok):
            return "int" if tok != "ap_int<32>" else "ap_int<32>"
        if tok in defs:
            tok = defs[tok]
        elif tok in typedefs:
            tok = typedefs[tok]
        else:
            break
    return None  # not a 32-bit integer


def functions(path: Path) -> list[tuple[str, list[Arg]]]:
    """Function definitions (not prototypes) in file order, with parameters."""
    text = _strip_comments(path.read_text())
    defs = _defines(path)
    typedefs = {new: old for old, new in re.findall(r"typedef\s+(\w+)\s+(\w+)\s*;", text)}
    out = []
    for m in re.finditer(r"^[ \t]*(?:static\s+)?(?:inline\s+)?void\s+(\w+)\s*\(", text, re.M):
        depth, i = 0, m.end() - 1
        while i < len(text):
            depth += {"(": 1, ")": -1}.get(text[i], 0)
            if depth == 0:
                break
            i += 1
        rest = text[i + 1:].lstrip()
        if not rest.startswith("{"):
            continue  # prototype
        args = []
        for chunk in text[m.end():i].split(","):
            chunk = chunk.strip()
            if not chunk or chunk == "void":
                continue
            am = re.fullmatch(r"(?:const\s+)?(ap_int<\d+>|\w+)\s+(\w+)\s*((?:\[\s*\w+\s*\])*)", chunk, re.S)
            if not am:   # e.g. pointer parameters of emitted helpers: not an entry
                args = None
                break
            dims = [_int_value(d, defs) for d in re.findall(r"\[\s*(\w+)\s*\]", am.group(3))]
            ty = _base_type(am.group(1), defs, typedefs)
            if ty is None:
                args = None
                break
            args.append(Arg(am.group(2), dims, ty))
        out.append((m.group(1), args))
    for name, args in out:
        if args is None and "top" in name:
            raise SystemExit(f"{path}: cannot parse the parameters of {name}")
    return out


def entry(funcs: list[tuple[str, list[Arg]]]) -> tuple[str, list[Arg]]:
    """prep_base.entry_point: first function whose name contains "top", else the last."""
    for f in funcs:
        if "top" in f[0]:
            return f
    return funcs[-1]


# ------------------------------------------------------------ harness pieces

def _lead(dims: list[int]) -> int:
    rest = 1
    for d in dims[1:]:
        rest *= d
    return max(dims[0], min(max(dims[0] * SLACK, 64), dims[0] + SLACK_MAX_ELEMS // rest))


def _nel(dims: list[int]) -> int:
    n = 1
    for d in dims:
        n *= d
    return n


def _loops(dims, body, ind="  "):
    s, d = "", ind
    for k, n in enumerate(dims):
        s += f"{d}for (int i{k} = 0; i{k} < {n}; i{k}++)\n"
        d += "  "
    return s + f"{d}{body}\n"


def _idx(n):
    return "".join(f"[i{k}]" for k in range(n))


def _emitted_includes(cpp: str) -> tuple[str, str]:
    inc = [l for l in cpp.splitlines() if l.startswith("#include")]
    body = "\n".join(l for l in cpp.splitlines() if not l.startswith("#include"))
    return "\n".join(inc), body


def orig_calls(src_dir: Path, extra: list[str]) -> list[tuple[Path, str, list[Arg]]]:
    files = sorted(p for p in src_dir.iterdir() if p.suffix in (".c", ".cpp"))
    calls, allfuncs = [], []
    for f in files:
        fs = functions(f)
        if not fs:
            raise SystemExit(f"{f}: no function definitions")
        name, args = entry(fs)
        if args is None:
            raise SystemExit(f"{f}: entry {name} has parameters other than 32-bit integers")
        calls.append((f, name, args))
        allfuncs += [(f, n, a) for n, a in fs]
    for x in extra:
        hit = [c for c in allfuncs if c[1] == x]
        if len(hit) != 1:
            raise SystemExit(f"extra entry {x}: {len(hit)} definitions")
        calls.append(hit[0])
    return calls


def _top_of(cpp_path: Path, side: str) -> list[Arg]:
    tops = [f for f in functions(cpp_path) if f[0] == "top"]
    if len(tops) != 1 or tops[0][1] is None:
        raise SystemExit(f"{side}: no parsable top in {cpp_path}")
    return tops[0][1]


def generate(test: str, label: str, src_dir: Path, designs: dict[str, Path],
             work: Path, regimes: list[str], vectors: int) -> list[tuple[str, str]]:
    """designs: version name -> HLS C++ (.cpp, used as is) or MLIR (.mlir,
    lowered as the synthesis flow does). Returns the compared legs."""
    if work.exists():
        shutil.rmtree(work)
    work.mkdir(parents=True)
    extra_f = REPO / "benchmarks" / test / "extra_entries.json"
    extra = json.loads(extra_f.read_text()) if extra_f.is_file() else []

    sides: dict[str, tuple[str, list[Arg]]] = {}
    for side, src in designs.items():
        cpp_path = work / f"{side}_design.cpp"
        if src.suffix == ".mlir":
            emit_cpp(src, cpp_path, "top")
        else:
            shutil.copy(src, cpp_path)
        sides[side] = (cpp_path.read_text(), _top_of(cpp_path, side))

    calls = orig_calls(src_dir, extra)
    logical = [Arg(f"{fn}.{a.name}", a.dims, "int") for _, fn, args in calls for a in args]
    # every version takes the original arguments first (possibly padded), then
    # any scratch ports the build added, which get random data and are not compared
    for side, (_, phys) in sides.items():
        head = phys[:len(logical)]
        if len(phys) < len(logical) or any(
                len(l.dims) != len(p.dims) or any(pd < ld for ld, pd in zip(l.dims, p.dims))
                for l, p in zip(logical, head)):
            raise SystemExit(f"{side}: top does not take the original arguments: "
                             f"{[a.dims for a in phys]} vs {[a.dims for a in logical]}")
    names = list(sides)
    legs = [("orig", n) for n in names]
    if "base" in sides and "arch" in sides:
        legs.append(("base", "arch"))

    def back(a: Arg) -> list[int]:  # backing storage, with slack rows
        if a.scalar:
            return []
        return [_lead(a.dims)] + a.dims[1:]

    h = ["#pragma once", "extern unsigned long long g_pad_seed;", "extern int g_regime;",
         "int draw_pad(unsigned long long *s);"]
    for k, a in enumerate(logical):
        h.append(f"extern int L{k};" if a.scalar else
                 f"extern int L{k}" + "".join(f"[{d}]" for d in back(a)) + ";")
    h += [f"void run_{n}(void);" for n in ["orig", *names]]
    (work / "logical.h").write_text("\n".join(h) + "\n")

    std_inc = "#include <stdio.h>\n#include <stdlib.h>\n#include <string.h>\n#include <math.h>\n"
    # orig: one translation unit per call, so macros of one file never leak into another
    k0, runs = 0, []
    for ci, (f, fn, args) in enumerate(calls):
        tu = [std_inc, '#include "logical.h"', f"namespace o{ci} {{", f'#include "{f}"', "}"]
        actual = ", ".join(f"L{k0 + j}" for j in range(len(args)))
        tu.append(f"void run_orig_{ci}(void) {{ o{ci}::{fn}({actual}); }}")
        (work / f"orig_{ci}.cpp").write_text("\n".join(tu) + "\n")
        runs.append(f"run_orig_{ci}")
        k0 += len(args)
    (work / "orig_main.cpp").write_text(
        "".join(f"void {r}(void);\n" for r in runs) +
        "void run_orig(void) {\n" + "".join(f"  {r}();\n" for r in runs) + "}\n")

    for side, (cpp, phys) in sides.items():
        inc, body = _emitted_includes(cpp)
        tu = [inc, '#include "logical.h"', f"namespace {side}_ns {{", body, "}"]
        for k, p in enumerate(phys):
            if not p.scalar:
                tu.append(f"static {p.ctype} P{k}" + "".join(f"[{d}]" for d in back(p)) + ";")
        tu.append(f"void run_{side}(void) {{")
        for k, p in enumerate(phys):
            if p.scalar:
                if k >= len(logical):
                    tu.append(f"  {p.ctype} P{k} = 0;")
                continue
            n = _nel(back(p))
            tu.append(f"  {{ unsigned long long s = g_pad_seed + {k + 1}ULL * 0x9E3779B97F4A7C15ULL;")
            if k < len(logical) and p.dims == logical[k].dims:
                # identical layout: copy the whole backing store, slack rows included
                tu.append(f"    {p.ctype} *d = &P{k}" + "[0]" * len(p.dims) + f"; const int *q = &L{k}" +
                          "[0]" * len(p.dims) + f"; for (long i = 0; i < {n}L; i++) d[i] = q[i]; }}")
            else:
                # padded or scratch: random contents, logical data (if any) in the corner
                tu.append(f"    {p.ctype} *d = &P{k}" + "[0]" * len(p.dims) +
                          f"; for (long i = 0; i < {n}L; i++) d[i] = draw_pad(&s); }}")
                if k < len(logical):
                    l = logical[k]
                    tu.append(_loops(l.dims, f"P{k}{_idx(len(l.dims))} = L{k}{_idx(len(l.dims))};"))
        actual = ", ".join(f"L{k}" if (p.scalar and k < len(logical)) else f"P{k}"
                           for k, p in enumerate(phys))
        tu.append(f"  {side}_ns::top({actual});")
        for k, l in enumerate(logical):
            if not l.scalar:
                tu.append(_loops(l.dims, f"L{k}{_idx(len(l.dims))} = (int)P{k}{_idx(len(l.dims))};"))
        tu.append("}")
        (work / f"side_{side}.cpp").write_text("\n".join(tu) + "\n")

    t = ["#include <stdio.h>", "#include <string.h>", "#include <limits.h>", '#include "logical.h"',
         "unsigned long long g_pad_seed; int g_regime;"]
    arrays = [(k, a) for k, a in enumerate(logical) if not a.scalar]
    for k, a in enumerate(logical):
        decl = "".join(f"[{d}]" for d in back(a))
        t.append(f"int L{k}{decl};" if not a.scalar else f"int L{k};")
        if not a.scalar:
            for c in ["IN", *(f"R_{n}" for n in ["orig", *names])]:
                t.append(f"static int {c}{k}{decl};")
    t.append("static const long long LO[] = {" + ", ".join(str(REGIMES[r][0]) for r in regimes) + "};")
    t.append("static const long long HI[] = {" + ", ".join(str(REGIMES[r][1]) for r in regimes) + "};")
    t.append("static const int EDGE[] = {" + ", ".join(str(REGIMES[r][2]) for r in regimes) + "};")
    t.append("static const char *RNAME[] = {" + ", ".join(f'"{r}"' for r in regimes) + "};")
    t.append("""
static unsigned long long lcg(unsigned long long *s) {
  *s = *s * 6364136223846793005ULL + 1442695040888963407ULL; return *s; }
static int draw(unsigned long long *s) {
  unsigned long long r = lcg(s);
  if (EDGE[g_regime] && (r >> 60) == 0) {
    static const int E[] = {0, 1, -1, INT_MIN, INT_MAX}; return E[(r >> 33) % 5]; }
  unsigned long long span = (unsigned long long)(HI[g_regime] - LO[g_regime] + 1);
  return (int)(LO[g_regime] + (long long)((r >> 16) % span)); }
int draw_pad(unsigned long long *s) { return draw(s); }
""")

    def each(fmt):
        return "".join(f"  memcpy({fmt.format(k=k)});\n" for k, _ in arrays)

    t.append("static void restore(void) {\n" + each("L{k}, IN{k}, sizeof L{k}") + "}")
    for n in ["orig", *names]:
        t.append(f"static void keep_{n}(void) {{\n" + each(f"R_{n}{{k}}, L{{k}}, sizeof L{{k}}") + "}")
    for x, y in legs:
        body = [f"static int diff_{x}__{y}(char *msg) {{"]
        for k, a in arrays:
            ix = _idx(len(a.dims))
            body.append(_loops(a.dims,
                               f"if (R_{x}{k}{ix} != R_{y}{k}{ix}) {{ "
                               f"snprintf(msg, 256, \"arg {k} ({a.name}) at [%d] %d vs %d\", "
                               f"(int)(&R_{x}{k}{ix} - &R_{x}{k}" + "[0]" * len(a.dims) + "), "
                               f"R_{x}{k}{ix}, R_{y}{k}{ix}); return 1; }}"))
        body.append("  return 0; }")
        t.append("\n".join(body))
    nleg = len(legs)
    t.append(f"""
int main(void) {{
  FILE *f = fopen("{work / 'result.txt'}", "w");
  if (!f) return 1;
  int bad_total = 0;
  for (g_regime = 0; g_regime < {len(regimes)}; g_regime++) {{
    int bad[{nleg}] = {{0}}; char first[{nleg}][300]; for (int l = 0; l < {nleg}; l++) first[l][0] = 0;
    for (int v = 0; v < {vectors}; v++) {{
      unsigned long long s = 12345ULL + 1000003ULL * (unsigned long long)v + 7919ULL * (unsigned long long)g_regime;
      g_pad_seed = s ^ 0xA5A5A5A5A5A5A5A5ULL;
""")
    for k, a in enumerate(logical):
        if a.scalar:
            t.append(f"      L{k} = draw(&s);")
        else:
            t.append(f"      {{ int *p = &L{k}" + "[0]" * len(a.dims) +
                     f"; for (long i = 0; i < {_nel(back(a))}L; i++) p[i] = draw(&s); }}")
    t.append("      " + "".join(f"memcpy(IN{k}, L{k}, sizeof L{k}); " for k, _ in arrays))
    for n in ["orig", *names]:
        t.append(f"      run_{n}(); keep_{n}(); restore();")
    t.append("      char msg[256];")
    for li, (x, y) in enumerate(legs):
        t.append(f"      if (diff_{x}__{y}(msg)) {{ if (!bad[{li}]++) snprintf(first[{li}], 300, \"vector %d: %s\", v, msg); }}")
    t.append("    }")
    for li, (x, y) in enumerate(legs):
        t.append(f'    fprintf(f, "%s {x}-{y} %d {vectors} %s\\n", RNAME[g_regime], bad[{li}], first[{li}]);'
                 f" bad_total += bad[{li}];")
    t.append("""  }
  fclose(f);
  printf("csim_check: %s\\n", bad_total ? "DIFFERENCES FOUND" : "all vectors match");
  return 0;
}""")
    (work / "tb.cpp").write_text("\n".join(t) + "\n")

    srcs = ["orig_main.cpp", *[f"orig_{i}.cpp" for i in range(len(calls))],
            *[f"side_{n}.cpp" for n in names]]
    (work / "run_csim.tcl").write_text(
        f"open_project -reset proj\nset_top run_{names[-1]}\n" +
        "".join(f'add_files {s} -cflags "-fwrapv -I{work}"\n' for s in srcs) +
        f'add_files -tb tb.cpp -cflags "-fwrapv -I{work}"\n'
        'open_solution -reset sol\nset_part {xczu9eg-ffvb1156-2-e}\n'
        'create_clock -period 10\ncsim_design -O\nexit\n')
    (work / "sources.txt").write_text("\n".join(srcs + ["tb.cpp"]) + "\n")
    (work / "meta.json").write_text(json.dumps({
        "test": label, "regimes": regimes, "vectors_per_regime": vectors,
        "orig_calls": [[str(f.relative_to(REPO)), fn] for f, fn, _ in calls],
        "designs": {n: str(p) for n, p in designs.items()}}, indent=1) + "\n")
    return legs


def run_harness(work: Path, runner: str, sanitize: bool) -> tuple[bool, str]:
    log = work / "run.log"
    if runner == "vitis":
        with log.open("w") as fh:
            rc = subprocess.run(["nice", "-n", "10", "vitis_hls", "-f", "run_csim.tcl"], cwd=work,
                                stdout=fh, stderr=subprocess.STDOUT).returncode
        txt = log.read_text()
        if rc != 0 or "CSim done with 0 errors" not in txt:
            err = next((l.strip() for l in txt.splitlines() if "ERROR" in l or "error:" in l),
                       f"vitis_hls rc={rc}")
            return False, err[:300]
        return True, ""
    ap_inc = Path(os.environ.get("AP_INCLUDE", REPO / "third_party/ap_types/include"))
    srcs = (work / "sources.txt").read_text().split()
    flags = ["-O2", "-std=c++14", "-w", "-fwrapv", f"-I{work}", f"-I{ap_inc}",
             f"-I{REPO / 'scripts' / 'hls_stubs'}"]
    if sanitize:
        flags += ["-fsanitize=address,undefined", "-fno-sanitize-recover=all", "-g"]
    with log.open("w") as fh:
        rc = subprocess.run(["nice", "-n", "10", "g++", *flags, *srcs, "-o", "tb"], cwd=work,
                            stdout=fh, stderr=subprocess.STDOUT).returncode
        if rc == 0:
            rc = subprocess.run(["nice", "-n", "10", "./tb"], cwd=work,
                                stdout=fh, stderr=subprocess.STDOUT).returncode
    if rc != 0:
        txt = log.read_text().splitlines()
        err = next((l.strip() for l in txt if "error" in l.lower()), f"rc={rc}")
        return False, err[:300]
    return True, ""


def check(label: str, test: str, src_dir: Path, designs: dict[str, Path], work: Path,
          regimes: list[str], vectors: int, runner: str, sanitize: bool) -> list[dict]:
    t0 = time.time()
    designs = {n: p.resolve() for n, p in designs.items()}
    work, src_dir = work.resolve(), src_dir.resolve()
    row = {"test": label, "runner": runner, "vectors_per_regime": vectors}
    try:
        generate(test, label, src_dir, designs, work, regimes, vectors)
    except SystemExit as e:
        return [dict(row, regime="-", leg="-", status="HARNESS-FAIL", note=str(e).splitlines()[0])]
    ok, err = run_harness(work, runner, sanitize)
    secs = f"{time.time() - t0:.0f}"
    if not ok or not (work / "result.txt").is_file():
        return [dict(row, regime="-", leg="-", status="RUN-FAIL", note=err, seconds=secs)]
    rows = []
    for line in (work / "result.txt").read_text().splitlines():
        reg, leg, bad, n, *first = line.split(" ", 4)
        rows.append(dict(row, regime=reg, leg=leg, mismatching_vectors=bad,
                         status="MATCH" if bad == "0" else "DIFFER",
                         note=first[0] if first else "", seconds=secs))
    return rows


def load_config() -> dict[str, tuple[list[str], int, str]]:
    cfg = {}
    with open(REPO / "benchmarks" / "csim.csv", newline="") as fh:
        for r in csv.DictReader(fh):
            cfg[r["test"]] = (r["regimes"].split(";") if r["regimes"] else DEFAULT_REGIMES,
                              int(r["vectors_per_regime"]) if r["vectors_per_regime"] else DEFAULT_VECTORS,
                              r["reason"])
    return cfg


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("tests", nargs="*")
    ap.add_argument("--root", type=Path, default=REPO / "runs" / "equiv")
    ap.add_argument("--runner", choices=["vitis", "gxx"],
                    default="vitis" if shutil.which("vitis_hls") else "gxx")
    ap.add_argument("--vectors", type=int, help="override the per-test vector count")
    ap.add_argument("--sanitize", action="store_true", help="gxx runner: ASan + UBSan")
    ap.add_argument("--built", action="store_true",
                    help="check the C++ of the synthesis projects under ROOT "
                         "(<test>/<test>_{%s}/top.cpp) instead of lowering base/arch.mlir" % ",".join(BUILT))
    ap.add_argument("-j", type=int, default=8)
    o = ap.parse_args()

    cfg = load_config()
    tests = o.tests or sorted(p.name for p in o.root.iterdir()
                              if (p / "base" / "base.mlir").is_file())
    jobs = []
    for t in tests:
        regimes, vectors, _ = cfg.get(t, (DEFAULT_REGIMES, DEFAULT_VECTORS, ""))
        vectors = o.vectors or vectors
        d = o.root / t
        if not (d / "base" / "base.mlir").is_file():
            print(f"{t}: no {d}/base/base.mlir (seed it with scripts/check_equivalence.sh)")
            continue
        if o.built:
            designs = {v: d / f"{t}_{v}" / "top.cpp" for v in BUILT
                       if (d / f"{t}_{v}" / "top.cpp").is_file()}
            if not designs:
                print(f"{t}: no synthesis projects under {d}")
                continue
        else:
            designs = {"base": d / "base" / "base.mlir", "arch": d / "arch" / "arch.mlir"}
        jobs.append((t, t, REPO / "benchmarks" / t / "1_input_c", designs, d / "csim",
                     regimes, vectors))
        ph = REPO / "benchmarks" / t / "2_learning_input"
        if (d / "base" / "base_placeholder.mlir").is_file() and ph.is_dir():
            regimes_p, vectors_p, _ = cfg.get(f"{t}@placeholder", (regimes, vectors, ""))
            jobs.append((f"{t}@placeholder", t, ph,
                         {"base": d / "base" / "base_placeholder.mlir",
                          "arch": d / "arch" / "arch_placeholder.mlir"},
                         d / "csim_placeholder", regimes_p, o.vectors or vectors_p))
    print(f"csim_check: {len(jobs)} harnesses, runner {o.runner}")
    with ThreadPoolExecutor(max_workers=o.j) as ex:
        results = list(ex.map(lambda j: check(*j, o.runner, o.sanitize), jobs))
    rows = [r for rs in results for r in rs]
    fields = ["test", "regime", "leg", "status", "mismatching_vectors", "vectors_per_regime",
              "runner", "seconds", "note"]
    out = o.root / "csim_results.csv"
    with out.open("w", newline="") as fh:
        w = csv.DictWriter(fh, fieldnames=fields, extrasaction="ignore")
        w.writeheader()
        w.writerows(rows)
    fail = 0
    for rs in results:
        bad = [r for r in rs if r["status"] != "MATCH"]
        fail |= bool(bad)
        r0 = rs[0]
        if not bad:
            regs = sorted({r["regime"] for r in rs})
            legs = sorted({r["leg"] for r in rs})
            print(f"  {r0['test']:30s} MATCH  {len(regs)} regimes x {r0['vectors_per_regime']} vectors, "
                  f"{len(legs)} legs ({','.join(regs)}; {r0.get('seconds', '?')} s)")
        for r in bad:
            print(f"  {r['test']:30s} {r['status']} {r['regime']} {r['leg']}: "
                  f"{r.get('mismatching_vectors', '')} {r['note']}")
    print(f"results: {out}")
    return 1 if fail else 0


if __name__ == "__main__":
    sys.exit(main())
