use crate::lang::{add_ast_to_egraph, add_uncanonical_ast_to_egraph, SimpleIR};
use crate::hls_beam::*;
use crate::polyhedral::LoopGrouping;

use core::{num, panic};
use std::convert::TryInto;
use std::sync::atomic::AtomicU32;
use std::{collections::HashMap, hash::Hash, iter::zip};
use babble::extract::beam::display_maybe_expr;
use babble::learn::LibId;
use babble::teachable::{BindingExpr, Teachable};
use egg::{rewrite as rw, *};
use indexmap::{map::OccupiedEntry, IndexSet};

use babble::{
    ast_node::{combine_exprs, Expr, Pretty, AstNode},
    experiments::Experiments,
    rewrites,
    sexp::Program,
    extract::*,
};
use itertools::Itertools;
use nalgebra::{iter, Affine2};
use log::{debug, info};
use nom::lib;

type SimpleLangEGraph = egg::EGraph<AstNode<SimpleIR>, GroupedAnalysis>;

// Function that creates a sub-egraph from the original, starting at the top_class_id, and including the save_ids
pub fn create_sub_egraph(egraph:&mut SimpleLangEGraph, top_class_id: Id, save_ids: Vec<Id>) -> SimpleLangEGraph{
    
    let mut cloned_egraph = egraph.clone();
    let mut subgraph_ids: IndexSet<Id> = egraph.get_all_child_ids(top_class_id);
    // debug!("subgraph_ids: {:?}", subgraph_ids);

    // Add relevant Ids even if not part of top_id_subgraph -> provided in vec of save_ids
    for &relevant_id in &save_ids{
        let relevant_subgraph_ids: IndexSet<Id> = egraph.get_all_child_ids(relevant_id);
        // subgraph_ids.append(&mut relevant_subgraph_ids);
        // In older versions of IndexSet no .appned() :(
        // debug!("{:?}", relevant_subgraph_ids);
        for id in relevant_subgraph_ids {
            subgraph_ids.insert(id);
        }
    }
    // debug!("subgraph_ids: {:?}", subgraph_ids);

    for eclass in cloned_egraph.clone().classes() {
        let eclass_id = eclass.id;
        if !subgraph_ids.contains(&eclass_id) {
            // if eclass id is not in the subgraph remove from the eclass
            cloned_egraph.remove(eclass_id); // I think this will need a local install of Egg so that I can acctual modify it to do this. - which shouldnot be too hard?
        }
    }



    // Remove the parents of the top_class_id that are not longer part of the subgraph
    for (_, parent_class_id) in (egraph[top_class_id]).parents() {
        // debug!("parent ids: {}", parent_class_id);
        cloned_egraph.remove(parent_class_id);
    }


    // Make sure top id has no parents -> this is what breaks union for unroll
    for &relevant_id in &save_ids{
        cloned_egraph[relevant_id].reset_parents();
    }

    cloned_egraph
}

fn replace_arg_in_egraph(egraph: &mut SimpleLangEGraph, old_id: Id, new_id: Id) {
    // WARNING WILL ONLY WORK IF replacement_id does not refernce the original id
    // This effectively works by unioning the two UNEQUAL Classes, and then removing the original_id nodes
    // debug!("Ids in Subgraph {:?}", egraph.classes().map(|c| c.id).collect::<Vec<Id>>());
    // debug!("Old Id: {old_id}, New Id : {new_id}");
    // we have to preserve cyclic nodes // These are identity rewrites -> MultiNode cycles I think I am cooked?
    


    let replacement_eclass = &egraph[new_id];
    let mut replacement_enodes = replacement_eclass.nodes.clone();


    // Check for nodes of old_id that are cyclic (reference them selves)
    // We need to save these as they are identity relations

    // let mut cyclic_nodes = vec![];
    let mut e_class_nodes = egraph[old_id].nodes.clone();
    for n in e_class_nodes.iter_mut(){
        // if egraph.is_node_cyclic(n) {
            // println!("Cyclic Node : {n:?}");
            // modify id to point at the new one
                // Mutably modify the node to point to new class references
            let child_classes = n.children_mut();
            let mut contains_cycle = false;
            for other_id in child_classes { 
                if *other_id == old_id { // if there is a cyclic node
                    *other_id = new_id; // preserve a version pointing the new_id
                    contains_cycle = true;
                }
            }
            
            if contains_cycle {
                // println!("Confirm not here?");
                replacement_enodes.push(n.clone());
            }
        // }
    }

    // let old_parents = egraph[old_id].parents().map(|(p_node, p_id)| p_node.children().to_vec()).collect_vec();
    // let new_parents = egraph[new_id].parents().map(|(p_node, p_id)| p_node.children().to_vec()).collect_vec();
    

    egraph.remove_class_exprs(old_id);
    for eclass in egraph.classes_mut(){
        let eclass_id = eclass.id;
        if eclass_id == old_id { // this effectively sets both ids to represent the same thing at which following the union leaves only the new_ids in the graph
            eclass.nodes = replacement_enodes;
            break; // original id *should* appear exactly once
        }
    }

    // let after_repl_parents = egraph[old_id].parents().map(|(p_node, p_id)| p_node.children().to_vec()).collect_vec();


    // if log::log_enabled!(log::Level::Debug){
    //     let _ = egraph.dot().to_dot(format!("without_union_subgraph.dot"));
    // }

    // let new_id_parents = (&egraph[new_id]).parents().len();
    // let old_id_parents = (&egraph[old_id]).parents().len();
    // println!("New Id: {new_id}, Old Id: {old_id}");
    egraph.union(new_id, old_id);
    // Need to remove the associated expr! with the ID oops 


    // egraph.rebuild();
    
    // if new_id_parents < old_id_parents {
    //     debug!("Removing: {new_id}");
    //     egraph.remove(new_id);
    //     debug!("Stored Egraph Expr {}", egraph.id_to_expr(old_id))
    // } else {
    //     debug!("Removing: {old_id}");
    //     egraph.remove(old_id);
    //     debug!("Stored Egraph Expr {}", egraph.id_to_expr(new_id))
    // }


}

