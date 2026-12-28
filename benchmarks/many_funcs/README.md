# Many Functions

One program with many similar functions. Shared module: the largest of them.

Kind: functional. Lemonade variants run on it: `lemonade`, `babble`, `no_pla_exhaustive`, `no_pla_constrained`, `area_cost`.

Reproduce:

    scripts/learn.py many_funcs            # learning, every variant above
    scripts/check_equivalence.sh many_funcs    # C simulation: original vs baseline vs Lemonade
    scripts/synthesize.sh functional usefulness    # Vitis HLS (all test cases of that step)

Stage folders: `1_input_c/`, `1_input_c_babble/`, `3_mlir/`, `3_mlir_babble/`, `4_learned/`, `4_learned_area_cost/`, `5_output_mlir/`, `6_final_cpp/`, `7_vitis_reports/` (described in the top-level README).
