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


const INF: usize = 10000000;

use crate::hw_costs::*;
use crate::lang::SimpleIR;

use egg::{
    merge_max, merge_min, merge_option, Analysis, CostFunction, DidMerge, EGraph, Extractor, Id,
    Language, RecExpr,
};
use itertools::Itertools;
use log::{debug, info};
use ron::de;
use std::{
    cmp::{Ordering, max},
    collections::{BinaryHeap, HashMap},
    fmt::Debug,
    ops::{Add, Mul},
};

use babble::{
    ast_node::{Arity, AstNode},
    experiments::LibLearningSupport,
    extract::beam::*,
    learn::LibId,
    teachable::{BindingExpr, Teachable},
};

type ConstFoldingData = Option<i32>; // constant propogation data for eclasses
type LoopNestingData = Option<i32>; // Loop Nest Paramter
type LoopItersData = Option<usize>; // Num Loop Iterations
type HW_EGraph = EGraph<AstNode<SimpleIR>, GroupedAnalysis>;

/*
for () { // LoopNestParam = 2
    for () { // LoopNestParam = 1
        for () { // LoopNestParam = 0
            ... // LoopNestParam = None
        }
    }
}
*/

#[derive(Clone, Copy)]
pub struct MultiLibCost {
    lib_cost: usize,
    area_cost: usize,
    delay_cost: usize,
}

impl Debug for MultiLibCost {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "lc: {}, area: {}", self.lib_cost, self.area_cost)
    }
}

impl MultiLibCost {
    // type Data = JointAnalysisData;

    pub fn new(lib_cost: usize, area_cost: usize, delay_cost: usize) -> Self {
        MultiLibCost {
            lib_cost,
            area_cost,
            delay_cost,
        }
    }

    pub fn combine(&mut self, other: Self) -> &mut Self {
        // self.length_cost = other.length_cost; // this will alw be recomputed on the complete expressions - do not fold
        self.lib_cost = self.lib_cost + other.lib_cost;
        self.area_cost = AreaHardwareCost::fold(self.area_cost, other.area_cost);
        self.delay_cost = DelayHardwareCost::fold(self.delay_cost, other.delay_cost);
        self
    }

    pub fn add_cost(&mut self, other: Self) -> &mut Self {
        self.lib_cost = self.lib_cost + other.lib_cost;
        self.area_cost = self.area_cost + other.area_cost;
        self.delay_cost = self.delay_cost + other.delay_cost;
        self
    }
}

// impl Add<MultiObjCost> for MultiObjCost {
//     type Output = MultiObjCost;

//     fn add(self, _rhs: MultiObjCost) -> MultiObjCost {
//         lib = self.hw_impl_cost + _rhs.hw_impl_cost;
//         area = self.area_cost + _rhs.area_cost;
//         delay = self.delay_cost + _rhs.delay_cost;
//         MultiObjCost { length_cost: self.length_cost, hw_impl_cost: lib, area_cost: (), delay_cost: () }
//     }
// }

impl Default for MultiLibCost {
    fn default() -> Self {
        Self {
            lib_cost: 0,
            area_cost: 0,
            delay_cost: 0,
        }
    }
}

impl PartialEq for MultiLibCost {
    fn eq(&self, other: &Self) -> bool {
        self.lib_cost == other.lib_cost
    }
}

impl Eq for MultiLibCost {}

impl PartialOrd for MultiLibCost {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        self.lib_cost.partial_cmp(&other.lib_cost)
    }
}

impl Ord for MultiLibCost {
    fn cmp(&self, other: &Self) -> Ordering {
        self.lib_cost.cmp(&other.lib_cost)
    }
}

/// A `LibSel` is a selection of library functions, paired with two
/// corresponding cost values: the cost of the expression without the library
/// functions, and the cost of the library functions themselves
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct HWLibSel {
    // We place this first so that it has prio in the Ord impl
    pub expr_cost: usize,
    // Memoized expr_cost + sum({ l.1 for l in libs })
    pub full_cost: usize,

    // The Area/Delay Cost of a Lib Implementation - Needed to adress the CSE Cost of Functions outside of just lib_related costs.
    pub expr_area_cost: usize,
    pub expr_delay_cost: usize,

    // The Corresponding full cost
    pub full_area_cost: usize,
    pub full_delay_cost: usize,

    pub libs: Vec<(LibId, MultiLibCost, usize)>, // this usize is the number of time the lib is used in the expression
}

impl Debug for HWLibSel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "HWSel(expr:{}, full:{}, libs:{:?})",
            self.expr_cost, self.full_cost, self.libs
        )
    }
}

impl HWLibSel {
    pub fn intro_op() -> HWLibSel {
        HWLibSel {
            libs: Vec::new(),
            expr_cost: 1,
            full_cost: 1,

            expr_area_cost: 0,
            expr_delay_cost: 0,

            full_area_cost: 0,
            full_delay_cost: 0,
        }
    }

    pub fn zero_op() -> HWLibSel {
        HWLibSel {
            libs: Vec::new(),
            expr_cost: 0,
            full_cost: 0,

            expr_area_cost: 0,
            expr_delay_cost: 0,

            full_area_cost: 0,
            full_delay_cost: 0,
        }
    }

    pub fn set_area_cost(&mut self, area_cost: usize) {
        self.expr_area_cost = area_cost;
        self.full_area_cost = area_cost;
    }