fn replace_arg_and_union(egraph: &mut SimpleLangEGraph, top_class_id: Id, original_id: Id, replacement_id: Id, temporary_id:Option<Id>) -> Id {
    // WARNING WILL ONLY WORK IF replacement_id does not refernce the original id
    // If it does then create an indepent class to original ID that is a clone -> make sure they have different IDs -> Pass this in as the temporary_id
    // This function will union the clone class and the original id
    // then remove the clone node from the unioned id

    let mut sub_egraph = create_sub_egraph(egraph, top_class_id, vec![replacement_id]); // create the sub egraph, preserving the replacement id
    
    // let sub_graph = sub_egraph.dot().to_dot("sub_egraph.dot");


    if log::log_enabled!(log::Level::Debug){
        let _ = sub_egraph.dot().to_dot(format!("for_loop_body_{top_class_id}_subgraph.dot"));
    }
    
    replace_arg_in_egraph(&mut sub_egraph, original_id, replacement_id);  // replace the original id in the sub egraph
    
    // let _ = sub_egraph.dot().to_dot(format!("after_repl_subgraph.dot"));

    if log::log_enabled!(log::Level::Debug){
        let _ = sub_egraph.dot().to_dot(format!("after_repl_{top_class_id}_subgraph.dot"));
    }

    
    let subgraph_to_main_map = egraph.egraph_union_with_outmap(&sub_egraph, top_class_id); // union the two egraphs to include the modified argument expression -> how to get its id?
    
    if log::log_enabled!(log::Level::Debug){
        let _ = egraph.dot().to_dot(format!("after_unioning_{top_class_id}_subgraph.dot"));
    }

    // let _ = egraph.dot().to_dot(format!("after_unioning_subgraph.dot"));
    
    // The egraph union Outmap maps IDs in the unioned e-graph (B), to its ID in the main egraph(A)
    // A = A U B 
    // Remove references to the temporary_id
    // debug!("E-Nodes in the Original id({original_id}): {:?}", egraph[original_id].nodes);
    if let Some(t_id) = temporary_id { // if temporary Id is not None
        replace_arg_in_egraph(egraph, t_id, original_id); // we are effectively replacing references to the temporary_id in the Egraph with references to the original id now
        egraph.rebuild();
    }

    // let _ = egraph.dot().to_dot(format!("after_repl_tmp.dot"));

    // debug!("E-Nodes in the Original id({original_id}): {:?}", egraph[original_id].nodes);

    // let does_this_exist = &sub_egraph[top_class_id];
    // debug!("The topclass id in the subgraph = {} == {top_class_id}", does_this_exist.id);
    
    // The original top_class_id in the subgraph now represents the modified expression
    // use canonical id
    let canonical_top = sub_egraph.find(top_class_id);
    // let in_egraph_id = egraph.find(top_class_id);
    match subgraph_to_main_map.get(&canonical_top) {
        Some(id_in_egraph) => *id_in_egraph,
        None => panic!("Unioned ID not in Egrpah!")
    }


    // Need to actually implement Egraph::remove(Id)
    // Somehow need to get the Id of the egraph_union and newely added expression
    // Both of the baove will probably need a local copy of Egg to mess with
}

fn replace_multargs_and_union(egraph: &mut SimpleLangEGraph, top_class_id: Id, replacement_ids_map:HashMap<Id,(Id,Option<Id>)>) -> Id {
    // The replacement_ids_map: Original Id -> Replacement Id, Option<Temporary Id>
    // WARNING WILL ONLY WORK IF replacement_id does not refernce the original id
    // If it does then create an indepent class to original ID that is a clone -> make sure they have different IDs -> Pass this in as the temporary_id
    // This function will union the clone class and the original id
    // then remove the clone node from the unioned id

    let replacement_ids = replacement_ids_map.values().map(|(replacement_id, _temporary_id)| *replacement_id).collect::<Vec<Id>>();
    let mut sub_egraph = create_sub_egraph(egraph, top_class_id, replacement_ids); // create the sub egraph, preserving the replacement id
    
    for (original_id, (replacement_id, _temporary_id)) in &replacement_ids_map {
        replace_arg_in_egraph(&mut sub_egraph, *original_id, *replacement_id);  // replace the original id in the sub egraph
    }
    
    let subgraph_to_main_map = egraph.egraph_union_with_outmap(&sub_egraph, top_class_id); // union the two egraphs to include the modified argument expression -> how to get its id?
    // The egraph union Outmap maps IDs in the unioned e-graph (B), to its ID in the main egraph(A)
    // A = A U B 
    // Remove references to the temporary_id
    for (original_id, (_replacement_id, temporary_id)) in &replacement_ids_map {

        if let Some(t_id) = temporary_id { // if temporary Id is not None
            replace_arg_in_egraph(egraph, *t_id, *original_id); // we are effectively replacing references to the temporary_id in the Egraph with references to the original id now
            egraph.rebuild();
        }
    }

    // let does_this_exist = &sub_egraph[top_class_id];
    // debug!("The topclass id in the subgraph = {} == {top_class_id}", does_this_exist.id);
    
    // The original top_class_id in the subgraph now represents the modified expression
    match subgraph_to_main_map.get(&top_class_id) {
        Some(id_in_egraph) => *id_in_egraph,
        None => panic!("Unioned ID not in Egrpah!")
    }

    // Need to actually implement Egraph::remove(Id)
    // Somehow need to get the Id of the egraph_union and newely added expression
    // Both of the baove will probably need a local copy of Egg to mess with
}

fn contain_eq<T> (container1:IndexSet<T>, container2:IndexSet<T>) -> bool where T: Hash, T: std::cmp::Eq {
    // I think guaranteed set equlity if size of intersection of 2 sets is equal to both
    let interesection_len = container1.intersection(&container2).count();
    (interesection_len == container1.len()) && (interesection_len == container2.len())
}

fn valid_bound_morph(target_bound: u32) -> impl Fn(&mut SimpleLangEGraph, Id, &Subst)  -> bool {
    move |egraph, matched_id, _| {
        let Some(num_iterations) = egraph[matched_id].data.const_folding else {return false};
        let remainder = num_iterations % (target_bound as i32); // Check if the target bound is a factor of the number of iterations
        remainder == 0
    }
}

