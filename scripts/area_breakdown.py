#!/usr/bin/env python3
"""Area breakdown of baseline and Lemonade designs, from the Vitis projects
scripts/perf_flow.sh built: the share of the Lemonade design taken by its
shared module ("% reuse"), the inputs' summed area, and latency.

    area_breakdown.py [--root runs/synth/perf] [--out ROOT/area_breakdown.csv]

Per benchmark, from <root>/<g>/<g>_<variant>/project_1/solution1/syn/report/csynth.xml:

  k_i         area of input program i synthesised alone (<g>_input_k<i>)
  base_top    area of all inputs under one merged `top` (<g>_base)
  arch        area of Lemonade's design (<g>_arch: shared module `inline off`,
              `allocation limit=1` in top)
  func        area of the shared module inside <g>_arch, i.e. of the function
              the allocation pragma names (taken from that project's report)
  shared_pct  func / arch * 100 -- "% reuse" (also the coverage column of
              the Pareto summary)
  base_cycles, arch_cycles, delay_ovh_pct    latency of base vs arch
  shared_dse_cycles, opt_delay_pct           <g>_arch_dse_shared vs base

Area is the average of LUT% and DSP% of the device, as in the paper.
Every group under ROOT with a synthesised Lemonade design (<g>_arch) gets a
row; base, inputs and DSE columns are filled where those were synthesised.
The six performance benchmarks' rows are named REAL/<Lemonade testcase name>,
the key make_pareto_table.py and the plot use.
"""
import argparse
import csv
import re
import sys
import xml.etree.ElementTree as ET
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
REPORT = Path("project_1/solution1/syn/report/csynth.xml")
ROW_NAME = {
    "poly_gemm": "REAL/gemm",
    "poly_matrix_vector": "REAL/matrix_vector",
    "poly_datamining": "REAL/datamining",
    "mlp_activations": "REAL/DNN_Blocks",
    "flow_gnn_linear": "REAL/flow_gnn_linear_GCN_GAT",
    "encoder": "REAL/encoder",
}


def _int(el, tag):
    try:
        return int(el.find(tag).text)
    except (AttributeError, TypeError, ValueError):
        return 0


def load(proj: Path):
    xml = proj / REPORT
    if not xml.is_file():
        return None
    return ET.parse(xml).getroot()


def avail(root):
    a = root.find("AreaEstimates/AvailableResources")
    return _int(a, "LUT"), _int(a, "DSP")


def area_of(res, av) -> float:
    lut, dsp = _int(res, "LUT"), _int(res, "DSP")
    return (100.0 * lut / av[0] if av[0] else 0.0) / 2 + (100.0 * dsp / av[1] if av[1] else 0.0) / 2


def top_area(root) -> float:
    return area_of(root.find("AreaEstimates/Resources"), avail(root))


def cycles(root):
    try:
        return int(root.find("PerformanceEstimates/SummaryOfOverallLatency/Average-caseLatency").text)
    except (AttributeError, TypeError, ValueError):
        return None


def limited_func_area(root):
    """Total area of the shared functions: every function an `allocation ...
    limit` pragma names that Vitis kept as a module (one it inlined has no
    module of its own and is reported as missing)."""
    names = []
    for p in root.iter("Pragma"):
        if p.get("type") == "allocation":
            m = re.search(r"function\s+instances\s*=\s*(\w+)", p.get("options", ""))
            if m:
                names.append(m.group(1))
    if not names:
        return "", None
    areas = {}
    for mod in root.iter("Module"):
        n = mod.findtext("Name") or ""
        res = mod.find("AreaEstimates/Resources")
        if n in names and res is not None:
            areas[n] = area_of(res, avail(root))
    label = "+".join(n for n in names if n in areas)
    missing = [n for n in names if n not in areas]
    if missing:
        label += f" (no module: {','.join(missing)})"
    return label, (sum(areas.values()) if areas else None)


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--root", type=Path, default=REPO / "runs" / "synth" / "perf")
    ap.add_argument("--out", type=Path)
    a = ap.parse_args()
    out = a.out or a.root / "area_breakdown.csv"

    cols = ["design", "k_1", "k_2", "k_3", "k_4", "k_1_7_sum", "func", "arch", "shared_pct",
            "arch_vs_sum_pct", "base_top", "base_cycles", "arch_cycles", "delay_ovh_pct",
            "shared_dse_cycles", "opt_delay_pct", "shared_fn"]
    rows = []
    groups = sorted((d.name for d in a.root.iterdir() if (d / f"{d.name}_arch").is_dir()),
                    key=lambda g: (g not in ROW_NAME, list(ROW_NAME).index(g) if g in ROW_NAME else 0, g))
    nan = float("nan")
    for g in groups:
        gdir = a.root / g
        r = {"design": ROW_NAME.get(g, g)}
        ks = sorted(gdir.glob(f"{g}_input_k*"), key=lambda p: int(p.name.rsplit("k", 1)[1]))
        total = 0.0
        for i, p in enumerate(ks, 1):
            x = load(p)
            v = top_area(x) if x is not None else nan
            r[f"k_{i}"] = v
            total += v
        for i in range(len(ks) + 1, 5):
            r[f"k_{i}"] = 0.0
        r["k_1_7_sum"] = total if ks else nan
        base, arch, dse = (load(gdir / f"{g}_{v}") for v in ("base", "arch", "arch_dse_shared"))
        if arch is None:
            print(f"{g}: no Lemonade design report, skipped", file=sys.stderr)
            continue
        fn, func = limited_func_area(arch)
        r["shared_fn"] = fn or "none"
        r["arch"] = top_area(arch)
        r["func"] = func if func is not None else (0.0 if not fn else nan)
        r["shared_pct"] = 100.0 * r["func"] / r["arch"] if r["arch"] else nan
        r["arch_vs_sum_pct"] = 100.0 * (r["arch"] - total) / total if ks and total else nan
        r["base_top"] = top_area(base) if base is not None else nan
        bc, ac = (cycles(base) if base is not None else None), cycles(arch)
        r["base_cycles"], r["arch_cycles"] = bc if bc is not None else "", ac
        r["delay_ovh_pct"] = round(100.0 * (ac - bc) / bc, 1) if bc and ac else nan
        dc = cycles(dse) if dse is not None else None
        r["shared_dse_cycles"] = dc if dc is not None else ""
        r["opt_delay_pct"] = round(100.0 * (dc - bc) / bc, 1) if bc and dc else nan
        rows.append(r)
        print(f"{g:<20} sum(k) {total:7.3f}  base {r['base_top']:7.3f}  arch {r['arch']:7.3f}  "
              f"func {r['func']:7.3f} ({fn})  reuse {r['shared_pct']:6.2f}%  "
              f"delay {r['delay_ovh_pct']}% / opt {r['opt_delay_pct']}%")
    with open(out, "w", newline="") as f:
        w = csv.DictWriter(f, fieldnames=cols)
        w.writeheader()
        w.writerows(rows)
    print(f"wrote {out}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
