#!/usr/bin/env python3
"""Usefulness u(x) of the shared module each library-selection cost picks, from Vitis HLS.

    module_usefulness.py [--learned runs/learned] [--out runs/synth/usefulness]
                         [-j 8] [--no-synth]

u(x) = (1 - Amin/Amax) * (1 - Lmin/Lmax) over a set D(x) of synthesised designs
of module x (Eq. 1): (Amax, Lmin) is the fastest design, (Amin, Lmax) the
smallest. Area is the average of LUT% and DSP%; delay is latency (cycles)
times the clock period (ns).

Modules, per test case (GEMM Tiling, Many Functions, Specialized Functions),
both taken verbatim from Lemonade's emitted C++ (the first, i.e. shared,
fn_* of <learned>/<variant>/<test>/arch_opt_cpp/*.cpp):

  CI    variant `lemonade`: the hardware-impact cost C_I
  Area  variant `area_cost`: plain area per node (hls_mlir --cost area)

Run scripts/learn.py --variant lemonade --variant area_cost gemm_tile
many_funcs specialized_func first (about a minute).

Design set D(x): the same knobs for every module, so the two columns are
comparable. The cross product of
  * loop directives -- all loops rolled; innermost loop pipelined;
    innermost unrolled by 2/4/8/full with the arrays it indexes partitioned
    to match; second-innermost loop pipelined (innermost fully unrolled,
    arrays partitioned). A module without loops (Area) has only the one
    variant;
  * clock target 2.5 / 3.33 / 5 / 10 / 20 ns;
  * goal: neutral (no directive); delay-oriented (`latency max=1`: Vitis
    gets as close as it can); area-oriented (`allocation` of one multiplier
    and one adder). Vitis has no global area/delay mode; these directives steer
    it the same way.
"""
import argparse
import concurrent.futures as cf
import csv
import math
import re
import subprocess
import sys
import xml.etree.ElementTree as ET
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
PART = "xczu9eg-ffvb1156-2-e"
TESTS = {  # artifact name -> (row label, paper u(Area), paper u(C_I))
    "gemm_tile": ("GEMM Tiling", 0.08, 0.96),
    "many_funcs": ("Many Functions", 0.08, 0.77),
    "specialized_func": ("Specialized Functions", 0.11, 0.87),
}

HEADER = "#include <ap_int.h>\nusing namespace std;\n\n"
TCL = """open_project -reset project_1
set_top top
add_files top.cpp
open_solution "solution1"
set_part {%s}
create_clock -period %s -name default
csynth_design
exit
"""
FOR_RE = re.compile(r"^(\s*)for \(int (v\d+) = \(int\)(\d+); \2 < \(int\)(\d+); \2 \+= \(int\)(\d+)\) \{")


def learned_module(learned: Path, test: str) -> str:
    """The shared function of Lemonade's emitted C++, renamed to top."""
    d = learned / test / "arch_opt_cpp"
    if not d.is_dir():
        raise SystemExit(f"{d} missing: run scripts/learn.py --variant {learned.name} {test}")
    cpp = next(d.glob("*.cpp")).read_text()
    m = re.search(r"^void (fn_\d+)\(.*?^\}\n", cpp, re.S | re.M)
    if not m:
        raise SystemExit(f"{test}: no fn_* in the emitted C++")
    body = m.group(0)
    body = re.sub(r"^\s*#pragma HLS resource .*\n\n?", "", body, flags=re.M)
    return body.replace(f"void {m.group(1)}(", "void top(", 1)


