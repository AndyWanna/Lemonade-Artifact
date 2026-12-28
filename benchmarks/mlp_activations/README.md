# MLP-Activations

Two MLP chains (linear, batch-norm, ReLU, hard sigmoid) in one program. Shared module: linear + batch-norm.

The functions listed in `2_learning_input/placeholders.json` are placeholders during learning; their bodies go back into the design afterwards (see the top-level README, "Placeholder flow").

Kind: functional and performance. Lemonade variants run on it: `lemonade`, `babble`.

Reproduce:

    scripts/learn.py mlp_activations            # learning, every variant above
    scripts/check_equivalence.sh mlp_activations    # C simulation: original vs baseline vs Lemonade
    scripts/synthesize.sh functional perf    # Vitis HLS (all test cases of that step)

Stage folders: `1_input_c/`, `2_learning_input/`, `3_mlir/`, `3_mlir_base/`, `4_learned/`, `5_output_mlir/`, `6_final_cpp/`, `7_vitis_reports/` (described in the top-level README).
