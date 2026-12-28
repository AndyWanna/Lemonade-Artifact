use std::{
    collections::HashMap, convert::TryInto, fmt::{self, Debug, Formatter}, str::FromStr, time::{Duration, Instant}
};

use egg::{AstSize, CostFunction, EGraph, Id, RecExpr, Rewrite, Runner};
use itertools::Itertools;
use log::{debug, info};
use nom::{FindSubstring, Parser};
use serde::ser::Serialize;

use babble::{
    ast_node::{AstNode, Expr, Pretty}, 
    co_occurrence::COBuilder, experiments::{CsvWriter, Experiment, ExperimentResult, Generalization, LibLearningSupport, Rounds}, 
    extract::{apply_libs, lift_libs}, 
    learn::LearnedLibrary, 
    sexp::Sexp, 
    teachable::Teachable
};

use crate::{hls_beam::MultiObjCost, specrewrites::{get_loop_reorder_rewrites, get_loop_tile_rewrites, get_loop_unroll_rewrites}, GroupedAnalysis, LibExtractorWithManyCF, SimpleIR};

// Given an `egraph` that contains the original expression at `roots`,
// and a set of library `rewrites`, extract the programs rewritten using the library with an Area Cost Function.
pub fn apply_libs_with_area(
    egraph: EGraph<AstNode<SimpleIR>, GroupedAnalysis>,
    roots: &[Id],
    rewrites: &[Rewrite<AstNode<SimpleIR>, GroupedAnalysis>],
    area_extractor: bool,
    delay_extractor: bool,
) -> (RecExpr<AstNode<SimpleIR>>, MultiObjCost)
{
    let mut fin = Runner::<_, _, ()>::new(Default::default())
        .with_egraph(egraph)
        .run(rewrites.iter())
        .egraph;
    let root = fin.add(AstNode::new(SimpleIR::list(), roots.iter().copied()));
    // let _ = fin.dot().to_dot("pre_extract.dot");
    info!("Extracor!");

    //TODO Will istantiate Cost Funcs Here
    
    let mut extractor = LibExtractorWithManyCF::new(&fin);
    
    if area_extractor{
        extractor = extractor.with_area_cost(); 
    }

    if delay_extractor{
        extractor = extractor.with_delay_cost(); 
    }

    // let mut extractor = hls_beam::AreaOrientedNoLibCost::new(&fin); 
    let (best_expr, cost) = extractor.best(root);
    // println!("{best_expr}");
    // println!("Best Cost: {cost}")
    // println!("Found Best!");
    (lift_libs(&best_expr), cost)
}

/// A `BeamExperiment` contains all of the information needed to run a
/// library learning experiment with the beam extractor.
#[derive(Debug)]
pub struct HLSBeamExperiment<Extra>
{
    /// The domain-specific rewrites to apply
    dsrs: Vec<Rewrite<AstNode<SimpleIR>, GroupedAnalysis>>,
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
    /// Any extra data associated with this experiment
    extra_data: Extra,
    /// Whether to learn "library functions" with no arguments.
    learn_constants: bool,
    /// Maximum arity of a library function.
    max_arity: Option<usize>,
    /// Account for Area in Extraction
    use_area_extractor: bool,
    /// Account for Delay in Extraction
    use_delay_extractor: bool,
    /// For each loop name, the tiling and reordering to apply
    polyhedral_loop_transforms : HashMap<String, (Vec<String>, Vec<usize>, Vec<usize>)>,
    /// For each loop name, if an unroll is valid
    polyhedral_loop_unroll_validitiy : HashMap<String, i32>,
    /// If Unroll Rewrites Should be used
    with_unroll : bool,
    
}

