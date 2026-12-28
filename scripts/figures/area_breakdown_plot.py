# /// script
# requires-python = ">=3.10,<3.13"
# dependencies = [
#     "pandas==2.2.2",
#     "numpy==1.26.4",
#     "jinja2==3.1.4",
#     "matplotlib==3.8.4"
# ]
# ///

import matplotlib.pyplot as plt
import numpy as np
import pandas as pd
from matplotlib.patches import Patch
from matplotlib import cm
from pathlib import Path
import argparse

display_names = {
    "REAL/gemm": ("poly\ngemm", ["2mm", "3mm", "gemm"]),
    "REAL/matrix_vector": ("poly\nmtx-vec", ["atax", "bicg", "gesummv", "mvt"]),
    "REAL/datamining": ("poly\ndatamining", ["Correlation", "Covariance"]),
    "REAL/DNN_Blocks": ("MLP\nactivations", ["MLP - BatchNorm - ReLU - Sigmoid"]),
    "REAL/flow_gnn_linear_GCN_GAT": ("flow-gnn\nlinear", ["GAT - Linear", "GCN - Linear"]),
    "REAL/encoder": ("encoder", ["Self-Attention Blocks"]),
}

# Name of the module Lemonade learned for each group, as described in the
# evaluation prose: the base gemm/gemv kernel for the Polybench groups, the
# nested-loop mean for datamining, GEMM+batch-norm for MLP-Activations, and a
# tiled GEMM for the two designs whose MLP units get tiled into a common module.
shared_names = {
    "REAL/gemm": "gemm",
    "REAL/matrix_vector": "gemv",
    "REAL/datamining": "mean",
    "REAL/DNN_Blocks": "gemm+bnorm",
    "REAL/flow_gnn_linear_GCN_GAT": "dot",
    "REAL/encoder": "gemm tile",
}

# Read CSV
_ap = argparse.ArgumentParser(description=__doc__)
_ap.add_argument("--csv", type=Path,
                 default=Path(__file__).resolve().parents[2] / "runs" / "synth" / "perf" / "area_breakdown.csv",
                 help="area table; use area_breakdown.csv for the sum "
                      "baseline + fully-rolled arch numbers")
_ap.add_argument("--coverage", choices=["in", "below"], default="in",
                 help="'in': coverage callout inside the shared segment, with "
                      "thicker bars to fit it. 'below': callout under the bar, "
                      "right-aligned to its end, with the narrower bars.")
_ap.add_argument("--dpi", type=int, default=600,
                 help="raster resolution for the .png (default 600)")
_ap.add_argument("--out", type=Path,
                 default=Path(__file__).resolve().parents[2] / "runs" / "figures" / "area_breakdown.pdf",
                 help="output file")
_args = _ap.parse_args()

csv_path = _args.csv
df = pd.read_csv(csv_path, index_col=0)

# Filter and order by display_names
designs = [d for d in display_names.keys() if d in df.index]
df_plot = df.loc[designs].copy()

# k columns (numeric, non-sum)
k_cols = sorted(
    [c for c in df_plot.columns if c.startswith('k_') and c != 'k_1_7_sum'
     and c.split('_', 1)[1].isdigit()],
    key=lambda x: int(x.split('_')[1]),
)

plt.rcParams.update({
    "font.family": "serif",
    "font.serif": ["DejaVu Serif", "Bitstream Vera Serif", "Computer Modern Roman", "serif"],
    "font.size": 16,
    "axes.titlesize": 18,
    "axes.labelsize": 20,
    "xtick.labelsize": 16,
    "ytick.labelsize": 15,
})

# Colors
blues = cm.get_cmap("Blues")
FUNC_COLOR = "#80CBC4"          # pastel/light teal (shared module)
ARCH_COLOR = (0/255, 110/255, 110/255)  # dark teal (modularized output)
BASE_COLOR = "#9575CD"          # merged top: what Vitis's own sharing achieves
DELAY_COLOR = "#FF6F00"         # delay overhead, rolled shared design
DELAY_OPT_COLOR = "#2E7D32"     # delay overhead at the shared-fn DSE point
COVERAGE_TEXT = "#004D40"       # dark teal, legible on the light shared segment
BAR_EDGE = "black"
BAR_LW = 2.0
# The in-bar callout needs a thicker bar to hold two 14pt lines; with the
# callout below the bar, the narrower bars read better.
_IN = _args.coverage == "in"
bar_thickness = 2.6 if _IN else 1.8
inner_gap = 0.0      # gap between the two bars in a group
group_gap = 1.3 if _IN else 2.5   # extra space between groups

