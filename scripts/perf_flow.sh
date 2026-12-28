#!/usr/bin/env bash
# Seed, check and synthesise Lemonade designs: baseline vs Lemonade, then (for
# the performance benchmarks) ScaleHLS design-space exploration and Vitis HLS.
#
#   scripts/perf_flow.sh [-j JOBS] [--skip-synth] [--arch-only] [--plain] [--runner vitis|gxx]
#                        [--vectors N] [--out DIR] [GROUP ...]
#
# Inputs (environment, set by scripts/synthesize.sh):
#   LEMONADE_DATASET       learned outputs, one dir per group   (default runs/learned/lemonade)
#   LEMONADE_BASE_DATASET  baselines of placeholder benchmarks   (default runs/learned/baseline)
# Output: DIR/<group>/... (default runs/synth/perf), and for the full flow
#   DIR/results.csv          every synthesised design point (Pareto plot)
#   DIR/area_breakdown.csv   per-benchmark area of the inputs, baseline, Lemonade
#                            design and its shared module (% reuse), and latency
#   DIR/pareto_summary.tex   hypervolume and iso-area/iso-delay gains
#
# Each group is seeded (base = frontend output of the original C; arch =
# Lemonade's output with placeholders filled back in), its HLS C++ is built
# (ScaleHLS, with design-space exploration), and the built C++ is checked
# against the original program by C simulation (scripts/csim_check.py) before
# anything is synthesised. --skip-synth stops after the check. --plain builds
# only the base and arch designs (no DSE). --arch-only synthesises just
# Lemonade's design (enough for its shared-module share of area).
set -euo pipefail
REPO="$(cd "$(dirname "$0")/.." && pwd)"
JOBS=8
SYNTH=1
ARCH_ONLY=0
PLAIN=0
CSIM_ARGS=()
OUT="$REPO/runs/synth/perf"
SEL=()
while [ $# -gt 0 ]; do
  case "$1" in
    -j) JOBS="$2"; shift 2 ;;
    --skip-synth) SYNTH=0; shift ;;
    --arch-only) ARCH_ONLY=1; shift ;;
    --plain) PLAIN=1; shift ;;
    --runner|--vectors) CSIM_ARGS+=("$1" "$2"); shift 2 ;;
    --out) OUT="$2"; shift 2 ;;
    *) SEL+=("$1"); shift ;;
  esac
done
[ ${#SEL[@]} -eq 0 ] && SEL=(poly_gemm poly_matrix_vector poly_datamining mlp_activations flow_gnn_linear encoder)

export LEMONADE_DATASET="${LEMONADE_DATASET:-$REPO/runs/learned/lemonade}"
export LEMONADE_BASE_DATASET="${LEMONADE_BASE_DATASET:-$REPO/runs/learned/baseline}"
FLOW="$REPO/scripts/scalehls_flow/gt"

mkdir -p "$OUT"
for g in "${SEL[@]}"; do
  if [ ! -f "$LEMONADE_DATASET/$g/intermediate_lmd/${g}_arch.lmd" ]; then
    echo "$g: no learned output under $LEMONADE_DATASET (run scripts/learn.py $g," >&2
    echo "  or scripts/synthesize.sh --from-saved to use the saved one)" >&2
    exit 1
  fi
  # groups learned from their own input use it as the baseline too
  [ -e "$LEMONADE_BASE_DATASET/$g" ] || { mkdir -p "$LEMONADE_BASE_DATASET"; ln -s "$LEMONADE_DATASET/$g" "$LEMONADE_BASE_DATASET/$g"; }
  mkdir -p "$OUT/$g"
  if [ -f "$REPO/benchmarks/$g/scalehls_flags.json" ]; then cp "$REPO/benchmarks/$g/scalehls_flags.json" "$OUT/$g/flags.json"; fi
done

echo "== seeding base/arch designs"
nice -n 10 python3 "$FLOW/run_design.py" --root "$OUT" --seed --designs "${SEL[@]}" > "$OUT/seed.log" 2>&1 \
  || { tail -20 "$OUT/seed.log"; exit 1; }
grep -E "^\[|FAILED|MISMATCH" "$OUT/seed.log" | sed 's/^/  /'

# Build the HLS C++ of every design point (ScaleHLS, including DSE), then check
# exactly those files by C simulation against the original programs before
# anything is synthesised.
if [ $PLAIN -eq 1 ] || [ $ARCH_ONLY -eq 1 ]; then VARIANTS=(base arch); INPUTS=(); else
  VARIANTS=(base base_scale_dse arch arch_scale_dse arch_dse_shared); INPUTS=(--inputs); fi
echo "== building HLS C++ (${VARIANTS[*]})"
nice -n 10 python3 "$FLOW/run_design.py" --root "$OUT" --designs "${SEL[@]}" --variants "${VARIANTS[@]}" "${INPUTS[@]}"
echo "== C simulation: original program vs every built design"
fail=0
python3 "$REPO/scripts/csim_check.py" --root "$OUT" --built -j "$JOBS" "${CSIM_ARGS[@]}" "${SEL[@]}" || fail=1
[ $SYNTH -eq 1 ] || exit $fail
[ $fail -eq 0 ] || echo "WARNING: some designs differ from the original program (above, and $OUT/csim_results.csv); synthesising anyway" >&2

if [ $ARCH_ONLY -eq 1 ]; then
  echo "== Vitis HLS, Lemonade design only (-j $JOBS)"
  nice -n 10 python3 "$FLOW/run_design.py" --root "$OUT" --designs "${SEL[@]}" --variants arch --no-build --synth -j "$JOBS"
  python3 "$REPO/scripts/area_breakdown.py" --root "$OUT"
  exit 0
fi
echo "== Vitis HLS (-j $JOBS)"
nice -n 10 python3 "$FLOW/run_design.py" --root "$OUT" --designs "${SEL[@]}" --inputs --no-build --synth --parse -j "$JOBS"
echo "== area breakdown"
python3 "$REPO/scripts/area_breakdown.py" --root "$OUT"
echo "== Pareto summary"
python3 "$FLOW/make_pareto_table.py" --csv "$OUT/results.csv" --coverage-csv "$OUT/area_breakdown.csv" --out "$OUT/pareto_summary.tex"; cat "$OUT/pareto_summary.tex"
