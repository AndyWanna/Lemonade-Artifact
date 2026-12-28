# Lemonade: artifact

Artifact for the ASPLOS'27 paper *Lemonade* (submission #2519): automated
discovery of shared hardware modules across HLS programs, by e-graph library
learning with polyhedral loop analysis.

Lemonade is built on [Babble](https://github.com/dcao/babble) (library learning
by anti-unification of e-graphs) and a modified [egg](https://github.com/egraphs-good/egg).
It reads programs lowered to MLIR by Polygeist/ScaleHLS, learns shared modules,
and writes the modularised design back as MLIR and HLS C++.

## Contents

| path | what |
|---|---|
| `src/babble/` | Lemonade (Rust). Binaries: `hls_mlir` (Lemonade; `--cost area` selects the plain-area cost function), `hls_babble` (Babble baseline), `hls_no_pla_1` / `hls_no_pla_2` (no-PLA ablations: exhaustive / manually constrained tiling) |
| `src/egg/`, `src/isl/` | modified egg; isl bindings |
| `patches/scalehls/` | two patches to ScaleHLS, applied by the Dockerfile (see its README) |
| `benchmarks/<name>/` | every test case, one folder per pipeline stage (below), with a README |
| `benchmarks/testcases.csv` | test case name, Lemonade test case id, kind (functional / performance), the Lemonade variants run on it, memory needed |
| `benchmarks/csim.csv` | per-test input ranges and vector counts of the functional check, where not the defaults |
| `scripts/` | experiment drivers (below) |
| `expected/` | the results this artifact produces, for comparison (`expected/README.md` maps them to the paper) |
| `STATUS.md` | the values that differ from the submitted paper |
| `Dockerfile` | the complete toolchain except Vitis HLS |

Stage folders in `benchmarks/<name>/`:

| folder | contents |
|---|---|
| `1_input_c/` | the original C/C++ program(s) |
| `2_learning_input/` | placeholder test cases only: the same C with the functions listed in `placeholders.json` replaced by placeholders (see "Placeholder flow") |
| `3_mlir/` | frontend output Lemonade learns from (`3_mlir_base/`: frontend output of `1_input_c` for placeholder test cases; `3_mlir_babble/`: Babble's inputs, without the `top` wrapper) |
| `4_learned/` | learned output: learned program (`*_arch.lmd`), input program (`*_pre_opt.lmd`), recorded function mapping. The reference for fresh runs, and the input of `--from-saved` |
| `4_learned_area_cost/` | the same for the `area_cost` variant (usefulness test cases) |
| `5_output_mlir/` | `base.mlir` (all inputs under one `top`) and `arch.mlir` (Lemonade's design, placeholders filled back in), as synthesised; `inputs/k*.mlir` each input alone; `lemonade_emitted/` Lemonade's raw output |
| `6_final_cpp/` | the HLS C++ of every synthesised design point (`base`, `arch`, `*_scale_dse`, `arch_dse_shared`, `input_k*`) |
| `7_vitis_reports/` | Vitis HLS `csynth.rpt` / `csynth.xml` for each of them |

## Requirements

* x86-64 Linux, Docker. 16 cores and 64 GB RAM cover everything except
  learning poly-gemm (about 120 GB, `--big`) and the exhaustive no-PLA runs,
  which are capped at 200 GB as in the paper (`--exhaustive-cap-gb`; with a
  lower cap GEMM - Dot stops early, at the same e-node count).
* **Vitis HLS 2024.1** (proprietary, not included) for synthesis and for C
  simulation. Part `xczu9eg-ffvb1156-2-e`, 10 ns clock. Learning needs no
  Vitis; without Vitis the functional check runs the same harness with g++.

| run | peak memory | time (16 cores) |
|---|---|---|
| `run_quick.sh` | < 4 GB | a few minutes |
| `learn.py`, any functional test case | < 4.3 GB | < 1 min each |
| `learn.py`, poly-datamining / encoder | 18 GB / 27 GB | 1.5 min / 6 min |
| `learn.py`, poly-gemm (`--big`) | about 116 GB | 7 min |
| `learn.py`, no_pla_exhaustive on GEMM - Dot | about 125 GB | 42 min |
| `learn.py`, no_pla_exhaustive on GEMM Tiling | stops at the 200 GB cap, as intended | 4 min |
| `learn.py`, all other no-PLA runs | < 4 GB | a few minutes in total |
| `check_equivalence.sh` | < 10 GB | about 70 min (the two largest designs take most of it) |
| `synthesize.sh perf` | < 20 GB at 16 parallel jobs | about 3.5 h with `-j 16` (measured in Docker: 3 h 23 min), including the functional check of every design point, most of it MLP-Activations (`--vectors N` shortens it) |
| `synthesize.sh functional` / `usefulness` / `design_points` | < 10 GB | about 70 min (mostly the functional check) / 10 min / about 1.5 h (mostly the functional check) |

## Getting started (about 1-2 h, mostly building LLVM)

    docker build -t lemonade-ae .
    docker run --rm -it -v $PWD/runs:/artifact/runs \
        -v /opt/Xilinx:/opt/Xilinx:ro -e XILINX_VITIS_HLS=/opt/Xilinx/Vitis_HLS/2024.1 lemonade-ae
    scripts/run_quick.sh

Adjust `/opt/Xilinx` to your Vitis install; the image puts
`$XILINX_VITIS_HLS/bin` on `PATH`. Without Vitis, leave out the two Vitis
options: learning and the g++ form of the functional check still run.

`run_quick.sh` runs Lemonade on five functional test cases and compares the
e-node counts with `expected/`, then learns flow-gnn-linear, takes it through
the backend (Lemonade's output to HLS C++) and checks it against the original
program by C simulation. It ends with `quick check passed`.

The container runs as root (Lemonade writes a debug file under its working
directory); files it creates in the mounted `runs/` are root-owned, so
`chown -R $(id -u):$(id -g) runs` afterwards if needed.

## Reproducing the results

Three steps. No script is named after a table or figure; `expected/README.md`
maps outputs to the paper.

**1. Learning (no Vitis):** `scripts/learn.py [-j 4] [--big] [TEST ...]`

Runs every Lemonade variant on every test case that lists it in
`benchmarks/testcases.csv` and writes `runs/learned/<variant>/<test>/`
(learned program, emitted MLIR, HLS C++) plus a metrics CSV per variant.

| variant | binary | test cases |
|---|---|---|
| `lemonade` | `hls_mlir` | all 14 |
| `babble` | `hls_babble` | the 9 functional test cases |
| `no_pla_exhaustive`, `no_pla_constrained` | `hls_no_pla_1`, `hls_no_pla_2` | 6 functional test cases |
| `area_cost` | `hls_mlir --cost area` | GEMM Tiling, Many Functions, Specialized Functions |

It prints `runs/learned/babble_vs_lemonade.csv` and
`runs/learned/pla_ablation.csv` with every cell next to its expected value
(`measured / expected`), and checks that every learned program is the saved
one in `benchmarks/*/4_learned` (`same` per test case). poly-gemm needs
`--big` (about 120 GB); without it, step 3 can use its saved output
(`--fill-from-saved`).

**2. Functional check:** `scripts/check_equivalence.sh [--from-saved] [--with-dse] [TEST ...]`

For each test case, builds the HLS C++ of the baseline and of Lemonade's
design exactly as for synthesis and runs both, by C simulation, against the
original C program on random inputs (see "Functional check" below). Prints
one line per test case, `MATCH` or `DIFFER` with the first difference; full
results in `runs/equiv/csim_results.csv`. `--from-saved` uses the saved
learned outputs (no step 1 needed); without it, test cases not learned yet are
skipped and listed. `--with-dse` also builds and checks the design-space
exploration points (about 50 min more); step 3 always checks every design it
synthesises.

**3. Synthesis (Vitis):** `scripts/synthesize.sh [-j 16] [--from-saved | --fill-from-saved] [STEP ...]`

| step | what | output |
|---|---|---|
| `functional` | Vitis on each functional test case's Lemonade design: share of area in the shared module (% reuse) | `runs/synth/functional/area_breakdown.csv` |
| `perf` | the six performance test cases: inputs alone, baseline and Lemonade designs, ScaleHLS DSE of both | `runs/synth/perf/area_breakdown.csv`, `results.csv`, `pareto_summary.tex` |
| `usefulness` | design space of the `lemonade` and `area_cost` modules (loop directives x clock x goal) and u(x) | `runs/synth/usefulness/usefulness.csv`, `designs.csv` |
| `design_points` | whole GEMM Tiling designs: baseline, Lemonade's design with the `area_cost` module, with the `lemonade` module, and with that module's innermost loop unrolled x2 to x16 (arrays partitioned to match) | `runs/synth/design_points/gemm_tile.csv` |
| `figures` | plots | `runs/figures/` |

`functional`, `perf` and `design_points` build every design's HLS C++, check it against the
original program (as in step 2; results in `<output>/csim_results.csv`), and
then synthesise it. `--from-saved` runs them from the saved learned outputs;
`--fill-from-saved` uses those only where `runs/learned` has no output.

### Comparing with `expected/`

| expected | fresh run |
|---|---|
| `tables/learning_lemonade_vs_babble.csv` | `runs/learned/babble_vs_lemonade.csv` + `shared_pct` of `runs/synth/functional/area_breakdown.csv` |
| `tables/pla_ablation.csv` | `runs/learned/pla_ablation.csv` |
| `tables/module_usefulness.csv` | `runs/synth/usefulness/usefulness.csv` |
| `tables/pareto_summary.{csv,tex}` | `runs/synth/perf/pareto_summary.tex` |
| `figures/area_breakdown.*` | `runs/synth/perf/area_breakdown.csv`, `runs/figures/area_breakdown.*` |
| `figures/pareto/` | `runs/synth/perf/results.csv`, `runs/figures/pareto/` |
| `figures/design_space/` | `runs/synth/usefulness/designs.csv`, `runs/figures/design_space/` |
| `figures/design_points/` | `runs/synth/design_points/gemm_tile.csv`, `runs/figures/design_points/` |

What to expect: e-node counts, design-space sizes and learned programs match
exactly (learning is deterministic). Vitis results (area, latency, % reuse,
Pareto points, u(x)) match exactly with Vitis HLS 2024.1 and the same part,
since ScaleHLS's DSE is seeded. Memory and runtime depend on the machine.

## Functional check

`scripts/csim_check.py` puts three kinds of design in one C-simulation
harness per test case:

* the original program(s) in `1_input_c/`, unchanged (each file's entry
  function, as the frontend picks it, plus `extra_entries.json` if present);
* the baseline: the frontend's lowering of those programs;
* Lemonade's design, and in step 3 every DSE point of both.

Each design is the exact HLS C++ given to Vitis, in its own translation unit.
For every input vector the harness runs all of them on identical copies of
the inputs and compares every array argument afterwards: each design against
the original program, and the baseline against Lemonade's design. Where a
design's buffers are padded (a shared module widened to fit all callers) or it
has extra scratch ports, the extra space is filled with random values and not
compared, so a design that reads it shows up as a difference.

Inputs are drawn from three ranges: [2, 17], [-1024, 1024] and the whole
int32 range (with 1 draw in 16 from {0, 1, -1, INT_MIN, INT_MAX}), 1000
vectors each (fewer for the largest designs, as `benchmarks/csim.csv` lists;
`--vectors N` overrides). Everything is compiled with `-fwrapv`, so signed overflow wraps as
in the hardware and in `ap_int<32>`. `benchmarks/csim.csv` restricts the
ranges of test cases whose original program is undefined for some inputs (and
says why). The runner is Vitis `csim_design` (`--runner vitis`, the default
when `vitis_hls` is on `PATH`) or g++ with the open-source `ap_int` headers
(`--runner gxx`).

## Placeholder flow

In MLP-Activations, encoder and poly-datamining, some functions (batch-norm,
ReLU, sigmoid, softmax, integer square root) are not what Lemonade is asked to
share, and their arithmetic inflates learning for no benefit. The learning
input (`2_learning_input/`) replaces each with a placeholder that keeps its
reads and writes. After learning, the backend
(`scripts/scalehls_flow/gt/fill_placeholders.py`) puts the original function
bodies back. The functional check runs at both levels: the original program
against the filled-in designs, and the learning input against the placeholder
designs (`<test>@placeholder`).

## Determinism

Learning is deterministic (hash maps use a fixed hasher), so e-node counts
and learned modules repeat exactly. ScaleHLS DSE is seeded
(`SCALEHLS_DSE_SEED`, default 0).

## Lower-level drivers

`scripts/run_lemonade.py NAME...` (one learning run per test case and binary,
with a memory cap), `scripts/perf_flow.sh` (seed, build, check and synthesise
a set of test cases), `scripts/csim_check.py` (the functional check),
`scripts/area_breakdown.py`, `scripts/module_usefulness.py`,
`scripts/make_figures.sh`, `scripts/stage_saved.sh`,
`scripts/collect_stages.py` (refreshes the `benchmarks/*/` stage folders from
`runs/`) and `scripts/collect_expected.py` (refreshes `expected/` from
`runs/`).
