use std::{
    fmt::{self, Debug, Formatter},
    path::PathBuf,
    time::{Duration, Instant},
};

use egg::{AstSize, CostFunction, EGraph, Id, RecExpr, Rewrite, Runner};
use itertools::Itertools;
use log::{debug, info, log_enabled};
use nom::Parser;
use serde::ser::Serialize;

use babble::{
    ast_node::{combine_exprs, combine_rec_exprs, AstNode, Expr, Pretty},
    co_occurrence::COBuilder,
    experiments::{
        CsvWriter, Experiment, ExperimentResult, Generalization, LibLearningSupport, Rounds,
    },
    extract::lift_libs,
    learn::{LearnedLibrary, LibId},
    teachable::Teachable,
};

use crate::{
    hls_beam::MultiObjCost,
    lang::MLIROps,
    lemonade_expriments,
    specrewrites::{get_block_rewrites, get_depth_targeted_loop_rewrites},
    GroupedAnalysis, LibExtractorWithManyCF, MLIRLang,
};

/// Walk the original program tree and return, per top-level loop nest, the
/// nesting depth (0-based) of every `For`/`YieldFor` loop contained in that nest.
/// Independent nests are returned as separate inner vectors so callers can
/// multiply their design-space contributions together.
fn collect_loop_nest_depths(rec: &RecExpr<AstNode<MLIRLang>>) -> Vec<Vec<usize>> {
    fn is_for(node: &AstNode<MLIRLang>) -> bool {
        matches!(
            node.operation().get_op(),
            MLIROps::ForLoop | MLIROps::YieldForLoop
        )
    }

    fn find_roots(
        rec: &RecExpr<AstNode<MLIRLang>>,
        id: Id,
        has_loop_ancestor: bool,
        roots: &mut Vec<Id>,
    ) {
        let node = &rec[id];
        let is_loop = is_for(node);
        if is_loop && !has_loop_ancestor {
            roots.push(id);
        }
        let child_has = has_loop_ancestor || is_loop;
        for child in node.args() {
            find_roots(rec, *child, child_has, roots);
        }
    }

    fn collect_depths(rec: &RecExpr<AstNode<MLIRLang>>, id: Id, depth: usize, out: &mut Vec<usize>) {
        let node = &rec[id];
        let is_loop = is_for(node);
        if is_loop {
            out.push(depth);
        }
        let child_depth = if is_loop { depth + 1 } else { depth };
        for child in node.args() {
            collect_depths(rec, *child, child_depth, out);
        }
    }

    let nodes = rec.as_ref();
    if nodes.is_empty() {
        return Vec::new();
    }
    let root = Id::from(nodes.len() - 1);
    let mut roots = Vec::new();
    find_roots(rec, root, false, &mut roots);

    roots
        .into_iter()
        .map(|r| {
            let mut depths = Vec::new();
            collect_depths(rec, r, 0, &mut depths);
            depths
        })
        .collect()
}

// Given an `egraph` that contains the original expression at `roots`,
// and a set of library `rewrites`, extract the programs rewritten using the library with an Area Cost Function.
#[must_use]
pub fn apply_libs_with_area(
    egraph: EGraph<AstNode<MLIRLang>, GroupedAnalysis>,
    roots: &[Id],
    rewrites: &[Rewrite<AstNode<MLIRLang>, GroupedAnalysis>],
    area_extractor: bool,
    delay_extractor: bool,
) -> (RecExpr<AstNode<MLIRLang>>, MultiObjCost) {
    let mut fin = Runner::<_, _, ()>::new(Default::default())
        .with_egraph(egraph)
        .run(rewrites.iter())
        .egraph;
    let root = fin.add(AstNode::new(MLIRLang::list(), roots.iter().copied()));
    // let _ = fin.dot().to_dot("pre_extract.dot");
    info!("Extracor!");

    //TODO Will istantiate Cost Funcs Here

    let mut extractor = LibExtractorWithManyCF::new(&fin);

    if area_extractor {
        extractor = extractor.with_area_cost();
    }

    if delay_extractor {
        extractor = extractor.with_delay_cost();
    }

    // let mut extractor = hls_beam::AreaOrientedNoLibCost::new(&fin);
    let (best_expr, cost) = extractor.best(root);
    // println!("{best_expr}");
    // println!("Best Cost: {cost}")
    // println!("Found Best!");
    (lift_libs(&best_expr), cost)
}

// Will now write my own experiment with less bloat for stuff I dont car about

