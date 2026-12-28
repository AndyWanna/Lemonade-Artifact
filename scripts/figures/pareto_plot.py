#!/usr/bin/env python3
"""Baseline and Lemonade Pareto fronts with ScaleHLS, one plot per benchmark.

    pareto_plot.py --csv runs/synth/perf/results.csv --out runs/figures/pareto


Same conventions as vitis_synth/encoder/encoder_pareto.py:
    Base (pastel blue) / Lmnd (pastel teal); 'x' = no DSE, square = DSE.
    x-axis delay in cycles, y-axis mean(LUT%, DSP%).

Reads scale_results.csv (written by parse_scale_results.py) with columns:
    group,variant,LUT,DSP,LUT_pct,DSP_pct,area,cycles

    ./scale_pareto.py                  # one PDF per group + a combined figure
    ./scale_pareto.py --log            # log-log axes (spans are wide)
    ./scale_pareto.py --with-all       # also plot the *_arch_scale_dse_all points
    ./scale_pareto.py --norm           # delay as a fraction of the slowest
                                       # point in each group; both axes autoscale

Output: pareto/<group>_pareto.{pdf,png} and pareto/all_groups_pareto.{pdf,png}
The PNG is a 600 dpi copy of the same figure (--png-dpi to change).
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
from matplotlib.lines import Line2D
from matplotlib.ticker import FuncFormatter

HERE = Path(__file__).resolve().parent
# the iso- numbers of the Pareto table, so the arrows match it exactly
sys.path.insert(0, str(HERE.parent / "scalehls_flow" / "gt"))
from make_pareto_table import ARCH_OPT, ARCH_V, BASE_V, pareto, pick_balanced  # noqa: E402


def fmt_cycles(x, _pos):
    """200000 -> 200K, 1500000 -> 1.5M: full numbers collide on a narrow axis."""
    for div, suf in ((1e6, "M"), (1e3, "K")):
        if abs(x) >= div:
            v = x / div
            return f"{v:.0f}{suf}" if v == int(v) else f"{v:.1f}{suf}"
    return f"{x:.0f}"


def annotate_iso(ax, sub):
    """Arrows from the base chord to the Lemonade design the table quotes:
    down = area saved at iso-delay, left = cycles saved at iso-area."""
    got = {v: (float(sub.loc[v]["area"]), float(sub.loc[v]["cycles"]))
           for v in sub.index}
    if any(v not in got for v in BASE_V):
        return
    fb = pareto([got[v] for v in BASE_V])
    cand = [(v, got[v]) for v in ARCH_V + ARCH_OPT if v in got]
    name, da, dd, _ = pick_balanced(fb, cand)
    if name is None:
        return
    a, d = got[name]
    a_base, d_base = a / (1 + da / 100), d / (1 + dd / 100)
    kw = dict(arrowstyle="-|>", color=COLOR_MOD_DARK, lw=2.0, mutation_scale=14,
              shrinkA=0, shrinkB=6)
    ax.annotate("", xy=(d, a), xytext=(d, a_base), arrowprops=kw, zorder=6)
    ax.annotate("", xy=(d, a), xytext=(d_base, a), arrowprops=kw, zorder=6)
    tk = dict(color=COLOR_MOD_DARK, fontsize=11, fontweight="bold", zorder=5,
              textcoords="offset points",
              bbox=dict(boxstyle="round,pad=0.1", facecolor="white",
                        edgecolor="none", alpha=0.8))
    ax.annotate(f"{-da:.1f}%", xy=(d, (a + a_base) / 2), xytext=(-6, 0),
                ha="right", va="center", **tk)
    ax.annotate(f"{-dd:.1f}%", xy=((d + d_base) / 2, a), xytext=(0, 5),
                ha="center", va="bottom", **tk)

plt.rcParams.update({
    "font.family": "serif",
    "font.serif": ["DejaVu Serif", "Bitstream Vera Serif", "Computer Modern Roman", "serif"],
    "font.size": 12,
    "axes.titlesize": 14,
    "axes.labelsize": 12,
    "xtick.labelsize": 12,
    "ytick.labelsize": 12,
})

COLOR_BASE = "#AED6F1"        # pastel light blue
COLOR_BASE_DARK = "#5B9EC9"   # base connection line
COLOR_MOD = "#A8DFCB"         # pastel teal/green
COLOR_MOD_DARK = "#5FB89A"    # mod connection line
COLOR_ALL = "#F5B7B1"         # pastel red, for the DSE-everything variant

POINTS = {
    "base":             {"label": "Base",             "color": COLOR_BASE, "marker": "x"},
    "base_scale_dse":   {"label": "Base DSE",         "color": COLOR_BASE, "marker": "s"},
    "arch":             {"label": "Lmnd",             "color": COLOR_MOD,  "marker": "x"},
    "arch_scale_dse":   {"label": "Lmnd All DSE",     "color": COLOR_MOD,  "marker": "s"},
    "arch_scale_dse_all": {"label": "Lmnd DSE (every fn)", "color": COLOR_ALL, "marker": "D"},
    "arch_dse_shared":  {"label": "Lmnd Shared DSE",  "color": COLOR_MOD_DARK, "marker": "^"},
}

DISPLAY = {
    "poly_gemm": "poly gemm",
    "poly_matrix_vector": "poly mtx-vec",
    "poly_datamining": "poly datamining",
    "mlp_activations": "MLP activations",
    "flow_gnn_linear": "flow-gnn linear",
    "encoder": "encoder",
}

ORDER = ["base", "base_scale_dse", "arch", "arch_dse_shared",
         "arch_scale_dse", "arch_scale_dse_all"]


def pareto_front(pts):
    """Non-dominated on (delay down, area down)."""
    keep = []
    for name, x, y in pts:
        if not any(x2 <= x and y2 <= y and (x2 < x or y2 < y)
                   for n2, x2, y2 in pts if n2 != name):
            keep.append(name)
    return set(keep)


def scatter(ax, x, y, cfg, label=None):
    kw = dict(marker=cfg["marker"], color=cfg["color"], s=120, zorder=3)
    if cfg["marker"] == "x":
        # 'x' is an unfilled marker: stroke width, and no edgecolor (matplotlib
        # warns and ignores it otherwise)
        kw["linewidths"] = 2.0
    else:
        kw["edgecolors"] = "none"
        kw["linewidths"] = 0
    if cfg["marker"] == "D":
        kw["s"] = 70
    ax.scatter(x, y, label=label, **kw)


PNG_DPI = 600


def save(fig, out) -> None:
    """Write `out` (a .pdf) and a same-named .png beside it.

    The PDF is what LaTeX includes; the PNG exists for slides, previews and
    anything that will not render vector art. PNG_DPI is set from --png-dpi.
    """
    fig.savefig(out, dpi=300, bbox_inches="tight")
    fig.savefig(out.with_suffix(".png"), dpi=PNG_DPI, bbox_inches="tight")


def plot_group(df, group, out, log=False, with_all=False, norm=False,
               annotate=True):
    sub = df[df["group"] == group].set_index("variant")
    wanted = [v for v in ORDER if v in sub.index
              and (with_all or v != "arch_scale_dse_all")]
    if not wanted:
        return False

    # Delay is normalized per group: the slowest plotted design sits at x = 1
    # and everything else is a fraction of it. Scaling x by a positive constant
    # cannot change which points are non-dominated, so the front is unaffected.
    xnorm = 1.0
    if norm:
        xnorm = max(float(sub.loc[v]["cycles"]) for v in wanted) or 1.0

    fig, ax = plt.subplots(figsize=(6, 2.8))
    plotted = {}
    # Bare series names in the legend; the group is identified by the filename,
    # so prefixing every entry with it only made the box wider.
    for v in wanted:
        row = sub.loc[v]
        x, y = float(row["cycles"]) / xnorm, float(row["area"])
        scatter(ax, x, y, POINTS[v], POINTS[v]["label"])
        plotted[v] = (x, y)

    # Two dotted lines, as encoder_pareto.py draws. The blue one always links
    # the Base pair -- that chord is the interpolant make_pareto_table.py reads
    # the iso- numbers off, so it belongs on the figure even when neither end is
    # Pareto-optimal. The black one traces the *front*: only points not
    # dominated across all four. Running it through every point drew a line
    # through designs another design strictly beats, which reads as a tradeoff
    # curve when it is nothing of the kind -- on datamining every base point is
    # dominated, so the front is the two arch points alone.
    base_pts = [plotted[p] for p in ("base_scale_dse", "base") if p in plotted]
    if len(base_pts) == 2:
        ax.plot([p[0] for p in base_pts], [p[1] for p in base_pts],
                color=COLOR_BASE_DARK, linewidth=1.2, linestyle=":", zorder=1)

    front = pareto_front([(n, x, y) for n, (x, y) in plotted.items()])
    front_pts = sorted((plotted[n] for n in front), key=lambda p: p[0])
    if len(front_pts) >= 2:
        ax.plot([p[0] for p in front_pts], [p[1] for p in front_pts],
                color="black", linewidth=1.0, linestyle=":", zorder=0)

    if annotate and not norm:
        annotate_iso(ax, sub)
    if log:
        ax.set_xscale("log")
        ax.set_yscale("log")
    elif not norm:
        ax.xaxis.set_major_formatter(FuncFormatter(fmt_cycles))
    ax.margins(x=0.08, y=0.16)
    ax.set_xlabel("Normalized Delay" if norm else "Delay (Cycles)")
    ax.set_ylabel("Avg Utilization (%)")
    ax.grid(True, which="major", color="0.85", linewidth=0.8, linestyle="--")

    # Name the testcase on the plot.  Bottom-left is the ideal corner -- least
    # area AND least delay -- so by construction no design sits there.
    ax.text(0.03, 0.05, DISPLAY.get(group, group), transform=ax.transAxes,
            ha="left", va="bottom", fontsize=11, fontstyle="italic",
            color="0.25",
            bbox=dict(boxstyle="round,pad=0.4", facecolor="white",
                      edgecolor="0.8", alpha=0.9))

    # Two legend rows: Base series on top, Lemonade series beneath, so the
    # reader can tell the two families apart without reading every entry.
    # Matplotlib fills the box column-major, hence the interleave.
    handles, _ = ax.get_legend_handles_labels()
    rows = [[h for h, v in zip(handles, wanted) if v.startswith("base")],
            [h for h, v in zip(handles, wanted) if not v.startswith("base")]]
    ncol = max(len(r) for r in rows)
    for r in rows:
        r.extend(Line2D([], [], linestyle="none", marker="none", label=" ")
                 for _ in range(ncol - len(r)))
    ax.legend(handles=[rows[r][c] for c in range(ncol) for r in (0, 1)],
              ncol=ncol, fontsize=9, framealpha=0.9, loc="upper right",
              columnspacing=1.0, handletextpad=0.4)
    fig.tight_layout()
    save(fig, out)
    plt.close(fig)
    print(f"  wrote {out} (+ .png)  "
          f"({len(plotted)} points, {len(front)} on the front)")
    return True


def plot_all(df, out, log=False, with_all=False, norm=False):
    groups = sorted(df["group"].unique())
    n = len(groups)
    cols = 3
    rows = (n + cols - 1) // cols
    fig, axes = plt.subplots(rows, cols, figsize=(5.0 * cols, 2.6 * rows))
    axes = axes.flatten() if n > 1 else [axes]

    for ax, group in zip(axes, groups):
        sub = df[df["group"] == group].set_index("variant")
        wanted = [v for v in ORDER if v in sub.index
                  and (with_all or v != "arch_scale_dse_all")]
        xnorm = 1.0
        if norm and wanted:
            xnorm = max(float(sub.loc[v]["cycles"]) for v in wanted) or 1.0
        plotted = {}
        for v in wanted:
            row = sub.loc[v]
            x, y = float(row["cycles"]) / xnorm, float(row["area"])
            scatter(ax, x, y, POINTS[v], POINTS[v]["label"])
            plotted[v] = (x, y)
        base_pts = [plotted[p] for p in ("base_scale_dse", "base") if p in plotted]
        if len(base_pts) == 2:
            ax.plot([p[0] for p in base_pts], [p[1] for p in base_pts],
                    color=COLOR_BASE_DARK, linewidth=1.2, linestyle=":", zorder=1)
        fr = pareto_front([(n, x, y) for n, (x, y) in plotted.items()])
        ap = sorted((plotted[n] for n in fr), key=lambda p: p[0])
        if len(ap) >= 2:
            ax.plot([p[0] for p in ap], [p[1] for p in ap],
                    color="black", linewidth=1.0, linestyle=":", zorder=0)
        if log:
            ax.set_xscale("log")
            ax.set_yscale("log")
        elif not norm:
            ax.xaxis.set_major_formatter(FuncFormatter(fmt_cycles))
        ax.margins(x=0.08, y=0.16)
        ax.set_title(group, fontsize=12)
        ax.grid(True, which="major", color="0.85", linewidth=0.8, linestyle="--")
        ax.set_xlabel("Normalized Delay" if norm else "Delay (Cycles)")
        ax.set_ylabel("Avg Utilization (%)")

    for ax in axes[len(groups):]:
        ax.axis("off")

    handles, labels = axes[0].get_legend_handles_labels()
    fig.tight_layout()
    # Anchor the legend clear of the bottom row's x-label: at the reduced row
    # height the old -0.02 offset sat on top of it. bbox_inches="tight" on the
    # save grows the canvas to include whatever this lands on.
    fig.legend(handles, labels, loc="upper center", ncol=len(labels), fontsize=11,
               framealpha=0.9, bbox_to_anchor=(0.5, -0.01))
    save(fig, out)
    plt.close(fig)
    print(f"  wrote {out} (+ .png)")


def main() -> int:
    global PNG_DPI
    ap = argparse.ArgumentParser(description=__doc__,
                                 formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--csv", type=Path, default=HERE.parents[1] / "runs" / "synth" / "perf" / "results.csv")
    ap.add_argument("--out", type=Path, default=HERE.parents[1] / "runs" / "figures" / "pareto")
    ap.add_argument("--log", action="store_true",
                    help="log-log axes; delay spans 10^2..10^7 across groups")
    ap.add_argument("--png-dpi", type=int, default=PNG_DPI,
                    help=f"resolution of the PNG copies (default {PNG_DPI})")
    ap.add_argument("--norm", action="store_true",
                    help="plot delay as a fraction of the group's slowest "
                         "point so the fronts line up; both axes autoscale")
    ap.add_argument("--with-all", action="store_true",
                    help="include the *_arch_scale_dse_all (DSE every function) points")
    ap.add_argument("--no-annotate", action="store_true",
                    help="leave out the iso-delay / iso-area arrows")
    args = ap.parse_args()
    PNG_DPI = args.png_dpi

    if not args.csv.is_file():
        print(f"ERROR: {args.csv} not found -- run parse_scale_results.py first",
              file=sys.stderr)
        return 1

    df = pd.read_csv(args.csv)
    for c in ("area", "cycles"):
        df[c] = pd.to_numeric(df[c], errors="coerce")
    df = df.dropna(subset=["area", "cycles"])

    args.out.mkdir(parents=True, exist_ok=True)
    for group in sorted(df["group"].unique()):
        plot_group(df, group, args.out / f"{group}_pareto.pdf",
                   log=args.log, with_all=args.with_all, norm=args.norm,
                   annotate=not args.no_annotate)
    plot_all(df, args.out / "all_groups_pareto.pdf",
             log=args.log, with_all=args.with_all, norm=args.norm)
    return 0


if __name__ == "__main__":
    sys.exit(main())
