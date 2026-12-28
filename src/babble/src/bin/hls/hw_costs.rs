/* Extraction File that effectviely suppersets Beam
- Will Extend Data Analysis Passes:
    - Namely, constant propogation,
    - Potentially loop bounds analysis
    - Typing eventually?

*/
type CostUnit = usize;

const INF:usize = 10000000;
use crate::lang::SimpleIR;

use egg::{CostFunction, EGraph, Id, Language, RecExpr};
use log::{info, debug};
use ron::de;
use std::{
    cmp::max, fmt::Debug, ops::*
};

use babble::{
    ast_node::{AstNode},
    learn::LibId,
    teachable::{BindingExpr, Teachable},
    extract::beam::*,
};

use crate::hls_beam::*;

pub trait NodeLevelCostFunction<C> 
where
    C: Add + Div + Mul + Sub + Rem + Copy + PartialEq + PartialOrd + Debug
{
    fn cost_of_node(&self, enode: &AstNode<SimpleIR>) -> C;
    fn fold(cost1: C, cost2: C) -> C where Self: Sized;
}

#[derive(Debug, Clone)]
pub struct AreaHardwareCost <'a>{
    pub egraph: &'a EGraph<AstNode<SimpleIR>, GroupedAnalysis>
}
#[derive(Debug, Clone)]
pub struct DelayHardwareCost <'a>{
    pub egraph: &'a EGraph<AstNode<SimpleIR>, GroupedAnalysis>
}

#[derive(Debug, Clone)]
pub struct HWLibLearningCost <'a>{
    pub egraph: &'a EGraph<AstNode<SimpleIR>, GroupedAnalysis>
}

impl<'a> NodeLevelCostFunction<CostUnit> for AreaHardwareCost<'a> {

    fn cost_of_node(&self, enode: &AstNode<SimpleIR>) -> CostUnit {
        match enode.operation() {
            SimpleIR::And => 1,
            SimpleIR::Add | SimpleIR::Sub => {
                    let args = enode.children();
                    
                    // let lower_bound_class = self.egraph[for_loop_params[1]].clone();
                    // let upper_bound_class = self.egraph[for_loop_params[2]].clone();
                    // let step_class = self.egraph[for_loop_params[3]].clone();

                    let op_0 = self.egraph[args[0]].data.const_folding;
                    let op_1 = self.egraph[args[1]].data.const_folding;

                    if op_0.is_some() || op_1.is_some() {
                        1
                    } else {
                        2
                    }
                }
            SimpleIR::Mult => {
                    let args = enode.children();
                    
                    // let lower_bound_class = self.egraph[for_loop_params[1]].clone();
                    // let upper_bound_class = self.egraph[for_loop_params[2]].clone();
                    // let step_class = self.egraph[for_loop_params[3]].clone();

                    let op_0 = self.egraph[args[0]].data.const_folding;
                    let op_1 = self.egraph[args[1]].data.const_folding;

                    if op_0.is_some() || op_1.is_some() {
                        5
                    } else {
                        7
                    }
                }
            SimpleIR::LeftShift => {
                let args = enode.children();
                    
                // let lower_bound_class = self.egraph[for_loop_params[1]].clone();
                // let upper_bound_class = self.egraph[for_loop_params[2]].clone();
                // let step_class = self.egraph[for_loop_params[3]].clone();

                let op_1 = self.egraph[args[1]].data.const_folding;

                if op_1.is_some() {
                    0
                } else {
                    5
                }
            }
            SimpleIR::ForLoop => {
                1 // Slight for loop area overhead
            }
            SimpleIR::Load2D | SimpleIR::Store2D => {
                3 // Arbitrary Cost I guess for memory controllers?
            }
            SimpleIR::Load3D | SimpleIR::Store3D => {
                4 // Arbitrary Cost I guess for memory controllers?
            }
            SimpleIR::Load4D | SimpleIR::Store4D => {
                5 // Arbitrary Cost I guess for memory controllers?
            }
            SimpleIR::Load | SimpleIR::Store => {
                1 // Arbitrary Cost I guess ...
            }
            _ => {0} // Variables + `Block` + Transpose should be 0
        } // Might use this later to implement a proper area cost function in additon to the lib cost stuff
    }