/// A `BeamExperiment` contains all of the information needed to run a
/// library learning experiment with the beam extractor.
#[derive(Debug)]
pub struct LemonadeExperimentInternal {
    /// The domain-specific rewrites to apply
    dsrs: Vec<Rewrite<AstNode<MLIRLang>, GroupedAnalysis>>,
    /// The final beam size to use
    final_beams: usize,
    /// The inter beam size to use
    inter_beams: usize,
    /// The number of times to apply library rewrites
    lib_iter_limit: usize,
    /// The number of times to apply ds rewrites
    explore_iter_limit: usize,
    /// The number of libs to learn at a time
    lps: usize,
    /// Account for Area in Extraction
    use_area_extractor: bool,
    /// Account for Delay in Extraction
    use_delay_extractor: bool,
    /// If Unroll Rewrites Should be used
    with_unroll: bool,
    /// Offset by Num of Preexisting Libs
    offset: usize,
    /// Testcase name — used to select tile configs
    case_name: String,
}

impl LemonadeExperimentInternal {
    // TODO: Use a builder pattern.
    #[allow(clippy::too_many_arguments)]
    pub fn new<I>(
        dsrs: I,
        final_beams: usize,
        inter_beams: usize,
        lps: usize,
        lib_iter_limit: usize,
        explore_iter_limit: usize,
        use_area_extractor: bool,
        use_delay_extractor: bool,
        with_unroll: bool,
        offset: usize,
        case_name: String,
    ) -> Self
    where
        I: IntoIterator<Item = Rewrite<AstNode<MLIRLang>, GroupedAnalysis>>,
    {
        Self {
            dsrs: dsrs.into_iter().collect(),
            final_beams,
            inter_beams,
            lps,
            lib_iter_limit,
            explore_iter_limit,
            use_area_extractor,
            use_delay_extractor,
            with_unroll,
            offset,
            case_name,
        }
    }

    /// Ablation 2: Depth-targeted loop tiling — no polyhedral analysis, but tiles target
    /// specific loop nesting depths. This is a middle ground: more targeted than generic
    /// tiling (Ablation 1) but without full polyhedral schedule computation.
    fn apply_polyhedral_loop_transforms(
        &self,
        _initial_combined_exprs: &RecExpr<AstNode<MLIRLang>>,
        egraph: EGraph<AstNode<MLIRLang>, GroupedAnalysis>,
    ) -> EGraph<AstNode<MLIRLang>, GroupedAnalysis> {
        let timeout = Duration::from_secs(60 * 100_000);

        // (tile_size, loop_nesting_depth) pairs — not derived from polyhedral analysis
        let lname = self.case_name.to_ascii_lowercase();
        let tile_configs: Vec<(usize, usize)> = if lname.contains("gemm_tile") {
            vec![(32, 0), (64, 1), (32, 2)]
        } else if lname.contains("gemm_square_tile") {
            vec![(8, 0), (8, 1), (8, 2)]
        } else if lname.contains("one_tile") {
            vec![(8, 0)]
        } else if lname.contains("gemm_dot") {
            vec![(6, 0)]
        } else if lname.contains("many_funcs") {
            vec![(8, 0), (8, 1)]
        } else if lname.contains("specialized_func") {
            vec![(16, 0)]
        } else {
            panic!("Undefined Testcase: {}", self.case_name)
        };
        info!("Ablation 2: applying depth-targeted loop rewrites with configs: {tile_configs:?}");

        // Loop transformation design-space size (analytical, not searched).
        // Depth-targeted tiling: loops may be reordered combinatorially (d!
        // orderings per nest of depth d, same as Ablation 1), and each loop may be
        // tiled by any configured tile size whose target depth matches that loop's
        // nesting depth, or left untiled, giving (1 + tile_choices_at_depth) choices
        // per loop. Independent loop nests multiply together. Unroll is excluded.
        let mut loop_design_space: u128 = 1;
        for nest in collect_loop_nest_depths(_initial_combined_exprs) {
            let d = nest.len();
            let mut nest_ds: u128 = 1;
            for k in 1..=d as u128 {
                nest_ds = nest_ds.saturating_mul(k);
            }
            for loop_depth in nest {
                let tile_choices = tile_configs
                    .iter()
                    .filter(|(_tile_size, depth)| *depth == loop_depth)
                    .count();
                nest_ds = nest_ds.saturating_mul(tile_choices as u128 + 1);
            }
            loop_design_space = loop_design_space.saturating_mul(nest_ds);
        }
        println!("loop_design_space: {loop_design_space}");

        let loop_rewrites = get_depth_targeted_loop_rewrites(tile_configs);

        let runner: Runner<AstNode<MLIRLang>, GroupedAnalysis> =
            Runner::<_, _, ()>::new(GroupedAnalysis::empty())
                .with_egraph(egraph)
                .with_time_limit(timeout)
                .with_iter_limit(loop_iter_limit())
                .with_node_limit(rewrite_node_limit())
                .run(&loop_rewrites);
        println!(
            "loop_rewrite: limit={} iters_run={} stop_reason={:?} enodes={}",
            loop_iter_limit(), runner.iterations.len(), runner.stop_reason, runner.egraph.total_size()
        );

        let tiled_egraph = runner.egraph;

        let rm_blocks_rws = get_block_rewrites(true, false);

        let runner: Runner<AstNode<MLIRLang>, GroupedAnalysis> =
            Runner::<_, _, ()>::new(GroupedAnalysis::empty())
                .with_egraph(tiled_egraph)
                .with_time_limit(timeout)
                .with_node_limit(rewrite_node_limit())
                .run(&rm_blocks_rws);

        runner.egraph
    }

