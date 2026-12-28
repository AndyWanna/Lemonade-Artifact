# One Tile

Two GEMV-like kernels whose loops have only one tiling factor in common. Lemonade tiles one loop to expose a common body.

Kind: functional. Lemonade variants run on it: `lemonade`, `babble`, `no_pla_exhaustive`, `no_pla_constrained`.

Reproduce:

    scripts/learn.py one_tile            # learning, every variant above
    scripts/check_equivalence.sh one_tile    # C simulation: original vs baseline vs Lemonade
    scripts/synthesize.sh functional    # Vitis HLS (all test cases of that step)

Stage folders: `1_input_c/`, `1_input_c_babble/`, `3_mlir/`, `3_mlir_babble/`, `4_learned/`, `5_output_mlir/`, `6_final_cpp/`, `7_vitis_reports/` (described in the top-level README).
