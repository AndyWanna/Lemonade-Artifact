# Results that differ from the submitted paper

The artifact's results are in `expected/` (see `expected/README.md` for which
file is which table or figure). This page lists every value that differs from
the submitted version of the paper. Memory and runtime are machine-dependent
and not listed.

## Table 4

| test case | Babble e-nodes (paper / artifact) | LMND e-nodes | % Reuse |
|---|---|---|---|
| One Tile | 90 / 90 | 114 / 114 | 70.71 / 64.44 |
| GEMM - Dot | 143 / 143 | 167 / 167 | 62.01 / 38.66 |
| GEMV - Dot | 101 / 101 | 125 / 125 | 67.21 / 55.04 |
| GEMM Square Tiling | 430 / 430 | 454 / 454 | 84.16 / 69.70 |
| GEMM Tiling | 1209 / 1209 | 1245 / 1245 | 58.27 / 56.55 |
| Arithmetic (new programs: `benchmarks/arith/1_input_c`) | 114 / 94 | 174 / 151 | 34.73 / 21.23 |
| MLP Activations | 138 / 185 | 256 / 185 | 26.80 / 81.18 |
| Many Functions | 340 / 339 | 340 / 339 | 39.07 / 46.05 |
| Specialized Functions | 176 / 178 | 176 / 178 | 26.17 / 20.97 |

## Table 5

| test case | cell | paper | artifact |
|---|---|---|---|
| GEMM - Dot | PLA: % exposed / e-nodes | 0.31 / 32 | 0.41 / 109 |
| GEMM - Dot | constrained: % exposed | 1.40 | 0.31 |
| GEMM Tiling | design space / constrained % exposed | 8,716 M / 0.001 | 8,716,379,112 / 0.00127 |
| Many Functions | design space | 1,000,000 | 1,048,576 |
| Many Functions | e-nodes: PLA / exhaustive / constrained | 326 / 392 / 337 | 325 / 391 / 336 |
| Specialized Functions | e-nodes: PLA / exhaustive / constrained | 170 / 174 / 174 | 172 / 176 / 176 |

## Table 6

| test case | u(x), Minimize Area (paper / artifact) | u(x), C_I (paper / artifact) |
|---|---|---|
| GEMM Tiling | 0.08 / 0.01 | 0.96 / 0.98 |
| Many Functions | 0.08 / 0.00 | 0.77 / 0.84 |
| Specialized Functions | 0.11 / 0.31 | 0.87 / 0.99 |

* Specialized Functions, C_I module: `Z[0] += t * X[t] * Y[t]` over the whole
  loop (`t` the loop index), instead of `Z[0] += k * X[t] * Y[t]` over a
  tiled loop.
* The C_I / Area ratio is about 98x, unbounded (u = 0) and 3.2x, instead of
  12x / 9.6x / 7.9x, so the 9.48x geomean has no counterpart.
* u(x) is measured with Vitis HLS 2024.1 over loop directives x clock target
  (2.5-20 ns) x goal (neutral / latency / allocation directives), the same
  design set for both modules.

## Table 7

| benchmark | Pareto size base / LMND (paper) | (artifact) | area @ iso-delay / delay @ iso-area (paper) | (artifact) |
|---|---|---|---|---|
| poly-gemm | 0.54 / 0.85 | 0.55 / 0.85 | 48.8% / 33.1% | 48.6% / 33.0% |
| poly-mtx-vec | 0.71 / 0.94 | 0.71 / 0.96 | 41.7% / 52.7% | 45.5% / 54.8% |
| poly-datamining | 0.70 / 1.11 | 0.70 / 0.78 | 77.3% / 12.8% | 11.5% / 4.1% |
| MLP-Activations | 0.21 / 0.30 | 0.21 / 0.88 | 8.5% / 84.4% | 64.7% / 96.8% |
| flow-gnn-linear | 0.22 / 0.22 | 0.26 / 0.77 | -- / -- | 83.4% / 54.3% |
| encoder | 0.37 / 0.89 | 0.24 / 0.53 | 67.2% / 77.4% | 24.1% / 60.6% |

Geomeans (abstract, Sec. 1, Sec. 5.5, conclusion): Pareto-size gain 1.5x ->
**2.01x** (up to 2.4x on encoder -> up to 4.3x on MLP-Activations);
**52.8%** lower area at iso-delay and **65.6%** fewer cycles at iso-area,
instead of 47.8% / 53.8% (geomean of the remaining fraction over all six
benchmarks, as in the paper). Sec. 5.5's poly-gemm example: 13.8% utilization
at 266K cycles, 48.6% / 33.0% (paper: 13.4%, 48.8% / 33.1%).

## Fig. 8

| benchmark | % Reuse (paper / artifact) | delay overhead before / after ScaleHLS (paper) | (artifact) |
|---|---|---|---|
| poly-gemm | 16.9 / 15.3 | +50 / -49 | +50 / -49 |
| poly-mtx-vec | 20.0 / 18.2 | +98 / -72 | +98 / -72 |
| poly-datamining | 22.3 / 43.9 | +15 / -15 | +30 / -21 |
| MLP-Activations | 26.8 / 81.2 | +0.1 / +0.1 | +0.0 / -98 |
| flow-gnn-linear | 38.1 / 35.1 | +1.0 / +0.6 | +5.5 / -56 |
| encoder | 34.5 / 8.7 | +19 / -83 | +3.2 / -86 |

Shared modules: flow-gnn-linear shares a dot product (GCN layers), not a
GEMM tile. Sec. 5.2.2's "% Reuse up to 38.1%" becomes 81.2%.

## Figs. 9 and 10

Regenerated from the artifact's results: `expected/figures/design_space/`
and `expected/figures/pareto/`.

## Text

* Sec. 5.3: loop rewriting and exploration are capped at 3 rewrite
  iterations, not 5.
* Evaluation set-up: all synthesis results are from Vitis HLS 2024.1
  (part xczu9eg-ffvb1156-2-e, 10 ns clock).
