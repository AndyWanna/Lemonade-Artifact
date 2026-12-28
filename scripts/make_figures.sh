#!/usr/bin/env bash
# Plots from finished synthesis runs (scripts/synthesize.sh); Python only
# (`uv run` for the pinned plotting packages, or plain python3 if installed).
#   runs/synth/perf/area_breakdown.csv     -> runs/figures/area_breakdown.{pdf,png}
#   runs/synth/perf/results.csv            -> runs/figures/pareto/*.{pdf,png}
#   runs/synth/usefulness/designs.csv      -> runs/figures/design_space/*.{pdf,png}
set -euo pipefail
REPO="$(cd "$(dirname "$0")/.." && pwd)"
if command -v uv >/dev/null; then PY=(uv run -q --script); else PY=(python3); fi
mkdir -p "$REPO/runs/figures"
P="$REPO/runs/synth/perf"
if [ -d "$P" ]; then
  [ -f "$P/area_breakdown.csv" ] || python3 "$REPO/scripts/area_breakdown.py" --root "$P"
  "${PY[@]}" "$REPO/scripts/figures/area_breakdown_plot.py"
  "${PY[@]}" "$REPO/scripts/figures/pareto_plot.py"
fi
[ -f "$REPO/runs/synth/usefulness/designs.csv" ] && "${PY[@]}" "$REPO/scripts/figures/design_space_plot.py"
ls "$REPO"/runs/synth/design_points/*.csv >/dev/null 2>&1 && "${PY[@]}" "$REPO/scripts/figures/design_points_plot.py"
exit 0