def loop_variants(src: str):
    """-> {variant: source} for a module with loops."""
    lines = src.splitlines()
    loops = [(i, FOR_RE.match(l)) for i, l in enumerate(lines) if FOR_RE.match(l)]
    if not loops:
        return {"noloop": src}
    inner_i, inner = loops[-1]
    ivar = inner.group(2)
    trip = (int(inner.group(4)) - int(inner.group(3))) // int(inner.group(5))
    # temps that depend on the innermost index, and the array dims they index
    dep = {ivar}
    for l in lines[inner_i:]:
        m = re.match(r"\s*int (v\d+) = (.*);", l)
        if m and any(re.search(rf"\b{d}\b", m.group(2)) for d in dep):
            dep.add(m.group(1))
    parts = set()
    for arr, idx in re.findall(r"\b(v\d+)((?:\[[^\]]+\])+)", "\n".join(lines[inner_i:])):
        for dim, e in enumerate(re.findall(r"\[([^\]]+)\]", idx), 1):
            if any(re.search(rf"\b{d}\b", e) for d in dep):
                parts.add((arr, dim))

    def build(directives: dict[int, list[str]], partition_factor: int | None) -> str:
        out = []
        for i, l in enumerate(lines):
            out.append(l)
            if FOR_RE.match(l):
                ind = FOR_RE.match(l).group(1) + "  "
                for d in directives.get(i, ["#pragma HLS pipeline off"]):
                    out.append(ind + d)
        text = "\n".join(out) + "\n"
        if partition_factor:
            prag = "".join(f"  #pragma HLS array_partition variable={a} cyclic factor={partition_factor} dim={d}\n"
                           for a, d in sorted(parts))
            text = re.sub(r"(\) \{[^\n]*\n)", lambda m: m.group(1) + prag, text, count=1)
        return text

    v = {"rolled": build({}, None),
         "pipe_inner": build({inner_i: ["#pragma HLS pipeline II=1"]}, None)}
    for f in (2, 4, 8):
        if f < trip:
            v[f"unroll{f}"] = build({inner_i: [f"#pragma HLS unroll factor={f}", "#pragma HLS pipeline off"]}, f)
    v["unroll_full"] = build({inner_i: ["#pragma HLS unroll"]}, trip)
    if len(loops) > 1:
        v["pipe_outer"] = build({loops[-2][0]: ["#pragma HLS pipeline II=1"],
                                 inner_i: ["#pragma HLS unroll"]}, trip)
    return v


CLOCKS = ("2.5", "3.33", "5", "10", "20")
GOALS = {
    # no directive: Vitis's default schedule
    "neutral": [],
    # delay-oriented: ask for the whole function in one cycle; Vitis relaxes
    # the bound as far as it must (warning) and parallelises/chains to get close
    "delay": ["#pragma HLS latency max=1"],
    # area-oriented: one multiplier and one adder, shared by every operation
    "area": ["#pragma HLS allocation operation instances=mul limit=1",
             "#pragma HLS allocation operation instances=add limit=1"],
}


def with_goal(src: str, goal: str) -> str:
    """Add the goal's directives at the top of the module's body."""
    prag = "".join(f"  {d}\n" for d in GOALS[goal])
    return re.sub(r"(\) \{[^\n]*\n)", lambda m: m.group(1) + prag, src, count=1)


def design_set(structural: dict[str, str]):
    """-> {variant: (source, clock_ns)}: structural variants x clock x goal."""
    out = {}
    for name, src in structural.items():
        for clk in CLOCKS:
            for goal in GOALS:
                out[f"{name}_clk{clk}_{goal}"] = (with_goal(src, goal), clk)
    return out


def write(proj: Path, src: str, clk: str) -> bool:
    """Write the project; True if it needs (re)synthesis: new or changed
    sources, or no report yet."""
    proj.mkdir(parents=True, exist_ok=True)
    files = {"top.cpp": HEADER + src, "run_hls.tcl": TCL % (PART, clk)}
    stale = not (proj / "project_1/solution1/syn/report/csynth.xml").is_file()
    for name, text in files.items():
        f = proj / name
        if not f.is_file() or f.read_text() != text:
            f.write_text(text)
            stale = True
    return stale


def synth(proj: Path) -> int:
    with open(proj / "vitis_hls.log", "w") as log:
        return subprocess.run(["nice", "-n", "10", "vitis_hls", "-f", "run_hls.tcl"], cwd=proj,
                              stdout=log, stderr=subprocess.STDOUT).returncode


