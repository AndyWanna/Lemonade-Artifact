#!/usr/bin/env python3
# /// script
# requires-python = ">=3.10,<3.13"
# dependencies = [
#     "matplotlib==3.8.4"
# ]
# ///
"""Design space of the module each cost function picks (Vitis HLS).

    design_space_plot.py [--csv runs/synth/usefulness/designs.csv] [--out runs/figures/design_space]

One plot per usefulness test case: area (mean LUT%/DSP%) against delay (ns) of
every synthesised design of the Area-cost module and of the C_I module.
"""
import argparse
import csv
from pathlib import Path

import matplotlib
matplotlib.use("Agg")
import matplotlib.pyplot as plt

REPO = Path(__file__).resolve().parents[2]
TITLE = {"gemm_tile": "GEMM Tiling", "many_funcs": "Many Functions",
         "specialized_func": "Specialized Functions"}
STYLE = {"Area": dict(marker="x", color="#7f7f7f", label="Minimize Area"),
         "CI": dict(marker="s", color="#2a9d8f", label="Minimize HW impact $C_I$")}

ap = argparse.ArgumentParser()
ap.add_argument("--csv", type=Path, default=REPO / "runs" / "synth" / "usefulness" / "designs.csv")
ap.add_argument("--out", type=Path, default=REPO / "runs" / "figures" / "design_space")
a = ap.parse_args()
rows = list(csv.DictReader(open(a.csv)))
a.out.mkdir(parents=True, exist_ok=True)
for t, title in TITLE.items():
    fig, ax = plt.subplots(figsize=(4.2, 3.2))
    for c, st in STYLE.items():
        pts = [(float(r["delay_ns"]), float(r["area"])) for r in rows if r["test"] == t and r["cost"] == c]
        if pts:
            ax.scatter(*zip(*pts), s=28, **st)
    ax.set_xscale("log"); ax.set_yscale("log")
    ax.set_xlabel("Delay (ns)"); ax.set_ylabel("Area (mean LUT%/DSP%)")
    ax.set_title(title); ax.legend(fontsize=8); ax.grid(alpha=0.3, which="both")
    fig.tight_layout()
    for ext in ("pdf", "png"):
        fig.savefig(a.out / f"{t}.{ext}", dpi=300)
    print(f"wrote {a.out / t}.pdf")
