#!/usr/bin/env python3
"""Run every Lemonade variant on every test case that lists it.

    scripts/learn.py [--variant V ...] [-j JOBS] [--mem-cap-gb 60] [--big]
                     [--big-cap-gb 150] [--exhaustive-cap-gb 200]
                     [--out runs/learned] [TEST ...]

Variants and test cases come from benchmarks/testcases.csv (column
`variants`):

  lemonade             Lemonade (hls_mlir), every test case
  babble               the Babble baseline (hls_babble)
  no_pla_exhaustive    exhaustive tiling without polyhedral loop analysis (hls_no_pla_1)
  no_pla_constrained   manually constrained tiling without PLA (hls_no_pla_2)
  area_cost            Lemonade with a plain-area library-selection cost
                       (hls_mlir --cost area)

Each run writes OUT/<variant>/<test>/ (learned program in intermediate_lmd/,
emitted MLIR in arch_opt_mlir/, HLS C++ in arch_opt_cpp/) and one metrics row
to OUT/<variant>/metrics.csv: e-nodes, loop design-space size, peak memory,
runtime. Placeholder benchmarks also get their baseline (the original C,
lowered) in OUT/baseline/<test>/. The learning metrics are then put next to
the expected values in expected/tables (scripts/compare_learning.py), and each learned program is
compared with the saved one in benchmarks/<test>/4_learned
(scripts/compare_saved.py).

No Vitis is needed. Test cases whose `mem_gb` exceeds --mem-cap-gb
(poly_gemm, about 120 GB) are skipped unless --big; with --big they run under
--big-cap-gb. Every run is `nice`d and capped (ulimit -v), so a run that
needs more memory fails instead of taking the machine. The exhaustive no-PLA
variant runs one test case at a time under --exhaustive-cap-gb (200 GB, the
limit used in the paper); its GEMM Tiling run is expected to stop at that cap.
"""
import argparse
import csv
import subprocess
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
BIN = {
    "lemonade": ("hls_mlir", []),
    "babble": ("hls_babble", []),
    "no_pla_exhaustive": ("hls_no_pla_1", []),
    "no_pla_constrained": ("hls_no_pla_2", []),
    "area_cost": ("hls_mlir", ["--cost", "area"]),
}


def registry():
    rows = []
    with open(REPO / "benchmarks" / "testcases.csv", newline="") as fh:
        for r in csv.DictReader(fh):
            rows.append({"name": r["name"], "kind": r["kind"].split(";"),
                         "variants": r["variants"].split(";"),
                         "mem_gb": float(r["mem_gb"]) if r["mem_gb"] else 0.0})
    return rows


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("tests", nargs="*", help="test cases (default: all)")
    ap.add_argument("--variant", action="append", choices=list(BIN), help="repeatable (default: all)")
    ap.add_argument("--out", type=Path, default=REPO / "runs" / "learned")
    ap.add_argument("-j", "--jobs", type=int, default=1)
    ap.add_argument("--mem-cap-gb", type=float, default=60)
    ap.add_argument("--big", action="store_true", help="also run test cases that need more than --mem-cap-gb")
    ap.add_argument("--big-cap-gb", type=float, default=150)
    ap.add_argument("--exhaustive-cap-gb", type=float, default=200,
                    help="memory cap of the no_pla_exhaustive runs, which run one at a time")
    a = ap.parse_args()

    reg = registry()
    known = {r["name"] for r in reg}
    for t in a.tests:
        if t not in known:
            raise SystemExit(f"unknown test case {t}; see benchmarks/testcases.csv")
    rc = 0
    for v in a.variant or list(BIN):
        binary, extra = BIN[v]
        sel = [r for r in reg if v in r["variants"] and (not a.tests or r["name"] in a.tests)]
        normal = [r["name"] for r in sel if r["mem_gb"] <= a.mem_cap_gb]
        big = [r["name"] for r in sel if r["mem_gb"] > a.mem_cap_gb]
        if big and not a.big:
            print(f"== {v}: skipping {' '.join(big)} (needs about "
                  f"{max(r['mem_gb'] for r in sel):.0f} GB; pass --big)")
            big = []
        groups = ((normal, a.mem_cap_gb), (big, a.big_cap_gb))
        jobs = a.jobs
        if v == "no_pla_exhaustive":
            groups, jobs = ((normal + big, a.exhaustive_cap_gb),), 1
        for names, cap in groups:
            if not names:
                continue
            print(f"== {v} ({binary} {' '.join(extra)}) on {' '.join(names)}  [cap {cap:.0f} GB]", flush=True)
            csv = a.out / v / ("metrics.csv" if cap == a.mem_cap_gb else "metrics_big.csv")
            cmd = [sys.executable, str(REPO / "scripts" / "run_lemonade.py"), "--bin", binary,
                   "--out", str(a.out / v), "--base", str(a.out / ("baseline" if v == "lemonade" else f"{v}/_baseline")), "--csv", str(csv),
                   "--mem-cap-gb", str(cap), "-j", str(jobs), *names]
            if extra:
                cmd += ["--cost", extra[1]]
            rc |= subprocess.run(cmd).returncode
    # merge the big runs into metrics.csv so the summaries see one file
    for v in BIN:
        m, b = a.out / v / "metrics.csv", a.out / v / "metrics_big.csv"
        if b.is_file():
            head, *rows = b.read_text().splitlines()
            keep = m.read_text().splitlines() if m.is_file() else [head]
            names = {r.split(",")[0] for r in rows}
            keep = [keep[0]] + [r for r in keep[1:] if r.split(",")[0] not in names] + rows
            m.write_text("\n".join(keep) + "\n")
            b.unlink()
    subprocess.run([sys.executable, str(REPO / "scripts" / "compare_learning.py"), str(a.out)])
    print("== fresh vs saved learned programs")
    subprocess.run([sys.executable, str(REPO / "scripts" / "compare_saved.py"), str(a.out),
                    *(a.tests or [])])
    return rc


if __name__ == "__main__":
    sys.exit(main())
