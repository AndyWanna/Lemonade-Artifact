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

use crate::lang::SimpleIR;
use crate::specrewrites::{get_rewrites, get_loop_tile_rewrites};
use crate::hls_beam::*;
use crate::hls_beam_experiment::HLSExperiments;

use babble::{
    ast_node::{combine_exprs, Expr, Pretty},
    rewrites,
    sexp::Program,
};

use clap::{Parser, ArgAction};
use egg::{AstSize, CostFunction, RecExpr};
use polyhedral::*;
use std::collections::HashMap;
use std::{
    convert::TryInto,
    env, fs,
    io::{self, Read},
    path::PathBuf,
};

use log::{debug, info};

pub mod lang;
pub mod specrewrites;
pub mod hls_beam;
pub mod hls_beam_experiment;
pub mod hw_costs;
pub mod polyhedral;
pub mod mlir_ast;
pub mod mlir_lang;

#[derive(Parser)]
#[clap(version, author, about)]
struct Opts {
    /// The input file. If no file is specified, reads from stdin.
    #[clap(parse(from_os_str))]
    file: Option<PathBuf>,

    /// Whether to learn "library functions" with no arguments.
    #[clap(long)]
    learn_constants: bool,

    /// Maximum arity of functions to learn.
    #[clap(long)]
    max_arity: Option<usize>,

    /// Optional file with domain-specific rewrites.
    #[clap(long)]
    dsr: Option<PathBuf>,

    /// The number of programs to anti-unify
    #[clap(long)]
    limit: Vec<usize>,

    /// The beam sizes to use for the beam extractor
    #[clap(long, default_value = "1000")] // do i need to change this to stop memory leaking?
    beams: Vec<usize>,

    /// The number of libs to learn at a time
    #[clap(long, default_value = "1")]
    lps: Vec<usize>,

    /// The number of rounds of lib learning to run
    #[clap(long, default_value_t = 1)]
    rounds: usize,

    /// The number of dsrs iters to run
    #[clap(long, default_value_t = 3, short='x')]
    explore: usize,

    /// With Arith Rewrites
    #[clap(long, default_value_t = false, short='a', action=ArgAction::SetTrue)]
    arith: bool,

    /// With Array (Load/Store) Rewrites
    #[clap(long, default_value_t = false, short='m', action=ArgAction::SetTrue)]
    array: bool,

    /// With Reordering Rewrite
    #[clap(long, default_value_t = false, short='r', action=ArgAction::SetTrue)]
    reorder: bool,

    /// With Unroll Rewrite
    #[clap(long, default_value_t = false, short='u', action=ArgAction::SetTrue)]
    unroll: bool,
    
    /// With Area Oriented Extractor
    #[clap(long, default_value_t = true, action=ArgAction::SetTrue)]
    ae: bool,

    /// With Delay Oriented Extractor
    #[clap(long, default_value_t = false, action=ArgAction::SetTrue)]
    de: bool,

}

fn main() {
    env::set_var("RUST_BACKTRACE", "1");
    env::set_var("RUST_LOG", "info");
    // env::set_var("RUST_LOG", "debug");
    env_logger::init();
    let opts: Opts = Opts::parse();
    // println!("Hello!");
    
    let input = opts
        .file
        .map_or_else(
            || {
                let mut buf = String::new();
                io::stdin().read_to_string(&mut buf).map(|_| buf)
            },
            fs::read_to_string,
        )
        .expect("Error reading input");

    // Parse a list of exprs
    let prog: Vec<Expr<SimpleIR>> = Program::parse(&input)
        .expect("Failed to parse program")
        .0
        .into_iter()
        .map(|x| {
            x.try_into()
                .expect("Input is not a valid list of expressions")
        }) // Vec<Sexp> -> Vec<Expr>
        .collect();

    // println!("Parsed prog : {prog:?}");
    // For the sake of pretty printing
    {
        let initial_expr: RecExpr<_> = combine_exprs(prog.clone());
        let initial_cost = AstSize.cost_rec(&initial_expr);
        
        println!("Initial expression (cost {initial_cost}):");
        println!("{}", Pretty(&Expr::from(initial_expr)));
        println!();
    }

    // Generate Loop Schedules
    let initial_expr: RecExpr<_> = combine_exprs(prog.clone());
    let mut polyhedral_loop_analysis = LoopAnalysisManager::new();
    polyhedral_loop_analysis.add_from_simpleir_recexpr(initial_expr);
    // polyhedral_loop_analysis.display_schedules();
    polyhedral_loop_analysis.group_loops();
    let loop_transforms = polyhedral_loop_analysis.loop_tiling_reordering();
    let loop_unroll_validity = polyhedral_loop_analysis.unroll_from_schedules();
    // return;
    
    let dsrs: Vec<egg::Rewrite<babble::ast_node::AstNode<SimpleIR>, GroupedAnalysis>> = {
        // define tile range here for now
        get_rewrites(opts.arith, opts.array)
        // get_loop_rewrite_rules()
    };

    // println!("{:?}", opts.beams);

    let exps = HLSExperiments::gen(
        prog,
        &[],
        &dsrs,
        opts.beams.clone(),
        &opts.lps,
        opts.rounds,
        (),
        opts.learn_constants,
        opts.max_arity,
        opts.explore,
        opts.ae,
        opts.de,
        loop_transforms,
        loop_unroll_validity,
        opts.unroll
    );

    println!("running...");
    exps.run("harness/data_gen/res_list.csv");
}
