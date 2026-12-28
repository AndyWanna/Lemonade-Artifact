use std::hash::Hash;

use super::{PathBuf, fs};
use crate::lemonade_expriments::{LemonadeFlowTestResult, Opts, format_summary, run_single_lemonade_test};
use itertools::Itertools;
use rayon::prelude::*;
use std::time::Instant;

#[derive(Default, Debug)]
pub struct LemonadeTest {
    with_arith: bool,
    with_memory: bool,
    with_unroll: bool,
    with_expand: bool,
    with_split: bool,
    test_name: String,
    cpp_path: PathBuf, // with_predication : bool,
                       // with_yielding  : bool,
}

impl LemonadeTest {
    fn new(
        with_arith: bool,
        with_memory: bool,
        with_expand: bool,
        with_split: bool,
        with_unroll: bool,
        cpp_path: &str,
        test_name: &str,
    ) -> Self {
        Self {
            with_arith,
            with_memory,
            with_unroll,
            with_expand,
            with_split,
            cpp_path: cpp_path.into(),
            test_name: test_name.to_string(),
        }
    }

    fn to_full_opt(&self) -> Opts {
        Opts {
            dsr: None,
            beam: 1000,
            lp: 1,
            rounds: 1,
            // Exploration (DSR) iteration cap; `LEMONADE_EXPLORE` overrides the default of 3.
            explore: std::env::var("LEMONADE_EXPLORE")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(3),
            arith: self.with_arith,
            array: self.with_memory,
            expand: self.with_expand,
            split: self.with_split,
            unroll: self.with_unroll,
            ae: true,
            de: false,
            cpp_in: self.cpp_path.clone(),
            test_c2c: false,
            from_mlir: false,
            skip_cpp: false,
        }
    }
}

// GEMM TEST CONFIG
// `(group path, display name, with_arith, with_memory, with_unroll)`

const GEMM_TESTS: &[(&str, &str, bool, bool, bool)] = &[
    ("lemonade_micro_tests/GEMM/GEMM_Tile", "GEMM_Tile", false, false, false),
    ("lemonade_micro_tests/GEMM/GEMM_Square_Tile", "GEMM_Square_Tile", false, false, false),
    ("lemonade_micro_tests/GEMM/One_Tile", "One_Tile", false, false, false),
    ("lemonade_micro_tests/GEMM/GEMM_Dot", "GEMM_Dot", false, true, false),
    ("lemonade_micro_tests/GEMM/GEMV_Dot", "GEMV_dot", false, true, false),
    ("lemonade_micro_tests/GEMM/GEMV_Transpose", "GEMV_Transpose", false, true, false),
];

const MISC_TESTS: &[(&str, &str, bool, bool, bool, bool)] = &[
    ("lemonade_micro_tests/MISC/Arith", "Arith", true, false, false, false),
    ("lemonade_micro_tests/MISC/Loop_Unroll", "Loop_Unroll", false, false, true, false),
    ("lemonade_micro_tests/MISC/Many_Funcs", "Many_Funcs", false, false, false, false),
    ("lemonade_micro_tests/MISC/DNN_Blocks", "DNN_Split", false, false, false, true),
    // ("lemonade_tests_old/MISC/Single_Head_Attn", "Single_Head_Attn", false, false, false),
    // ("lemonade_tests_old/MISC/DNN_Blocks", "DNN_Blocks", false, false, false),
    ("lemonade_micro_tests/MISC/Specialized_Func", "Specialized_Func", false, false, false, false),
];

const POLYBENCH_CATEGORIES: &[(&str, &str, bool, bool, bool)] = &[
    ("medley", "Polybench_medley", false, false, false),
    ("stencils", "Polybench_stencils", false, false, false),
    ("linear-algebra-solvers", "Polybench_linear_algebra_solvers", false, false, false),
    ("datamining", "Polybench_datamining", false, false, false),
    ("gemm", "Polybench_gemm", false, true, false),
    ("symmetric", "Polybench_symmetric", true, true, false),
    ("matrix_vector", "Polybench_matrix_vector", true, true, false),
    ("decomposition", "Polybench_decomposition", true, true, false),
    ("grid_stencils", "Polybench_grid_stencils", false, false, false),
    ("finite_difference", "Polybench_finite_difference", false, false, false),
];

