# flow-gnn-linear

The GCN and GAT linear layers from FlowGNN. Shared module: a GEMM tile. `extra_entries.json` makes `linear_GCN` a third entry point next to the two `top`s.

Kind: performance. Lemonade variants run on it: `lemonade`.

Reproduce:

    scripts/learn.py flow_gnn_linear            # learning, every variant above
    scripts/check_equivalence.sh flow_gnn_linear    # C simulation: original vs baseline vs Lemonade
    scripts/synthesize.sh perf    # Vitis HLS (all test cases of that step)

Stage folders: `1_input_c/`, `3_mlir/`, `4_learned/`, `5_output_mlir/`, `6_final_cpp/`, `7_vitis_reports/` (described in the top-level README).