impl<Extra> HLSBeamExperiment<Extra>
{
    // TODO: Use a builder pattern.
    #[allow(clippy::too_many_arguments)]
    pub fn new<I>(
        dsrs: I,
        final_beams: usize,
        inter_beams: usize,
        lps: usize,
        extra_data: Extra,
        learn_constants: bool,
        max_arity: Option<usize>,
        lib_iter_limit: usize,
        explore_iter_limit: usize,
        use_area_extractor: bool,
        use_delay_extractor: bool,
        polyhedral_loop_transforms : HashMap<String, (Vec<String>, Vec<usize>, Vec<usize>)>,
        polyhedral_loop_unroll_validitiy : HashMap<String, i32>,
        with_unroll : bool,
    ) -> Self
    where
        I: IntoIterator<Item = Rewrite<AstNode<SimpleIR>, GroupedAnalysis>>,
    {
        Self {
            dsrs: dsrs.into_iter().collect(),
            final_beams,
            inter_beams,
            lps,
            extra_data,
            learn_constants,
            max_arity,
            lib_iter_limit,
            explore_iter_limit,
            use_area_extractor,
            use_delay_extractor,
            polyhedral_loop_transforms,
            polyhedral_loop_unroll_validitiy,
            with_unroll
        }
    }

    pub fn apply_loop_transforms(
        &self,
        egraph:  EGraph<AstNode<SimpleIR>, GroupedAnalysis>,
    ) -> EGraph<AstNode<SimpleIR>, GroupedAnalysis> {
        // let mut loop_egraph = egraph.clone();
        let timeout = Duration::from_secs(60 * 100_000);
        let loop_transforms = self.polyhedral_loop_transforms.to_owned();
        let loop_unrolls = self.polyhedral_loop_unroll_validitiy.to_owned();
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
            reorders.push((top_loop.to_owned(), reordering.to_owned()));
        }
        
        
        
        // println!()
        
        // println!("Tilings: {:?}", tilings);
        // println!("Reorders: {:?}", reorders);
        
        
        let tiling_rewrites = get_loop_tile_rewrites(tilings);
        let reorder_rewrites = get_loop_reorder_rewrites(reorders);
        
        // println!("Tiling!");
        let init_egraph = if self.with_unroll {

            for (top_loop, u_valid) in loop_unrolls {
                // let reordered_tiling = permute_vec_back(tile_sizes, &reordering);
                if u_valid > 0 {
                    unrolls.push(top_loop.to_owned());
                }
            }
            
            // println!("Unrolls: {:?}", unrolls);
            
            let unroll_rewrites = get_loop_unroll_rewrites(unrolls);
            let runner: Runner<AstNode<SimpleIR>, GroupedAnalysis> = Runner::<_, _, ()>::new(GroupedAnalysis::empty())
            .with_egraph(egraph)
            .with_time_limit(timeout)
            .with_iter_limit(1)
            .run(&unroll_rewrites);
            let loop_egraph = runner.egraph;
            loop_egraph
        } else {
            egraph
        };
        
        let runner: Runner<AstNode<SimpleIR>, GroupedAnalysis> = Runner::<_, _, ()>::new(GroupedAnalysis::empty())
        .with_egraph(init_egraph)
        .with_time_limit(timeout)
        .with_iter_limit(3)
        .run(&tiling_rewrites);
    
        let tiled_egraph = runner.egraph;
        
        let runner: Runner<AstNode<SimpleIR>, GroupedAnalysis> = Runner::<_, _, ()>::new(GroupedAnalysis::empty())
        .with_egraph(tiled_egraph)
        .with_time_limit(timeout)
        .with_iter_limit(1)
        .run(&reorder_rewrites);

        let reordered_egraph = runner.egraph;