fn valid_tile(lb: &'static str, ub: &'static str, step_size: &'static str, matched_name: &'static str, tile_size: usize, loop_name: String) -> impl Fn(&mut SimpleLangEGraph, Id, &Subst) -> bool {
    let lower_bound: Var = lb.parse().unwrap();
    let upper_bound: Var = ub.parse().unwrap();
    let step_size: Var = step_size.parse().unwrap();
    let matched_name: Var = matched_name.parse().unwrap();

    
    move |egraph, matched_id, subst| {
        // println!("matching the for loop? -- {:?}", matched_id);
        // The bound range must both be constant and greater than the tile size
        let lower_bound= egraph[subst[lower_bound]].data.const_folding.clone();
        let upper_bound = egraph[subst[upper_bound]].data.const_folding.clone();
        let step_size = egraph[subst[step_size]].data.const_folding.clone();
        let matched_loop_name = egraph[subst[matched_name]].id;

        // let same_name = matched_name == loop_name; // somehow comapre the matched_name and the loop name

        // compare loop_name by finding/adding name to egraph and seeing if same ID.
        // let true_name_id = add_ast_to_egraph(egraph, SimpleIR::Variable(loop_name.into()), vec![]);
        
        let true_loop_name_node = AstNode::new(SimpleIR::Variable(loop_name.as_str().into()), vec![]);

        let name_id_opt = egraph.lookup(true_loop_name_node); 

        if let (Some(lb), Some(ub), Some(s), Some(true_name_id)) = (lower_bound, upper_bound, step_size, name_id_opt) {
            let same_name = matched_loop_name == true_name_id; // somehow comapre the matched_name and the loop name
            let x = (ub - lb) / s;
            // info!("Lop Iterations for class {_matched_id} : {x}");
            let r = (x as usize > tile_size) && same_name && tile_size > 1;            
            r
        } else {
            false
        }
    }
}

fn valid_name(matched_name: &'static str, loop_name: String) -> impl Fn(&mut SimpleLangEGraph, Id, &Subst) -> bool {
    
    let matched_name: Var = matched_name.parse().unwrap();

    move |egraph, matched_id, subst| {
        let matched_loop_name = egraph[subst[matched_name]].id;
        
        let true_loop_name_node = AstNode::new(SimpleIR::Variable(loop_name.as_str().into()), vec![]);

        let name_id_opt = egraph.lookup(true_loop_name_node); 

        if let Some(true_name_id) = name_id_opt {
            true_name_id == matched_loop_name
        } else {
            false
        }
        // let same_name = matched_name == loop_name; // somehow comapre the matched_name and the loop name
    }
}

fn valid_unroll(lb: &'static str, ub: &'static str, step_size: &'static str) -> impl Fn(&mut SimpleLangEGraph, Id, &Subst) -> bool {
    let lower_bound: Var = lb.parse().unwrap();
    let upper_bound: Var = ub.parse().unwrap();
    let step_size: Var = step_size.parse().unwrap();

    move |egraph, _matched_id, subst| {
        // The bound range must both be constant and greater than the tile size
        let lower_bound= egraph[subst[lower_bound]].data.const_folding.clone();
        let upper_bound = egraph[subst[upper_bound]].data.const_folding.clone();
        let step_size = egraph[subst[step_size]].data.const_folding.clone();
        !([lower_bound, upper_bound, step_size].iter().any(|&x| x.is_none()))
    }
}

// fn is_const(lb: &'static str, ub: &'static str, step_size: &'static str) -> impl Fn(&mut SimpleLangEGraph, Id, &Subst) -> bool {
//     move |egraph, matched_id, _subst| {
//         // The bound range must both be constant and greater than the tile size
//         egraph[matched_id].data.const_folding.is_some()
//     }
// }


fn is_for_loop_iter_var() -> impl Fn(&mut SimpleLangEGraph, Id, &Subst)  -> bool {
    // We will only tile if it is both valid
    // I think to adress when they are applied, i need to modify the scheduler :o
    move |egraph, matched_id: Id, _| {
        // get the parent of the current node
        let mut for_loop_iterator = false;
        for (parent_node, _) in egraph[matched_id].parents(){
            match parent_node.operation() {
                SimpleIR::ForLoop => {
                    for_loop_iterator = parent_node.args()[1] == matched_id; // If has iterator in a for loop can apply the ?x --> 0 + ?x
                }
                _ => {}
            }
            if for_loop_iterator {break}; // found one instance can break early
        }
    
        for_loop_iterator
    }
}

// fn is_lib(func_name: &'static str) -> impl Fn(&mut SimpleLangEGraph, Id, &Subst) -> bool {
//     // let lib_name: Var = func_name.parse().unwrap();
//     move |egraph, _matched_id, subst| {
//         // The bound range must both be constant and greater than the tile size
//         // let x = subst[lib_name];
//         println!("Func Name is {func_name}");
//         let func_name.strip_prefix("lib-").ok_or(ParseLibIdError::NoLeadingL);
//     }
// }

pub fn get_rewrites(with_all_arith: bool, with_array_rewrites:bool) -> Vec<Rewrite<AstNode<SimpleIR>, GroupedAnalysis>> {
    [
        arith_rewrites(with_all_arith).as_slice(),
        array_rewrites(with_array_rewrites).as_slice(),
        function_rewrites().as_slice(),
    ].concat()
}

pub fn get_loop_tile_rewrites(tile_lims: Vec<(String, usize)>) -> Vec<Rewrite<AstNode<SimpleIR>, GroupedAnalysis>> {
    let mut tile_rules : Vec<Rewrite<AstNode<SimpleIR>, GroupedAnalysis>> = vec![];
    // let lhs = "For ?iv ?lb ?ub ?sp ?b";
    for (loop_name, tile_size) in &tile_lims {
        let rewrite_name = format!("loop-tile-{tile_size}-{}", loop_name.as_str());
        let match_loop : Pattern<AstNode<SimpleIR>> = format!("(For ?fname ?iv ?lb ?ub ?sp ?b)").parse().unwrap();
        tile_rules.push(
            rw!(rewrite_name; match_loop => {
                LoopTile {
                    loop_name: "?fname".parse().unwrap(),
                    iter_var: "?iv".parse().unwrap(), 
                    lower_bound: "?lb".parse().unwrap(),
                    upper_bound: "?ub".parse().unwrap(),
                    step: "?sp".parse().unwrap(),
                    body: "?b".parse().unwrap(),
                    tile_size: (*tile_size),
                }
            } if valid_tile("?lb", "?ub", "?sp", "?fname", *tile_size, loop_name.to_owned()))
        );
    }
    tile_rules
}

