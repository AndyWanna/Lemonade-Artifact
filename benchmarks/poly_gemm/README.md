# poly-gemm

PolyBench 2mm, 3mm and gemm. Shared module: the GEMM kernel.

Kind: performance. Lemonade variants run on it: `lemonade`.

Reproduce:

    scripts/learn.py --big poly_gemm            # learning, every variant above
    scripts/check_equivalence.sh poly_gemm    # C simulation: original vs baseline vs Lemonade
    scripts/synthesize.sh perf    # Vitis HLS (all test cases of that step)

Stage folders: `1_input_c/`, `3_mlir/`, `4_learned/`, `5_output_mlir/`, `6_final_cpp/`, `7_vitis_reports/` (described in the top-level README).
