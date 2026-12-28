#!/usr/bin/env bash
# Lay out the saved learned outputs (benchmarks/<test>/4_learned) the way
# scripts/learn.py writes fresh ones, so the synthesis scripts can use them
# without running Lemonade:
#   DEST/lemonade/<test>/{intermediate_lmd,pre_opt_mlir}/   learned program + its input MLIR
#   DEST/lemonade/<test>/arch_opt_cpp/                      Lemonade's emitted C++
#   DEST/area_cost/<test>/{intermediate_lmd,pre_opt_mlir,arch_opt_cpp}/  area_cost variant, where saved
#   DEST/baseline/<test>/pre_opt_mlir/                      placeholder benchmarks' baseline
#
#   scripts/stage_saved.sh DEST [TEST ...]       (default: every test case)
set -euo pipefail
REPO="$(cd "$(dirname "$0")/.." && pwd)"
DEST="$1"; shift
SEL=("$@")
[ ${#SEL[@]} -eq 0 ] && mapfile -t SEL < <(tail -n +2 "$REPO/benchmarks/testcases.csv" | cut -d, -f1)
for g in "${SEL[@]}"; do
  b="$REPO/benchmarks/$g"; d="$DEST/lemonade/$g"
  rm -rf "$d"; mkdir -p "$d/intermediate_lmd" "$d/pre_opt_mlir"
  cp "$b/4_learned/"*.lmd "$d/intermediate_lmd/"; cp "$b/4_learned/"*.json "$d/intermediate_lmd/" 2>/dev/null || true
  cp "$b/3_mlir/"*.mlir "$d/pre_opt_mlir/"
  if [ -d "$b/6_final_cpp/lemonade_emitted" ]; then
    mkdir -p "$d/arch_opt_cpp"; cp "$b/6_final_cpp/lemonade_emitted/"*.cpp "$d/arch_opt_cpp/"
  fi
  rm -rf "$DEST/area_cost/$g"
  if [ -d "$b/4_learned_area_cost" ]; then
    a="$DEST/area_cost/$g"; mkdir -p "$a/intermediate_lmd" "$a/arch_opt_cpp" "$a/pre_opt_mlir"
    cp "$b/3_mlir/"*.mlir "$a/pre_opt_mlir/"
    cp "$b/4_learned_area_cost/"*.lmd "$b/4_learned_area_cost/"*.json "$a/intermediate_lmd/"
    cp "$b/4_learned_area_cost/"*.cpp "$a/arch_opt_cpp/"
  fi
  for f in placeholders.json extra_entries.json; do
    [ -f "$b/2_learning_input/$f" ] && cp "$b/2_learning_input/$f" "$d/"
    [ -f "$b/$f" ] && cp "$b/$f" "$d/"
  done
  rm -rf "$DEST/baseline/$g"
  if [ -d "$b/3_mlir_base" ]; then mkdir -p "$DEST/baseline/$g/pre_opt_mlir"; cp "$b/3_mlir_base/"*.mlir "$DEST/baseline/$g/pre_opt_mlir/"; fi
done
echo "staged ${#SEL[@]} saved learned output(s) under $DEST"
