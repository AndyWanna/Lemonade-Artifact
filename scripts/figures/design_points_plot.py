#!/usr/bin/env python3
"""Whole-design area/delay points of a test case under each library-selection cost.

    design_points_plot.py [--csv runs/synth/design_points/gemm_tile.csv]
                          [--out runs/figures/design_points/gemm_tile.pdf]

Reads the CSV written by scripts/design_points.py (columns
test,design,cost,label,LUT,DSP,FF,area,cycles): x = cycles, y = mean of
LUT% and DSP%. The C_I designs that are Pareto-optimal among themselves are
joined by a dotted line. Writes a PDF and a 600 dpi PNG beside it.
"""

# /// script
# requires-python = ">=3.10,<3.13"
# dependencies = [
#     "pandas==2.2.2",
#     "numpy==1.26.4",
#     "matplotlib==3.8.4"
# ]
# ///

import argparse
import sys
from pathlib import Path

import matplotlib
matplotlib.use("Agg")
import matplotlib.pyplot as plt
import pandas as pd
from matplotlib.ticker import FuncFormatter

HERE = Path(__file__).resolve().parent
REPO = HERE.parents[1]

plt.rcParams.update({
    "font.family": "serif",
    "font.serif": ["DejaVu Serif", "Bitstream Vera Serif", "Computer Modern Roman", "serif"],
    "font.size": 12,
    "axes.labelsize": 12,
    "xtick.labelsize": 12,
    "ytick.labelsize": 12,
})

COSTS = {  # cost -> legend label, marker, fill, annotation colour
    "ci":    ("Lmnd: Hardware Impact", "s", "#A8DFCB", "#4E9E82"),
    "area":  ("Lmnd: Area",            "^", "#F4B8C1", "#C0506A"),
    "input": ("Input",                 "x", "#AED6F1", "#4A90C4"),
}
# per test case: display name, input label, name of each cost's module
NAMES = {
    "gemm_tile": ("GEMM Tiling", "Input GEMMs", {"ci": "Mod: GEMM Tile", "area": "Mod: MAC"}),
}


# label placement (offset in points, horizontal alignment) by design; others
# go up and to the right of their point
PLACE = {
    "ci":         ((-10, 8), "right", "bottom"),
    "area":       ((0, 14), "center", "bottom"),
    "ci_unroll2": ((0, -12), "center", "top"),
}


def fmt_cycles(x, _pos):
    for div, suf in ((1e6, "M"), (1e3, "K")):
        if abs(x) >= div:
            v = x / div
            return f"{v:.0f}{suf}" if v == int(v) else f"{v:.1f}{suf}"
    return f"{x:.0f}"


def front(pts):
    """Non-dominated (cycles, area) points, by increasing cycles."""
    keep = [p for p in pts
            if not any(q[0] <= p[0] and q[1] <= p[1] and q != p for q in pts)]
    return sorted(set(keep))


def plot(df: pd.DataFrame, out: Path) -> None:
    test = df["test"].iloc[0]
    disp, input_label, modules = NAMES.get(test, (test, "Input", {}))
    fig, ax = plt.subplots(figsize=(6, 3))
    for cost, (label, marker, color, dark) in COSTS.items():
        sub = df[df["cost"] == cost]
        if sub.empty:
            continue
        kw = dict(marker=marker, color=color, s=90, zorder=3,
                  label=input_label if cost == "input" else label)
        if marker == "x":
            kw["linewidths"] = 2.0
        else:
            kw.update(edgecolors="none", linewidths=0)
        ax.scatter(sub["cycles"], sub["area"], **kw)
        for _, r in sub.iterrows():
            if cost == "input":
                continue
            text = modules.get(cost, r["label"]) if r["design"] in ("ci", "area") else r["label"]
            off, ha, va = PLACE.get(r["design"], ((6, 4), "left", "baseline"))
            ax.annotate(text, (r["cycles"], r["area"]), textcoords="offset points",
                        xytext=off, ha=ha, va=va, fontsize=9, color=dark, fontweight="bold", zorder=4)
    ci = df[df["cost"] == "ci"]
    fr = front(list(zip(ci["cycles"], ci["area"])))
    if len(fr) >= 2:
        ax.plot([p[0] for p in fr], [p[1] for p in fr], color=COSTS["ci"][3],
                linewidth=1.2, linestyle=":", zorder=1)
    ax.text(0.97, 0.93, disp, transform=ax.transAxes, ha="right", va="top",
            fontsize=12, fontstyle="italic", color="0.25",
            bbox=dict(boxstyle="round,pad=0.4", facecolor="white", edgecolor="0.8", alpha=0.9))
    ax.xaxis.set_major_formatter(FuncFormatter(fmt_cycles))
    ax.set_xlabel("Delay (Cycles)")
    ax.set_ylabel("Avg Utilization (%)")
    ax.margins(x=0.1, y=0.2)
    ax.grid(True, which="major", color="0.85", linewidth=0.8, linestyle="--")
    ax.legend(fontsize=10, ncol=3, loc="lower center", bbox_to_anchor=(0.5, 1.01),
              framealpha=0.9, borderpad=0.5, columnspacing=1.0)
    fig.tight_layout()
    out.parent.mkdir(parents=True, exist_ok=True)
    fig.savefig(out, dpi=300, bbox_inches="tight")
    fig.savefig(out.with_suffix(".png"), dpi=600, bbox_inches="tight")
    plt.close(fig)
    print(f"  wrote {out} (+ .png)")


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[1])
    ap.add_argument("--csv", type=Path, nargs="+",
                    default=sorted((REPO / "runs" / "synth" / "design_points").glob("*.csv")))
    ap.add_argument("--out", type=Path, default=REPO / "runs" / "figures" / "design_points")
    a = ap.parse_args()
    if not a.csv:
        print("no design_points CSV: run scripts/synthesize.sh design_points", file=sys.stderr)
        return 1
    for c in a.csv:
        df = pd.read_csv(c)
        plot(df, a.out / f"{c.stem}.pdf")
    return 0


if __name__ == "__main__":
    sys.exit(main())
