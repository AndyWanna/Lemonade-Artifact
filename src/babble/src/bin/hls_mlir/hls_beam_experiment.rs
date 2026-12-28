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
    polyhedral::LoopAnalysisManager,
    specrewrites::{get_block_rewrites, get_loop_reorder_rewrites, get_loop_tile_rewrites, get_loop_unroll_rewrites},
    GroupedAnalysis, LibExtractorWithManyCF, MLIRLang,
};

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
        }
    }

    /// Loops that could replace their loop group's reference (see
    /// `LoopAnalysisManager::reference_candidates`).
    fn pla_reference_candidates(&self, exprs: &RecExpr<AstNode<MLIRLang>>) -> Vec<String> {
        let mut pla = LoopAnalysisManager::new();
        pla.add_from_MLIRLang_recexpr(exprs);
        pla.group_loops();
        pla.reference_candidates()
    }

    fn apply_polyhedral_loop_transforms(
        &self,
        initial_combined_exprs: &RecExpr<AstNode<MLIRLang>>,
        egraph: EGraph<AstNode<MLIRLang>, GroupedAnalysis>,
        front: &[String],
        metrics: &mut Vec<String>,
    ) -> EGraph<AstNode<MLIRLang>, GroupedAnalysis> {
        // let mut loop_egraph = egraph.clone();
        let timeout = Duration::from_secs(60 * 100_000);
        // let loop_transforms = self.polyhedral_loop_transforms.clone();
        // let loop_unrolls = self.polyhedral_loop_unroll_validitiy.clone();

        // let initial_combined_exprs = combine_rec_exprs(self.exprs.iter());

        let mut polyhedral_loop_analysis = LoopAnalysisManager::new();
        polyhedral_loop_analysis.add_from_MLIRLang_recexpr(initial_combined_exprs);
        polyhedral_loop_analysis.set_front(front);
        polyhedral_loop_analysis.group_loops();
        let loop_transforms = polyhedral_loop_analysis.loop_tiling_reordering(); // which tiling and unroll rewrites we should be looking to apply
        polyhedral_loop_analysis.prune_report(&loop_transforms);
        let loop_unrolls = polyhedral_loop_analysis.unroll_from_schedules(); // If unroll is valid

        info!("Found Loop Transforms: {loop_transforms:?}");

        // first for each string and Vec<string> create the tile vec for tiling rewrites.
        // let mut tilings = vec![];
        let mut tilings = vec![];
        let mut reorders = vec![];
        let mut unrolls = vec![];

        // Loop design space exposed by the polyhedral loop analysis (Table 5):
        // per nest, 2 if the derived schedule differs from identity (else 1),
        // times 2 per loop with a usable (>1) tile size; nests multiply.
        // Unroll is intentionally excluded.
        let mut loop_design_space: u128 = 1;
        for (_top_loop, (_loop_children, tile_sizes, reordering)) in loop_transforms.iter() {
            let is_identity = reordering.iter().enumerate().all(|(i, &p)| i == p);
            let mut nest_ds: u128 = if is_identity { 1 } else { 2 };
            for &tile in tile_sizes {
                nest_ds = nest_ds.saturating_mul(if tile > 1 { 2 } else { 1 });
            }
            loop_design_space = loop_design_space.saturating_mul(nest_ds);
        }
        println!("loop_design_space: {loop_design_space}");
        metrics.push(format!("loop_design_space: {loop_design_space}"));
        for (top_loop, (loop_children, tile_sizes, reordering)) in loop_transforms {
            // let reordered_tiling = permute_vec_back(tile_sizes, &reordering);
            for (loop_name, tiling) in loop_children.iter().zip(tile_sizes.iter()) {
                tilings.push((loop_name.to_owned(), tiling.to_owned()));
            }
            reorders.push((top_loop.clone(), reordering.clone()));
        }

        // println!()

        println!("Tilings: {tilings:?}");
        println!("Reorders: {:?}", reorders);

        let tiling_rewrites = get_loop_tile_rewrites(tilings);
        let reorder_rewrites = get_loop_reorder_rewrites(reorders);

        // we should pre run the egrpah un-yielding statements to apply tiling etc to them

        // println!("Tiling!");
        let init_egraph = if self.with_unroll {
            for (top_loop, u_valid) in loop_unrolls {
                // let reordered_tiling = permute_vec_back(tile_sizes, &reordering);
                if u_valid > 0 {
                    unrolls.push(top_loop.clone());
                }
            }

            // println!("Unrolls: {:?}", unrolls);

            let unroll_rewrites = get_loop_unroll_rewrites(unrolls);
            let runner: Runner<AstNode<MLIRLang>, GroupedAnalysis> =
                Runner::<_, _, ()>::new(GroupedAnalysis::empty())
                    .with_egraph(egraph)
                    .with_time_limit(timeout)
                    .with_iter_limit(1)
                    .run(&unroll_rewrites);

            runner.egraph
        } else {
            egraph
        };

        let runner: Runner<AstNode<MLIRLang>, GroupedAnalysis> =
            Runner::<_, _, ()>::new(GroupedAnalysis::empty())
                .with_egraph(init_egraph)
                .with_time_limit(timeout)
                .with_iter_limit(loop_iter_limit())
                .with_node_limit(rewrite_node_limit())
                .run(&tiling_rewrites);
        println!(
            "loop_rewrite: limit={} iters_run={} stop_reason={:?} enodes={}",
            loop_iter_limit(), runner.iterations.len(), runner.stop_reason, runner.egraph.total_size()
        );

        let tiled_egraph = runner.egraph;
        
        let rm_blocks_rws = get_block_rewrites(true, false); // no need for splitting here

        let runner: Runner<AstNode<MLIRLang>, GroupedAnalysis> =
            Runner::<_, _, ()>::new(GroupedAnalysis::empty())
                .with_egraph(tiled_egraph)
                .with_time_limit(timeout)
                .with_node_limit(rewrite_node_limit())
                .run(&rm_blocks_rws); // should go to saturation....

        let sr = runner.stop_reason;

        let no_blocks = runner.egraph;
 
        let runner: Runner<AstNode<MLIRLang>, GroupedAnalysis> =
            Runner::<_, _, ()>::new(GroupedAnalysis::empty())
                .with_egraph(no_blocks)
                .with_time_limit(timeout)
                .with_iter_limit(1)
                .with_node_limit(rewrite_node_limit())
                .run(&reorder_rewrites);

        runner.egraph
        // both require the rewrite function to take in vec/maps of which combinations are valide
        // needs a dynamic reorder rewrite based on a loop ordering.
    }

    /// Learning, with the loop groups' references chosen by cost.
    ///
    /// The polyhedral loop analysis aligns every loop of a group to the
    /// group's first loop, and which loop comes first used to be the hash
    /// map's iteration order -- random per run before deterministic hashing,
    /// arbitrary after it. Where a group's members do not all share one loop
    /// order, the choice decides which loop nests can take a library (e.g.
    /// matrix_vector: atax's second loop matches the GEMV, transposed, only
    /// when mvt's loop is the reference). So: run once as before, then once
    /// with each alternative reference first, and keep the result with the
    /// lowest final cost (`MultiObjCost::get_cost`, the objective extraction
    /// uses). Ties keep the first run. The chosen run's metrics are printed
    /// again at the end, so they are the last ones in the log; `peak_mem_kb`
    /// there is the whole process's peak, across every run.
    fn run_egraph(
        &self,
        roots: &[Id],
        combined_exprs: &RecExpr<AstNode<MLIRLang>>,
        egraph: EGraph<AstNode<MLIRLang>, GroupedAnalysis>,
    ) -> ExperimentResult<MLIRLang, GroupedAnalysis> {
        let candidates = self.pla_reference_candidates(combined_exprs);
        if candidates.is_empty() {
            let mut m = vec![];
            return self.run_egraph_once(roots, combined_exprs, egraph, &[], &mut m).0;
        }
        let search_time = Instant::now();
        println!("pla_reference: {} alternative reference(s): {candidates:?}", candidates.len());
        let mut m = vec![];
        let (mut best, cost) =
            self.run_egraph_once(roots, combined_exprs, egraph.clone(), &[], &mut m);
        println!("pla_reference: first-in-order cost={:.1} {cost:?}", cost.get_cost());
        let (mut best_cost, mut best_m, mut best_name) = (cost.get_cost(), m, "first-in-order".to_string());
        for c in &candidates {
            let mut m = vec![];
            let (res, cost) = self.run_egraph_once(
                roots, combined_exprs, egraph.clone(), std::slice::from_ref(c), &mut m);
            println!("pla_reference: {c} cost={:.1} {cost:?}", cost.get_cost());
            if cost.get_cost() < best_cost {
                (best, best_cost, best_m, best_name) = (res, cost.get_cost(), m, c.clone());
            }
        }
        println!("pla_reference: chose {best_name} (cost {best_cost:.1}) search_ms={}",
                 search_time.elapsed().as_millis());
        for line in &best_m {
            println!("{line}");
        }
        println!("peak_mem_kb: {}", peak_mem_kb());
        best
    }

    #[allow(clippy::too_many_lines)]
    fn run_egraph_once(
        &self,
        roots: &[Id],
        combined_exprs: &RecExpr<AstNode<MLIRLang>>,
        egraph: EGraph<AstNode<MLIRLang>, GroupedAnalysis>,
        front: &[String],
        metrics: &mut Vec<String>,
    ) -> (ExperimentResult<MLIRLang, GroupedAnalysis>, MultiObjCost) {
        let start_time = Instant::now();
        let timeout = Duration::from_secs(60 * 100_000);

        info!("Initial egraph size: {}", egraph.total_size());

        // let combined_exprs = combine_exprs(exprs);
        let loop_egraph = self.apply_polyhedral_loop_transforms(combined_exprs, egraph, front, metrics);
        println!("enodes_after_loop_rewrites: {}", loop_egraph.total_size());
        metrics.push(format!("enodes_after_loop_rewrites: {}", loop_egraph.total_size()));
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
            self.explore_iter_limit,
            runner.iterations.len(),
            runner.stop_reason,
            explore_time.elapsed().as_millis()
        );
        let aeg = runner.egraph;
        println!(
            "enodes_after_explore_before_au: {} eclasses: {}",
            aeg.total_size(),
            aeg.number_of_classes()
        );
        metrics.push(format!(
            "enodes_after_explore_before_au: {} eclasses: {}",
            aeg.total_size(),
            aeg.number_of_classes()
        ));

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
            lib_rewrite_time.elapsed().as_millis(),
            runner.stop_reason,
            egraph.total_size()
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
        metrics.push(format!("final cost: {final_cost:?}"));
        println!("peak_mem_kb: {}", peak_mem_kb());
        debug!("{}", Pretty(&Expr::from(lifted.clone())));
        info!("round time: {}ms", start_time.elapsed().as_millis());

        (
            ExperimentResult {
                final_expr: lifted.into(),
                num_libs: chosen_rewrites.len(),
                rewrites: chosen_rewrites,
            },
            final_cost,
        )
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