    pub fn set_delay_cost(&mut self, delay_cost: usize) {
        self.expr_delay_cost = delay_cost;
        self.full_delay_cost = delay_cost;
    }

    /// Combines two `LibSel`s. Unions the lib sets, adds
    /// the expr
    #[must_use]
    pub fn combine(&self, other: &HWLibSel, lps: usize) -> Option<HWLibSel> {
        let mut res = self.clone();

        for (k, v, n) in &other.libs {
            match res.libs.binary_search_by_key(k, |(id, _, _)| *id) {
                Ok(ix) => {
                    // info!("OK: {k}");
                    if v < &res.libs[ix].1 {
                        res.full_cost -= res.libs[ix].1.lib_cost;
                        res.full_area_cost -= res.libs[ix].1.area_cost;
                        // I dont think there is anything to do with delay cost due to max propogation?
                        res.libs[ix].1 = *v;
                    }
                    res.libs[ix].2 += n;
                }
                Err(ix) => {
                    // info!("Err: {k}");
                    res.full_cost += (*v).lib_cost;
                    res.full_area_cost += (*v).area_cost;
                    res.full_delay_cost =
                        DelayHardwareCost::fold((*v).delay_cost, res.full_delay_cost);
                    res.libs.insert(ix, (*k, *v, *n));
                    if res.libs.len() > lps {
                        return None;
                    }
                }
            }
        }

        res.expr_cost = self.expr_cost + other.expr_cost;
        res.full_cost += other.expr_cost;

        res.expr_area_cost = AreaHardwareCost::fold(self.expr_area_cost, other.expr_area_cost);
        res.expr_delay_cost = DelayHardwareCost::fold(self.expr_area_cost, other.expr_area_cost);

        // info!("Returning: {res:?}");

        Some(res)
    }

    // pub fn free_combine(&self, other: &HWLibSel, lps: usize) -> Option<HWLibSel> {
    //     let mut res = self.clone();

    //     for (k, v) in &other.libs {
    //         match res.libs.binary_search_by_key(k, |(id, _)| *id) {
    //             Ok(ix) => {
    //                 if v < &res.libs[ix].1 {
    //                     res.full_cost -= res.libs[ix].1.lib_cost;
    //                     res.full_area_cost -= res.libs[ix].1.area_cost;
    //                     // I dont think there is anything to do with delay cost due to max propogation?
    //                     res.libs[ix].1 = *v;
    //                 }
    //             }
    //             Err(ix) => {
    //                 res.full_cost += (*v).lib_cost;
    //                 res.full_area_cost += (*v).area_cost;
    //                 res.full_delay_cost = DelayHardwareCost::fold((*v).delay_cost, res.full_delay_cost);
    //                 res.libs.insert(ix, (*k, *v));
    //                 if res.libs.len() > lps {
    //                     return None;
    //                 }
    //             }
    //         }
    //     }

    //     // I think it might be ideal to do only one of these --- which??
    //     // res.expr_cost = self.expr_cost + other.expr_cost;
    //     // res.full_cost += other.expr_cost;

    //     Some(res)
    // }

    #[must_use]
    pub fn add_lib(&self, lib: LibId, cost: &HWLibSel, lps: usize) -> Option<HWLibSel> {
        let mut res = self.clone();

        let v = cost.expr_cost; // will not pay the + 1; // +1 for the lib node, which you also have to pay for if you use the lib
        let a = cost.expr_area_cost;
        let d = cost.expr_delay_cost;
        // let usage = cost.libs[2]

        let mut full_cost = res.full_cost;
        let mut full_area_cost = res.full_area_cost;
        let mut full_delay_cost = res.full_delay_cost;

        // Add all nested libs that the lib uses, then add the lib itself.
        for (nested_lib, v, n) in &cost.libs {
            let nested_lib = *nested_lib;
            let v = *v;
            let n = *n;

            match res.libs.binary_search_by_key(&nested_lib, |(id, _, _)| *id) {
                Ok(ix) => {
                    if v < res.libs[ix].1 {
                        full_cost -= res.libs[ix].1.lib_cost;
                        full_area_cost -= res.libs[ix].1.area_cost;
                        // I dont think there is anything to do with delay cost due to max propogation?
                        res.libs[ix].1 = v;
                    }
                    // res.libs[ix].2 += n;
                }
                Err(ix) => {
                    full_cost += v.lib_cost;
                    full_area_cost += v.area_cost;
                    full_delay_cost = DelayHardwareCost::fold(v.delay_cost, full_delay_cost);
                    res.libs.insert(ix, (nested_lib, v, n));
                    if res.libs.len() > lps {
                        return None;
                    }
                }
            }
        }

        match res.libs.binary_search_by_key(&lib, |(id, _, _)| *id) {
            Ok(ix) => {
                if v < res.libs[ix].1.lib_cost {
                    full_cost -= res.libs[ix].1.lib_cost;
                    full_area_cost -= res.libs[ix].1.area_cost;
                    // I dont think there is anything to do with delay cost due to max propogation?
                    res.libs[ix].1.lib_cost = v;
                    // res.libs[ix].2 = 1;
                }
            }

            Err(ix) => {
                full_cost += v;
                full_area_cost += a;
                full_delay_cost += d;

                let lib_cost = MultiLibCost::new(v, a, d);

                res.libs.insert(ix, (lib, lib_cost, 1));
                if res.libs.len() > lps {
                    return None;
                }
            }
        }

        res.full_cost = full_cost;
        res.full_area_cost = full_area_cost;
        res.full_delay_cost = full_delay_cost;

        Some(res)
    }