    #[allow(clippy::too_many_lines)]
    fn run_egraph(
        &self,
        roots: &[Id],
        combined_exprs: &RecExpr<AstNode<MLIRLang>>,
        egraph: EGraph<AstNode<MLIRLang>, GroupedAnalysis>,
    ) -> ExperimentResult<MLIRLang, GroupedAnalysis> {
        let start_time = Instant::now();
        let timeout = Duration::from_secs(60 * 100_000);

        info!("Initial egraph size: {}", egraph.total_size());

        // let combined_exprs = combine_exprs(exprs);
        let loop_egraph = self.apply_polyhedral_loop_transforms(combined_exprs, egraph);
        println!("enodes_after_loop_rewrites: {}", loop_egraph.total_size());
        let explore_time = Instant::now();
        
        if log_enabled!(log::Level::Debug) {
            let _after_loop = loop_egraph.dot().to_dot("after_loop_rws.dot");
        }

        // panic!("stop here");

        let runner: Runner<AstNode<MLIRLang>, GroupedAnalysis> =
            Runner::<_, _, ()>::new(GroupedAnalysis::empty())
                .with_egraph(loop_egraph)
                .with_time_limit(timeout)
                .with_iter_limit(self.explore_iter_limit)
                .with_node_limit(rewrite_node_limit())
                .run(&self.dsrs);

        println!(
            "explore: limit={} iters_run={} stop_reason={:?} ms={}",
            self.explore_iter_limit, runner.iterations.len(), runner.stop_reason,
            explore_time.elapsed().as_millis()
        );
        let aeg = runner.egraph;
        println!(
            "enodes_after_explore_before_au: {} eclasses: {}",
            aeg.total_size(), aeg.number_of_classes()
        );

        if log_enabled!(log::Level::Debug) {
            let _after_rw = aeg.dot().to_dot("after_ds_rws.dot");
        }

        info!("Running co-occurrence analysis... ");
        let co_time = Instant::now();
        let co_ext = COBuilder::new(&aeg, roots);
        let co_occurs = co_ext.run();
        info!("Finished in {}ms", co_time.elapsed().as_millis());

        info!("Running anti-unification... ");
        let au_time = Instant::now();
        let mut learned_lib = LearnedLibrary::new(&aeg, false, None, co_occurs, self.offset);
        info!(
            "Found {} patterns in {}ms",
            learned_lib.size(),
            au_time.elapsed().as_millis()
        );

        // learned libs should add the offset libs

        info!("Deduplicating patterns... ");
        let dedup_time = Instant::now();
        println!("au: patterns={} ms={}", learned_lib.size(), au_time.elapsed().as_millis());
        learned_lib.deduplicate(&aeg);
        let lib_rewrites: Vec<_> = learned_lib.rewrites().collect();
        println!("dedup: patterns={} ms={}", learned_lib.size(), dedup_time.elapsed().as_millis());
        info!(
            "Reduced to {} patterns in {}ms",
            learned_lib.size(),
            dedup_time.elapsed().as_millis()
        );

        info!("Adding libs and running beam search... ");
        let lib_rewrite_time = Instant::now();


        let runner = Runner::<_, _, ()>::new(GroupedAnalysis::new(
            self.final_beams,
            self.inter_beams,
            self.lps,
            self.offset,
        ))
        .with_egraph(aeg.clone())
        .with_iter_limit(self.lib_iter_limit)
        .with_time_limit(timeout)
        .with_node_limit(1_000_000)
        .run(lib_rewrites.iter());
        // .run(specific_lib_rws.iter());

        debug!("Adding Root Node to EGraph");
        let mut egraph = runner.egraph;
        let _applied_lib = egraph.dot().to_dot("applied_lib.dot");
        let root = egraph.add(AstNode::new(MLIRLang::list(), roots.iter().copied()));

        let mut cs = egraph[egraph.find(root)].data.clone();

        cs.lib_costset
            .set
            .sort_unstable_by_key(|elem| elem.full_cost);


        info!("Finished in {}ms", lib_rewrite_time.elapsed().as_millis());
        info!("Stop reason: {:?}", runner.stop_reason.as_ref().unwrap());
        info!("Number of nodes: {}", egraph.total_size());
        println!(
            "lib_rewrite: ms={} stop_reason={:?} enodes={}",
            lib_rewrite_time.elapsed().as_millis(), runner.stop_reason, egraph.total_size()
        );

        debug!("learned libs");

        // THIS EXCLUDES THE LEARNED LIBRARY I EXPECT
        let all_libs: Vec<_> = learned_lib.libs().collect();
        debug!("All Libs Size: {}", all_libs.len());

        let mut chosen_rewrites = Vec::new();
        for lib in &cs.lib_costset.set[0].libs {
            info!("Found lib");

            if lib.0 .0 < self.offset {
                continue; // ignore libs that are part of the initial definiton
            }

            let true_lib_idx = lib.0 .0 - self.offset;

            info!("{}: {}", lib.0, &all_libs[true_lib_idx]);
            chosen_rewrites.push(lib_rewrites[true_lib_idx].clone());
        }
        // - Probably determined the lib to be too general?

        debug!("Chosen Rewrites Size: {}", chosen_rewrites.len());
        debug!(
            "upper bound ('full') cost: {}",
            cs.lib_costset.set[0].full_cost
        );

        // chosen rewrites here should be reintroduce the to-yield statements that we removed for better lib learning, but now with the learned library implementations in place.

        let ex_time = Instant::now();
        info!("Extracting... ");
        let (lifted, final_cost) = apply_libs_with_area(
            aeg.clone(),
            roots,
            &chosen_rewrites,
            self.use_area_extractor,
            self.use_delay_extractor,
        );
        // let final_cost = AstSize.cost_rec(&lifted);

        // println!("{lifted}");

        // let _end_egraph = aeg.dot().to_dot("egraph_debug/functions_egraph_end.dot");

        info!("Finished in {}ms", ex_time.elapsed().as_millis());
        println!("extract: ms={}", ex_time.elapsed().as_millis());
        println!("final cost: {final_cost:?}");
        println!("peak_mem_kb: {}", peak_mem_kb());
        debug!("{}", Pretty(&Expr::from(lifted.clone())));
        info!("round time: {}ms", start_time.elapsed().as_millis());

        ExperimentResult {
            final_expr: lifted.into(),
            num_libs: chosen_rewrites.len(),
            rewrites: chosen_rewrites,
        }
    }

