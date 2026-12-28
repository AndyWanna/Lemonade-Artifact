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
pub mod mlir_fixer;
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

    /// Run the native MLIR fixer on a group dir (with intermediate_lmd/ and
    /// pre_opt_mlir/) and exit. Writes to --fix-out, or stdout.
    #[clap(long, value_name = "GROUP_DIR")]
    fix_mlir: Option<PathBuf>,

    /// Output path for --fix-mlir (default: stdout).
    #[clap(long, value_name = "OUT")]
    fix_out: Option<PathBuf>,

    /// Verbose output for --fix-mlir (matching decisions, dead-lib handling).
    #[clap(long)]
    fix_verbose: bool,

    /// Group directory to run the testcase in (holds `cpp/` or, with
    /// --from-mlir, `pre_opt_mlir/`). Outputs are written under it.
    /// Defaults to the testcase's registered path.
    #[clap(long, value_name = "GROUP_DIR")]
    group: Option<PathBuf>,

    /// Start from the group's lowered `pre_opt_mlir/*.mlir` instead of C/C++,
    /// so neither Polygeist nor the ScaleHLS frontend is needed.
    #[clap(long)]
    from_mlir: bool,

    /// Do not emit HLS C++ at the end (no ScaleHLS needed).
    #[clap(long)]
    skip_cpp: bool,

    /// Library-selection cost: `lemonade` (default, loop-aware hardware
    /// cost) or `area` (plain area per node; the cost-function ablation).
    #[clap(long, default_value = "lemonade", value_parser = ["lemonade", "area"])]
    cost: String,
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

    if let Some(group) = cli.fix_mlir.as_deref() {
        match mlir_fixer::fix_group(group, cli.fix_verbose) {
            Ok(text) => {
                if let Some(out) = cli.fix_out.as_deref() {
                    if let Some(parent) = out.parent() {
                        let _ = fs::create_dir_all(parent);
                    }
                    fs::write(out, &text).expect("write --fix-out");
                    println!("wrote {}", out.display());
                } else {
                    print!("{text}");
                }
                return;
            }
            Err(e) => {
                eprintln!("fixer failed: {e}");
                std::process::exit(1);
            }
        }
    }

    let Some(name) = cli.testcase.as_deref() else {
        eprintln!(
            "error: missing --testcase; pass --list-testcases to see names, or --testcase NAME"
        );
        std::process::exit(2);
    };

    if cli.cost == "area" {
        hls_beam::AREA_ONLY_COST.store(true, std::sync::atomic::Ordering::Relaxed);
        println!("cost: area");
    }

    let overrides = RunOverrides {
        group: cli.group.clone(),
        from_mlir: cli.from_mlir,
        skip_cpp: cli.skip_cpp,
    };
    let Some(result) = run_named_testcase_with(name, &overrides) else {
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