const FLOW_GNN_CATEGORIES: &[(&str, &str)] = &[
    ("linear_DGN", "FlowGNN_linear_DGN"),
    ("linear_GCN_GAT", "FlowGNN_linear_GCN_GAT"),
    ("linear_GIN_GINVN", "FlowGNN_linear_GIN_GCN"),
    ("node_embedding", "FlowGNN_node_embedding"),
    ("message_passing", "FlowGNN_message_passing"),
];

const ML_CATEGORIES: &[(&str, &str, bool)] = &[
    ("dnn_blocks", "ML_dnn_blocks", false),
    ("llama_gpt2", "ML_llama_gpt2", true),
    ("encoder", "ML_encoder", false),
];


fn gemm_testcase(display_name: &str) -> LemonadeTest {
    GEMM_TESTS
        .iter()
        .find(|(_, d, _, _, _)| *d == display_name)
        .map(|(p, d, a, m, u)| LemonadeTest::new(*a, *m, true, false, *u, p, d))
        .unwrap_or_else(|| panic!("unknown GEMM test display name: {}", display_name))
}

pub fn all_gemm_testcases() -> Vec<LemonadeTest> {
    GEMM_TESTS
        .iter()
        .map(|(p, d, a, m, u)| LemonadeTest::new(*a, *m, true, false, *u, p, d))
        .collect()
}

// MISC TEST CONFIG

fn misc_testcase(display_name: &str) -> LemonadeTest {
    MISC_TESTS
        .iter()
        .find(|(_, d, _, _, _, _)| *d == display_name)
        .map(|(p, d, a, m, u, s)| LemonadeTest::new(*a, *m, true, *s, *u, p, d))
        .unwrap_or_else(|| panic!("unknown MISC test display name: {}", display_name))
}

pub fn all_misc_testcases() -> Vec<LemonadeTest> {
    MISC_TESTS
        .iter()
        .map(|(p, d, a, m, u, s)| LemonadeTest::new(*a, *m, true, *s, *u, p, d))
        .collect()
}

// POLYBENCH TEST CONFIG (with_arith + with_memory)
// One test per top-level category under `lemonade_micro_tests/POLYBENCH/` (group dir with `cpp/`).

/// `(subdir under POLYBENCH, display name for reports)`


fn polybench_category(subdir: &str, display: &str, with_memory: bool, with_expand: bool, with_split: bool) -> LemonadeTest {
    let path = format!("lemonade_micro_tests/POLYBENCH/{subdir}");
    LemonadeTest::new(false, with_memory, with_expand, with_split, false, &path, display)
}

fn polybench_testcase(display_name: &str) -> LemonadeTest {
    POLYBENCH_CATEGORIES
        .iter()
        .find(|(_, d, _, _, _)| *d == display_name)
        .map(|(s, d, m, e, sp)| polybench_category(s, d, *m, *e, *sp))
        .unwrap_or_else(|| {
            panic!("unknown Polybench test display name: {}", display_name)
        })
}

pub fn all_polybench_testcases() -> Vec<LemonadeTest> {
    POLYBENCH_CATEGORIES
        .iter()
        .map(|(s, d, m, e, sp)| polybench_category(s, d, *m, *e, *sp))
        .collect()
}

fn flow_gnn_category(subdir: &str, display: &str) -> LemonadeTest {
    let path = format!("lemonade_micro_tests/FLOWGNN/{subdir}");
    LemonadeTest::new(false, false, true, false, false, &path, display)
}

fn flow_gnn_testcase(display_name: &str) -> LemonadeTest {
    FLOW_GNN_CATEGORIES
        .iter()
        .find(|(_, d)| *d == display_name)
        .map(|(s, d)| flow_gnn_category(format!("flow_gnn_{s}").as_str(), d))
        .unwrap_or_else(|| {
            panic!("unknown FlowGNN test display name: {}", display_name)
        })
}

pub fn all_flow_gnn_testcases() -> Vec<LemonadeTest> {
    FLOW_GNN_CATEGORIES
        .iter()
        .map(|(s, d)| flow_gnn_category(format!("flow_gnn_{s}").as_str(), d))
        .collect()
}

fn ml_category(subdir: &str, display: &str, split: bool) -> LemonadeTest {
    let path = format!("lemonade_micro_tests/ML/{subdir}");
    LemonadeTest::new(false, false, true, split, false, &path, display)
}