    // pub fn run(&self) -> RecExpr<AstNode<MLIRLang>> {
    //     let mut egraph = EGraph::new(GroupedAnalysis::new(
    //         self.final_beams,
    //         self.inter_beams,
    //         self.lps,
    //     ));

    //     let roots = self.exprs
    //         .iter()
    //         .map(|x| egraph.add_expr(x))
    //         .collect::<Vec<_>>();

    //     egraph.rebuild();

    //     self.run_egraph(&roots, egraph)
    // }
}

impl Experiment<MLIRLang, GroupedAnalysis> for LemonadeExperimentInternal {
    fn dsrs(&self) -> &[Rewrite<AstNode<MLIRLang>, GroupedAnalysis>] {
        &self.dsrs
    }

    fn run(
        &self,
        exprs: Vec<Expr<MLIRLang>>,
        _writer: &mut CsvWriter,
    ) -> ExperimentResult<MLIRLang, GroupedAnalysis> {
        let mut egraph = EGraph::new(GroupedAnalysis::new(
            self.final_beams,
            self.inter_beams,
            self.lps,
            self.offset,
        ));

        let recexprs = exprs.iter().cloned().map_into().collect_vec();

        let roots = recexprs.iter().map(|x| egraph.add_expr(x)).collect_vec();

        let combined = &combine_exprs(exprs);

        egraph.rebuild();

        self.run_egraph(&roots, combined, egraph)
    }

    fn total_rounds(&self) -> usize {
        1
    }