    fn fold(cost1: CostUnit, cost2: CostUnit) -> CostUnit {
        cost1 + cost2
    }
    
}

impl<'a> NodeLevelCostFunction<CostUnit> for DelayHardwareCost<'a> {

    fn cost_of_node(&self, enode: &AstNode<SimpleIR>) -> CostUnit {
        match enode.operation() {
            SimpleIR::And => 1,
            SimpleIR::Add | SimpleIR::Sub => {
                    let args = enode.children();
                    
                    // let lower_bound_class = self.egraph[for_loop_params[1]].clone();
                    // let upper_bound_class = self.egraph[for_loop_params[2]].clone();
                    // let step_class = self.egraph[for_loop_params[3]].clone();

                    let op_0 = self.egraph[args[0]].data.const_folding;
                    let op_1 = self.egraph[args[1]].data.const_folding;

                    if op_0.is_some() || op_1.is_some() {
                        1
                    } else {
                        2
                    }
                }
            SimpleIR::Mult => {
                    let args = enode.children();
                    
                    // let lower_bound_class = self.egraph[for_loop_params[1]].clone();
                    // let upper_bound_class = self.egraph[for_loop_params[2]].clone();
                    // let step_class = self.egraph[for_loop_params[3]].clone();

                    let op_0 = self.egraph[args[0]].data.const_folding;
                    let op_1 = self.egraph[args[1]].data.const_folding;

                    if op_0.is_some() || op_1.is_some() {
                        5
                    } else {
                        7
                    }
                }
            SimpleIR::LeftShift => {
                let args = enode.children();
                    
                // let lower_bound_class = self.egraph[for_loop_params[1]].clone();
                // let upper_bound_class = self.egraph[for_loop_params[2]].clone();
                // let step_class = self.egraph[for_loop_params[3]].clone();

                let op_1 = self.egraph[args[1]].data.const_folding;

                if op_1.is_some() {
                    0
                } else {
                    5
                }
            }
            SimpleIR::ForLoop => {
                let for_loop_params = enode.children();

                let for_iter_var = for_loop_params[1];
                let lower_bound = self.egraph[for_loop_params[2]].data.const_folding;
                let upper_bound = self.egraph[for_loop_params[3]].data.const_folding;
                let step = self.egraph[for_loop_params[4]].data.const_folding;
                let body_ids = self.egraph.get_all_child_ids(for_loop_params[5]);

                if !body_ids.contains(&for_iter_var) { // Punish For Loops for not using their iter vars - I think there is a way to incorporate this into scoping and stuff
                    INF
                } else if let (Some(lb), Some(ub), Some(s)) = (lower_bound, upper_bound, step) {
                    ((ub - lb) / s) as CostUnit // This is actually not rlly tru but acts as shitty pipeline metric
                } else {
                    INF
                }
            }
            _ => {0} // Might use this later to implement a proper area cost function in additon to the lib cost stuff
        }
    }

    fn fold(cost1: CostUnit, cost2: CostUnit) -> CostUnit {
        max(cost1, cost2)
    }
    
}

impl<'a> NodeLevelCostFunction<CostUnit> for HWLibLearningCost<'a> {