fn ml_testcase(display_name: &str) -> LemonadeTest {
    ML_CATEGORIES
        .iter()
        .find(|(_, d, _)| *d == display_name)
        .map(|(s, d, split)| ml_category(s, d, *split))
        .unwrap_or_else(|| {
            panic!("unknown ML test display name: {}", display_name)
        })
}

pub fn all_ml_testcases() -> Vec<LemonadeTest> {
    ML_CATEGORIES
        .iter()
        .map(|(s, d, split)| ml_category(s, d, *split))
        .collect()
}

/// Resolve a display name to a testcase, or `None` if unknown.
pub fn resolve_testcase(name: &str) -> Option<LemonadeTest> {
    if GEMM_TESTS.iter().any(|(_, d, _, _, _)| *d == name) {
        Some(gemm_testcase(name))
    } else if MISC_TESTS.iter().any(|(_, d, _, _, _, _)| *d == name) {
        Some(misc_testcase(name))
    } else if POLYBENCH_CATEGORIES.iter().any(|(_, d, _, _, _)| *d == name) {
        Some(polybench_testcase(name))
    } else if FLOW_GNN_CATEGORIES.iter().any(|(_, d)| *d == name) {
        Some(flow_gnn_testcase(name))
    } else if ML_CATEGORIES.iter().any(|(_, d, _)| *d == name) {
        Some(ml_testcase(name))
    } else {
        None
    }
}

/// All known testcase display names (GEMM, then MISC, then Polybench).
pub fn all_testcase_display_names() -> Vec<String> {
    let mut v: Vec<String> = GEMM_TESTS.iter().map(|(_, d, _, _, _)| (*d).to_string()).collect();
    v.extend(MISC_TESTS.iter().map(|(_, d, _, _, _, _)| (*d).to_string()));
    v.extend(POLYBENCH_CATEGORIES.iter().map(|(_, d, _, _, _)| (*d).to_string()));
    v.extend(FLOW_GNN_CATEGORIES.iter().map(|(_, d)| (*d).to_string()));
    v.extend(ML_CATEGORIES.iter().map(|(_, d, _)| (*d).to_string()));
    v
}

fn run_testcase(testcase: LemonadeTest) -> LemonadeFlowTestResult {
    let testname = testcase.test_name.clone();
    let opt = testcase.to_full_opt();
    run_single_lemonade_test(&testname, &opt)
}

/// Run a single testcase by display name (for CLI / external harness).
pub fn run_named_testcase(name: &str) -> Option<LemonadeFlowTestResult> {
    resolve_testcase(name).map(run_testcase)
}

/// Command-line overrides applied on top of a registered testcase.
#[derive(Debug, Default, Clone)]
pub struct RunOverrides {
    /// Group directory to run in, instead of the registry's default path.
    pub group: Option<PathBuf>,
    /// Read `pre_opt_mlir/*.mlir` instead of running the C/C++ frontend.
    pub from_mlir: bool,
    /// Skip the final MLIR -> C++ step.
    pub skip_cpp: bool,
}

/// Run a registered testcase (its rewrite-set flags) with overrides.
pub fn run_named_testcase_with(name: &str, ov: &RunOverrides) -> Option<LemonadeFlowTestResult> {
    resolve_testcase(name).map(|t| {
        let testname = t.test_name.clone();
        let mut opt = t.to_full_opt();
        if let Some(g) = &ov.group {
            opt.cpp_in = g.clone();
        }
        opt.from_mlir = ov.from_mlir;
        opt.skip_cpp = ov.skip_cpp;
        run_single_lemonade_test(&testname, &opt)
    })
}

// RUN GEMM TESTS

pub fn test_gemm_dot() {
    let result = run_testcase(gemm_testcase("GEMM_Dot"));
    println!("{result}");
    assert!(result.passed);
}

pub fn test_gemv_dot() {
    let result = run_testcase(gemm_testcase("GEMV_dot"));
    println!("{result}");
    assert!(result.passed);
}

pub fn test_gemv_transpose() {
    let result = run_testcase(gemm_testcase("GEMV_Transpose"));
    println!("{result}");
    assert!(result.passed);
}

pub fn test_one_tile() {
    let result = run_testcase(gemm_testcase("One_Tile"));
    println!("{result}");
    assert!(result.passed);
}

pub fn test_square_tile() {
    let result = run_testcase(gemm_testcase("GEMM_Square_Tile"));
    println!("{result}");
    assert!(result.passed);
}