def read(proj: Path, clk: str):
    xml = proj / "project_1/solution1/syn/report/csynth.xml"
    if not xml.is_file():
        return None
    r = ET.parse(xml).getroot()
    res, av = r.find("AreaEstimates/Resources"), r.find("AreaEstimates/AvailableResources")
    g = lambda e, t: int(e.find(t).text)  # noqa: E731
    area = (100 * g(res, "LUT") / g(av, "LUT") + 100 * g(res, "DSP") / g(av, "DSP")) / 2
    lat = r.find("PerformanceEstimates/SummaryOfOverallLatency/Average-caseLatency").text
    try:
        cyc = int(lat)
    except ValueError:
        return None
    return {"area": area, "cycles": cyc, "delay_ns": cyc * float(clk),
            "LUT": g(res, "LUT"), "DSP": g(res, "DSP"), "FF": g(res, "FF")}


def usefulness(pts):
    fastest = min(pts, key=lambda p: (p["delay_ns"], p["area"]))
    smallest = min(pts, key=lambda p: (p["area"], p["delay_ns"]))
    a_max, l_min = fastest["area"], fastest["delay_ns"]
    a_min, l_max = smallest["area"], smallest["delay_ns"]
    if a_max <= 0 or l_max <= 0:
        return 0.0, fastest, smallest
    return max(0.0, 1 - a_min / a_max) * max(0.0, 1 - l_min / l_max), fastest, smallest


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--learned", type=Path, default=REPO / "runs" / "learned")
    ap.add_argument("--out", type=Path, default=REPO / "runs" / "synth" / "usefulness")
    ap.add_argument("-j", "--jobs", type=int, default=8)
    ap.add_argument("--no-synth", action="store_true", help="only (re)parse existing projects")
    a = ap.parse_args()

    projects = []  # (test, column, variant, proj, clk)
    todo = []      # projects that need (re)synthesis
    for t in TESTS:
        for col, variant in (("CI", "lemonade"), ("Area", "area_cost")):
            mod = learned_module(a.learned / variant, t)
            for name, (src, clk) in design_set(loop_variants(mod)).items():
                p = a.out / t / col / name
                if write(p, src, clk):
                    todo.append(p)
                projects.append((t, col, name, p, clk))

    if not a.no_synth:
        print(f"synthesising {len(todo)} of {len(projects)} designs (the rest are up to date), "
              f"-j{a.jobs}", flush=True)
        with cf.ThreadPoolExecutor(max_workers=a.jobs) as ex:
            for p, rc in zip(todo, ex.map(synth, todo)):
                if rc:
                    print(f"  {p.relative_to(a.out)}: vitis_hls rc={rc}")

    rows, summary = [], []
    for t, c, n, p, clk in projects:
        r = read(p, clk)
        if r:
            rows.append({"test": t, "cost": c, "design": n, "clock_ns": clk, **r})
    with open(a.out / "designs.csv", "w", newline="") as f:
        w = csv.DictWriter(f, fieldnames=["test", "cost", "design", "clock_ns", "area", "cycles",
                                          "delay_ns", "LUT", "DSP", "FF"])
        w.writeheader()
        w.writerows(rows)
    print(f"{'test case':<24} {'u(Area) meas/paper':>20} {'u(C_I) meas/paper':>20}  (designs)")
    for t, (label, pa, pc) in TESTS.items():
        res = {}
        for c in ("Area", "CI"):
            pts = [r for r in rows if r["test"] == t and r["cost"] == c]
            res[c] = (usefulness(pts) if pts else (math.nan, None, None)), len(pts)
        (ua, fa, sa), na = res["Area"]
        (uc, fc, sc), nc = res["CI"]
        summary.append({"test": t, "u_area": f"{ua:.2f}", "u_ci": f"{uc:.2f}",
                        "paper_u_area": pa, "paper_u_ci": pc,
                        "area_fastest": fa and fa["design"], "area_smallest": sa and sa["design"],
                        "ci_fastest": fc and fc["design"], "ci_smallest": sc and sc["design"]})
        print(f"{label:<24} {ua:>9.2f} / {pa:<8} {uc:>9.2f} / {pc:<8}  ({na}, {nc})")
    with open(a.out / "usefulness.csv", "w", newline="") as f:
        w = csv.DictWriter(f, fieldnames=list(summary[0].keys()))
        w.writeheader()
        w.writerows(summary)
    print(f"wrote {a.out / 'usefulness.csv'}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