        reordered_egraph
        // both require the rewrite function to take in vec/maps of which combinations are valide
        // needs a dynamic reorder rewrite based on a loop ordering. 

    }

    fn run_egraph(
        &self,
        roots: &[Id],
        egraph: EGraph<AstNode<SimpleIR>, GroupedAnalysis>,
    ) -> ExperimentResult<SimpleIR, GroupedAnalysis> {
        let start_time = Instant::now();
        let timeout = Duration::from_secs(60 * 100_000);

        info!("Initial egraph size: {}", egraph.total_size());
        
        // let init_egraph = egraph.dot().to_dot("initial_egraph.dot");

        // modfiy the roots through lib_ids

        let mut mod_roots = vec![];
        for root_id in roots{
            let root_class = &egraph[*root_id];
            assert!(root_class.iter().len() == 1);
            let enode = &root_class.nodes[0];
            match enode.operation() {
                SimpleIR::Lib(_) => {
                    // println!("matched root!");
                    let child_eclasses = enode.args();
                    let _lib_def = child_eclasses[0];
                    let prog = child_eclasses[1];
                    mod_roots.push(prog)
                }
                _ => mod_roots.push(*root_id)
            }
        }

        let loop_egraph = self.apply_loop_transforms(egraph);

        // // Split Rewrites into two phases, dont want to apply tiling after reorder
        // let phase_1_runner: Runner<AstNode<SimpleIR>, GroupedAnalysis> = Runner::<_, _, ()>::new(GroupedAnalysis::empty())
        //     .with_egraph(egraph)
        //     .with_time_limit(timeout)
        //     .with_iter_limit(3)
        //     .run(&self.pre_rewrites);

        // info!("Running {} PreExplore... ", self.pre_rewrites.len());

        // let peg = phase_1_runner.egraph;

        // let _ = loop_egraph.dot().to_dot("loop_analysis.dot");

        let runner: Runner<AstNode<SimpleIR>, GroupedAnalysis> = Runner::<_, _, ()>::new(GroupedAnalysis::empty())
            .with_egraph(loop_egraph)
            .with_time_limit(timeout)
            .with_iter_limit(self.explore_iter_limit)
            .run(&self.dsrs);

        let aeg = runner.egraph;

        info!(
            "Finished in {}ms; final egraph size: {}",
            start_time.elapsed().as_millis(),
            aeg.total_size()
        );

        // let test_expr_str = 
        //             "(For i_tile_8_314 0 8 1
        //                 (For i_tile_8_15 0 8 1
        //                    (For i_tile_8_325 0 8 1
        //                         (Store2D R (+ i i_tile_8_314) (+ j i_tile_8_325)
        //                             (+  (Load2D R (+ i i_tile_8_314) (+ j i_tile_8_325))
        //                                 (* (Load2D A (+ i i_tile_8_314) (+ k i_tile_8_15)) (Load2D B (+ k i_tile_8_15) (+ j i_tile_8_325)) )
        //                             )
        //                         )
        //                     )
        //                 )
        //             )";
        
        // let test_expr:Expr<SimpleIR> = Sexp::parse(test_expr_str).expect("Failed To Parse TestExpr").try_into().expect("TestExpr is Not a Valid Expr");
        // let test_rec_expr:RecExpr<AstNode<SimpleIR>> = RecExpr::from_str(test_expr_str).expect("Failed to Parse TestExpr");
        // let test_exists = aeg.lookup_expr(&test_rec_expr);
        
        // if test_exists.is_none() {
        //     println!("Could Not Find Expected Tiled Loop!!!");
        // }

        // let _ = aeg.dot().to_dot("pre_lib_learning.dot");


        info!("Running co-occurrence analysis... ");
        let co_time = Instant::now();
        let co_ext = COBuilder::new(&aeg, mod_roots.as_slice());
        let co_occurs = co_ext.run();
        info!("Finished in {}ms", co_time.elapsed().as_millis());

        info!("Running anti-unification... ");
        let au_time = Instant::now();
        let mut learned_lib =
            LearnedLibrary::new(&aeg, self.learn_constants, self.max_arity, co_occurs);
        info!(
            "Found {} patterns in {}ms",
            learned_lib.size(),
            au_time.elapsed().as_millis()
        );
        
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
        ))
        .with_egraph(aeg.clone())
        .with_iter_limit(self.lib_iter_limit)
        .with_time_limit(timeout)
        .with_node_limit(1_000_000)
        .run(lib_rewrites.iter());

        debug!("Adding Root Node to EGraph");
        let mut egraph = runner.egraph;
        let root = egraph.add(AstNode::new(SimpleIR::list(), mod_roots.iter().copied()));

        // egraph.dot().to_dot("debug_egraph_early.dot").unwrap();


        let mut cs = egraph[egraph.find(root)].data.clone();

        cs.lib_costset.set.sort_unstable_by_key(|elem| elem.full_cost);

        // println!("{:?}", cs.lib_costset);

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
            info!("{}: {}", lib.0, &all_libs[lib.0 .0]);
            chosen_rewrites.push(lib_rewrites[lib.0 .0].clone());
        }
        // - Probably determined the lib to be too general? 

        debug!("Chosen Rewrites Size: {}", chosen_rewrites.len());
        debug!("upper bound ('full') cost: {}", cs.lib_costset.set[0].full_cost);

        let ex_time = Instant::now();
        info!("Extracting... ");
        let (lifted , final_cost)= apply_libs_with_area(aeg.clone(), mod_roots.as_slice(), &chosen_rewrites, self.use_area_extractor, self.use_delay_extractor);
        // let final_cost = AstSize.cost_rec(&lifted);

        // println!("{lifted}");

        info!("Finished in {}ms", ex_time.elapsed().as_millis());
        println!("final cost: {:?}", final_cost);
        debug!("{}", Pretty(&Expr::from(lifted.clone())));
        info!("round time: {}ms", start_time.elapsed().as_millis());

        ExperimentResult {
            final_expr: lifted.into(),
            num_libs: chosen_rewrites.len(),
            rewrites: chosen_rewrites,
        }
    }
}

