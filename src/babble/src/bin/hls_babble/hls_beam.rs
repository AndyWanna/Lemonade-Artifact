/* Extraction File that effectviely suppersets Beam
- Will Extend Data Analysis Passes:
    - Namely, constant propogation,
    - Potentially loop bounds analysis
    - Typing eventually?

*/

// Make the Methods in this file general to any lamguage
// So that we can do this on verilog etc eventually

// I suspect its mainly going to be supporting custom analysis pass
// Most of my changes are to do with the propogating cost over my ops - which are lang specifc
// The functions here should be the changes made to the LibSels etc...
// And a type we can inherit in a bin to make custom cost pass for

// const INF : usize = usize::MAX;
const INF: usize = 10000000;

use babble::det::{HashMap, HashSet};
use crate::hw_costs::{
    AreaHardwareCost, DelayHardwareCost, FLOPCost, HWLibLearningCost, NodeLevelCostFunction,
};
use crate::lang::{MLIRLang, MLIROps};

use egg::{
    merge_max, merge_min, merge_option, Analysis, CostFunction, DidMerge, EGraph, Extractor, Id,
    Language, RecExpr,
};
use indexmap::IndexSet;
use itertools::Itertools;
use log::{debug, info, warn};
use nom::lib;
use std::ops::AddAssign;
use std::usize;
use std::{
    cmp::Ordering,
    collections::BinaryHeap,
    fmt::Debug,
    ops::Add,
};

use babble::{
    ast_node::AstNode,
    experiments::LibLearningSupport,
    extract::beam::{display_maybe_expr, LibContext, MaybeExpr, PartialLibCost, CostSet},
    learn::LibId,
    teachable::{BindingExpr, Teachable},
};

type ELang = RecExpr<AstNode<MLIRLang>>;

type ConstFoldingData = Option<i32>; // constant propogation data for eclasses
type LoopNestingData = Option<i32>; // Loop Nest Paramter
type LoopItersData = Option<usize>; // Num Loop Iterations
type ArgOfLibCore = (LibId, Vec<Id>);
// For a `Call` (@): The arg its calling and which lib_id it belongs to
// Vec Builds Upwards to top Call

// Propogates through LibVar: Hence Option ID

type ArgOfLibData = Option<ArgOfLibCore>;
type HW_EGraph = EGraph<AstNode<MLIRLang>, GroupedAnalysis>;

#[derive(Debug, Clone)]
pub struct GroupedAnalysis {
    pub plc: PartialLibCost,
    pub preserve: HashSet<LibId>,
    // Most likely here will have a cost function of aribtrary type that impls cost function
}

impl GroupedAnalysis {
    #[must_use]
    pub fn new(beam_size: usize, inter_beam: usize, lps: usize, offset: usize) -> GroupedAnalysis {
        GroupedAnalysis {
            plc: PartialLibCost::new(beam_size, inter_beam, lps),
            preserve: (0..offset).map(|i| LibId(i)).collect(),
        }
    }
}

impl Default for GroupedAnalysis {
    fn default() -> Self {
        GroupedAnalysis::empty()
    }
}