pub fn get_loop_reorder_rewrites(reorders: Vec<(String, Vec<usize>)>) -> Vec<Rewrite<AstNode<SimpleIR>, GroupedAnalysis>> {
    let mut tile_rules : Vec<Rewrite<AstNode<SimpleIR>, GroupedAnalysis>> = vec![];
    // let lhs = "For ?iv ?lb ?ub ?sp ?b";
    for (loop_name, reorder_permutation) in &reorders {
        let rewrite_name = format!("loop-reorder-{}-{reorder_permutation:?}", loop_name.as_str());
        
        let mut match_string = "".to_string();
        let mut body_string = "?b".to_string();
        let reorder_len = reorder_permutation.len();
        for i in 0..reorder_len {
            // let loop_name = loop_names[i].as_str();
            let for_string = format!("(For ?fname-{i} ?iv-{i} ?lb-{i} ?ub-{i} ?sp-{i} ");
            match_string += for_string.as_str();
            body_string += ")"
        }
        match_string += body_string.as_str();

        let match_string : Pattern<AstNode<SimpleIR>> = match_string.parse().unwrap();

        tile_rules.push(
            rw!(rewrite_name; match_string => {
                LoopReorder {
                    loop_names: (0 .. reorder_len).map(|i| format!("?fname-{i}").parse().unwrap()).collect::<Vec<_>>(), 
                    iter_vars: (0 .. reorder_len).map(|i| format!("?iv-{i}").parse().unwrap()).collect::<Vec<_>>(), 
                    lower_bounds: (0 .. reorder_len).map(|i| format!("?lb-{i}").parse().unwrap()).collect::<Vec<_>>(),
                    upper_bounds: (0 .. reorder_len).map(|i| format!("?ub-{i}").parse().unwrap()).collect::<Vec<_>>(),
                    steps: (0 .. reorder_len).map(|i| format!("?sp-{i}").parse().unwrap()).collect::<Vec<_>>(),
                    body: "?b".parse().unwrap(),
                    reorder: reorder_permutation.to_owned(),
                }
            // }) // the validity is built in with the name?
            } if valid_name("?fname-0", loop_name.to_owned()))
        );
    }
    tile_rules
}

pub fn get_loop_unroll_rewrites(unrolls: Vec<String>) -> Vec<Rewrite<AstNode<SimpleIR>, GroupedAnalysis>> {
    let mut unroll_rules : Vec<Rewrite<AstNode<SimpleIR>, GroupedAnalysis>> = vec![];
    // let lhs = "For ?iv ?lb ?ub ?sp ?b";
    for loop_name in &unrolls {
        let rewrite_name = format!("loop-unroll-{}", loop_name.as_str());
        unroll_rules.push(
            rw!(rewrite_name; "(For ?fname ?iv ?lb ?ub ?sp ?b)" => {
                LoopUnroll { 
                    iter_var: "?iv".parse().unwrap(), 
                    lower_bound: "?lb".parse().unwrap(),
                    upper_bound: "?ub".parse().unwrap(),
                    step: "?sp".parse().unwrap(),
                    body: "?b".parse().unwrap(), 
                }
            } if valid_name("?fname", loop_name.to_owned()))
        );
    }
    unroll_rules
}


// Real For Loop Rewrites:
// fn for_loop_rewrites(with_unroll: bool, with_reorder: bool) -> Vec<Rewrite<AstNode<SimpleIR>, GroupedAnalysis>> {
//     // LOOP TILE
//     let mut loop_rules : Vec<Rewrite<AstNode<SimpleIR>, GroupedAnalysis>> = vec![];

//     // LOOP UNROLL
//     if with_unroll{
//         loop_rules.push(
//             rw!("loop-unroll"; "(For ?fname ?iv ?lb ?ub ?sp ?b)" => {
//                 LoopUnroll { 
//                     iter_var: "?iv".parse().unwrap(), 
//                     lower_bound: "?lb".parse().unwrap(),
//                     upper_bound: "?ub".parse().unwrap(),
//                     step: "?sp".parse().unwrap(),
//                     body: "?b".parse().unwrap(), 
//                 }
//             })
//         );
//     }

//     // // LOOP REORDER
//     // if with_reorder{
//     //     loop_rules.push(
//     //         rw!("loop-reorder"; "(For ?iv ?lb ?ub ?sp (For ?i_iv ?i_lb ?i_ub ?i_sp ?b))" => "(For ?i_iv ?i_lb ?i_ub ?i_sp (For ?iv ?lb ?ub ?sp ?b))")
//     //     );
//     // }

//     loop_rules
// }