impl<Extra> Experiment<SimpleIR, GroupedAnalysis> for HLSBeamExperiment<Extra>
where
    Extra: Serialize + Debug + Clone,
{
    /// The list of domain-specific rewrites used in this experiment.
    fn dsrs(&self) -> &[Rewrite<AstNode<SimpleIR>, GroupedAnalysis>] {
        &self.dsrs
    }

    fn run(&self, exprs: Vec<Expr<SimpleIR>>, _writer: &mut CsvWriter) -> ExperimentResult<SimpleIR, GroupedAnalysis> {
        // First, let's turn our list of exprs into a list of recexprs
        println!("Running beam experiment");
        
        let recexprs: Vec<RecExpr<AstNode<SimpleIR>>> = exprs.into_iter().map_into().collect();

        // from here we need to do some sort of manipulation

        // Add one to account for root node, not added yet
        let initial_cost = {
            let s: usize = recexprs.iter().map(|x| AstSize.cost_rec(x)).sum();
            s + 1
        };

        debug!("Starting cost: {}", initial_cost);

        let mut egraph = EGraph::new(GroupedAnalysis::new(
            self.final_beams,
            self.inter_beams,
            self.lps,
        ));

        let roots = recexprs
            .iter()
            .map(|x| egraph.add_expr(x))
            .collect::<Vec<_>>();


        egraph.rebuild();

        self.run_egraph(&roots, egraph)
    }

    fn total_rounds(&self) -> usize {
        1
    }

    fn run_multi(&self, expr_groups: Vec<Vec<Expr<SimpleIR>>>) -> ExperimentResult<SimpleIR, GroupedAnalysis> {
        // First, let's turn our list of exprs into a list of recexprs
        let recexpr_groups: Vec<Vec<_>> = expr_groups
            .into_iter()
            .map(|group| group.into_iter().map(RecExpr::from).collect())
            .collect();

        let mut egraph = EGraph::new(GroupedAnalysis::new(
            self.final_beams,
            self.inter_beams,
            self.lps,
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

        self.run_egraph(&roots, egraph)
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
                self.extra_data.clone(),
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
            extra_data,
            ..
        } = self;
        write!(
            f,
            "beam | final_beams: {final_beams}, inter_beams: {inter_beams}, lps: {lps:?}, extra_data: {extra_data:?}",
        )
    }
}

/// A set of `Experiments` is just a list of individual `Experiment` structs
pub struct HLSExperiments {
    experiments: Vec<Box<dyn Experiment<SimpleIR, GroupedAnalysis>>>,
    exprs: Vec<Expr<SimpleIR>>,
}

impl Debug for HLSExperiments {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.debug_struct("Experiments")
            .field(
                "experiments",
                &format_args!("<{} experiments>", self.experiments.len()),
            )
            .field("exprs", &self.exprs)
            .finish()
    }
}