    pub fn inc_cost(&mut self) {
        self.expr_cost += 1;
        self.full_cost += 1;
    }

    pub fn add_cost(&mut self, val: usize) {
        self.expr_cost += val;
        self.full_cost += val;
    }

    pub fn add_area(&mut self, area_cost: usize) {
        self.expr_area_cost += area_cost;
        self.full_area_cost += area_cost;
    }

    pub fn add_delay(&mut self, delay_cost: usize) {
        self.expr_delay_cost += delay_cost;
        self.full_delay_cost += delay_cost;
    }

    /// O(n) subset check
    #[must_use]
    pub fn is_subset(&self, other: &HWLibSel) -> bool {
        let mut oix = 0;

        // For every element in this LibSel, we want to see
        // if it exists in other.
        'outer: for (lib, _, _) in &self.libs {
            loop {
                // If oix is beyond the length of other, return false.
                if oix >= other.libs.len() {
                    return false;
                }

                match &other.libs[oix].0.cmp(lib) {
                    Ordering::Less => {
                        // Increment oix by default
                        oix += 1;
                    }
                    Ordering::Equal => {
                        // If other[oix] is equal to lib, continue in the outer loop and increment oix
                        oix += 1;
                        continue 'outer;
                    }
                    Ordering::Greater => {
                        // Otherwise if it's larger, there was no element equal. Not subset, ret false.
                        return false;
                    }
                }
            }
        }

        // We made it! ret true
        true
    }
}

/// A wrapper around `LibSel`s that orders based on their full cost.
#[derive(Debug, Clone, PartialEq, Eq)]
struct HWLibSelFC(pub(crate) HWLibSel);

impl PartialOrd for HWLibSelFC {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        let mut r = self.0.full_cost.cmp(&other.0.full_cost);
        if !r.is_eq() {
            return Some(r);
        }

        r = self.0.expr_cost.cmp(&other.0.expr_cost);
        if !r.is_eq() {
            return Some(r);
        }

        Some(self.0.libs.cmp(&other.0.libs))
    }
}

impl Ord for HWLibSelFC {
    fn cmp(&self, other: &Self) -> Ordering {
        self.partial_cmp(other).unwrap()
    }
}

/// A `CostSet` is a set of pairs; each pair contains a set of library
/// functions paired with the cost of the current expression/eclass
/// without the lib fns, and the cost of the lib fns themselves.
#[derive(Clone, PartialEq, Eq)]
pub struct HWCostSet {
    /// The set of library selections and their associated costs.
    /// Invariant: sorted in ascending order of `expr_cost`, except during
    /// pruning, when it's sorted in order of `full_cost`.
    pub set: Vec<HWLibSel>,
}

impl Debug for HWCostSet {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "set: {:?}", self.set)
    }
}

impl HWCostSet {
    /// Creates a `CostSet` corresponding to introducing a nullary operation.
    /// This will always have the value [{} -> (1, 1)].
    pub fn intro_op() -> HWCostSet {
        let mut set = Vec::with_capacity(10);
        set.push(HWLibSel::intro_op());
        HWCostSet { set }
    }

    pub fn zero_op() -> HWCostSet {
        let mut set = Vec::with_capacity(10);
        set.push(HWLibSel::zero_op());
        HWCostSet { set }
    }

    pub fn hw_op(area_cost: usize, delay_cost: usize, zero_op: bool) -> HWCostSet {
        let mut set = Vec::with_capacity(10);
        let mut lib_set;
        if zero_op {
            lib_set = HWLibSel::zero_op();
        } else {
            lib_set = HWLibSel::intro_op();
        }
        lib_set.set_area_cost(area_cost);
        lib_set.set_delay_cost(delay_cost);

        set.push(lib_set);
        HWCostSet { set }
    }

    /// Crosses over two `CostSet`s.
    /// This is essentially a Cartesian product between two `CostSet`s (e.g. if
    /// each `CostSet` corresponds to an argument of a node) such that paired
    /// `LibSel`s have their libraries combined and costs added.
    #[must_use]
    pub fn cross(&self, other: &HWCostSet, lps: usize) -> HWCostSet {
        let mut set = Vec::new();

        for ls1 in &self.set {
            for ls2 in &other.set {
                match ls1.combine(ls2, lps) {
                    None => continue,
                    Some(ls) => {
                        if let Err(pos) = set.binary_search(&ls) {
                            set.insert(pos, ls);
                        }
                    }
                }
            }
        }

        HWCostSet { set }
    }

    /// Combines two `CostSets` by unioning them together.
    /// Used for e.g. different `ENodes` of an `EClass`.
    pub fn combine(&mut self, other: HWCostSet) {
        // println!("combine");
        let mut cix = 0;

        for elem in other.set {
            while cix < self.set.len() && elem >= self.set[cix] {
                cix += 1;
            } // Nadia: can't this be done with a binary search?

            self.set.insert(cix, elem);
            cix += 1;
        }
    }

