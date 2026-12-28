/* Extraction File that effectviely suppersets Beam
- Will Extend Data Analysis Passes:
    - Namely, constant propogation,
    - Potentially loop bounds analysis
    - Typing eventually?

*/
type CostUnit = usize;

// const usize::MAX:usize = 10000000;
use crate::lang::{MLIRLang, MLIROps};

use egg::{CostFunction, EGraph, Id, Language};
use std::{
    cmp::max, fmt::Debug, ops::{Add, Div, FnMut, Mul, RangeBounds, Rem, Sub}, usize
};

use babble::{
    ast_node::{AstNode},
    teachable::{BindingExpr, Teachable},
};

use crate::hls_beam::GroupedAnalysis;

pub trait NodeLevelCostFunction<C> 
where
    C: Add + Div + Mul + Sub + Rem + Copy + PartialEq + PartialOrd + Debug
{
    fn cost_of_node(&self, enode: &AstNode<MLIRLang>) -> C;
    fn fold(cost1: C, cost2: C) -> C where Self: Sized;
}

#[derive(Debug, Clone)]
pub struct AreaHardwareCost <'a>{
    pub egraph: &'a EGraph<AstNode<MLIRLang>, GroupedAnalysis>
}

#[derive(Debug, Clone)]
pub struct FLOPCost <'a>{
    pub egraph: &'a EGraph<AstNode<MLIRLang>, GroupedAnalysis>
}

#[derive(Debug, Clone)]
pub struct DelayHardwareCost <'a>{
    pub egraph: &'a EGraph<AstNode<MLIRLang>, GroupedAnalysis>
}

#[derive(Debug, Clone)]
pub struct HWLibLearningCost <'a>{
    pub egraph: &'a EGraph<AstNode<MLIRLang>, GroupedAnalysis>
}

impl NodeLevelCostFunction<CostUnit> for AreaHardwareCost<'_> {

    fn cost_of_node(&self, enode: &AstNode<MLIRLang>) -> CostUnit {
        match enode.operation().get_op() {
            MLIROps::And | MLIROps::Or => 1,
            MLIROps::Add | MLIROps::Sub => {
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
            MLIROps::Mult => {
                    let args = enode.children();

                    let op_0 = self.egraph[args[0]].data.const_folding;
                    let op_1 = self.egraph[args[1]].data.const_folding;

                    if op_0.is_some() || op_1.is_some() {
                        5
                    } else {
                        7
                    }
                }
            MLIROps::Div => {
                    let args = enode.children();
                    
                    let op_0 = self.egraph[args[0]].data.const_folding;
                    let op_1 = self.egraph[args[1]].data.const_folding;

                    if op_0.is_some() || op_1.is_some() {
                        5
                    } else {
                        10
                    }
                }
            
            MLIROps::CmpEq | MLIROps::CmpNe | 
            MLIROps::CmpSlt | MLIROps::CmpSle | MLIROps::CmpSgt | MLIROps::CmpSge | 
            MLIROps::CmpUlt | MLIROps::CmpUle | MLIROps::CmpUgt | MLIROps::CmpUge=> 1,

            MLIROps::Select => 2,    

            MLIROps::LeftShift => {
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
            
            MLIROps::ForLoop | MLIROps::YieldForLoop | 
            MLIROps::IfThen | MLIROps::IfThenElse | MLIROps::YieldingIfThen | MLIROps::YieldingIfThenElse  => {
                1 // Slight for loop area overhead
            }
            MLIROps::Load2D | MLIROps::Store2D => {
                3 // Arbitrary Cost I guess for memory controllers?
            }
            MLIROps::Load3D | MLIROps::Store3D => {
                4 // Arbitrary Cost I guess for memory controllers?
            }
            MLIROps::Load4D | MLIROps::Store4D => {
                5 // Arbitrary Cost I guess for memory controllers?
            }
            MLIROps::Load | MLIROps::Store => {
                1 // Arbitrary Cost I guess ...
            }
            _ => {0} // Variables + `Block` + Transpose should be 0
        } // Might use this later to implement a proper area cost function in additon to the lib cost stuff
    }

    fn fold(cost1: CostUnit, cost2: CostUnit) -> CostUnit {
        cost1.saturating_add(cost2)
    }
    
}

impl NodeLevelCostFunction<CostUnit> for FLOPCost<'_> {

    fn cost_of_node(&self, enode: &AstNode<MLIRLang>) -> CostUnit {
        match enode.operation().get_op() {
            MLIROps::ForLoop | MLIROps::YieldForLoop | 
            MLIROps::IfThen | MLIROps::IfThenElse | MLIROps::YieldingIfThen | MLIROps::YieldingIfThenElse  => {
                1 // Slight for loop area overhead
            }

            MLIROps::Load2D | MLIROps::Store2D => {
                2 * 16 // Holds 1 more weight than a 1D load/store
            }

            MLIROps::Load3D | MLIROps::Store3D => {
                3 * 16 // Holds 2 more weight than a 1D load/store
            }

            MLIROps::Load4D | MLIROps::Store4D => {
                4 * 16 // Holds 3 more weight than a 1D load/store
            }

            MLIROps::Load | MLIROps::Store | 
            MLIROps::And | MLIROps::Or |
            MLIROps::Add | MLIROps::Sub |
            MLIROps::Mult | MLIROps::Div |
            MLIROps::CmpEq | MLIROps::CmpNe | 
            MLIROps::CmpSlt | MLIROps::CmpSle | MLIROps::CmpSgt | MLIROps::CmpSge | 
            MLIROps::CmpUlt | MLIROps::CmpUle | MLIROps::CmpUgt | MLIROps::CmpUge |
            MLIROps::Select | MLIROps::LeftShift => 16, // These are all one FLOP

            _ => {0} // Variables + `Block` + Transpose should be 0
        } // Might use this later to implement a proper area cost function in additon to the lib cost stuff
    }

    fn fold(cost1: CostUnit, cost2: CostUnit) -> CostUnit {
        cost1.saturating_add(cost2)
    }
    
}

