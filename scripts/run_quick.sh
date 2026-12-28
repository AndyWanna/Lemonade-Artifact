#!/usr/bin/env bash
# Kick-the-tires check (a few minutes, no Vitis):
#   1. Lemonade on five functional test cases; e-node counts compared with expected/;
#   2. Lemonade on flow_gnn_linear, then its design (Lemonade output -> HLS C++)
#      checked against the original program by C simulation (Vitis csim, or g++
#      without Vitis).
set -euo pipefail
REPO="$(cd "$(dirname "$0")/.." && pwd)"
OUT="$REPO/runs/quick"
NAMES=(one_tile gemm_dot gemv_dot many_funcs specialized_func)
echo "== 1. Lemonade on ${NAMES[*]}"
python3 "$REPO/scripts/run_lemonade.py" --out "$OUT/lemonade" -j 5 "${NAMES[@]}"
python3 - "$OUT/lemonade/metrics_hls_mlir.csv" "$REPO/expected/tables/learning_lemonade_vs_babble.csv" <<'PY'
import csv, sys
got = {r["name"]: r for r in csv.DictReader(open(sys.argv[1]))}
exp = {r["name"]: r for r in csv.DictReader(open(sys.argv[2]))}
bad = 0
for n, r in got.items():
    want = exp[n]["lmnd_enodes"]
    ok = r["status"] == "PASS" and r["enodes_before_au"] == want
    bad += not ok
    print(f"  {n:<18} e-nodes {r['enodes_before_au'] or '-':>5} (expected {want:>4})  {'OK' if ok else 'MISMATCH'}")
sys.exit(1 if bad else 0)
PY
echo "== 2. flow_gnn_linear: learn, then Lemonade's design vs the original, C simulation"
python3 "$REPO/scripts/run_lemonade.py" --out "$OUT/lemonade" flow_gnn_linear
LEMONADE_DATASET="$OUT/lemonade" LEMONADE_BASE_DATASET="$OUT/baseline" \
  "$REPO/scripts/perf_flow.sh" --skip-synth --plain --vectors 100 --out "$OUT/equiv" flow_gnn_linear | grep -E "MATCH|DIFFER"
echo "quick check passed"
