#![warn(
    clippy::all,
    clippy::pedantic,
    anonymous_parameters,
    elided_lifetimes_in_paths,
    missing_copy_implementations,
    missing_debug_implementations,
    single_use_lifetimes,
    trivial_casts,
    unreachable_pub,
    unused_lifetimes
)]
#![allow(clippy::non_ascii_literal)]

use crate::lang::MLIRLang;
use crate::mlir_lang::{MLIRRecExprParser, RecExprToMLIR};
use crate::specrewrites::get_rewrites;
use crate::hls_beam::{GroupedAnalysis, LibExtractorWithManyCF};
use crate::lemonade_expriments::{LemonadeFlowTestResult, Opts, run_single_lemonade_test};
use crate::tests::*;

use std::{
    env, fs,
    path::PathBuf,
};
use clap::{Parser, ArgAction};



pub mod lang;
pub mod specrewrites;
pub mod hls_beam;
pub mod hls_beam_experiment;
pub mod hw_costs;
pub mod polyhedral;
pub mod mlir_ast;
pub mod mlir_lang;
pub mod cpp_array_sizes;
pub mod lemonade_expriments;
pub mod tests;


#[derive(Parser, Debug)]
#[clap(version, author, about = "hls_mlir: run a single Lemonade testcase by name")]
struct HlsMlirCli {
    /// Which testcase to run (see `--list-testcases`).
    #[clap(long)]
    testcase: Option<String>,

    /// Print all known testcase names and exit.
    #[clap(long)]
    list_testcases: bool,

    /// Group directory to run in (holds `cpp/` or, with --from-mlir, `pre_opt_mlir/`).
    #[clap(long, value_name = "GROUP_DIR")]
    group: Option<PathBuf>,

    /// Start from the group's lowered `pre_opt_mlir/*.mlir` instead of C/C++.
    #[clap(long)]
    from_mlir: bool,

    /// Do not emit HLS C++ at the end.
    #[clap(long)]
    skip_cpp: bool,
}

fn main() {
    env::set_var("RUST_BACKTRACE", "1");
    // env::set_var("RUST_LOG", "info");
    env_logger::init();

    let cli = HlsMlirCli::parse();

    if cli.list_testcases {
        for name in all_testcase_display_names() {
            println!("{name}");
        }
        return;
    }

    let Some(name) = cli.testcase.as_deref() else {
        eprintln!(
            "error: missing --testcase; pass --list-testcases to see names, or --testcase NAME"
        );
        std::process::exit(2);
    };

    let Some(result) = run_named_testcase_with(name, cli.group.clone(), cli.from_mlir, cli.skip_cpp) else {
        eprintln!("error: unknown testcase {name:?}");
        eprintln!("valid names:");
        for n in all_testcase_display_names() {
            eprintln!("  {n}");
        }
        std::process::exit(2);
    };
    println!("{result}");
    if !result.passed {
        std::process::exit(1);
    }
}