impl NodeLevelCostFunction<CostUnit> for DelayHardwareCost<'_> {

    fn cost_of_node(&self, enode: &AstNode<MLIRLang>) -> CostUnit {
        match enode.operation().get_op() {
            MLIROps::And => 1,
            MLIROps::Add | MLIROps::Sub => {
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
            MLIROps::Mult => {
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
            MLIROps::LeftShift => {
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
            MLIROps::ForLoop => {
                let for_loop_params = enode.children();

                let for_iter_var = for_loop_params[1];
                let lower_bound = self.egraph[for_loop_params[2]].data.const_folding;
                let upper_bound = self.egraph[for_loop_params[3]].data.const_folding;
                let step = self.egraph[for_loop_params[4]].data.const_folding;
                let body_ids = self.egraph.get_all_child_ids(for_loop_params[5]);

                if !body_ids.contains(&for_iter_var) { // Punish For Loops for not using their iter vars - I think there is a way to incorporate this into scoping and stuff
                    usize::MAX
                } else if let (Some(lb), Some(ub), Some(s)) = (lower_bound, upper_bound, step) {
                    ((ub - lb) / s) as CostUnit // This is actually not rlly tru but acts as shitty pipeline metric
                } else {
                    usize::MAX
                }
            }
            _ => {0} // Might use this later to implement a proper area cost function in additon to the lib cost stuff
        }
    }

    fn fold(cost1: CostUnit, cost2: CostUnit) -> CostUnit {
        max(cost1, cost2)
    }
    
}

impl NodeLevelCostFunction<CostUnit> for HWLibLearningCost<'_> {

    fn cost_of_node(&self, enode: &AstNode<MLIRLang>) -> CostUnit {
        // dbg!(enode);
        match enode.operation().get_op() {
            // For Loops Dont Add Area as a Node I think 
            
            MLIROps::ForLoop => {
                let for_loop_params = enode.children();

                let for_iter_var = for_loop_params[1];
                let lower_bound = self.egraph[for_loop_params[2]].data.const_folding;
                let upper_bound = self.egraph[for_loop_params[3]].data.const_folding;
                let step = self.egraph[for_loop_params[4]].data.const_folding;
                let body_ids = self.egraph.get_all_child_ids(for_loop_params[5]);

                if !body_ids.contains(&for_iter_var) { // Punish For Loops for not using their iter vars - I think there is a way to incorporate this into scoping and stuff
                    usize::MAX
                } else if let (Some(lb), Some(ub), Some(s)) = (lower_bound, upper_bound, step) {
                    ((ub - lb) / s) as CostUnit
                    // 0 // the cost of the for loop as iters will be done with LibId
                } else {
                    usize::MAX
                }
            }

            // MLIROps::Block => {
            //     let block_size = enode.children().len();
            //     (3 * block_size) as CostUnit
            // }

            MLIROps::Load2D | MLIROps::Store2D => {
                2 * 16 // Holds 1 more weight than a 1D load/store
            }

            MLIROps::Load3D | MLIROps::Store3D => {
                3 * 16 // Holds 2 more weight than a 1D load/store
            }

            MLIROps::Load4D | MLIROps::Store4D => {
                4 * 16 // Holds 3 more weight than a 1D load/store
            }

            MLIROps::Load | MLIROps::Store | 
            MLIROps::And | MLIROps::Or |
            MLIROps::Add | MLIROps::Sub |
            MLIROps::Mult | MLIROps::Div |
            MLIROps::CmpEq | MLIROps::CmpNe | 
            MLIROps::CmpSlt | MLIROps::CmpSle | MLIROps::CmpSgt | MLIROps::CmpSge | 
            MLIROps::CmpUlt | MLIROps::CmpUle | MLIROps::CmpUgt | MLIROps::CmpUge |
            MLIROps::Select | MLIROps::LeftShift => 16, // These are all one FLOP

            MLIROps::YieldForLoop | MLIROps::YieldingIfThen | MLIROps::YieldingIfThenElse => {usize::MAX} // we dont want to learn yield control flow -> they will be reintroduced during extraction


            _ => {0} // Might use this later to implement a proper area cost function in additon to the lib cost stuff
        }
    }

    fn fold(cost1: CostUnit, cost2: CostUnit) -> CostUnit {
        cost1.saturating_add(cost2)
    }
    
}





// pub enum AugementorCostFunctions<'a>{
//     AreaCF(AreaHardwareCost<'a>),
//     DelayCF(DelayHardwareCost<'a>),
//     LibLearnCF(HWLibLearningCost<'a>)
// }

// Account For Prog Lenngth Cost Here
impl CostFunction<AstNode<MLIRLang>> for AreaHardwareCost<'_> 
{
    type Cost = CostUnit;
    fn cost<CT>(&mut self, enode: &AstNode<MLIRLang>, mut costs: CT) -> Self::Cost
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

impl CostFunction<AstNode<MLIRLang>> for DelayHardwareCost<'_> 
{
    type Cost = CostUnit;
    fn cost<CT>(&mut self, enode: &AstNode<MLIRLang>, mut costs: CT) -> Self::Cost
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

impl CostFunction<AstNode<MLIRLang>> for HWLibLearningCost<'_> 
{
    type Cost = CostUnit;
    fn cost<CT>(&mut self, enode: &AstNode<MLIRLang>, mut costs: CT) -> Self::Cost
    where
        CT: FnMut(Id) -> Self::Cost,
    {
        match enode.as_binding_expr() {
            Some(BindingExpr::Lib(_, _, body)) => costs(*body),
            _ => self.cost_of_node(enode).saturating_add(enode.fold(1, |sum, id| Self::fold(sum,costs(id)) )),
        }
        // self.cost_of_node(enode).saturating_add(enode.fold(1, |sum, id| Self::fold(sum,costs(id))))

        // self.cost_of_node(enode)
    }
}