    fn run_multi(
        &self,
        expr_groups: Vec<Vec<Expr<MLIRLang>>>,
    ) -> ExperimentResult<MLIRLang, GroupedAnalysis> {
        panic!("Run Multi Not Supported!");

        let recexpr_groups: Vec<Vec<_>> = expr_groups
            .into_iter()
            .map(|group| group.into_iter().map(RecExpr::from).collect())
            .collect();

        let mut egraph = EGraph::new(GroupedAnalysis::new(
            self.final_beams,
            self.inter_beams,
            self.lps,
            self.offset,
        ));

        let roots: Vec<_> = recexpr_groups
            .into_iter()
            .map(|mut group| {
                let first_expr = group.pop().unwrap();
                let root = egraph.add_expr(&first_expr);
                for expr in group {
                    let class = egraph.add_expr(&expr);
                    egraph.union(root, class);
                }

                root
            })
            .collect();

        egraph.rebuild();

        let flat_exprs = expr_groups.into_iter().flatten().collect_vec();
        let combined = &combine_exprs(flat_exprs);

        self.run_egraph(&roots, combined, egraph)
    }

    fn write_to_csv(
        &self,
        writer: &mut CsvWriter,
        round: usize,
        initial_cost: usize,
        final_cost: usize,
        compression: f64,
        num_libs: usize,
        time_elapsed: Duration,
    ) {
        writer
            .serialize((
                "beam",
                0,
                self.final_beams,
                self.inter_beams,
                self.lps,
                round,
                initial_cost,
                final_cost,
                compression,
                num_libs,
                time_elapsed.as_secs_f64(),
            ))
            .unwrap();
        writer.flush().unwrap();
    }

    fn fmt_title(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let Self {
            final_beams,
            inter_beams,
            lps,
            ..
        } = self;
        write!(
            f,
            "beam | final_beams: {final_beams}, inter_beams: {inter_beams}, lps: {lps:?}",
        )
    }
}

#[derive(Debug)]
pub struct LemonadeExperiment {
    lemonade_round: Rounds<MLIRLang, GroupedAnalysis, LemonadeExperimentInternal>,
}

impl LemonadeExperiment {
    #[allow(clippy::too_many_arguments)]
    pub fn new<I>(
        dsrs: I,
        final_beams: usize,
        inter_beams: usize,
        lps: usize,
        lib_iter_limit: usize,
        explore_iter_limit: usize,
        use_area_extractor: bool,
        use_delay_extractor: bool,
        with_unroll: bool,
        offset: usize,
        case_name: String,
    ) -> Self
    where
        I: IntoIterator<Item = Rewrite<AstNode<MLIRLang>, GroupedAnalysis>>,
    {
        let lemonade_experiment = LemonadeExperimentInternal::new(
            dsrs,
            final_beams,
            inter_beams,
            lps,
            lib_iter_limit,
            explore_iter_limit,
            use_area_extractor,
            use_delay_extractor,
            with_unroll,
            offset,
            case_name,
        );
        let lemonade_round: Rounds<MLIRLang, GroupedAnalysis, LemonadeExperimentInternal> =
            Rounds::new(1, lemonade_experiment);

        Self { lemonade_round }
    }

    pub fn run_experiment(
        &self,
        exprs: Vec<Expr<MLIRLang>>,
        csv_path: PathBuf,
    ) -> RecExpr<AstNode<MLIRLang>> {
        let file = std::fs::File::create(csv_path).unwrap();
        let mut writer: CsvWriter = csv::Writer::from_writer(Box::new(file));

        // let round =
        let result = self.lemonade_round.run(exprs, &mut writer);
        result.final_expr.into()
    }
}

/// Iteration cap for the loop-rewrite (tiling) phase. Default 3; `LEMONADE_LOOP_ITERS` overrides.
fn loop_iter_limit() -> usize {
    std::env::var("LEMONADE_LOOP_ITERS").ok().and_then(|v| v.parse().ok()).unwrap_or(3)
}

/// E-node limit for the loop-rewrite and exploration phases. Default is egg's 10k;
/// `LEMONADE_NODE_LIMIT` overrides (scalability studies).
fn rewrite_node_limit() -> usize {
    std::env::var("LEMONADE_NODE_LIMIT").ok().and_then(|v| v.parse().ok()).unwrap_or(10_000)
}

/// Peak resident set size of this process (VmHWM), in kB. 0 if unavailable.
fn peak_mem_kb() -> u64 {
    std::fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|s| {
            s.lines()
                .find(|l| l.starts_with("VmHWM:"))
                .and_then(|l| l.split_whitespace().nth(1).and_then(|v| v.parse().ok()))
        })
        .unwrap_or(0)
}
