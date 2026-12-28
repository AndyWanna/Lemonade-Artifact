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
    extract::apply_libs,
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

/// Peak resident set size (VmHWM) of this process in kB, read from /proc/self/status.
/// Returns 0 if unavailable (e.g. non-Linux).
#[must_use]
pub fn peak_mem_kb() -> u64 {
    std::fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|status| {
            status
                .lines()
                .find(|line| line.starts_with("VmHWM:"))
                .and_then(|line| line.split_whitespace().nth(1))
                .and_then(|kb| kb.parse::<u64>().ok())
        })
        .unwrap_or(0)
}

// Given an `egraph` that contains the original expression at `roots`,
// and a set of library `rewrites`, extract the programs rewritten using the library with an Area Cost Function.
#[must_use]
// pub fn apply_libs_with_area(
//     egraph: EGraph<AstNode<MLIRLang>, GroupedAnalysis>,
//     roots: &[Id],
//     rewrites: &[Rewrite<AstNode<MLIRLang>, GroupedAnalysis>],
//     area_extractor: bool,
//     delay_extractor: bool,
// ) -> (RecExpr<AstNode<MLIRLang>>, MultiObjCost) {
//     let mut fin = Runner::<_, _, ()>::new(Default::default())
//         .with_egraph(egraph)
//         .run(rewrites.iter())
//         .egraph;
//     let root = fin.add(AstNode::new(MLIRLang::list(), roots.iter().copied()));
//     // let _ = fin.dot().to_dot("pre_extract.dot");
//     info!("Extracor!");

//     //TODO Will istantiate Cost Funcs Here

//     let mut extractor = LibExtractorWithManyCF::new(&fin);

//     if area_extractor {
//         extractor = extractor.with_area_cost();
//     }

//     if delay_extractor {
//         extractor = extractor.with_delay_cost();
//     }

//     // let mut extractor = hls_beam::AreaOrientedNoLibCost::new(&fin);
//     let (best_expr, cost) = extractor.best(root);
//     // println!("{best_expr}");
//     // println!("Best Cost: {cost}")
//     // println!("Found Best!");
//     (lift_libs(&best_expr), cost)
// }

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

    fn apply_polyhedral_loop_transforms(
        &self,
        initial_combined_exprs: &RecExpr<AstNode<MLIRLang>>,
        egraph: EGraph<AstNode<MLIRLang>, GroupedAnalysis>,
    ) -> EGraph<AstNode<MLIRLang>, GroupedAnalysis> {
        // let mut loop_egraph = egraph.clone();
        let timeout = Duration::from_secs(60 * 100_000);
        // let loop_transforms = self.polyhedral_loop_transforms.clone();
        // let loop_unrolls = self.polyhedral_loop_unroll_validitiy.clone();

        // let initial_combined_exprs = combine_rec_exprs(self.exprs.iter());

        let mut polyhedral_loop_analysis = LoopAnalysisManager::new();
        polyhedral_loop_analysis.add_from_MLIRLang_recexpr(initial_combined_exprs);
        polyhedral_loop_analysis.group_loops();
        let loop_transforms = polyhedral_loop_analysis.loop_tiling_reordering(); // which tiling and unroll rewrites we should be looking to apply
        let loop_unrolls = polyhedral_loop_analysis.unroll_from_schedules(); // If unroll is valid

        info!("Found Loop Transforms: {loop_transforms:?}");

        // first for each string and Vec<string> create the tile vec for tiling rewrites.
        // let mut tilings = vec![];
        let mut tilings = vec![];
        let mut reorders = vec![];
        let mut unrolls = vec![];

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
                .with_iter_limit(3)
                .run(&tiling_rewrites);

        let tiled_egraph = runner.egraph;
        
        let rm_blocks_rws = get_block_rewrites(true, false); // no need for splitting here

        let runner: Runner<AstNode<MLIRLang>, GroupedAnalysis> =
            Runner::<_, _, ()>::new(GroupedAnalysis::empty())
                .with_egraph(tiled_egraph)
                .with_time_limit(timeout)
                .run(&rm_blocks_rws); // should go to saturation....

        let sr = runner.stop_reason;

        let no_blocks = runner.egraph;
 
        let runner: Runner<AstNode<MLIRLang>, GroupedAnalysis> =
            Runner::<_, _, ()>::new(GroupedAnalysis::empty())
                .with_egraph(no_blocks)
                .with_time_limit(timeout)
                .with_iter_limit(1)
                .run(&reorder_rewrites);

        runner.egraph
        // both require the rewrite function to take in vec/maps of which combinations are valide
        // needs a dynamic reorder rewrite based on a loop ordering.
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
        
        if log_enabled!(log::Level::Debug) {
            let _after_loop = loop_egraph.dot().to_dot("after_loop_rws.dot");
        }

        // panic!("stop here");

        let runner: Runner<AstNode<MLIRLang>, GroupedAnalysis> =
            Runner::<_, _, ()>::new(GroupedAnalysis::empty())
                .with_egraph(loop_egraph)
                .with_time_limit(timeout)
                .with_iter_limit(self.explore_iter_limit)
                .run(&self.dsrs);

        let aeg = runner.egraph;

        println!("enodes_after_explore_before_au: {}", aeg.total_size());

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
        learned_lib.deduplicate(&aeg);
        let lib_rewrites: Vec<_> = learned_lib.rewrites().collect();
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
        info!("Stop reason: {:?}", runner.stop_reason.unwrap());
        info!("Number of nodes: {}", egraph.total_size());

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
        let (lifted) = apply_libs(
            aeg.clone(),
            roots,
            &chosen_rewrites,
        );
        // let final_cost = AstSize.cost_rec(&lifted);

        // println!("{lifted}");

        // let _end_egraph = aeg.dot().to_dot("egraph_debug/functions_egraph_end.dot");

        info!("Finished in {}ms", ex_time.elapsed().as_millis());
        debug!("{}", Pretty(&Expr::from(lifted.clone())));
        info!("round time: {}ms", start_time.elapsed().as_millis());

        println!("peak_mem_kb: {}", peak_mem_kb());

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
