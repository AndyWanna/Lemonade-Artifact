#!/usr/bin/env bash
# Functional equivalence of Lemonade's designs by C simulation. For each test
# case the HLS C++ of the baseline (the frontend's lowering of the original
# program) and of Lemonade's design is built as for synthesis, and both run
# against the original C program on many random input vectors
# (scripts/csim_check.py; input ranges and vector counts per test case in
# benchmarks/csim.csv). Placeholder benchmarks are also checked at the
# placeholder level. --with-dse also builds and checks the design-space
# exploration points (slow: about 50 min for the performance benchmarks);
# scripts/synthesize.sh always checks every design it synthesises.
# Needs Vitis HLS (vitis_hls on PATH, for csim_design); without it, or with
# --runner gxx, the same harness is compiled with g++ and the ap_int headers.
#
#   scripts/check_equivalence.sh [--from-saved] [--with-dse] [--runner vitis|gxx] [--vectors N] [TEST ...]
#     (default: every test case that has a learned output; with --from-saved, all)
#
# Uses the learned outputs of scripts/learn.py (runs/learned/lemonade), or with
# --from-saved the saved ones (benchmarks/*/4_learned), so no learning run is
# needed. Results land in runs/equiv/<test>/.
set -euo pipefail
REPO="$(cd "$(dirname "$0")/.." && pwd)"
SAVED=0; DSE=0; SEL=(); CSIM_ARGS=()
while [ $# -gt 0 ]; do
  case "$1" in
    --from-saved) SAVED=1; shift ;;
    --with-dse) DSE=1; shift ;;
    --runner|--vectors) CSIM_ARGS+=("$1" "$2"); shift 2 ;;
    *) SEL+=("$1"); shift ;;
  esac
done
if [ ${#SEL[@]} -eq 0 ]; then
  mapfile -t ALL < <(tail -n +2 "$REPO/benchmarks/testcases.csv" | cut -d, -f1)
  SEL=(); SKIP=()
  for g in "${ALL[@]}"; do
    if [ $SAVED -eq 1 ] || [ -f "${LEMONADE_DATASET:-$REPO/runs/learned/lemonade}/$g/intermediate_lmd/${g}_arch.lmd" ]; then
      SEL+=("$g"); else SKIP+=("$g"); fi
  done
  [ ${#SKIP[@]} -gt 0 ] && echo "skipping (not learned; learn.py --big, or --from-saved): ${SKIP[*]}"
fi
if [ $SAVED -eq 1 ]; then
  "$REPO/scripts/stage_saved.sh" "$REPO/runs/saved" "${SEL[@]}"
  export LEMONADE_DATASET="$REPO/runs/saved/lemonade" LEMONADE_BASE_DATASET="$REPO/runs/saved/baseline"
fi
PLAIN=(--plain); [ $DSE -eq 1 ] && PLAIN=()
"$REPO/scripts/perf_flow.sh" --skip-synth "${PLAIN[@]}" "${CSIM_ARGS[@]}" --out "$REPO/runs/equiv" "${SEL[@]}"