bars_k = []      # (y_bottom, segments[(width, color, subname)])
bars_base = []   # (y_bottom, width) -- merged top, i.e. Vitis sharing alone
bars_arch = []   # (y_bottom, func_w, rem_w)
delay_notes = [] # (y_bottom, bar_end_x, base_ovh_pct, opt_ovh_pct)
group_ticks = [] # (y_center, group_name)
annotations = [] # (arch_func_center_x, pct, y_arch_bottom)

# Pre-compute a starting y near the top and grow downward (decreasing y),
# so the first design appears at the top without axis inversion.
total_groups = len(designs)
y_start = total_groups * (3 * bar_thickness + group_gap)
y = y_start
for design in designs:
    row = df_plot.loc[design]

    func_val = float(row.get('func', 0))
    arch_val = float(row.get('arch', 0))
    pct = float(row.get('shared_pct', np.nan))
    k_sum = sum(float(row.get(k, 0)) for k in k_cols)
    norm = k_sum if k_sum > 0 else 1.0

    group_name, subnames = display_names[design]

    # keep k columns in original order so they align with subnames
    k_vals = [(k, float(row.get(k, 0))) for k in k_cols]
    k_vals = [(k, v) for k, v in k_vals if v > 0]

    segs = []
    n_seg_total = 7
    for i, (_k, v) in enumerate(k_vals):
        shade = blues(0.62 + 0.55 * (i / max(1, n_seg_total - 1)))
        sub = subnames[i] if i < len(subnames) else ""
        segs.append((v / norm, shade, sub))

    # sum (k) on top, then the merged top, then the modularized (arch) bar
    y_k = y - bar_thickness
    y_base = y_k - bar_thickness - inner_gap
    y_arch = y_base - bar_thickness - inner_gap

    bars_k.append((y_k, segs))

    base_val = float(row.get('base_top', 0))
    bars_base.append((y_base, base_val / norm if norm > 0 else 0.0))

    func_w = func_val / norm if norm > 0 else 0.0
    arch_w = arch_val / norm if norm > 0 else 0.0
    rem_w = max(arch_w - func_w, 0.0)
    bars_arch.append((y_arch, func_w, rem_w))

    # func (shared module) starts at x = rem_w, so its center is:
    func_center_x = rem_w + func_w / 2
    annotations.append((rem_w + func_w, func_w, pct, y_arch,
                        shared_names.get(design, "")))

    delay_notes.append((y_arch, func_w + rem_w,
                        float(row.get('delay_ovh_pct', float('nan'))),
                        float(row.get('opt_delay_pct', float('nan')))))

    y_center = (y_arch + y_k + bar_thickness) / 2
    group_ticks.append((y_center, group_name))

    y = y_arch - group_gap

# x-max
all_rights = []
for _, segs in bars_k:
    all_rights.append(sum(w for w, _, _ in segs))
for _, fw, rw in bars_arch:
    all_rights.append(fw + rw)
for _, bw in bars_base:
    all_rights.append(bw)
x_max = max(all_rights) if all_rights else 1.0

n_groups = len(designs)
fig_height = max(8, n_groups * (1.9 if _IN else 2.1))
fig, ax = plt.subplots(figsize=(11 if _IN else 12, fig_height))

# draw k stacked bars (horizontal)
for y_bot, segs in bars_k:
    left = 0.0
    for w, color, sub in segs:
        ax.barh(y_bot, w, bar_thickness, left=left, color=color,
                edgecolor='white', linewidth=BAR_LW, align='edge')
        # subname centred inside its own segment
        if sub:
            ax.text(left + w / 2, y_bot + bar_thickness / 2, sub,
                    ha='center', va='center', fontsize=16, fontweight='bold',
                    color='white')
        left += w

# merged top: one synthesis of all input programs under a single `top`, so the
# bar shows what Vitis's own cross-function sharing buys before Lemonade.
for y_bot, bw in bars_base:
    if bw > 0:
        ax.barh(y_bot, bw, bar_thickness, left=0.0, color=BASE_COLOR,
                edgecolor='white', linewidth=BAR_LW, align='edge')

# draw arch bars: remainder (dark) first so func (light, shared) is on the right
for y_bot, fw, rw in bars_arch:
    if rw > 0:
        ax.barh(y_bot, rw, bar_thickness, left=0.0, color=ARCH_COLOR,
                edgecolor='white', linewidth=BAR_LW, align='edge')
    if fw > 0:
        ax.barh(y_bot, fw, bar_thickness, left=rw, color=FUNC_COLOR,
                edgecolor='white', linewidth=BAR_LW, align='edge')

