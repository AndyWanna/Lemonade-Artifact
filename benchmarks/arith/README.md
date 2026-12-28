# Arithmetic

Three programs computing a quadratic polynomial in Horner, expanded and nested form. Lemonade finds the common arithmetic core through arithmetic rewrites.

Kind: functional. Lemonade variants run on it: `lemonade`, `babble`.

Reproduce:

    scripts/learn.py arith            # learning, every variant above
    scripts/check_equivalence.sh arith    # C simulation: original vs baseline vs Lemonade
    scripts/synthesize.sh functional    # Vitis HLS (all test cases of that step)

Stage folders: `1_input_c/`, `1_input_c_babble/`, `3_mlir/`, `3_mlir_babble/`, `4_learned/`, `5_output_mlir/`, `6_final_cpp/`, `7_vitis_reports/` (described in the top-level README).