impl Default for HLSExperiments {
    fn default() -> Self {
        Self {
            experiments: vec![],
            exprs: vec![],
        }
    }
}

impl HLSExperiments
{
    /// Creates a new empty set of experiments
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds all the experiments from another experiment set into this one
    pub fn add(&mut self, other: Self) {
        self.experiments.extend(other.experiments);
        self.exprs.extend(other.exprs);
    }

    // TODO: Use a builder pattern
    // TODO: How to specify DSRs
    /// Generates a set of experiments from a set of params
    ///
    /// # Panics
    ///
    /// This function panics if `beams` or `lpss` is empty
    #[allow(clippy::too_many_arguments)]
    pub fn gen<Extra>(
        exprs: Vec<Expr<SimpleIR>>,
        test_exprs: &[Expr<SimpleIR>],
        dsrs: &[Rewrite<AstNode<SimpleIR>, GroupedAnalysis>],
        beams: Vec<usize>,
        lpss: &[usize],
        rounds: usize,
        extra: Extra,
        learn_constants: bool,
        max_arity: Option<usize>,
        explore_iter_lim: usize,
        use_area_extractor: bool,
        use_delay_extractor: bool,
        polyhedral_loop_transforms : HashMap<String, (Vec<String>, Vec<usize>, Vec<usize>)>,
        polyhedral_loop_unroll_validity : HashMap<String, i32>,
        with_unroll : bool
    ) -> Self
    where
        Extra: serde::ser::Serialize + Clone + Debug + Clone + 'static,
    {
        let mut res: Vec<Box<dyn Experiment<SimpleIR, GroupedAnalysis>>> = Vec::new();

        // TODO: be more graceful about this
        assert!(!beams.is_empty(), "beams not specified");
        assert!(!lpss.is_empty(), "lps not specified");

        for beam in beams {
            for &lps in lpss {
                // TODO: be more graceful about this too
                assert!(lps <= beam, "lps {} greater than beam {}", lps, beam);

                let hls_beam_experiment = HLSBeamExperiment::new(
                    dsrs.to_owned(),
                    beam,
                    beam,
                    lps,
                    extra.clone(),
                    learn_constants,
                    max_arity,
                    1,
                    explore_iter_lim,
                    use_area_extractor,
                    use_delay_extractor,
                    polyhedral_loop_transforms.to_owned(),
                    polyhedral_loop_unroll_validity.to_owned(),
                    with_unroll
                );

                if test_exprs.is_empty() {
                    // We always use Rounds so that we unconditionally run our
                    // plumbing infra, in the case of e.g. nested libs
                    res.push(Box::new(Rounds::new(rounds, hls_beam_experiment)));
                } else {
                    res.push(Box::new(Generalization::new(
                        hls_beam_experiment,
                        test_exprs.to_owned(),
                        rounds,
                    )));
                }
            }
        }

        Self {
            exprs,
            experiments: res,
        }
    }

    /// Runs all experiments in this set
    ///
    /// # Panics
    ///
    /// Panics if a csv cannot be created at the given path, or if any of the
    /// experiments' `run_csv` methods panic.
    pub fn run(self, csv_path: &str) {
        let file = std::fs::File::create(csv_path).unwrap();
        let mut writer: CsvWriter = csv::Writer::from_writer(Box::new(file));

        for experiment in self.experiments {
            experiment.run_csv(self.exprs.clone(), &mut writer);
        }
    }

    pub fn run_test(self, csv_path: &str) {
        let file = std::fs::File::create(csv_path).unwrap();
        let mut writer: CsvWriter = csv::Writer::from_writer(Box::new(file));

        for experiment in self.experiments {
            experiment.test_run(self.exprs.clone(), &mut writer);
        }
    }
}