    fn cost_of_node(&self, enode: &AstNode<SimpleIR>) -> CostUnit {
        match enode.operation() {
            // For Loops Dont Add Area as a Node I think 
            SimpleIR::ForLoop => {
                let for_loop_params = enode.children();

                let for_iter_var = for_loop_params[1];
                let lower_bound = self.egraph[for_loop_params[2]].data.const_folding;
                let upper_bound = self.egraph[for_loop_params[3]].data.const_folding;
                let step = self.egraph[for_loop_params[4]].data.const_folding;
                let body_ids = self.egraph.get_all_child_ids(for_loop_params[5]);

                if !body_ids.contains(&for_iter_var) { // Punish For Loops for not using their iter vars - I think there is a way to incorporate this into scoping and stuff
                    INF
                } else if let (Some(lb), Some(ub), Some(s)) = (lower_bound, upper_bound, step) {
                    ((ub - lb) / s) as CostUnit
                    // 0 // the cost of the for loop as iters will be done with LibId
                } else {
                    INF
                }
            }

            SimpleIR::Block => {
                let block_size = enode.children().len();
                (3 * block_size) as CostUnit
            }

            SimpleIR::Load2D | SimpleIR::Store2D => {
                2 * 16 // Holds 1 more weight than a 1D load/store
            }

            SimpleIR::Load3D | SimpleIR::Store3D => {
                3 // Holds 2 more weight than a 1D load/store
            }

            SimpleIR::Load4D | SimpleIR::Store4D => {
                4 // Holds 3 more weight than a 1D load/store
            }

            SimpleIR::Load | SimpleIR::Store => {
                16 // Holds 1 more weight than a 1D load/store
            }

            SimpleIR::And |
            SimpleIR::Add | SimpleIR::Sub |
            SimpleIR::Mult | SimpleIR::LeftShift => {
                16
            }

            _ => {0} // Might use this later to implement a proper area cost function in additon to the lib cost stuff
        }
    }

    fn fold(cost1: CostUnit, cost2: CostUnit) -> CostUnit {
        cost1 + cost2
    }
    
}





// pub enum AugementorCostFunctions<'a>{
//     AreaCF(AreaHardwareCost<'a>),
//     DelayCF(DelayHardwareCost<'a>),
//     LibLearnCF(HWLibLearningCost<'a>)
// }

// Account For Prog Lenngth Cost Here
impl<'a> CostFunction<AstNode<SimpleIR>> for AreaHardwareCost<'a> 
{
    type Cost = CostUnit;
    fn cost<CT>(&self, enode: &AstNode<SimpleIR>, mut costs: CT) -> Self::Cost
    where
        CT: FnMut(Id) -> Self::Cost,
    {
        match enode.as_binding_expr() {
            Some(BindingExpr::Lib(_, _, body)) => costs(*body),
            _ => self.cost_of_node(enode) + enode.fold(0, |sum, id| Self::fold(sum,costs(id)) ),
        }
        // self.cost_of_node(enode)
    }
}

impl<'a> CostFunction<AstNode<SimpleIR>> for DelayHardwareCost<'a> 
{
    type Cost = CostUnit;
    fn cost<CT>(&self, enode: &AstNode<SimpleIR>, mut costs: CT) -> Self::Cost
    where
        CT: FnMut(Id) -> Self::Cost,
    {
        match enode.as_binding_expr() {
            Some(BindingExpr::Lib(_, _, body)) => costs(*body),
            _ => self.cost_of_node(enode) + enode.fold(0, |sum, id| Self::fold(sum,costs(id)) ),
        }
        // self.cost_of_node(enode)
    }
}

impl<'a> CostFunction<AstNode<SimpleIR>> for HWLibLearningCost<'a> 
{
    type Cost = CostUnit;
    fn cost<CT>(&self, enode: &AstNode<SimpleIR>, mut costs: CT) -> Self::Cost
    where
        CT: FnMut(Id) -> Self::Cost,
    {
        match enode.as_binding_expr() {
            Some(BindingExpr::Lib(_, _, body)) => costs(*body),
            _ => self.cost_of_node(enode) + enode.fold(1, |sum, id| Self::fold(sum,costs(id)) ),
        }
        // self.cost_of_node(enode)
    }
}