# Coverage callout sits inside the shared segment itself, name over percentage.
# Two 12pt lines need 1.60 of the bar's 1.8 thickness, and the widest label
# ("gemm+bnorm") needs 0.16 of DNN_Blocks' 0.22-wide segment, so every group
# clears both.
for x_end, fw, pct, y_arch_bot, sname in annotations:
    if not np.isfinite(pct):
        continue
    if _IN and fw < 0.10:
        # too narrow for the label: put it on the unshared bar, just left of the segment
        txt = f"{sname}\n{pct:.1f}%" if sname else f"{pct:.1f}%"
        ax.text(x_end - fw - 0.01, y_arch_bot + bar_thickness / 2, txt,
                ha='right', va='center', fontsize=14, weight='bold',
                linespacing=0.95, color="white")
    elif _IN:
        txt = f"{sname}\n{pct:.1f}%" if sname else f"{pct:.1f}%"
        ax.text(x_end - fw / 2, y_arch_bot + bar_thickness / 2, txt,
                ha='center', va='center', fontsize=14, weight='bold',
                linespacing=0.95, color=COVERAGE_TEXT)
    else:
        txt = f"{sname}: {pct:.1f}%" if sname else f"{pct:.1f}%"
        ax.text(x_end, y_arch_bot - 0.05, txt,
                ha='right', va='top', fontsize=14, weight='bold',
                color="#26A69A")

# delay cost of sharing, called out just past the end of the Lemonade bar so
# the text never overlaps it: rolled overhead on the bar's top edge, and the
# shared-function DSE point directly beneath it.
def _dlabel(v):
    return f"{v:+.1f}% del." if abs(v) < 10 else f"{v:+.0f}% del."

for y_bot, x_end, ovh, ovh_opt in delay_notes:
    x = x_end + 0.008
    if np.isfinite(ovh):
        ax.text(x, y_bot + bar_thickness * 0.92, _dlabel(ovh),
                ha='left', va='top', fontsize=14, weight='bold',
                color=DELAY_COLOR)
    if np.isfinite(ovh_opt):
        ax.text(x, y_bot + bar_thickness * 0.50, _dlabel(ovh_opt),
                ha='left', va='top', fontsize=14, weight='bold',
                color=DELAY_OPT_COLOR)

# y ticks = group names
tick_ys = [e[0] for e in group_ticks]
tick_lbls = [e[1] for e in group_ticks]
ax.set_yticks(tick_ys)
ax.set_yticklabels([])
for _yy, _lbl in group_ticks:
    ax.text(-0.035, _yy, _lbl, transform=ax.get_yaxis_transform(),
            ha='center', va='center', rotation=90, fontsize=16,
            fontstyle='italic', multialignment='center')
ax.tick_params(axis='y', which='both', length=0)

ax.set_ylim(y + group_gap * 0.3, y_start + bar_thickness * 0.35)
ax.set_xlim(0, 1.1)
ax.set_xlabel("Average Resource Utilization (normalized to $\\Sigma$ Input Designs = 1)", fontsize=18)

handles = [
    Patch(facecolor=blues(0.6), edgecolor=BAR_EDGE, linewidth=BAR_LW, label="$\\Sigma$ Input"),
    Patch(facecolor=BASE_COLOR, edgecolor=BAR_EDGE, linewidth=BAR_LW, label="Vitis Merged Top"),
    Patch(facecolor=ARCH_COLOR, edgecolor=BAR_EDGE, linewidth=BAR_LW, label="Lemonade Unshared"),
    Patch(facecolor=FUNC_COLOR, edgecolor=BAR_EDGE, linewidth=BAR_LW, label="Lemonade Shared - % Reuse"),
    Patch(facecolor=DELAY_COLOR, edgecolor=BAR_EDGE, linewidth=BAR_LW, label="Base Delay Overhead"),
    Patch(facecolor=DELAY_OPT_COLOR, edgecolor=BAR_EDGE, linewidth=BAR_LW, label="Opt Delay Overhead"),
]
ax.legend(handles=handles, loc='lower center', bbox_to_anchor=(0.5, 1.002),
          frameon=True, fontsize=16, ncol=3,
          columnspacing=1.2, handletextpad=0.3, handlelength=1.2, borderpad=0.4)

ax.set_axisbelow(True)
ax.grid(axis='x', linestyle='--', linewidth=0.5, alpha=0.5)
plt.tight_layout()

out_path = _args.out
out_path.parent.mkdir(parents=True, exist_ok=True)
for _suffix in (".pdf", ".png"):
    _p = out_path.with_suffix(_suffix)
    plt.savefig(_p, bbox_inches='tight', dpi=_args.dpi)
    print(f"Saved to {_p}")
