# Expected results

The results this artifact produces, for comparison with a fresh run. File
names describe the content; this page maps them to the paper.

| paper | file | produced by |
|---|---|---|
| Table 4 (functional test cases: e-nodes, memory, runtime, % reuse) | `tables/learning_lemonade_vs_babble.csv` | `learn.py` (e-nodes, MB, s); `synthesize.sh functional` (`lmnd_reuse_pct`) |
| Table 5 (PLA ablation) | `tables/pla_ablation.csv` | `learn.py` |
| Table 6 (shared modules under the two cost functions, u(x)) | `tables/module_usefulness.csv` | `learn.py` + `synthesize.sh usefulness` |
| Table 7 (Pareto expansion with ScaleHLS) | `tables/pareto_summary.csv`, `tables/pareto_summary.tex` | `synthesize.sh perf` |
| Fig. 8 (area breakdown, % reuse, delay) | `figures/area_breakdown.{pdf,png,csv}` | `synthesize.sh perf` + `figures` |
| Fig. 9 (GEMM Tiling designs under each cost function) | `figures/design_points/` (data: `gemm_tile.csv`) | `synthesize.sh design_points` + `figures` |
| (module design spaces behind Table 6) | `figures/design_space/` (data: `designs.csv`) | `synthesize.sh usefulness` + `figures` |
| Fig. 10 (Pareto fronts) | `figures/pareto/` (data: `pareto_points.csv`) | `synthesize.sh perf` + `figures` |

What to expect from a fresh run:

* **E-node counts, design-space sizes and learned programs** are deterministic:
  they match exactly. (`learn.py` checks the learned programs against
  `benchmarks/*/4_learned` and prints every count next to the expected one.)
* **Memory and runtime** depend on the machine.
* **Vitis results** (area, latency, % reuse, Pareto points, u(x)) match
  exactly with Vitis HLS 2024.1 and part `xczu9eg-ffvb1156-2-e`: ScaleHLS's
  design-space exploration is seeded, so it repeats.

`scripts/collect_expected.py` rewrites this folder from `runs/`.
