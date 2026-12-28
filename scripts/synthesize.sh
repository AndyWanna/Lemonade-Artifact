#!/usr/bin/env bash
# Everything that needs Vitis HLS, from the learned outputs of scripts/learn.py.
#
#   scripts/synthesize.sh [--from-saved | --fill-from-saved] [-j JOBS] [STEP ...]
#
# Steps (default: all, in this order):
#   functional   Lemonade's design of every functional test case: C simulation
#                against the original, then Vitis on the design alone -> the
#                share of its area taken by the shared module (% reuse).
#                -> runs/synth/functional/area_breakdown.csv            (~70 min)
#   perf         the six performance benchmarks: C simulation, inputs alone,
#                baseline and Lemonade designs, ScaleHLS DSE of both
#                -> runs/synth/perf/{area_breakdown.csv,results.csv,pareto_summary.tex}
#                                                                    (~3.5 h at -j 16)
#   usefulness   design space of the module the lemonade and area_cost variants
#                learn -> runs/synth/usefulness/{usefulness.csv,designs.csv}
#                                                                    (~10 min at -j 16)
#   design_points  whole GEMM Tiling designs: baseline, the area_cost and
#                lemonade modules, and directive variants of the latter
#                -> runs/synth/design_points/gemm_tile.csv
#   figures      plots from the above -> runs/figures/                (seconds)
#
# Inputs: runs/learned/{lemonade,baseline,area_cost} from scripts/learn.py.
# --from-saved uses the saved learned outputs (benchmarks/*/4_learned*)
# instead (no learning run needed); --fill-from-saved uses them only for test
# cases with no fresh output, e.g. poly_gemm when learn.py ran without --big.
#
# Needs vitis_hls (2024.1) on PATH. Every Vitis/ScaleHLS process is `nice`d.
set -euo pipefail
REPO="$(cd "$(dirname "$0")/.." && pwd)"
JOBS=8; SAVED=none; STEPS=()
while [ $# -gt 0 ]; do
  case "$1" in
    -j) JOBS="$2"; shift 2 ;;
    --from-saved) SAVED=all; shift ;;
    --fill-from-saved) SAVED=fill; shift ;;
    functional|perf|usefulness|design_points|figures) STEPS+=("$1"); shift ;;
    *) echo "unknown argument $1" >&2; exit 2 ;;
  esac
done
[ ${#STEPS[@]} -eq 0 ] && STEPS=(functional perf usefulness design_points figures)

tests_of() {  # kind -> test cases of that kind
  awk -F, -v k="$1" 'NR > 1 && index($3, k) {print $1}' "$REPO/benchmarks/testcases.csv"
}

LEARNED="$REPO/runs/learned"
if [ "$SAVED" != none ]; then
  # build a mixed tree under runs/inputs: saved outputs, plus (fill) fresh ones
  MIX="$REPO/runs/inputs"; rm -rf "$MIX"; mkdir -p "$MIX/lemonade" "$MIX/baseline"
  mapfile -t ALL < <(tail -n +2 "$REPO/benchmarks/testcases.csv" | cut -d, -f1)
  NEED=()
  for g in "${ALL[@]}"; do
    if [ "$SAVED" = fill ] && [ -f "$LEARNED/lemonade/$g/intermediate_lmd/${g}_arch.lmd" ]; then
      ln -s "$LEARNED/lemonade/$g" "$MIX/lemonade/$g"
      [ -e "$LEARNED/baseline/$g" ] && ln -s "$LEARNED/baseline/$g" "$MIX/baseline/$g"
      [ -e "$LEARNED/area_cost/$g" ] && mkdir -p "$MIX/area_cost" && ln -s "$LEARNED/area_cost/$g" "$MIX/area_cost/$g"
    else
      NEED+=("$g")
    fi
  done
  if [ ${#NEED[@]} -gt 0 ]; then
    echo "== using saved learned outputs for: ${NEED[*]}"
    "$REPO/scripts/stage_saved.sh" "$MIX" "${NEED[@]}"
  fi
  LEARNED="$MIX"
fi
export LEMONADE_DATASET="$LEARNED/lemonade" LEMONADE_BASE_DATASET="$LEARNED/baseline"

for s in "${STEPS[@]}"; do
  echo "######## $s"
  case "$s" in
    functional)
      mapfile -t T < <(tests_of functional)
      "$REPO/scripts/perf_flow.sh" --arch-only -j "$JOBS" --out "$REPO/runs/synth/functional" "${T[@]}" || true ;;
    perf)
      mapfile -t T < <(tests_of performance)
      "$REPO/scripts/perf_flow.sh" -j "$JOBS" --out "$REPO/runs/synth/perf" "${T[@]}" ;;
    usefulness)
      python3 "$REPO/scripts/module_usefulness.py" --learned "$LEARNED" -j "$JOBS" ;;
    design_points)
      python3 "$REPO/scripts/design_points.py" --learned "$LEARNED" -j "$JOBS" ;;
    figures)
      "$REPO/scripts/make_figures.sh" ;;
  esac
done