    /// Performs trivial partial order reduction: if `CostSet` A contains a superset
    /// of the libs of another `CostSet` B, and A has a higher `expr_cost` than B, remove A.
    pub fn unify(&mut self) {
        // println!("unify");
        let mut i = 0;

        while i < self.set.len() {
            let mut j = i + 1;

            while j < self.set.len() {
                let ls1 = &self.set[i];
                let ls2 = &self.set[j];

                if ls1.is_subset(ls2) {
                    self.set.remove(j);
                } else {
                    j += 1;
                }
            }
            i += 1;
        }
    }

    /// Increments the expr and full cost of every `LibSel` in this `CostSet`.
    /// This is done if we e.g. cross all the args of a node, then have to add
    /// the node itself to the cost.
    pub fn inc_cost(&mut self) {
        // println!("inc_cost");
        for ls in &mut self.set {
            ls.inc_cost();
        }
    }

    /// Increments the expr and full cost of every `LibSel` in this `CostSet`.
    /// This is done if we e.g. cross all the args of a node, then have to add
    /// the node itself to the cost.
    pub fn add_cost(&mut self, val: usize) {
        // println!("inc_cost");
        for ls in &mut self.set {
            ls.add_cost(val);
        }
    }

    /// Scale the expr and full cost of every `LibSel` in this `CostSet`
    pub fn scale_cost(&mut self, scale: usize, with_multi_penalty: bool) {
        if scale == 0 {
            panic!("Should Not be trying to scale by 0!")
        }

        if scale >= INF {
            self.add_cost(INF);
        }

        for ls in &mut self.set {
            // let cost_of_expr = ls.expr_cost;
            let cost_of_expr = ls.full_cost;
            let cost_of_libs = ls
                .libs
                .iter()
                .map(|(_, cost, u)| cost.lib_cost * (u - 1))
                .sum::<usize>();

            // let scaled_cost = (ls.full_cost) * (scale - 1);

            let scaled_cost = (cost_of_expr) * (scale - 1) // -1 to as we add to the existing
            + (cost_of_libs * scale) * (with_multi_penalty as usize); // if with_multi_penalty add this cost accounting for multiple uses of the lib in the loop body

            ls.add_cost(scaled_cost); // effectively the expr and full cost now account for n * cost
        }
    }

    pub fn add_area_cost(&mut self, val: usize) {
        for ls in &mut self.set {
            ls.add_area(val);
        }
    }

    pub fn add_delay_cost(&mut self, val: usize) {
        for ls in &mut self.set {
            ls.add_delay(val);
        }
    }

    #[must_use]
    pub fn add_lib(&self, lib: LibId, cost: &HWCostSet, lps: usize) -> HWCostSet {
        // println!("add_lib");
        // To add a lib, we do a modified cross.
        let mut set = Vec::new();

        for ls1 in &cost.set {
            if ls1.libs.iter().any(|l| l.0 == lib) {
                // If this libsel contains the lib we are defining,
                // we can't use in in the definition.
                continue;
            }
            for ls2 in &self.set {
                match ls2.add_lib(lib, ls1, lps) {
                    None => continue,
                    Some(ls) => {
                        if let Err(pos) = set.binary_search(&ls) {
                            set.insert(pos, ls);
                        }
                    }
                }
            }
        }

        HWCostSet { set }
    }

    /// prune takes care of two different tasks to reduce the number
    /// of functions in a `LibSel`:
    ///
    /// - If we have an lps limit, we remove anything that has more fns
    ///   than we allow in a `LibSel`
    /// - Then, if we still have too many `LibSel`s, we prune based on
    ///   beam size.
    ///
    /// Our pruning strategy preserves n `LibSel`s per # of libs, where
    /// n is the beam size. In other words, we preserve n `LibSel`s with
    /// 0 libs, n `LibSel`s with 1 lib, etc.
    pub fn prune(&mut self, n: usize, lps: usize) {
        use std::cmp::Reverse;

        let old_set = std::mem::take(&mut self.set);

        // First, we create a table from # of libs to a list of LibSels
        let mut table: HashMap<usize, BinaryHeap<Reverse<HWLibSelFC>>> = HashMap::new();

        // We then iterate over all of the LibSels in this set
        for ls in old_set {
            let num_libs = ls.libs.len();

            // We don't need to do this anymore, because this is happening in cross:
            // If lps is set, if num_libs > lps, give up immediately
            // if num_libs > lps {
            //     panic!("LibSels that are too large should have been filtered out by cross!");
            // }

            let h = table.entry(num_libs).or_insert_with(BinaryHeap::new);

            h.push(Reverse(HWLibSelFC(ls)));
        }

        // From our table, recombine into a sorted vector
        let mut set = Vec::new();
        let beams_per_size = std::cmp::max(1, n / lps);

        for (_sz, mut h) in table {
            // Take the first n items from the heap
            let mut i = 0;
            while i < beams_per_size {
                if let Some(ls) = h.pop() {
                    let ls = ls.0 .0;

                    if let Err(pos) = set.binary_search(&ls) {
                        set.insert(pos, ls);
                    }

                    i += 1;
                } else {
                    break;
                }
            }
        }

        self.set = set;
    }