fn arith_rewrites(with_all_arith: bool) -> Vec<Rewrite<AstNode<SimpleIR>, GroupedAnalysis>> {
    
    let mut arith_rules = vec![
        rw!("add-identity-rev"; "(?x)" => "(+ 0 ?x)" if is_for_loop_iter_var()), // What I can do here is only apply if this is the iter var of a loop body to prevent matching everything
        rw!("const-propogate"; "(?x)" => {ConstPropagate{}}), // condition check in dynamic rewrite
        rw!("mult-zero"; "(* ?x 0)" => "(0)"),
        rw!("mult-identity"; "(* ?x 1)" => "(?x)"),
        rw!("mult-two"; "(* ?x 2)" => "(<< ?x 1)"),
        // rw!("mult-four"; "(* ?x 4)" => "(<< ?x 2)"),
        ];
        
        if with_all_arith{
            let adv_artih = vec![
            rw!("mult-commute"; "(* ?x ?y)" => "(* ?y ?x)"),
            rw!("add-commute"; "(+ ?x ?y)" => "(+ ?y ?x)"),
            rw!("add-associate"; "(+ (+ ?x ?y) ?z)" => "(+ ?x (+ ?y ?z))"),
            rw!("add-identity"; "(+ ?x 0)" => "(?x)"),
    
            // rw!("mult-associate"; "(* (* ?x ?y) ?z)" => "(* ?x (* ?y ?z))"),
            // rw!("mult-neg"; "(* ?x (- ?y))" => "(- (* ?x ?y))"),
    
            rw!("and-commute"; "(& ?x ?y)" => "(& ?y ?x)"),
            // rw!("and-associate"; "(& (& ?x ?y) ?z)" => "(& ?x (& ?y ?z))"),
            // rw!("and-identity"; "(& ?x 1)" => "(?x)"),
            rw!("and-zero"; "(& ?x 0)" => "(0)"),
            // rw!("and-double"; "(& ?x ?x)" => "(?x)"),
            // rw!("and-double-rev"; "(?x)" => "(& ?x ?x)"),
            // rw!("and-inverse"; "(& ?x (~ ?x))" => "(0)"),
    
            // rw!("mult-over-add"; "(* ?a (+ ?b ?c))" => "(+ (* ?a ?b) (* ?a ?c))"),
            // rw!("and-over-add"; "(& ?a (+ ?b ?c))" => "(+ (& ?a ?b) (& ?a ?c))"),
            rw!("mult-over-add-rev"; "(+ (* ?a ?b) (* ?a ?c))" => "(* ?a (+ ?b ?c))"),
    
            // rw!("sub-to-neg"; "(-- ?a ?b)" => "(+ ?a (- ?b))"),
            // rw!("neg-to-not"; "(- ?x)" => "(+ (~ ?x) 1)"),
        ];

        arith_rules.extend(adv_artih);
    }

    arith_rules
}

// Rewrites over Stores and Loads
fn array_rewrites(with_array_rewrites:bool) -> Vec<Rewrite<AstNode<SimpleIR>, GroupedAnalysis>> {
    if with_array_rewrites{
        vec![
            rw!("Load2D_with_1D"; "(Load2D ?A ?i ?j)" => "(Load (Load ?A ?i) ?j)"),
            rw!("Store2D_with_1D"; "(Store2D ?A ?i ?j ?v)" => "(Store (Load ?A ?i) ?j ?v)"), // this one is arguable lol
            // rw!("Load1D_to_2D"; "(Load ?A ?i)" => "(Load2D ?A 0 ?i)"), // Add singleton dimension
            // rw!("Store1D_to_2D"; "(Store ?A ?i ?v)" => "(Store2D ?A 0 ?i ?v)"), // Add singleton dimension
            rw!("Load2D_transpose"; "(Load2D ?A ?i ?j)" => "(Load2D (Tpose ?A) ?j ?i)"),
        ]
    } else {
        vec![]
    }
}