impl LibLearningSupport for GroupedAnalysis {
    #[must_use]
    fn empty() -> GroupedAnalysis {
        GroupedAnalysis {
            plc: PartialLibCost::empty(),
            preserve: HashSet::default(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JointAnalysisData {
    pub const_folding: ConstFoldingData,
    pub lib_costset: CostSet,
    pub loop_nesting: LoopNestingData,
    pub loop_iterations: LoopItersData,
}


impl Analysis<AstNode<MLIRLang>> for GroupedAnalysis {
    type Data = JointAnalysisData;

    fn merge(&mut self, to: &mut Self::Data, from: Self::Data) -> DidMerge {
        let did_merge_const = merge_option(&mut to.const_folding, from.const_folding, merge_max);
        let did_merge_loop_nest = merge_option(&mut to.loop_nesting, from.loop_nesting, merge_min); // When merging loops of different nested pararms, we will choose to represent with the smaller nest value -> this is to prevent tiling increasing loop depth unnecesarily I think
        let did_merge_loop_iters = merge_option(&mut to.loop_iterations, from.loop_iterations, merge_min); // When merging loops of different nested pararms, we will choose to represent with the smaller nest value -> this is to prevent tiling increasing loop depth unnecesarily I think

        let lib_to = &mut to.lib_costset;
        let lib_from = from.lib_costset.clone();
        let a0 = lib_to.clone();

        // Merging consists of combination, followed by unification and beam
        // pruning.
        // let pre_unify1 = lib_to.set.len();
        // let pre_unify2 = lib_from.set.len();
        // info!("Before Merging");
        // info!("Left : {lib_to:?}");
        // info!("Right : {lib_from:?}");

        lib_to.combine(lib_from.clone());
        // lib_to.unify();

        // let post_unfiy = &lib_to;
        // info!("After merging: {lib_to:?}");

        lib_to.prune(self.plc.beam_size, self.plc.lps);

        // let post_prune = lib_to.set.len();

        // info!("After pruning: {lib_to:?}");

        // info!("Size: {} + {} -> {} -> {}", pre_unify1, pre_unify2, post_unfiy, post_prune );
        // info!("After merge {lib_to:?}");
        // println!("{:?}", to);
        // println!("{} {}", &a0 != to, to != &from);
        // TODO: be more efficient with how we do this
        let did_merge_lib = DidMerge(&a0 != lib_to, lib_to != &lib_from);
        did_merge_const | did_merge_lib | did_merge_loop_nest | did_merge_loop_iters
    }

    fn make(
        &self,
        egraph: &EGraph<AstNode<MLIRLang>, Self>,
        enode: &AstNode<MLIRLang>,
    ) -> Self::Data {

        let id_to_const_data = |i: &Id| &egraph[*i].data.const_folding;
        let id_to_impl_cost = |i: &Id| &egraph[*i].data.lib_costset;
        let id_to_loop_nest = |i: &Id| &egraph[*i].data.loop_nesting;
        let id_to_loop_iter = |i: &Id| &egraph[*i].data.loop_iterations;

        let loop_iterations = match enode.operation().get_op() {
            MLIROps::ForLoop => {
                let for_loop_params = enode.children();

                let lower_bound = egraph[for_loop_params[2]].data.const_folding;
                let upper_bound = egraph[for_loop_params[3]].data.const_folding;
                let step = egraph[for_loop_params[4]].data.const_folding;
                let body = for_loop_params[5];
                
                let body_iters = id_to_loop_iter(&body).unwrap_or(1);

                if let (Some(lb), Some(ub), Some(s)) = (lower_bound, upper_bound, step) {
                    Some((((ub - lb) / s) as usize) * body_iters)
                } else {
                    Some(INF)
                }
            }
            MLIROps::Block => {
                let block_size = enode.children().len();
                Some(block_size)
            }

            _ => {
                match Teachable::as_binding_expr(enode) {
                  Some(BindingExpr::Lambda(_, func )) => *id_to_loop_iter(func),
                  Some(BindingExpr::Lib(id, f, b )) => *id_to_loop_iter(f),
                  _ => None 
                } 
            },
        };

        if let Some(iters) = loop_iterations{
            debug!("Loop Iters : {} - {}", enode.to_string(), iters);
        }

        let const_folding = match enode.operation().get_op() {
            MLIROps::Constant(c) => Some(c),
            MLIROps::Add => {
                let children = enode.args();
                if let Some(constant_child0) = id_to_const_data(&children[0]) {
                    if let Some(constant_child1) = id_to_const_data(&children[1]) {
                        Some(constant_child0 + constant_child1)
                    } else {
                        None
                    }
                } else {
                    None
                }
            }
            MLIROps::Sub => {
                let children = enode.args();
                if let Some(constant_child0) = id_to_const_data(&children[0]) {
                    if let Some(constant_child1) = id_to_const_data(&children[1]) {
                        Some(constant_child0 - constant_child1)
                    } else {
                        None
                    }
                } else {
                    None
                }
            }
            MLIROps::Mult => {
                let children = enode.args();
                if let Some(constant_child0) = id_to_const_data(&children[0]) {
                    if let Some(constant_child1) = id_to_const_data(&children[1]) {
                        Some(constant_child0 * constant_child1)
                    } else {
                        None
                    }
                } else {
                    None
                }
            }
            // SimpleIR::Loop => {
            //     let children = enode.args();
            //     if let Some(lower_bound) = id_to_const_data(&children[0]) {
            //         if let Some(upper_bound) = id_to_const_data(&children[1]) {
            //             if let Some(step) = id_to_const_data(&children[2]) {
            //                 Some(upper_bound - lower_bound / step)
            //             } else {None}
            //         } else {None}
            //     } else {None}
            // }, // The constant representation of a for loop will be the number of iterations
            // SimpleIR::ForLoop => { // This is not acctually useful here, bc we will equate tiled for loops which have different numbers of iters :(
            //     let children = enode.args();
            //         if let Some(lower_bound) = id_to_const_data(&children[1]) {
            //             if let Some(upper_bound) = id_to_const_data(&children[2]) {
            //                 if let Some(step) = id_to_const_data(&children[3]) {
            //                     Some(upper_bound - lower_bound / step)
            //                 } else {None}
            //             } else {None}
            //         } else {None}
            // }, // The constant representation of a for loop will be the number of iterations
            _ => None,
        };

        let lib_costset = match Teachable::as_binding_expr(enode) {
            Some(BindingExpr::Lib(id, f, b)) => {
                // This is a lib binding!
                // cross e1, e2 and introduce a lib!
                let mut e = id_to_impl_cost(b).add_lib(id, id_to_impl_cost(f), self.plc.lps);
                e.unify();
                e.prune(self.plc.beam_size, self.plc.lps);
                e
            }
            Some(_) | None => {
                // This is some other operation of some kind.
                // We test the arity of the function

                if enode.is_empty() {
                    // 0 args. Return intro.
                    CostSet::intro_op()
                } else if enode.args().len() == 1 {
                    // 1 arg. Get child cost set, inc, and return.
                    let mut e = id_to_impl_cost(&enode.args()[0]).clone();
                    e.inc_cost();
                    e
                } else {
                    // 2+ args. Cross/unify time!

                    let mut e = id_to_impl_cost(&enode.args()[0]).clone();

                    for cs in &enode.args()[1..] {
                        e = e.cross(id_to_impl_cost(cs), self.plc.lps);
                        info!("Enode: {enode} with args: {:?}, impl cost: {e:?}", enode.args());
                        // Intermediate prune.
                        e.unify();
                        e.prune(self.plc.inter_beam, self.plc.lps);
                    }


                    e.unify();
                    e.prune(self.plc.beam_size, self.plc.lps);
                    e.inc_cost();
                    e
                }
            }
        };

        let loop_nesting = match enode.operation().get_op() {
            MLIROps::ForLoop => {
                let children = enode.args();
                let loop_body = children[5];
                let body_depth = id_to_loop_nest(&loop_body);
                if let Some(nest_param) = body_depth {
                    Some(nest_param + 1)
                } else {
                    Some(0)
                }
            }
            _ => None,
        };


        JointAnalysisData {
            const_folding,
            lib_costset,
            loop_nesting,
            loop_iterations,
        }
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct MultiObjCost {
    length_cost: usize,
    hw_impl_cost: usize,
    area_cost: usize,
    delay_cost: usize,
}

impl MultiObjCost {
    // type Data = JointAnalysisData;
    const WEIGHTS: [f32; 4] = [0.1, 0.1, 5.0, 1.0];

    #[must_use]
    pub fn new(
        length_cost: usize,
        hw_impl_cost: usize,
        area_cost: usize,
        delay_cost: usize,
    ) -> Self {
        MultiObjCost {
            length_cost,
            hw_impl_cost,
            area_cost,
            delay_cost,
        }
    }

    #[must_use]
    pub fn get_cost(&self) -> f32 {
        // let w_length:f32 = 0.25;
        // let w_hw_impl:f32 = 0.25;
        // let w_area:f32 = 0.25;
        // let w_delay:f32 = 0.25;

        let w_length = Self::WEIGHTS[0];
        let w_hw_impl = Self::WEIGHTS[1];
        let w_area = Self::WEIGHTS[2];
        let w_delay = Self::WEIGHTS[3];

        w_length * (self.length_cost as f32)
            + w_hw_impl * (self.hw_impl_cost as f32)
            + w_area * (self.area_cost as f32)
            + w_delay * (self.delay_cost as f32)
    }

    pub fn combine(&mut self, other: Self) -> &mut Self {
        // self.length_cost = other.length_cost; // this will alw be recomputed on the complete expressions - do not fold
        self.hw_impl_cost = HWLibLearningCost::fold(self.hw_impl_cost, other.hw_impl_cost);
        self.area_cost = AreaHardwareCost::fold(self.area_cost, other.area_cost);
        self.delay_cost = DelayHardwareCost::fold(self.delay_cost, other.delay_cost);
        self
    }

    pub fn add_cost(&mut self, other: Self) -> &mut Self {
        self.hw_impl_cost += other.hw_impl_cost;
        self.area_cost += other.area_cost;
        self.delay_cost += other.delay_cost;
        self
    }

    pub fn true_combine(&mut self, other: Self) -> &mut Self {
        self.length_cost += other.length_cost; // this will alw be recomputed on the complete expressions - do not fold
        self.hw_impl_cost = HWLibLearningCost::fold(self.hw_impl_cost, other.hw_impl_cost);
        self.area_cost = AreaHardwareCost::fold(self.area_cost, other.area_cost);
        self.delay_cost = DelayHardwareCost::fold(self.delay_cost, other.delay_cost);
        self
    }

    pub fn combine_delay(&mut self, other: Self) -> &mut Self {
        self.delay_cost = DelayHardwareCost::fold(self.delay_cost, other.delay_cost);
        self
    }
}

impl PartialEq for MultiObjCost {
    fn eq(&self, other: &Self) -> bool {
        self.get_cost() == other.get_cost()
    }
}

impl Eq for MultiObjCost {}

impl PartialOrd for MultiObjCost {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        self.get_cost().partial_cmp(&other.get_cost())
    }

    fn lt(&self, other: &Self) -> bool {
        self.partial_cmp(other).is_some_and(Ordering::is_lt)
    }

    fn le(&self, other: &Self) -> bool {
        self.partial_cmp(other).is_some_and(Ordering::is_le)
    }

    fn gt(&self, other: &Self) -> bool {
        self.partial_cmp(other).is_some_and(Ordering::is_gt)
    }

    fn ge(&self, other: &Self) -> bool {
        self.partial_cmp(other).is_some_and(Ordering::is_ge)
    }
}

impl Ord for MultiObjCost {
    fn cmp(&self, other: &Self) -> Ordering {
        self.get_cost().total_cmp(&other.get_cost())
    }
}

#[derive(Debug)]
pub struct LibExtractorWithManyCF<'a> {
    /// Remembers the best expression so far for each pair of class id and lib context;
    /// if an entry is absent, we haven't visited this class in this context yet;
    /// if an entry is `None`, it's currently under processing, but we have no results for it yet;
    /// if an entry is `Some(_)`, we have found an expression for it (but it might still be improved).
    memo: HashMap<Id, HashMap<LibContext, (MaybeExpr<MLIRLang>, MultiObjCost)>>,
    /// Current lib context:
    /// contains all lib ids inside whose definitions we are currently extracting.
    lib_context: LibContext,
    /// The egraph to extract from.
    egraph: &'a HW_EGraph,
    /// This is here for pretty debug messages.
    indent: usize,

    lib_learn_extractor: Extractor<'a, HWLibLearningCost<'a>, AstNode<MLIRLang>, GroupedAnalysis>,
    area_hw_extractor:
        Option<Extractor<'a, AreaHardwareCost<'a>, AstNode<MLIRLang>, GroupedAnalysis>>,
    delay_hw_extractor:
        Option<Extractor<'a, DelayHardwareCost<'a>, AstNode<MLIRLang>, GroupedAnalysis>>,
}

impl<'a> LibExtractorWithManyCF<'a> {
    /// Create a lib extractor for the given egraph
    #[must_use]
    pub fn new(egraph: &'a HW_EGraph) -> Self {
        let ll_ex = Extractor::new(egraph, HWLibLearningCost { egraph });
        Self {
            memo: HashMap::default(),
            lib_context: LibContext::new(),
            egraph,
            indent: 0,
            lib_learn_extractor: ll_ex,
            delay_hw_extractor: None,
            area_hw_extractor: None,
        }
    }

    #[must_use]
    pub fn with_area_cost(self) -> Self {
        let area_ex = Extractor::new(
            self.egraph,
            AreaHardwareCost {
                egraph: self.egraph,
            },
        );
        Self {
            area_hw_extractor: Some(area_ex),
            ..self
        }
    }

    #[must_use]
    pub fn with_delay_cost(self) -> Self {
        let delay_ex = Extractor::new(
            self.egraph,
            DelayHardwareCost {
                egraph: self.egraph,
            },
        );
        Self {
            delay_hw_extractor: Some(delay_ex),
            ..self
        }
    }

    /// Get best best expression for `id` in the current lib context.
    fn get_from_memo(&self, id: Id) -> Option<&(MaybeExpr<MLIRLang>, MultiObjCost)> {
        self.memo.get(&id)?.get(&self.lib_context)
    }

    /// Set best best expression for `id` in the current lib context.
    fn insert_into_memo(&mut self, id: Id, val: MaybeExpr<MLIRLang>, cost_val: MultiObjCost) {
        self.memo
            .entry(id)
            .or_default()
            .insert(self.lib_context.clone(), (val, cost_val));
    }

    /// Extract the smallest expression for the eclass `id`.
    /// # Panics
    /// Panics if extraction fails
    /// (this should never happen because the e-graph must contain a non-cyclic expression)
    pub fn best(&mut self, id: Id) -> (ELang, MultiObjCost) {
        // Populate the memo:
        self.extract(id);
        // Get the best expression from the memo:
        let (expr, cost) = self.get_from_memo(id).unwrap().clone();
        (expr.unwrap(), cost)
    }

    /// Expression cost used by this extractor (which is `NoLibCost`)
    fn cost_babble(&self, expr: &ELang) -> usize {
        let mut cost_fn = LeniantProgLengthCost {
            egraph: self.egraph,
        };
        cost_fn.cost_rec(expr)
    }

    fn cost_hw_ll(&self, expr: &AstNode<MLIRLang>) -> usize {
        // if let Some(c) = self.lib_learn_extractor.node_total_cost(expr){
        //     c
        // } else {
        //     println!("I think I should panic!");
        //     0
        // }
        0
    }

    fn cost_area(&mut self, expr: &AstNode<MLIRLang>) -> usize {
        if let Some(ae) = &mut self.area_hw_extractor {
            if let Some(c) = ae.node_total_cost(expr) {
                c
            } else {
                println!("I think I should panic!");
                0
            }
        } else {
            0
        }

        // let mut area_cost_fn = AreaHardwareCost{egraph: self.egraph};
        // area_cost_fn.cost(expr)
    }

    fn cost_delay(&mut self, expr: &AstNode<MLIRLang>) -> usize {
        if let Some(de) = &mut self.delay_hw_extractor {
            if let Some(c) = de.node_total_cost(expr) {
                c
            } else {
                println!("I think I should panic!");
                0
            }
        } else {
            0
        }

        // let mut delay_cost_fn = DelayHardwareCost{egraph: self.egraph};
        // delay_cost_fn.cost(expr)
    }

    fn cost(&mut self, ast_expr: &ELang, true_expr: &AstNode<MLIRLang>) -> MultiObjCost {
        // let babble_cost = self.cost_babble(ast_expr);
        // let area_cost = self.cost_area(true_expr);
        // info!("For RecExpr: {true_expr} / {ast_expr},  Babble Cost: {babble_cost}, Area Cost: {area_cost}");
        // self.cost_babble(ast_expr) + self.cost_area(true_expr)
        // MultiObjCost::new(self.cost_babble(ast_expr), self.cost_hw_ll(true_expr), self.cost_area(true_expr), self.cost_delay(true_expr))
        MultiObjCost::new(
            self.cost_babble(ast_expr),
            self.cost_hw_ll(true_expr),
            self.cost_area(true_expr),
            self.cost_delay(true_expr),
        )
    }

    /// Extract the smallest expression from the eclass id and its descendants
    /// in the current context, storing results in the memo
    fn extract(&mut self, id: Id) {
        self.debug_indented(&format!("extracting eclass {id}"));
        if let Some((res, _val)) = self.get_from_memo(id) {
            // This node has already been visited in this context (either done or under processing)
            self.debug_indented(&format!(
                "visited, memoized value: {}",
                display_maybe_expr(res)
            ));
        } else {
            // Initialize memo with None to prevent infinite recursion in case of cycles in the egraph cost would be inf in this case
            // Start with INF cost
            let inf_cost = MultiObjCost::new(usize::MAX, usize::MAX, usize::MAX, usize::MAX);
            self.insert_into_memo(id, None, inf_cost);
            // Extract a candidate expression from each node
            for node in self.egraph[id].iter() {
                let (children_expr, _children_cost) = self.extract_node(node);
                match children_expr {
                    None => (), // Extraction for this node failed (must be a cycle)
                    Some(cand) => {
                        // Extraction succeeded: check if cand is better than what we have so far
                        // info!("Now working with ID: {id}, Node: {node}, Cand: {cand}");
                        let cand_cost = self.cost(&cand, node);
                        // cand_cost.add_cost(children_cost.unwrap()); // Can unwrap bc if None caught with matching on children_expr
                        let (prev, prev_cost) = self.get_from_memo(id).unwrap();

                        if prev.is_none() || (*prev_cost > cand_cost) {
                            self.debug_indented(&format!(
                                "new best for {id}: {} (cost {} - {:?})",
                                cand.pretty(100),
                                cand_cost.get_cost(),
                                cand_cost,
                            ));
                            // info!("Setting ID{id}: {node} with {cand}, cost {cand_cost}");

                            self.insert_into_memo(id, Some(cand), cand_cost);
                        } else {
                            self.debug_indented(&format!(
                                "Worse than existing for {id}: {} (cost {} - {:?}), (prev cost {} - {:?})",
                                cand.pretty(100),
                                cand_cost.get_cost(),
                                cand_cost,
                                prev_cost.get_cost(),
                                prev_cost,
                            ));
                        }
                        // }
                    }
                }
            }
        }
    }

    /// Extract the smallest expression from `node`.
    fn extract_node(
        &mut self,
        node: &AstNode<MLIRLang>,
    ) -> (MaybeExpr<MLIRLang>, Option<MultiObjCost>) {
        self.debug_indented(&format!("extracting node {node:?}"));
        if let Some(BindingExpr::Lib(lid, _, _)) = node.as_binding_expr() {
            if self.lib_context.contains(lid) {
                // This node is a definition of one of the libs, whose definition we are currently extracting:
                // do not go down this road since it leads to lib definitions using themselves
                self.debug_indented(&format!("encountered banned lib: {lid}"));
                return (None, None);
            }
        }
        // Otherwise: extract all children
        let mut child_indexes = vec![];
        self.extract_children(node, 0, vec![], MultiObjCost::default(), &mut child_indexes)
    }

    /// Process the children of `node` starting from index `current`
    /// and accumulate results in `partial expr`;
    /// `child_indexes` stores the indexes of already processed children within `partial_expr`,
    /// so that we can use them in the `AstNode` at the end.
    fn extract_children(
        &mut self,
        node: &AstNode<MLIRLang>,
        current: usize,
        mut partial_expr: Vec<AstNode<MLIRLang>>,
        mut cost_of_children: MultiObjCost,
        child_indexes: &mut Vec<usize>,
    ) -> (MaybeExpr<MLIRLang>, Option<MultiObjCost>) {
        if current == node.children().len() {
            // Done with children: add ourselves to the partial expression and return
            let child_ids: Vec<Id> = child_indexes.iter().map(|x| (*x).into()).collect();
            let root = AstNode::new(node.operation().clone(), child_ids);
            partial_expr.push(root);
            (Some(partial_expr.into()), Some(cost_of_children))
        } else {
            // If this is the first child of a lib node (i.e. lib definition) add this lib to the context:
            let old_lib_context = self.lib_context.clone();
            if let Some(BindingExpr::Lib(lid, _, _)) = node.as_binding_expr() {
                if current == 0 {
                    // self.debug_indented(&format!(
                    //     "processing first child of {node:?}, adding {lid} to context"
                    // ));
                    // debug!("Processing with Lib Context: {lid}, Node: {node:?}");
                    self.lib_context.add(lid);
                }
            }

            // Process the current child
            let child = &node.children()[current];
            self.indent += 1;
            self.extract(*child);
            self.indent -= 1;
            // We need to get the result before restoring the context
            let (child_res, cost_of_child) = self.get_from_memo(*child).unwrap().clone();
            // Restore lib context
            self.lib_context = old_lib_context;

            match child_res {
                None => (None, None), // Failed to extract a child, so the extraction of this node fails
                Some(expr) => {
                    // We need to clone the expr because we're going to mutate it (offset child indexes),
                    // and we don't want it to affect the memo result for child.
                    let mut new_expr = expr.as_ref().to_vec();
                    for n in &mut new_expr {
                        // Increment all indexes inside `n` by the current expression length;
                        // this is needed to make a well-formed `RecExpr`
                        Self::offset_children(n, partial_expr.len());
                    }
                    partial_expr.extend(new_expr);
                    cost_of_children.combine_delay(cost_of_child); // we are recomputing the cost this time ...
                    child_indexes.push(partial_expr.len() - 1);
                    self.extract_children(
                        node,
                        current + 1,
                        partial_expr,
                        cost_of_children,
                        child_indexes,
                    )
                }
            }
        }
    }

    /// Add `offset` to all children of `node`
    fn offset_children(node: &mut AstNode<MLIRLang>, offset: usize) {
        for child in node.children_mut() {
            let child_index: usize = (*child).into();
            *child = (child_index + offset).into();
        }
    }

    /// Print a debug message with the current indentation
    /// TODO: this should be a macro
    fn debug_indented(&self, msg: &str) {
        debug!("{:indent$}{msg}", "", indent = 2 * self.indent);
    }
}

/// Cost function that ignores library definitions but accounts for Area of implemented hardware
/// What this means is ignores the Fdef chain <- which is provided via the anaylsis data chain 'partialLibCost, `CostSet`'
#[derive(Debug, Clone, Copy)]
pub struct LeniantProgLengthCost<'a> {
    pub egraph: &'a HW_EGraph,
}

impl CostFunction<AstNode<MLIRLang>> for LeniantProgLengthCost<'_> {
    type Cost = usize;

    fn cost<C>(&mut self, enode: &AstNode<MLIRLang>, mut costs: C) -> Self::Cost
    where
        C: FnMut(Id) -> Self::Cost,
    {
        // debug!("Calling NoLibCost");
        match enode.as_binding_expr() {
            Some(BindingExpr::Lib(_, _, body)) => {
                costs(*body) // Just Propogate Cost, Dont add the LibCall Node Itself
            }
            Some(BindingExpr::Apply(func, arg)) => {
                costs(*func) + costs(*arg) // Just Propogate Cost, Dont add the Apply Node itself
            }
            Some(BindingExpr::Lambda(_, body)) => {
                costs(*body) // Just Propogate Cost, Dont add the FN Node Itself
            }
            // Some(BindingExpr::LibVar(_lib_id)) => 0, // No cost to this lib id
            _ => {
                match enode.operation().get_op() {
                    MLIROps::ForLoop => {
                        let body = enode.args().last().unwrap(); // Can guarantee args are not empty
                        1 + costs(*body)
                    }

                    MLIROps::Load
                    | MLIROps::Load2D
                    | MLIROps::Load3D
                    | MLIROps::Load4D
                    | MLIROps::Store
                    | MLIROps::Store2D
                    | MLIROps::Store3D
                    | MLIROps::Store4D => {
                        enode.fold(2, |sum, id| sum + costs(id)) // Dont Add Length For Load/Load2D/Load3D/Load4D/Store/Store2D/Store3D/Store4D
                    }

                    // MLIROps::Block => {enode.fold(0, |sum, id| sum + costs(id))}
                    _ => enode.fold(1, |sum, id| sum + costs(id)), // Might use this later to implement a proper area cost function in additon to the lib cost stuff
                }
            }
        }
    }
}