pub fn test_gemm_tile() {
    let result = run_testcase(gemm_testcase("GEMM_Tile"));
    println!("{result}");
    assert!(result.passed);
}

// RUN MISC TESTS

pub fn test_arith() {
    let result = run_testcase(misc_testcase("Arith"));
    println!("{result}");
    assert!(result.passed);
}

pub fn test_loop_unroll() {
    let result = run_testcase(misc_testcase("Loop_Unroll"));
    println!("{result}");
    assert!(result.passed);
}

pub fn test_many_funcs() {
    let result = run_testcase(misc_testcase("Many_Funcs"));
    println!("{result}");
    assert!(result.passed);
}

pub fn test_single_head_attn() {
    let result = run_testcase(misc_testcase("Single_Head_Attn"));
    println!("{result}");
    assert!(result.passed);
}

pub fn test_dnn_blocks() {
    let result = run_testcase(misc_testcase("DNN_Blocks"));
    println!("{result}");
    assert!(result.passed);
}

pub fn test_specialized_func() {
    let result = run_testcase(misc_testcase("Specialized_Func"));
    println!("{result}");
    assert!(result.passed);
}

// RUN POLYBENCH TESTS

pub fn test_polybench_medley() {
    let result = run_testcase(polybench_testcase("Polybench_medley"));
    println!("{result}");
    assert!(result.passed);
}

pub fn test_polybench_stencils() {
    let result = run_testcase(polybench_testcase("Polybench_stencils"));
    println!("{result}");
    assert!(result.passed);
}

pub fn test_polybench_linear_algebra_solvers() {
    let result = run_testcase(polybench_testcase("Polybench_linear_algebra_solvers"));
    println!("{result}");
    assert!(result.passed);
}

pub fn test_polybench_linear_algebra_kernels() {
    let result = run_testcase(polybench_testcase("Polybench_linear_algebra_kernels"));
    println!("{result}");
    assert!(result.passed);
}

pub fn test_polybench_scale_sub() {
    let result = run_testcase(polybench_testcase("Polybench_scalesub"));
    println!("{result}");
    assert!(result.passed);
}

pub fn test_polybench_datamining() {
    let result = run_testcase(polybench_testcase("Polybench_datamining"));
    println!("{result}");
    assert!(result.passed);
}

pub fn test_polybench_gemm() {
    let result = run_testcase(polybench_testcase("Polybench_gemm"));
    println!("{result}");
    assert!(result.passed);
}

pub fn test_polybench_symmetric() {
    let result = run_testcase(polybench_testcase("Polybench_symmetric"));
    println!("{result}");
    assert!(result.passed);
}

pub fn test_polybench_matrix_vector() {
    let result = run_testcase(polybench_testcase("Polybench_matrix_vector"));
    println!("{result}");
    assert!(result.passed);
}

pub fn test_polybench_decomposition() {
    let result = run_testcase(polybench_testcase("Polybench_decomposition"));
    println!("{result}");
    assert!(result.passed);
}

pub fn test_polybench_grid_stencils() {
    let result = run_testcase(polybench_testcase("Polybench_grid_stencils"));
    println!("{result}");
    assert!(result.passed);
}

pub fn test_polybench_finite_difference() {
    let result = run_testcase(polybench_testcase("Polybench_finite_difference"));
    println!("{result}");
    assert!(result.passed);
}

// RUN FLOW GNN TESTS

pub fn test_flow_gnn_linear_dag_gat() {
    let result = run_testcase(flow_gnn_testcase("FlowGNN_linear_DAG_GAT"));
    println!("{result}");
    assert!(result.passed);
}

pub fn test_flow_gnn_linear_gin_gcn_ginvn() {
    let result = run_testcase(flow_gnn_testcase("FlowGNN_linear_GIN_GCN_GINVN"));
    println!("{result}");
    assert!(result.passed);
}

pub fn test_flow_gnn_node_embedding() {
    let result = run_testcase(flow_gnn_testcase("FlowGNN_node_embedding"));
    println!("{result}");
    assert!(result.passed);
}

pub fn test_flow_gnn_message_passing() {
    let result = run_testcase(flow_gnn_testcase("FlowGNN_message_passing"));
    println!("{result}");
    assert!(result.passed);
}

// RUN ML TESTS

pub fn test_ml_dnn_blocks() {
    let result = run_testcase(ml_testcase("ML_dnn_blocks"));
    println!("{result}");
    assert!(result.passed);
}