    pub fn unify2(&mut self) {
        // println!("unify");
        let mut i = 0;

        while i < self.set.len() {
            let mut j = i + 1;

            while j < self.set.len() {
                let ls1 = &self.set[i];
                let ls2 = &self.set[j];

                if ls2.is_subset(ls1) {
                    self.set.remove(j);
                } else {
                    j += 1;
                }
            }
            i += 1;
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct GroupedAnalysis {
    pub plc: PartialLibCost,
    // Most likely here will have a cost function of aribtrary type that impls cost function
}

impl GroupedAnalysis {
    #[must_use]
    pub fn new(beam_size: usize, inter_beam: usize, lps: usize) -> GroupedAnalysis {
        GroupedAnalysis {
            plc: PartialLibCost::new(beam_size, inter_beam, lps),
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
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JointAnalysisData {
    pub const_folding: ConstFoldingData,
    pub lib_costset: HWCostSet,
    pub loop_nesting: LoopNestingData,
    pub loop_iterations: LoopItersData,
}

// Check if an id is a for loop scope param i.e. the name or iterator
fn is_for_scoped_var_id(egraph: &EGraph<AstNode<SimpleIR>, GroupedAnalysis>, var: Id) -> bool {
    for (p, _parent_id) in egraph[var].parents() {
    if matches!(p.operation(), SimpleIR::ForLoop) {
            // check if this node has a parent that is a for loop
            let for_children = p.args();
            let for_name = for_children[0];
            let for_iter = for_children[1];

            if (var == for_name) | (var == for_iter) {
                // The scoped (for loop dep vars) are the name or the iterator
                return true;
            }
        }
    }
    false
}

// number of out of scoped vars.
// Out of scope will be detemrine as any args which depend on loop names that are args

fn get_out_of_scope_vars(egraph: &EGraph<AstNode<SimpleIR>, GroupedAnalysis>, arg_call: Id, _lib_id: LibId) -> usize {
    // get all args
    let mut arg_id = arg_call;
    let mut args_list = Vec::new();
    let mut for_iters_count = HashMap::new();


    while !egraph[arg_id].nodes.iter().any(|n| matches!(n.operation(), SimpleIR::LibVar(_m_lib_id))) {
        let arg_call = &egraph[arg_id].nodes[0]; // assume arg calls will only be 1 @ node; // might need to first filters args then idx
        match Teachable::as_binding_expr(arg_call) {
            Some(BindingExpr::Apply(&func, &arg)) => {
                args_list.push(arg);
                arg_id = func;
            },
            _ => panic!("Should only find Arg Calls!")
        }
    }

    // From the Args find which are loop names - and keep track of their iterators.
    for &arg in args_list.iter() {
        for (p, _parent_id) in egraph[arg].parents() {
            if matches!(p.operation(), SimpleIR::ForLoop) {
                // check if this node has a parent that is a for loop
                let for_children = p.args();
                let for_name = for_children[0];
                let for_iter = for_children[1];

                if arg == for_name {
                    // Initialize baseline usage to 1 (baseline means 'present but not additionally used')
                    for_iters_count.insert(for_iter, 0);
                }
            }
        }
    }

    // compare each the children of each arg to find out if it uses the bound loop iters
    for &arg in args_list.iter() {
        let arg_children = egraph.get_all_child_ids(arg);
        for unique_child in arg_children {
            // If this child corresponds to a tracked loop iterator, increment its usage count
            if let Some(v) = for_iters_count.get_mut(&unique_child) {
                *v += 1;
            }
        }
    }
    // Total extra uses across all iterators beyond baseline 1 each.
    // Baseline definition: a value count of 1 means the iterator was only bound, not additionally used.
    let mut total_excess: usize = 0;
    for &uses in for_iters_count.values() {
        if uses > 1 {
            total_excess += uses - 1;
        }
    }
    total_excess
}
// if the function is a for loop return the scale of the for loop 
// if nested loops args are n x m x k? or just first?

// Check if an id is a for loop scope param i.e. the name or iterator
// fn is_for_iter_var_id(egraph: &EGraph<AstNode<SimpleIR>, GroupedAnalysis>, var: Id) -> bool {
//     let all_children = egraph.get_child_ids(var);

//     for child_id in all_children {
//         for (p, _parent_id) in egraph[child_id].parents() {
//             if matches!(p.operation(), SimpleIR::ForLoop) {
//                 // check if this node has a parent that is a for loop
//                 let for_children = p.args();
//                 let for_name = for_children[0];
//                 let for_iter = for_children[1];
    
//                 if (child_id == for_iter) {
//                     // The scoped (for loop dep vars) are the name or the iterator
//                     return true;
//                 }
//             }
//         }
//     }
//     false
// }

// fn out_of_scope_var_id(egraph: &EGraph<AstNode<SimpleIR>, GroupedAnalysis>, var: Id) -> bool {
//     let all_parents = egraph.get_all_ancestors(var);

//     // Collect iterators of all ancestor for-loops into a set for fast lookup
//     let parent_loop_iterators: std::collections::HashSet<Id> = all_parents
//         .iter()
//         .filter_map(|p| {
//             if matches!(p.operation(), SimpleIR::ForLoop) {
//                 let for_children = p.args();
//                 let for_iter = for_children[1];
//                 Some(for_iter)
//             } else {
//                 None
//             }
//         })
//         .collect();

//     let mut all_children = egraph.get_all_child_ids(var);
//     all_children.remove(&var);

//     // If any child depends on a parent loop iterator, it's in scope
//     if all_children
//         .iter()
//         .any(|child| parent_loop_iterators.contains(child))
//     {
//         return true;
//     }

//     false
// }

impl Analysis<AstNode<SimpleIR>> for GroupedAnalysis {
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
        egraph: &EGraph<AstNode<SimpleIR>, Self>,
        enode: &AstNode<SimpleIR>,
    ) -> Self::Data {
        let id_to_const_data = |i: &Id| &egraph[*i].data.const_folding;
        let id_to_hw_impl_cost = |i: &Id| &egraph[*i].data.lib_costset;
        let id_to_loop_nest = |i: &Id| &egraph[*i].data.loop_nesting;
        let id_to_loop_iter = |i: &Id| &egraph[*i].data.loop_iterations;

        let lib_learn_cost = HWLibLearningCost { egraph };
        let area_cost_fn = AreaHardwareCost { egraph };
        let delay_cost_fn = DelayHardwareCost { egraph };

        let loop_iterations = match enode.operation() {
            SimpleIR::ForLoop => {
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
            SimpleIR::Block => {
                let block_size = enode.children().len();
                Some(block_size)
            }

            _ => {
                match Teachable::as_binding_expr(enode) {
                  Some(BindingExpr::Lambda(func )) => *id_to_loop_iter(func),
                  Some(BindingExpr::Lib(id, f, b )) => *id_to_loop_iter(f),
                  _ => None 
                } 
            },
        };

        if let Some(iters) = loop_iterations{
            debug!("Loop Iters : {} - {}", enode.to_string(), iters);
        }

        let const_folding = match enode.operation() {
            SimpleIR::Constant(c) => Some(*c),
            SimpleIR::Add => {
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
            SimpleIR::Sub => {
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
            SimpleIR::Mult => {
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
                
                // check understanding:

                // This should happen
                // println!("For lib {id}: Body has - {:?}, Adding {:?}", id_to_hw_impl_cost(b), id_to_hw_impl_cost(f));
                
                // cost of body needs to be scaled by iter
                let mut body = id_to_hw_impl_cost(b).to_owned();
                
                let num_out_of_scope_cost = get_out_of_scope_vars(egraph, *b, id);
                let out_of_scope_penalty = num_out_of_scope_cost * 100; // no out of scope penalty if 0 or 1 args use an out of scope var;
                body.add_cost(out_of_scope_penalty);
                
                // I believe this should be adressed by the out of scope penalty
                info!("LibId: {id} Loop Iterations : {loop_iterations:?}");
                let fn_iters = loop_iterations.map(|s| (s as f32 * 0.5).ceil() as usize).unwrap_or(1); // if no iters than jjust 1
                body.scale_cost(fn_iters, false);

                let mut e = body.add_lib(id, id_to_hw_impl_cost(f), self.plc.lps); // I think this one should be free is anything
                // e.scale_cost(fn_iters as usize);
                
                e.unify();
                e.prune(self.plc.beam_size, self.plc.lps);

                // println!("After Unify + Prune {:?} ", e);

                e
            }
            Some(BindingExpr::Apply(func, arg )) => {
                // This is a function application!
                // cross e1, e2 and introduce a lib!
                // Do not increment cost here, because we are not adding a cost-full node. // 90% certain I need to undo this
                // let mut e = id_to_hw_impl_cost(func).free_cross(id_to_hw_impl_cost(arg), self.plc.lps); // we need to make a cross func here which does not propogate cost of the children
                let mut e = id_to_hw_impl_cost(func).cross(id_to_hw_impl_cost(arg), self.plc.lps); // The apply should propogate children not application
                
                e.unify();
                e.prune(self.plc.inter_beam, self.plc.lps);
                // e.inc_cost(); // Think we should do this bc the apply shouldnt be completely free // more args bad!

                if !is_for_scoped_var_id(egraph, *arg) && id_to_const_data(arg).is_none(){ // constant argumnets are also free
                    e.inc_cost();
                }


                // if out_of_scope_var_id(egraph, *arg) {
                //     e.add_cost(INF);
                // }

                e
            },
            Some(BindingExpr::Lambda(func_def)) => {
                let mut e = id_to_hw_impl_cost(func_def).clone();
                // e.inc_cost(); // again we are not adding a cost-full node
                e
            },
            Some(BindingExpr::LibVar(_lib_id)) => {
                HWCostSet::zero_op() // No cost for this node
            }
            Some(_) | None => { // This is where we need to increase the cost of the for loop I think.  
                // This is some other operation of some kind.
                // We test the arity of the function
                let hw_impl_cost = lib_learn_cost.cost_of_node(enode);
                let area_cost = area_cost_fn.cost_of_node(enode);
                let delay_cost = delay_cost_fn.cost_of_node(enode);

                if enode.is_empty() {
                    // 0 args. Return intro.
                    HWCostSet::hw_op(area_cost, delay_cost, true) // this used to be false assinging 1 to every var/const node - with applies havng zero cost
                    // I moved applies to having 1 cost each but 0 cost for vars -> lets see how this interacts?
                } else if enode.args().len() == 1 {
                    // 1 arg. Get child cost set, inc, and return.
                    let mut e = id_to_hw_impl_cost(&enode.args()[0]).clone();
                    e.add_area_cost(area_cost);
                    e.add_delay_cost(delay_cost);
                    e.add_cost(hw_impl_cost);
                    // e.inc_cost(); // Node itself
                    e
                } else {
                    
                    let mut e = id_to_hw_impl_cost(&enode.args()[0]).clone();
                    
                    // Add node costs
                    match enode.operation() {
                        
                        SimpleIR::ForLoop => {   
                            let body_cs = enode.args().last().unwrap(); // Only cross in the body for length
                            // let body_impl_impl_cost_set = id_to_hw_impl_cost(body_cs);
                            // e = e.cross(id_to_hw_impl_cost(body_cs), self.plc.lps); // Add the cost of body
                            e = id_to_hw_impl_cost(body_cs).to_owned(); // set 8 to only be the cost of the for loop body
                        }

                        SimpleIR::Store | SimpleIR::Store2D | SimpleIR::Store3D | SimpleIR::Store4D => {
                            let val_cs = enode.args().last().unwrap();
                            e = e.cross(id_to_hw_impl_cost(val_cs), self.plc.lps); // Add the cost of assignment, not indexes
                        }
                    
                        SimpleIR::Load | SimpleIR::Load2D | SimpleIR::Load3D | SimpleIR::Load4D => { }

                        _ => {                    
                            for cs in &enode.args()[1..] {
                                e = e.cross(id_to_hw_impl_cost(cs), self.plc.lps);
                                // Intermediate prune.
                                e.unify();
                                e.prune(self.plc.inter_beam, self.plc.lps);
                            }
                        }
                    }
                
                    if matches!(enode.operation(), SimpleIR::ForLoop) {
                        // println!("Loop Iters by analysis : {:?}", loop_iterations);
                        // println!("Loop Iters by HW Cost : {}", hw_impl_cost);
                        e.scale_cost(hw_impl_cost, true);
                        e.unify();
                        e.prune(self.plc.beam_size, self.plc.lps);
                        // let name = &egraph[enode.args()[0]].nodes[0];
                        // info!("For Loop {} (id = {:?}) impl cost: {e:?}", name.to_string(), egraph.lookup(enode.clone()).map(|l| egraph.find(l)));
                    } else {
                        e.unify();
                        e.prune(self.plc.beam_size, self.plc.lps);
                        e.add_cost(hw_impl_cost);
                        // e.inc_cost();
                    }
                    
                    e.add_area_cost(area_cost);
                    // e.unify();
                    // e.prune(self.plc.beam_size, self.plc.lps);
                    // e.add_cost(hw_impl_cost);

                    if matches!(enode.operation(), SimpleIR::ProgList) {
                        println!("ProgList Cost: {e:?}");
                    }

                    e
                }
            }
        };

        let loop_nesting = match enode.operation() {
            SimpleIR::ForLoop => {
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

        debug!("Enode: {enode} impl cost: {lib_costset:?}");

        JointAnalysisData {
            const_folding,
            lib_costset,
            loop_nesting,
            loop_iterations,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct MultiObjCost {
    length_cost: usize,
    hw_impl_cost: usize,
    area_cost: usize,
    delay_cost: usize,
}

impl MultiObjCost {
    // type Data = JointAnalysisData;
    const WEIGHTS: [f32; 4] = [0.1, 0.1, 5.0, 1.0];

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
        self.hw_impl_cost = self.hw_impl_cost + other.hw_impl_cost;
        self.area_cost = self.area_cost + other.area_cost;
        self.delay_cost = self.delay_cost + other.delay_cost;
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

// impl Add<MultiObjCost> for MultiObjCost {
//     type Output = MultiObjCost;

//     fn add(self, _rhs: MultiObjCost) -> MultiObjCost {
//         lib = self.hw_impl_cost + _rhs.hw_impl_cost;
//         area = self.area_cost + _rhs.area_cost;
//         delay = self.delay_cost + _rhs.delay_cost;
//         MultiObjCost { length_cost: self.length_cost, hw_impl_cost: lib, area_cost: (), delay_cost: () }
//     }
// }

impl Default for MultiObjCost {
    fn default() -> Self {
        Self {
            length_cost: 0,
            hw_impl_cost: 0,
            area_cost: 0,
            delay_cost: 0,
        }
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
    memo: HashMap<Id, HashMap<LibContext, (MaybeExpr<SimpleIR>, MultiObjCost)>>,
    /// Current lib context:
    /// contains all lib ids inside whose definitions we are currently extracting.
    lib_context: LibContext,
    /// The egraph to extract from.
    egraph: &'a HW_EGraph,
    /// This is here for pretty debug messages.
    indent: usize,

    lib_learn_extractor: Extractor<'a, HWLibLearningCost<'a>, AstNode<SimpleIR>, GroupedAnalysis>,
    area_hw_extractor:
        Option<Extractor<'a, AreaHardwareCost<'a>, AstNode<SimpleIR>, GroupedAnalysis>>,
    delay_hw_extractor:
        Option<Extractor<'a, DelayHardwareCost<'a>, AstNode<SimpleIR>, GroupedAnalysis>>,
}

impl<'a> LibExtractorWithManyCF<'a> {
    /// Create a lib extractor for the given egraph
    pub fn new(egraph: &'a HW_EGraph) -> Self {
        let ll_ex = Extractor::new(egraph, HWLibLearningCost { egraph: egraph });
        Self {
            memo: HashMap::new(),
            lib_context: LibContext::new(),
            egraph,
            indent: 0,
            lib_learn_extractor: ll_ex,
            delay_hw_extractor: None,
            area_hw_extractor: None,
        }
    }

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
    fn get_from_memo(&self, id: Id) -> Option<&(MaybeExpr<SimpleIR>, MultiObjCost)> {
        self.memo.get(&id)?.get(&self.lib_context)
    }

    /// Set best best expression for `id` in the current lib context.
    fn insert_into_memo(&mut self, id: Id, val: MaybeExpr<SimpleIR>, cost_val: MultiObjCost) {
        self.memo
            .entry(id)
            .or_insert_with(HashMap::new)
            .insert(self.lib_context.clone(), (val, cost_val));
    }

    /// Extract the smallest expression for the eclass `id`.
    /// # Panics
    /// Panics if extraction fails
    /// (this should never happen because the e-graph must contain a non-cyclic expression)
    pub fn best(&mut self, id: Id) -> (RecExpr<AstNode<SimpleIR>>, MultiObjCost) {
        // Populate the memo:
        self.extract(id);
        // Get the best expression from the memo:
        let (expr, cost) = self.get_from_memo(id).unwrap().clone();
        (expr.unwrap(), cost)
    }

    /// Expression cost used by this extractor (which is `NoLibCost`)
    fn cost_babble(&self, expr: &RecExpr<AstNode<SimpleIR>>) -> usize {
        let mut cost_fn = LeniantProgLengthCost {
            egraph: self.egraph,
        };
        cost_fn.cost_rec(expr)
    }

    fn cost_hw_ll(&self, expr: &AstNode<SimpleIR>) -> usize {
        // if let Some(c) = self.lib_learn_extractor.node_total_cost(expr){
        //     c
        // } else {
        //     println!("I think I should panic!");
        //     0
        // }
        0
    }

    fn cost_area(&self, expr: &AstNode<SimpleIR>) -> usize {
        if let Some(ae) = &self.area_hw_extractor {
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

    fn cost_delay(&self, expr: &AstNode<SimpleIR>) -> usize {
        if let Some(de) = &self.delay_hw_extractor {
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

    fn cost(
        &self,
        ast_expr: &RecExpr<AstNode<SimpleIR>>,
        true_expr: &AstNode<SimpleIR>,
    ) -> MultiObjCost {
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
            let inf_cost = MultiObjCost::new(INF, INF, INF, INF);
            self.insert_into_memo(id, None, inf_cost);
            // Extract a candidate expression from each node
            for node in self.egraph[id].iter() {
                let (children_expr, children_cost) = self.extract_node(node);
                match children_expr {
                    None => (), // Extraction for this node failed (must be a cycle)
                    Some(cand) => {
                        // Extraction succeeded: check if cand is better than what we have so far
                        // info!("Now working with ID: {id}, Node: {node}, Cand: {cand}");
                        let mut cand_cost = self.cost(&cand, node);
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
        node: &AstNode<SimpleIR>,
    ) -> (MaybeExpr<SimpleIR>, Option<MultiObjCost>) {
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
        node: &AstNode<SimpleIR>,
        current: usize,
        mut partial_expr: Vec<AstNode<SimpleIR>>,
        mut cost_of_children: MultiObjCost,
        child_indexes: &mut Vec<usize>,
    ) -> (MaybeExpr<SimpleIR>, Option<MultiObjCost>) {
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
                    debug!("Processing with Lib Context: {lid}, Node: {node:?}");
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
    fn offset_children(node: &mut AstNode<SimpleIR>, offset: usize) {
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
/// What this means is ignores the Fdef chain <- which is provided via the anaylsis data chain 'partialLibCost, CostSet'
#[derive(Debug, Clone, Copy)]
pub struct LeniantProgLengthCost<'a> {
    pub egraph: &'a HW_EGraph,
}

impl<'a> CostFunction<AstNode<SimpleIR>> for LeniantProgLengthCost<'a> {
    type Cost = usize;

    fn cost<C>(&self, enode: &AstNode<SimpleIR>, mut costs: C) -> Self::Cost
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
            Some(BindingExpr::Lambda(body)) => {
                costs(*body) // Just Propogate Cost, Dont add the FN Node Itself
            }
            // Some(BindingExpr::LibVar(_lib_id)) => 0, // No cost to this lib id
            _ => {
                match enode.operation() {
                    SimpleIR::ForLoop => {
                        let body = enode.args().last().unwrap(); // Can guarantee args are not empty
                        1 + costs(*body)
                    }

                    SimpleIR::Load
                    | SimpleIR::Load2D
                    | SimpleIR::Load3D
                    | SimpleIR::Load4D
                    | SimpleIR::Store
                    | SimpleIR::Store2D
                    | SimpleIR::Store3D
                    | SimpleIR::Store4D => {
                        enode.fold(2, |sum, id| sum + costs(id)) // Dont Add Length For Load/Load2D/Load3D/Load4D/Store/Store2D/Store3D/Store4D
                    }

                    // SimpleIR::Block => {enode.fold(0, |sum, id| sum + costs(id))}
                    _ => enode.fold(1, |sum, id| sum + costs(id)), // Might use this later to implement a proper area cost function in additon to the lib cost stuff
                }
            }
        }
    }
}
