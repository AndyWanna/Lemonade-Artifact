use super::{PathBuf, fs};
use crate::lemonade_expriments::{LemonadeFlowTestResult, Opts, format_summary, run_single_lemonade_test};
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
    cpp_path: PathBuf,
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

// PLA Ablation 1 test subset — only cases where loop tiling matters

const GEMM_TESTS: &[(&str, &str, bool, bool, bool)] = &[
    ("lemonade_micro_tests_no_pla_1/GEMM/GEMM_Tile", "GEMM_Tile", false, false, false),
    ("lemonade_micro_tests_no_pla_1/GEMM/GEMM_Square_Tile", "GEMM_Square_Tile", false, false, false),
    ("lemonade_micro_tests_no_pla_1/GEMM/One_Tile", "One_Tile", false, false, false),
    ("lemonade_micro_tests_no_pla_1/GEMM/GEMM_Dot", "GEMM_Dot", false, true, false),
];

const MISC_TESTS: &[(&str, &str, bool, bool, bool, bool)] = &[
    ("lemonade_micro_tests_no_pla_1/MISC/Many_Funcs", "Many_Funcs", false, false, false, false),
    ("lemonade_micro_tests_no_pla_1/MISC/Specialized_Func", "Specialized_Func", false, false, false, false),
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

/// Resolve a display name to a testcase, or `None` if unknown.
pub fn resolve_testcase(name: &str) -> Option<LemonadeTest> {
    if GEMM_TESTS.iter().any(|(_, d, _, _, _)| *d == name) {
        Some(gemm_testcase(name))
    } else if MISC_TESTS.iter().any(|(_, d, _, _, _, _)| *d == name) {
        Some(misc_testcase(name))
    } else {
        None
    }
}

pub fn all_testcase_display_names() -> Vec<String> {
    let mut v: Vec<String> = GEMM_TESTS.iter().map(|(_, d, _, _, _)| (*d).to_string()).collect();
    v.extend(MISC_TESTS.iter().map(|(_, d, _, _, _, _)| (*d).to_string()));
    v
}

fn run_testcase(testcase: LemonadeTest) -> LemonadeFlowTestResult {
    let testname = testcase.test_name.clone();
    let opt = testcase.to_full_opt();
    run_single_lemonade_test(&testname, &opt)
}

pub fn run_named_testcase(name: &str) -> Option<LemonadeFlowTestResult> {
    resolve_testcase(name).map(run_testcase)
}

/// Run a registered testcase with a group-dir override and frontend/backend switches.
pub fn run_named_testcase_with(
    name: &str,
    group: Option<PathBuf>,
    from_mlir: bool,
    skip_cpp: bool,
) -> Option<LemonadeFlowTestResult> {
    resolve_testcase(name).map(|t| {
        let testname = t.test_name.clone();
        let mut opt = t.to_full_opt();
        if let Some(g) = group {
            opt.cpp_in = g;
        }
        opt.from_mlir = from_mlir;
        opt.skip_cpp = skip_cpp;
        run_single_lemonade_test(&testname, &opt)
    })
}

// Individual tests

pub fn test_gemm_dot() {
    let result = run_testcase(gemm_testcase("GEMM_Dot"));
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

pub fn test_many_funcs() {
    let result = run_testcase(misc_testcase("Many_Funcs"));
    println!("{result}");
    assert!(result.passed);
}

pub fn test_specialized_func() {
    let result = run_testcase(misc_testcase("Specialized_Func"));
    println!("{result}");
    assert!(result.passed);
}

// Test groups

pub fn test_all_gemm() {
    let gemm_start = Instant::now();
    let testcases = all_gemm_testcases();
    let all_results = testcases
        .into_par_iter()
        .map(run_testcase)
        .collect::<Vec<_>>();

    let summary_path = PathBuf::from("no_pla_1_gemm_summary.md");
    let summary = format_summary(&all_results, gemm_start.elapsed().as_secs_f64());
    fs::write(summary_path.clone(), &summary).unwrap_or_else(|e| eprintln!("Failed to write summary: {e}"));

    let all_passed = all_results.iter().all(|result| result.passed);
    println!("Summary written to {}", &summary_path.display());
    assert!(all_passed);
}

pub fn test_all_misc() {
    let misc_start = Instant::now();
    let testcases = all_misc_testcases();
    let all_results = testcases
        .into_par_iter()
        .map(run_testcase)
        .collect::<Vec<_>>();

    let summary_path = PathBuf::from("no_pla_1_misc_summary.md");
    let summary = format_summary(&all_results, misc_start.elapsed().as_secs_f64());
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
        .collect::<Vec<_>>();

    let all_results = testcases
        .into_par_iter()
        .map(run_testcase)
        .collect::<Vec<_>>();

    let summary_path = PathBuf::from("no_pla_1_all_summary.md");
    let summary = format_summary(&all_results, all_start.elapsed().as_secs_f64());
    fs::write(summary_path.clone(), &summary).unwrap_or_else(|e| eprintln!("Failed to write summary: {e}"));

    let all_passed = all_results.iter().all(|result| result.passed);
    println!("Summary written to {}", summary_path.display());
    assert!(all_passed);
}