pub fn test_ml_llama_gpt2() {
    let result = run_testcase(ml_testcase("ML_llama_gpt2"));
    println!("{result}");
    assert!(result.passed);
}

// TEST GROUPS

pub fn test_all_polybench() {
    let poly_start = Instant::now();

    let testcases = all_polybench_testcases();

    let all_results = testcases
        .into_par_iter()
        .map(run_testcase)
        .collect::<Vec<_>>();

    let summary_path = PathBuf::from("polybench_summary.md");
    let summary = format_summary(&all_results, poly_start.elapsed().as_secs_f64());
    fs::write(summary_path.clone(), &summary)
        .unwrap_or_else(|e| eprintln!("Failed to write summary: {e}"));

    let all_passed = all_results.iter().all(|result| result.passed);
    println!("Summary written to {}", summary_path.display());

    assert!(all_passed);
}

pub fn test_all_misc() {
    let misc_start = Instant::now();

    let testcases = all_misc_testcases();

    let all_results = testcases
        .into_par_iter()
        .map(run_testcase)
        .collect::<Vec<_>>();

    let summary_path = PathBuf::from("misc_summary.md");
    let summary = format_summary(&all_results, misc_start.elapsed().as_secs_f64());
    fs::write(summary_path.clone(), &summary).unwrap_or_else(|e| eprintln!("Failed to write summary: {e}"));
    
    let all_passed = all_results.iter().all(|result| result.passed);
    println!("Summary written to {}", summary_path.display());
    
    assert!(all_passed);
}

pub fn test_all_gemm() {
    let gemm_start = Instant::now();

    let testcases = all_gemm_testcases();

    let all_results = testcases
        .into_par_iter()
        .map(run_testcase)
        .collect::<Vec<_>>();

    let summary_path = PathBuf::from("gemm_summary.md");
    let summary = format_summary(&all_results, gemm_start.elapsed().as_secs_f64());
    fs::write(summary_path.clone(), &summary).unwrap_or_else(|e| eprintln!("Failed to write summary: {e}"));

    let all_passed = all_results.iter().all(|result| result.passed);
    println!("Summary written to {}", &summary_path.display());

    assert!(all_passed);
}

pub fn test_all_flow_gnn() {
    let flow_gnn_start = Instant::now();
    let testcases = all_flow_gnn_testcases();
    let all_results = testcases
        .into_par_iter()
        .map(run_testcase)
        .collect::<Vec<_>>();

    let summary_path = PathBuf::from("flow_gnn_summary.md");
    let summary = format_summary(&all_results, flow_gnn_start.elapsed().as_secs_f64());
    fs::write(summary_path.clone(), &summary).unwrap_or_else(|e| eprintln!("Failed to write summary: {e}"));

    let all_passed = all_results.iter().all(|result| result.passed);
    println!("Summary written to {}", summary_path.display());
    assert!(all_passed);
}

pub fn test_all_ml() {
    let ml_start = Instant::now();
    let testcases = all_ml_testcases();
    let all_results = testcases
        .into_par_iter()
        .map(run_testcase)
        .collect::<Vec<_>>();

    let summary_path = PathBuf::from("ml_summary.md");
    let summary = format_summary(&all_results, ml_start.elapsed().as_secs_f64());
    fs::write(summary_path.clone(), &summary).unwrap_or_else(|e| eprintln!("Failed to write summary: {e}"));

    let all_passed = all_results.iter().all(|result| result.passed);
    println!("Summary written to {}", summary_path.display());
    assert!(all_passed);
}

pub fn test_all() {
    let all_start = Instant::now();

    let testcases = all_gemm_testcases()
        .into_iter()
        .chain(all_misc_testcases())
        .chain(all_flow_gnn_testcases())
        .chain(all_ml_testcases())
        .chain(all_polybench_testcases())
        .collect::<Vec<_>>();

    let all_results = testcases
        .into_par_iter()
        .map(run_testcase)
        .collect::<Vec<_>>();

    let summary_path = PathBuf::from("all_summary.md");
    let summary = format_summary(&all_results, all_start.elapsed().as_secs_f64());
    fs::write(summary_path.clone(), &summary).unwrap_or_else(|e| eprintln!("Failed to write summary: {e}"));

    let all_passed = all_results.iter().all(|result| result.passed);
    println!("Summary written to {}", summary_path.display());
   
    assert!(all_passed);
}