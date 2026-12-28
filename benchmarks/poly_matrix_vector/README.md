# poly-mtx-vec

PolyBench atax, bicg, gesummv and mvt. Shared module: GEMV. Transposed uses go through a copy helper, so every call shares one module.

Kind: performance. Lemonade variants run on it: `lemonade`.

Reproduce:

    scripts/learn.py poly_matrix_vector            # learning, every variant above
    scripts/check_equivalence.sh poly_matrix_vector    # C simulation: original vs baseline vs Lemonade
    scripts/synthesize.sh perf    # Vitis HLS (all test cases of that step)

Stage folders: `1_input_c/`, `3_mlir/`, `4_learned/`, `5_output_mlir/`, `6_final_cpp/`, `7_vitis_reports/` (described in the top-level README).