fn function_rewrites() -> Vec<Rewrite<AstNode<SimpleIR>, GroupedAnalysis>> {
    vec![
        rw!("FuncRename"; "(Fn ?b)" => {
                FunctionRename {}
            })
    ]
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct LoopTile {
    loop_name: Var,
    iter_var: Var,
    lower_bound: Var,
    upper_bound: Var,
    step: Var,
    body: Var,
    tile_size: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct LoopReorder {
    loop_names: Vec<Var>,
    iter_vars: Vec<Var>,
    lower_bounds: Vec<Var>,
    upper_bounds: Vec<Var>,
    steps: Vec<Var>,
    body: Var,
    reorder: Vec<usize>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct LoopUnroll {
    iter_var: Var,
    lower_bound: Var,
    upper_bound: Var,
    step: Var,
    body: Var,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct ConstPropagate {}

#[derive(Debug, Clone, PartialEq, Eq)]
struct FunctionRename {}


impl Applier<AstNode<SimpleIR>,GroupedAnalysis> for LoopReorder{
    fn apply_one(&self, egraph: &mut SimpleLangEGraph, matched_id: Id, subst: &Subst, _searcher_pattern: Option<&PatternAst<AstNode<SimpleIR>>>, _rule_name: Symbol) -> Vec<Id> {
        
        // static mut COUNT:u32 = 0;
        // println!("Reorder!");

        let loop_name_id = self.loop_names.iter().map(|v| subst[*v]).collect_vec();
        let iter_var_id = self.iter_vars.iter().map(|v| subst[*v]).collect_vec();
        let lb_id = self.lower_bounds.iter().map(|v| subst[*v]).collect_vec();
        let ub_id = self.upper_bounds.iter().map(|v| subst[*v]).collect_vec();
        let sp_id = self.steps.iter().map(|v| subst[*v]).collect_vec();
        let b_id = subst[self.body];

        let reorder_permutation = self.reorder.to_owned();
        
        // let inner_most_pos = reorder_permutation.last().expect("reorder vec empty!").to_owned();
        // let inner_most_loop_children = vec![
        //     iter_var_id[inner_most_pos],
        //     lb_id[inner_most_pos],
        //     ub_id[inner_most_pos],
        //     sp_id[inner_most_pos],
        //     b
        // ];

        let mut nested_loop = b_id;

        for reorder_position in reorder_permutation.iter().rev() {
            let idx = reorder_position.to_owned();
            
            let nested_loop_children = vec![
                loop_name_id[idx],
                iter_var_id[idx],
                lb_id[idx],
                ub_id[idx],
                sp_id[idx],
                nested_loop
            ];

            nested_loop = add_ast_to_egraph(egraph, SimpleIR::ForLoop, nested_loop_children);
        }

        // nested loop ends as the top loop

        if egraph.union(matched_id, nested_loop) {
            egraph.rebuild();
            // let _ = egraph.dot().to_dot(format!("loop_tiled.dot"));
            vec![nested_loop]
        } else {
            vec![]
        }
    }
}


impl Applier<AstNode<SimpleIR>,GroupedAnalysis> for LoopTile{
    fn apply_one(&self, egraph: &mut SimpleLangEGraph, matched_id: Id, subst: &Subst, _searcher_pattern: Option<&PatternAst<AstNode<SimpleIR>>>, _rule_name: Symbol) -> Vec<Id> {
        
        // static mut COUNT:u32 = 0;
        // println!("Tiling!");

        let loop_name_id = subst[self.loop_name];
        let iter_var_id = subst[self.iter_var];
        let lb_id = subst[self.lower_bound];
        let ub_id = subst[self.upper_bound];
        let sp_id = subst[self.step];
        let b_id = subst[self.body];

        let tile_size = self.tile_size.try_into().expect("Cannot fit tile:usize into i32");

        // Set up the Outer loop:
        // We will use the same outer variable, iterating over the same bound with a larger step size
        // let outer_loop_name = format!("outer_tiling_loop_{}_{}", tile_size, matched_id);
        let outer_loop_name_id = loop_name_id;

        let outer_loop_var_id = iter_var_id; 
        let outer_lower_bound_id = lb_id;
        let outer_upper_bound_id = ub_id;

        // the outer step var is actually tile_size * inner_step_size
        let step_size_val = (&egraph[sp_id]).data.const_folding.clone().expect("Step Size does not have constant bound! - This should be caught by conditional applier!");
        let outer_step_size = tile_size * (step_size_val);
        let outer_step_id = add_ast_to_egraph(egraph, SimpleIR::Constant(outer_step_size), vec![]);
        // verify the analysis data is added:
        // println!("The new step id:{:?}", (&egraph[outer_step_id]).data.const_folding);

        // Set up the Inner Loop

        // Inner loop iterates from 0 to 0 + tile_size
        // Original iter var inside loop is replaced with outer loop var + inner loop var

        // let inner_loop_var_name = format!("i_tile_{}_{}_{}", tile_size, matched_id, unsafe {COUNT});
        let inner_loop_name = format!("inner_tiled_loop_{}_{}", tile_size, matched_id);
        let inner_loop_name_id = add_ast_to_egraph(egraph, SimpleIR::Variable(inner_loop_name.into()), vec![]);
        
        let inner_loop_var_name = format!("i_tile_{}_{}", tile_size, matched_id);
        let inner_loop_var_id = add_ast_to_egraph(egraph, SimpleIR::Variable(inner_loop_var_name.into()), vec![]);

        let inner_lower_bound_id = add_ast_to_egraph(egraph, SimpleIR::Constant(0), vec![]);
        let inner_upper_bound_id = add_ast_to_egraph(egraph, SimpleIR::Constant(tile_size), vec![]);
        let inner_step_id = sp_id;

        // Create the modified block for the inner loop
        // The original block with the iter_var replaced with (inner_iter + outer_iter)
        
        // let temporary_var_name = format!("i_outer_clone_{}_{}_{}", tile_size, matched_id, unsafe {COUNT}); // This is a placeholder to do the replacement with
        let temporary_var_name = format!("i_outer_clone_{}_{}", tile_size, matched_id); // This is a placeholder to do the replacement with
        debug!("E-Nodes in the Outer Iter id({iter_var_id}): {:?}", egraph[iter_var_id].nodes);

        // stupid but make sure the temporary_var name?????
        debug!("{temporary_var_name}");
        let hidden_id = egraph.lookup(AstNode::leaf(SimpleIR::Variable((&temporary_var_name).into())));
        if let Some(real_temp_id) = hidden_id {
            debug!("This node is linked with {real_temp_id}!");
        } else {
            debug!("New ID!");
        }
        let temporary_outer_loop_var_id = add_ast_to_egraph(egraph, SimpleIR::Variable(temporary_var_name.into()), vec![]); // Previously I used an uncanonical add - is that needed rn?
        debug!("E-Nodes in the Temporary id({temporary_outer_loop_var_id}): {:?}", egraph[temporary_outer_loop_var_id].nodes);

        // create the sum variable:
        let tiled_arg_id = add_ast_to_egraph(egraph, SimpleIR::Add, vec![temporary_outer_loop_var_id, inner_loop_var_id]);
        
        // Do the replacement:
        // Create a new body where we replace access to the original index with accesses to original index + inner_index
        // F(i) -> F(i + ii)

        debug!("Orignial Outer Iter id: {iter_var_id}, Inner Id: {inner_loop_var_id}, Temporary Id: {temporary_outer_loop_var_id}, Tiled Arg Id: {tiled_arg_id}");
        let inner_body_id = replace_arg_and_union(egraph, b_id, iter_var_id, tiled_arg_id, Some(temporary_outer_loop_var_id));
        
        // // Add the replacements to be done
        // let mut replacement_ids_map: HashMap<Id, (Id, Option<Id>)> = HashMap::new(); // Original Id -> (Replacement Id, Option<Temporary Id>)
        // replacement_ids_map.insert(iter_var_id, (tiled_arg_id, Some(temporary_outer_loop_var_id))); // repalce original iter_var_id with the tiled iterator
        // // for (outer_iter_arg, inner_iter_arg) in zip(outer_iter_args.clone(), inner_iter_args.clone()){
        // //     replacement_ids_map.insert(outer_iter_arg, (inner_iter_arg, None)); // repalce the original iter_arg (outer) with the the new inner iter_arg
        // // }

        // // The top_class_Id is the old body_id
        // let inner_body_id = replace_multargs_and_union(egraph, b_id, replacement_ids_map);

        // // Verify Tile IDs
        // println!("Inner Tile LB Value:{:?}", (&egraph[inner_lower_bound_id]).data.const_folding);
        // println!("Inner Tile UB Value:{:?}", (&egraph[inner_upper_bound_id]).data.const_folding);
        // println!("Inner Tile ST Value:{:?}", (&egraph[inner_step_id]).data.const_folding);

        //         //Verify Tile IDs
        // println!("Outer Tile LB Value:{:?}", (&egraph[outer_lower_bound_id]).data.const_folding);
        // println!("Outer Tile UB Value:{:?}", (&egraph[outer_upper_bound_id]).data.const_folding);
        // println!("Outer Tile ST Value:{:?}", (&egraph[outer_step_id]).data.const_folding);



        // Create the inner loop
        let inner_loop_children = vec![inner_loop_name_id, inner_loop_var_id, inner_lower_bound_id, inner_upper_bound_id, inner_step_id, inner_body_id];
        let inner_loop_id = add_ast_to_egraph(egraph, SimpleIR::ForLoop, inner_loop_children);

        // Create the outer loop
        let outer_loop_children = vec![outer_loop_name_id, outer_loop_var_id, outer_lower_bound_id, outer_upper_bound_id, outer_step_id, inner_loop_id];
        let outer_loop_id = add_ast_to_egraph(egraph, SimpleIR::ForLoop, outer_loop_children);

        // unsafe {
        //  COUNT += 1;
        // }

        if egraph.union(matched_id, outer_loop_id) {
            egraph.rebuild();
            // let _ = egraph.dot().to_dot(format!("loop_tiled.dot"));
            vec![outer_loop_id]
        } else {
            vec![]
        }
    }
}

impl Applier<AstNode<SimpleIR>,GroupedAnalysis> for LoopUnroll{
    fn apply_one(&self, egraph: &mut SimpleLangEGraph, matched_id: Id, subst: &Subst, _searcher_pattern: Option<&PatternAst<AstNode<SimpleIR>>>, _rule_name: Symbol) -> Vec<Id> {
        
        // static mut COUNT:u32 = 0;

        let iter_var_id = subst[self.iter_var];
        let lb_id = subst[self.lower_bound];
        let ub_id = subst[self.upper_bound];
        let sp_id = subst[self.step];
        let b_id = subst[self.body];

        // for each x in the range lb .. up + sp_id
        // create a new id replacing iter_var_id with x
        // Block the vec of them 
        let lb_val = (&egraph[lb_id]).data.const_folding.clone().expect("Lower Bound does not have constant bound! - This should be caught by conditional applier!");
        let ub_val = (&egraph[ub_id]).data.const_folding.clone().expect("Upper Bound does not have constant bound! - This should be caught by conditional applier!");
        let step_size_val = (&egraph[sp_id]).data.const_folding.clone().expect("Step Size does not have constant bound! - This should be caught by conditional applier!");


        let mut unrolled_loop = vec![];
        for i in (lb_val..ub_val).step_by(step_size_val as usize) {
            let const_id = add_ast_to_egraph(egraph, SimpleIR::Constant(i), vec![]);
            // println!("const_id: {const_id}, iter_id: {iter_var_id}");
            let inner_body_id = replace_arg_and_union(egraph, b_id, iter_var_id, const_id, None); // I think there is an issue with constantly replacing iter_var_id
            // println!("old_b_id: {b_id}, iter_id: {inner_body_id}");

            unrolled_loop.push(inner_body_id);
        }

        let block_id =add_ast_to_egraph(egraph, SimpleIR::Block,unrolled_loop);
        if egraph.union(matched_id, block_id) {
            egraph.rebuild();
            vec![block_id]
        } else {
            vec![]
        }
    }
}

impl Applier<AstNode<SimpleIR>,GroupedAnalysis> for ConstPropagate {
    fn apply_one(&self, egraph: &mut SimpleLangEGraph, matched_id: Id, subst: &Subst, _searcher_pattern: Option<&PatternAst<AstNode<SimpleIR>>>, _rule_name: Symbol) -> Vec<Id>{
        let Some(const_value) = egraph[matched_id].data.const_folding else {return vec![]}; 

        let const_val_id = add_ast_to_egraph(egraph, SimpleIR::Constant(const_value), vec![]);
        if egraph.union(matched_id, const_val_id) {
            egraph.rebuild();
            vec![const_val_id]
        } else {
            vec![]
        }
    }
}

impl Applier<AstNode<SimpleIR>,GroupedAnalysis> for FunctionRename {
    fn apply_one(&self, egraph: &mut SimpleLangEGraph, matched_id: Id, subst: &Subst, _searcher_pattern: Option<&PatternAst<AstNode<SimpleIR>>>, _rule_name: Symbol) -> Vec<Id>{
        
        // let eclass = egraph[matched_id].clone();
        // let fn_parents:Vec<(&AstNode<SimpleIR>, Id)> = eclass.parents().map(|x: (&AstNode<SimpleIR>, Id)| x).collect();
        let mut parent_libs = vec![];
        // let mut lib_calls = vec![];
        for (parent_node, parent_id) in egraph[matched_id].parents() { // if Function Definitions have LibID parents, this is the same function with multiple lib names.
            // functions of same name should be unioned
            match parent_node.operation() {
                SimpleIR::Lib(lib_id) => {
                    //  egraph.union(matched_id, parent_id);
                    //  egraph.rebuild();
                    parent_libs.push((parent_node, parent_id, *lib_id));
                    // let lib_var: AstNode<SimpleIR, Id> = SimpleIR::lib_var(*lib_id);

                    // let eclass_id_of_lib = egraph.lookup(lib_var);
                    // match eclass_id_of_lib {
                    //     Some(x) => {lib_calls.push(x);},
                    //     None => {println!("LibVar {lib_id} not in e-graph?")}
                    // }
                }
                _ => {}
            }
        }

        // let parent_ids = parent_libs.iter().map(|(_, x, _)| *x).collect::<Vec<Id>>();
        // // match parent_libs.len() {
        // //     0 | 1 => {}
        // //     2 => {egraph.union(parent_libs[0], parent_libs[1]);}
        // //     _ => {
        // //         let parent_1 = parent_libs[0];
        // //         for parent_id in parent_libs{
        // //             egraph.union(parent_1, parent_id);
        // //         }
        // //     }
        // // }

        // if parent_libs.len() >= 2 {
        //     // let parent_1 = parent_libs[0];
        //     // let lib_call_1 = lib_calls[0];
        //     // for parent_id in parent_libs{
        //     //     egraph.union(parent_1, parent_id);
        //     // }
        //     // for lib_var_id in lib_calls{
        //     //     egraph.union(lib_call_1, lib_var_id);
        //     // }

        //     let (_, _, parent_lib_id) = parent_libs[0];
        //     for (parent_node, parent_id) in &mut egraph[matched_id].parents(){
        //         if parent_ids.contains(&parent_id) {
        //             let children = parent_node.args();
        //             let b0 = children[0];
        //             let b1 = children[1];
        //             let renamed_lib = AstNode::new(SimpleIR::Lib(parent_lib_id), [b0, b1]);
        //             *parent_node = renamed_lib;
        //         }
        //     }
        //         // for (parent_node, parent_id, _lib_num) in parent_libs{
        //         //     let children = parent_node.args();
        //         //     let b0 = children[0];
        //         //     let b1 = children[1];
        //         //     let renamed_lib = AstNode::new(SimpleIR::Lib(parent_lib_id), [b0, b1]);
        //         //     *parent_node = renamed_lib;
        //         // }   

        // }



        egraph.rebuild();

        vec![]

    }
} 
// pub fn get_loop_rewrite_rules() -> Vec<Rewrite<AstNode<SimpleIR>, GroupedAnalysis>>  {
//     let mut rules : Vec<Rewrite<AstNode<SimpleIR>, GroupedAnalysis>> = vec![];
//     // LOOP REORDER
//     rules.push(
//         rw!("loop-reorder"; "(Loop ?start1 ?end1 ?step1 (Loop ?start2 ?end2 ?step2 ?b ))" => "(Loop ?start2 ?end2 ?step2 (Loop ?start1 ?end1 ?step1 ?b ))"),
//         // Add more trivial rewrites here
//     );
//     let target_inner_bound: u32 = 1;
//     let bound_morph_name = format!("bound-morph-{}", target_inner_bound);
//     rules.push(
//         rw!(bound_morph_name; "(Loop ?start1 ?end1 ?step1 (Loop ?start2 ?end2 ?step2 ?b))" => {
//             BoundMorph { 
//                 inner_lower_bound: "?start1".parse().unwrap(), 
//                 inner_upper_bound: "?end1".parse().unwrap(), 
//                 inner_step: "?step1".parse().unwrap(), 
//                 outer_lower_bound: "?start2".parse().unwrap(), 
//                 outer_upper_bound: "?end2".parse().unwrap(), 
//                 outer_step: "?step2".parse().unwrap(), 
//                 loop_body: "?b".parse().unwrap(),
//                 target_inner_bound: target_inner_bound 
//             }
//         } if valid_bound_morph(target_inner_bound))
//     );


//     // LOOP BOUND MORPHING
//     todo!("Implement get_loop_rewrite_rules");
// }

// #[derive(Debug, Clone, PartialEq, Eq)]
// struct BoundMorph {
//     inner_lower_bound: Var,
//     inner_upper_bound: Var,
//     inner_step: Var,
//     outer_lower_bound: Var,
//     outer_upper_bound: Var,
//     outer_step: Var,
//     loop_body: Var,
//     target_inner_bound: u32,
// }

// impl Applier<AstNode<SimpleIR>,GroupedAnalysis> for BoundMorph{
//     fn apply_one(&self, egraph: &mut SimpleLangEGraph, matched_id: Id, subst: &Subst, _searcher_pattern: Option<&PatternAst<AstNode<SimpleIR>>>, _rule_name: Symbol) -> Vec<Id> {
//         let lower_bound_id = subst[self.inner_lower_bound];
//         let upper_bound_id = subst[self.inner_upper_bound];
//         let step_id = subst[self.inner_step];
//         let outer_lower_bound_id = subst[self.outer_lower_bound];
//         let outer_upper_bound_id = subst[self.outer_upper_bound];
//         let outer_step_id = subst[self.outer_step];
//         let loop_body_id = subst[self.loop_body];
//         let target_inouter_step_sizener_bound = self.target_inner_bound as i32;

//         //We will superset the partiallibcost anaylsis to include constant propagation

//         // assume lower_bound, upper_bound, step are all constants
//         // let lower_bound = &egraph[lower_bound_id].data;
//         // let upper_bound = &egraph[upper_bound_id].data;
        
//         let inner_loop_id: Id = todo!();
//         let Some(num_iterations) = egraph[inner_loop_id].data.const_folding else {panic!("Conditional Bound Checker / Constant Folding Failed - Variable Bounds!")};
//         let Some(outer_num_iterations) = egraph[matched_id].data.const_folding else {panic!("Conditional Bound Checker / Constant Folding Failed - Variable Bounds!")};
//         // Work out the factor of inner target loop
//         let target_outer_iterations = (num_iterations * outer_num_iterations) / (target_inner_bound);

//         match (egraph[outer_lower_bound_id].data.const_folding) {
//             Some(outer_lower_bound) => {
//                 // In this case the loop bound is easy
//             }
//             None => {
//                 // Outer lower bound is a variable
//                 // In this case I need to do
//             }
//         }
//         // Work out the new outer loop bounds
//         let new_outer_lower_bound = outer_lower_bound;
//         let new_outer_upper_bound = new_outer_lower_bound + target_outer_iterations * outer_step;

//         // new inner loop bounds will be simple - with assumed step = 1 -> for generalization purposes
//         let new_inner_lower_bound = 0;
//         let new_inner_upper_bound = target_inner_bound;
//         let new_inner_step = 1;

//         // Add the changes to the e-graph
//         let new_inner_lower_bound_id = egraph.add(AstNode::new(SimpleIR::Constant(new_inner_lower_bound), vec![]));
//         let new_inner_upper_bound_id = egraph.add(AstNode::new(SimpleIR::Constant(new_inner_upper_bound), vec![]));
//         let new_inner_step_id = egraph.add(AstNode::new(SimpleIR::Constant(new_inner_step), vec![]));

//         let new_outer_lower_bound_id = egraph.add(AstNode::new(SimpleIR::Constant(new_outer_lower_bound), vec![]));
//         let new_outer_upper_bound_id = egraph.add(AstNode::new(SimpleIR::Constant(new_outer_upper_bound), vec![]));
//         let new_outer_step_id = egraph.add(AstNode::new(SimpleIR::Constant(outer_step), vec![]));

//         let new_inner_loop_id = egraph.add(AstNode::new(SimpleIR::Loop, vec![new_inner_lower_bound_id, new_inner_upper_bound_id, new_inner_step_id, loop_body_id]));
//         let new_outer_loop_id = egraph.add(AstNode::new(SimpleIR::Loop, vec![new_outer_lower_bound_id, new_outer_upper_bound_id, new_outer_step_id, new_inner_loop_id]));

//         if egraph.union(matched_id, new_outer_loop_id) {
//             egraph.rebuild();
//             vec![new_outer_loop_id]
//         } else {
//             vec![]
//         }
//     }
// }