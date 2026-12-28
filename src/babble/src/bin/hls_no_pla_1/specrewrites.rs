use babble::det::HashMap;
use crate::lang::{add_ast_from_op_to_egraph, add_ast_to_egraph, MLIRLang, MLIROps};
use crate::hls_beam::GroupedAnalysis;

use core::panic;
use std::convert::TryInto;
use std::{
    hash::Hash,
};
use egg::{rewrite as rw, Id, Language, LanguageChildren, Subst, Var, Rewrite, Pattern, Applier, PatternAst, Symbol};
use indexmap::IndexSet;

use babble::ast_node::AstNode;
use itertools::Itertools;
use log::debug;

type MLIRLangEgraph = egg::EGraph<AstNode<MLIRLang>, GroupedAnalysis>;

const MAX_BLOCK_SIZE: u8 = 4;

// Function that creates a sub-egraph from the original, starting at the top_class_id, and including the save_ids
pub fn create_sub_egraph(egraph:&mut MLIRLangEgraph, top_class_id: Id, save_ids: Vec<Id>) -> MLIRLangEgraph{
    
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

fn replace_arg_in_egraph(egraph: &mut MLIRLangEgraph, old_id: Id, new_id: Id) {
    // WARNING WILL ONLY WORK IF replacement_id does not refernce the original id
    // This effectively works by unioning the two UNEQUAL Classes, and then removing the original_id nodes
    // debug!("Ids in Subgraph {:?}", egraph.classes().map(|c| c.id).collect::<Vec<Id>>());
    // debug!("Old Id: {old_id}, New Id : {new_id}");
    // we have to preserve cyclic nodes // These are identity rewrites -> MultiNode cycles I think I am cooked?
    


    // The raw-id helpers below (remove_class_exprs, the class scan)
    // do not canonicalize, so a stale id panics with "no entry found for key".
    let old_id = egraph.find(old_id);
    let new_id = egraph.find(new_id);
    let replacement_eclass = &egraph[new_id];
    let mut replacement_enodes = replacement_eclass.nodes.clone();


    // Check for nodes of old_id that are cyclic (reference them selves)
    // We need to save these as they are identity relations

    // let mut cyclic_nodes = vec![];
    let mut e_class_nodes = egraph[old_id].nodes.clone();
    for n in &mut e_class_nodes{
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

fn replace_arg_and_union(egraph: &mut MLIRLangEgraph, top_class_id: Id, original_id: Id, replacement_id: Id, temporary_id:Option<Id>) -> Id {
    // WARNING WILL ONLY WORK IF replacement_id does not refernce the original id
    // If it does then create an indepent class to original ID that is a clone -> make sure they have different IDs -> Pass this in as the temporary_id
    // This function will union the clone class and the original id
    // then remove the clone node from the unioned id

    if std::env::var("LEMONADE_TILE_DIAG").is_ok() {
        let kids = egraph.get_all_child_ids(top_class_id);
        let o = egraph.find(original_id);
        let t = egraph.find(top_class_id);
        let is_parent = egraph[top_class_id].parents().any(|(_, p)| egraph.find(p) == o);
        let top_parent_in_kids = egraph[top_class_id].parents().filter(|(_, p)| kids.contains(&egraph.find(*p))).count();
        if !kids.contains(&o) || is_parent || top_parent_in_kids > 0 {
            for (n, p) in egraph[top_class_id].parents() { eprintln!("TILE_DIAG  parent_of_top class={} node={:?}", egraph.find(p), n); }
            for (n, p) in egraph[o].parents() { eprintln!("TILE_DIAG  parent_of_orig class={} node={:?}", egraph.find(p), n); }
            eprintln!("TILE_DIAG  top_nodes={:?}", egraph[top_class_id].nodes);
            eprintln!("TILE_DIAG top={t} orig={o} orig_in_body={} orig_is_parent_of_top={is_parent} parents_of_top_inside_body={top_parent_in_kids} orig_nodes={:?}", kids.contains(&o), egraph[o].nodes);
        }
    }
    // If the variable being replaced is not reachable from the body,
    // the substitution is the identity. The sub-egraph below would not contain `original_id`
    // and `replace_arg_in_egraph` would panic with "Invalid id". Return the body unchanged,
    // which is what the full path produces whenever it does not panic.
    {
        let orig = egraph.find(original_id);
        if !egraph.get_all_child_ids(top_class_id).contains(&orig) {
            if let Some(t_id) = temporary_id {
                replace_arg_in_egraph(egraph, t_id, original_id);
                egraph.rebuild();
            }
            return egraph.find(top_class_id);
        }
    }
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

fn valid_tile(lb: &'static str, ub: &'static str, step_size: &'static str, matched_name: &'static str, tile_size: usize, loop_name: String) -> impl Fn(&mut MLIRLangEgraph, Id, &Subst) -> bool {
    let lower_bound: Var = lb.parse().unwrap();
    let upper_bound: Var = ub.parse().unwrap();
    let step_size: Var = step_size.parse().unwrap();
    let matched_name: Var = matched_name.parse().unwrap();

    
    move |egraph, matched_id, subst| {
        // println!("matching the for loop? -- {:?}", matched_id);
        // The bound range must both be constant and greater than the tile size
        let lower_bound= egraph[subst[lower_bound]].data.const_folding;
        let upper_bound = egraph[subst[upper_bound]].data.const_folding;
        let step_size = egraph[subst[step_size]].data.const_folding;
        let matched_loop_name = egraph[subst[matched_name]].id;

        // let same_name = matched_name == loop_name; // somehow comapre the matched_name and the loop name

        // compare loop_name by finding/adding name to egraph and seeing if same ID.
        // let true_name_id = add_ast_to_egraph(egraph, MLIRLang::Variable(loop_name.into()), vec![]);
        
        // let true_loop_name_node = AstNode::new(MLIRLang::Variable(loop_name.as_str().into()), vec![]);
        let true_loop_name_node = AstNode::new(
            MLIRLang::new_var(loop_name.as_str()), 
            vec![]
        );

        let name_id_opt = egraph.lookup(true_loop_name_node); 

        if let (Some(lb), Some(ub), Some(s), Some(true_name_id)) = (lower_bound, upper_bound, step_size, name_id_opt) {
            let same_name = matched_loop_name == true_name_id; // somehow comapre the matched_name and the loop name
            let x = (ub - lb) / s;
            // info!("Lop Iterations for class {_matched_id} : {x}");
                        
            (x as usize > tile_size) && same_name && tile_size > 1
        } else {
            false
        }
    }
}

fn valid_name(matched_name: &'static str, loop_name: String) -> impl Fn(&mut MLIRLangEgraph, Id, &Subst) -> bool {
    
    let matched_name: Var = matched_name.parse().unwrap();

    move |egraph, matched_id, subst| {
        let matched_loop_name = egraph[subst[matched_name]].id;
        
        // let true_loop_name_node = AstNode::new(MLIRLang::Variable(loop_name.as_str().into()), vec![]);
        let true_loop_name_node = AstNode::new(
            MLIRLang::new_var(loop_name.as_str()), 
            vec![]
        );

        let name_id_opt = egraph.lookup(true_loop_name_node); 

        if let Some(true_name_id) = name_id_opt {
            true_name_id == matched_loop_name
        } else {
            false
        }
        // let same_name = matched_name == loop_name; // somehow comapre the matched_name and the loop name
    }
}

fn valid_unroll(lb: &'static str, ub: &'static str, step_size: &'static str) -> impl Fn(&mut MLIRLangEgraph, Id, &Subst) -> bool {
    let lower_bound: Var = lb.parse().unwrap();
    let upper_bound: Var = ub.parse().unwrap();
    let step_size: Var = step_size.parse().unwrap();

    move |egraph, _matched_id, subst| {
        // The bound range must both be constant and greater than the tile size
        let lower_bound= egraph[subst[lower_bound]].data.const_folding;
        let upper_bound = egraph[subst[upper_bound]].data.const_folding;
        let step_size = egraph[subst[step_size]].data.const_folding;
        !([lower_bound, upper_bound, step_size].iter().any(|&x| x.is_none()))
    }
}

fn is_for_loop_iter_var() -> impl Fn(&mut MLIRLangEgraph, Id, &Subst)  -> bool {
    // We will only tile if it is both valid
    // I think to adress when they are applied, i need to modify the scheduler :o

    move |egraph, matched_id: Id, _| {    
        egraph[matched_id].parents().into_iter()
        .any(|(parent_node, _)| 
            {
                let part_of_loop = matches!(parent_node.operation().get_op(), MLIROps::ForLoop | MLIROps::YieldForLoop);
                let is_arg_one = parent_node.args().get(1).is_some_and(|&x| x == matched_id);            
                part_of_loop && is_arg_one// is part of a for loop
                // If has iterator in a for loop can apply the ?x --> 0 + ?x
            })
        }
    }   

fn idx_is_for_loop_iter_var(idx: &'static str) -> impl Fn(&mut MLIRLangEgraph, Id, &Subst)  -> bool {
    // We will only tile if it is both valid
    // I think to adress when they are applied, i need to modify the scheduler :o
    let matched_idx: Var = idx.parse().unwrap();

    move |egraph, _matched_id: Id, subst| {    
        let matched_idx_id = egraph[subst[matched_idx]].id;
        
        egraph[matched_idx_id].parents().into_iter()
        .any(|(parent_node, _)| 
            {
                let part_of_loop = matches!(parent_node.operation().get_op(), MLIROps::ForLoop | MLIROps::YieldForLoop);
                let is_arg_one = parent_node.args().get(1).is_some_and(|&x| x == matched_idx_id);            
                part_of_loop && is_arg_one// is part of a for loop
                // If has iterator in a for loop can apply the ?x --> 0 + ?x
            })
        }
    }   

fn is_conditon(cond: &'static str) -> impl Fn(&mut MLIRLangEgraph, Id, &Subst)  -> bool {
    let matched_cond: Var = cond.parse().unwrap();
    // We will only tile if it is both valid
    // I think to adress when they are applied, i need to modify the scheduler :o
    move |egraph, _matched_id: Id, subst| {
        let matched_cond_id = egraph[subst[matched_cond]].id;
        // get the parent of the current node
        egraph[matched_cond_id].parents().into_iter()
        .any(|(parent_node, _)| 
            {
                let part_of_loop = matches!(parent_node.operation().get_op(), MLIROps::IfThen | MLIROps::IfThenElse | MLIROps::YieldingIfThen | MLIROps::YieldingIfThenElse);
                let is_arg_zero = parent_node.args().first().is_some_and(|&x| x == matched_cond_id);            
                part_of_loop && is_arg_zero// is part of a for loop
                // If condition of an if-then/if-else then we can modify to include dummy bools)
            })
    }
}

#[must_use] 
pub fn get_remove_yield() -> Vec<Rewrite<AstNode<MLIRLang>, GroupedAnalysis>> { 
    vec![
        rw!("RemoveYieldForLoop"; "(YieldForLoop ?name ?i ?lb ?ub ?stp ?iarg ?init ?body ?yield)" => {
            YieldForLoop{
            name: "?name".parse().unwrap(),
            iter_var: "?i".parse().unwrap(),
            lower_bound: "?lb".parse().unwrap(),
            upper_bound: "?ub".parse().unwrap(),
            step: "?stp".parse().unwrap(),
            iterarg: "?iarg".parse().unwrap(),
            init_val: "?init".parse().unwrap(),
            body: "?body".parse().unwrap(),
            yieldarg: "?yield".parse().unwrap(),
        }}),
        rw!("RemoveYieldIfThen"; "(YieldIfThen ?cond ?body ?yield)" => {
            YieldIfThen{
            cond: "?cond".parse().unwrap(),
            body: "?body".parse().unwrap(),
            yieldarg: "?yield".parse().unwrap(),
        }}),
        rw!("RemoveYieldIfThenElse"; "(YieldIfThenElse ?cond ?tbody ?tyield ?fbody ?fyield)" => {
            YieldIfThenElse{
            cond: "?cond".parse().unwrap(),
            thenbody: "?tbody".parse().unwrap(),
            thenyieldarg: "?tyield".parse().unwrap(),
            elsebody: "?fbody".parse().unwrap(),
            elseyieldarg: "?fyield".parse().unwrap(),
        }}),
    ]
}

#[must_use] 
pub fn get_add_yield() -> Vec<Rewrite<AstNode<MLIRLang>, GroupedAnalysis>> { 
    vec![
        rw!("AddYieldForLoop"; "(Block (Store ?arr 0 ?val) ForLoop ?name ?lb ?ub ?stp (Block ?body (Store ?arr 0 ?new_val))" => {
            YieldLikeForLoop{
                name: "?name".parse().unwrap(),
                iter_var: "?i".parse().unwrap(), // we will need to add this to the pattern
                lower_bound: "?lb".parse().unwrap(),
                upper_bound: "?ub".parse().unwrap(),
                step: "?stp".parse().unwrap(), // only support unrolling with step size of 1 for now
                body: "?body".parse().unwrap(),
                tmp_arry: "?arr".parse().unwrap(),
                init_val: "?val".parse().unwrap(),
                update_val: "?new_val".parse().unwrap(),
            }
        })
    ]
}

fn make_join_block_rule(len: u8) -> Rewrite<AstNode<MLIRLang>, GroupedAnalysis> {
    let inner_len = len - 1;
    let match_patterns = (0..inner_len).map(|j| format!("?x{j}")).collect_vec();
    let match_patern_string = match_patterns.join(" ");
    let matches_as_vars = match_patterns
        .iter()
        .map(|pattern| pattern.parse().unwrap())
        .collect_vec();

    let join_rw_name = format!("join_block{len}");
    let join_lhs: Pattern<AstNode<MLIRLang>> = format!("(Block (Block {match_patern_string}) ?new)").parse().unwrap();

    rw!(join_rw_name; join_lhs => {JoinBlock{child_vars: matches_as_vars, new_var: "?new".parse().unwrap()}})
}

fn make_split_block_rule(len: u8) -> Rewrite<AstNode<MLIRLang>, GroupedAnalysis> {
    let match_patterns = (0..len).map(|j| format!("?x{j}")).collect_vec();
    let match_patern_string = match_patterns.join(" ");
    let matches_as_vars = match_patterns
        .iter()
        .map(|pattern| pattern.parse().unwrap())
        .collect_vec();

    let sum_rw_name = format!("split_block{len}");
    let sum_lhs: Pattern<AstNode<MLIRLang>> = format!("(Block {match_patern_string})").parse().unwrap();

    rw!(sum_rw_name; sum_lhs => {SplitBlock{child_vars: matches_as_vars}})
}

#[must_use] 
pub fn get_block_rewrites(with_join_block: bool, with_split_block: bool) -> Vec<Rewrite<AstNode<MLIRLang>, GroupedAnalysis>> { 
    let mut block_rws = vec![
        rw!("SingleBlock"; "(Block ?x)" => "?x")
    ];

    // use the same extending style as optimult

    for len in 2..=MAX_BLOCK_SIZE { // Arbitrarly choose blocks of size 8, but this can be easily extended
        
        if with_join_block{
            block_rws.push(make_join_block_rule(len));
        }
        if with_split_block{
            block_rws.push(make_split_block_rule(len));
        }
    }

    block_rws
}

pub fn get_split_block_rws() -> Vec<Rewrite<AstNode<MLIRLang>, GroupedAnalysis>> { 
    let mut block_rws = vec![
        rw!("SingleBlock"; "(Block ?x)" => "?x")
    ];

    // use the same extending style as optimult

    for len in 2..=MAX_BLOCK_SIZE { // Arbitrarly choose blocks of size 8, but this can be easily extended
        // block_rws.push(make_join_block_rule(len));
        block_rws.push(make_split_block_rule(len));
    }

    block_rws
}

#[must_use] 
pub fn get_rewrites(with_all_arith: bool, with_array_rewrites:bool, with_expand_rewrites:bool, with_join_block: bool, with_split_block: bool) -> Vec<Rewrite<AstNode<MLIRLang>, GroupedAnalysis>> {
    [
        get_block_rewrites(with_join_block, with_split_block).as_slice(),
        arith_rewrites(with_all_arith).as_slice(),
        array_rewrites(with_array_rewrites, with_expand_rewrites).as_slice(),
        cond_rewrites().as_slice(),
        // function_rewrites().as_slice(),
    ].concat()
}

// #[must_use] 
// pub fn get_block_rewrites() -> Vec<Rewrite<AstNode<MLIRLang>, GroupedAnalysis>> {
//     [
//         get_join_block_rws().as_slice(),
//         // function_rewrites().as_slice(),
//     ].concat()
// }

#[must_use] 
pub fn get_loop_tile_rewrites(tile_lims: Vec<(String, usize)>) -> Vec<Rewrite<AstNode<MLIRLang>, GroupedAnalysis>> {
    let mut tile_rules : Vec<Rewrite<AstNode<MLIRLang>, GroupedAnalysis>> = vec![];
    // let lhs = "For ?iv ?lb ?ub ?sp ?b";
    for (loop_name, tile_size) in &tile_lims {
        let rewrite_name = format!("loop-tile-{tile_size}-{}", loop_name.as_str());
        let match_loop : Pattern<AstNode<MLIRLang>> = "(For ?fname ?iv ?lb ?ub ?sp ?b)".to_string().parse().unwrap();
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

// ── Ablation 1: generic loop tiling (no polyhedral analysis, no name matching) ──

fn valid_tile_generic(lb: &'static str, ub: &'static str, step_size: &'static str, tile_size: usize) -> impl Fn(&mut MLIRLangEgraph, Id, &Subst) -> bool {
    let lower_bound: Var = lb.parse().unwrap();
    let upper_bound: Var = ub.parse().unwrap();
    let step_size: Var = step_size.parse().unwrap();

    move |egraph, _matched_id, subst| {
        let lower_bound = egraph[subst[lower_bound]].data.const_folding;
        let upper_bound = egraph[subst[upper_bound]].data.const_folding;
        let step_size = egraph[subst[step_size]].data.const_folding;

        if let (Some(lb), Some(ub), Some(s)) = (lower_bound, upper_bound, step_size) {
            let x = (ub - lb) / s;
            (x as usize > tile_size) && tile_size > 1
        } else {
            false
        }
    }
}

#[must_use]
pub fn get_generic_loop_rewrites(tiles: Vec<usize>) -> Vec<Rewrite<AstNode<MLIRLang>, GroupedAnalysis>> {
    let mut loop_rules: Vec<Rewrite<AstNode<MLIRLang>, GroupedAnalysis>> = vec![];

    for tile_size in &tiles {
        let rewrite_name = format!("loop-tile-{tile_size}");
        let match_loop: Pattern<AstNode<MLIRLang>> = "(For ?fname ?iv ?lb ?ub ?sp ?b)".to_string().parse().unwrap();
        loop_rules.push(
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
            } if valid_tile_generic("?lb", "?ub", "?sp", *tile_size))
        );
    }

    // LOOP REORDER
    loop_rules.push(
        rw!("loop-reorder"; "(For ?fname1 ?iv ?lb ?ub ?sp (For ?fname2 ?i_iv ?i_lb ?i_ub ?i_sp ?b))" => "(For ?fname2 ?i_iv ?i_lb ?i_ub ?i_sp (For ?fname1 ?iv ?lb ?ub ?sp ?b))")
    );

    loop_rules
}

#[must_use]
pub fn get_loop_reorder_rewrites(reorders: Vec<(String, Vec<usize>)>) -> Vec<Rewrite<AstNode<MLIRLang>, GroupedAnalysis>> {
    let mut tile_rules : Vec<Rewrite<AstNode<MLIRLang>, GroupedAnalysis>> = vec![];
    // let lhs = "For ?iv ?lb ?ub ?sp ?b";
    for (loop_name, reorder_permutation) in &reorders {
        let rewrite_name = format!("loop-reorder-{}-{reorder_permutation:?}", loop_name.as_str());
        
        let mut match_string = String::new();
        let mut body_string = "?b".to_string();
        let reorder_len = reorder_permutation.len();
        for i in 0..reorder_len {
            // let loop_name = loop_names[i].as_str();
            let for_string = format!("(For ?fname-{i} ?iv-{i} ?lb-{i} ?ub-{i} ?sp-{i} ");
            match_string += for_string.as_str();
            body_string += ")";
        }
        match_string += body_string.as_str();

        let match_string : Pattern<AstNode<MLIRLang>> = match_string.parse().unwrap();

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

#[must_use] 
pub fn get_loop_unroll_rewrites(unrolls: Vec<String>) -> Vec<Rewrite<AstNode<MLIRLang>, GroupedAnalysis>> {
    let mut unroll_rules : Vec<Rewrite<AstNode<MLIRLang>, GroupedAnalysis>> = vec![];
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

fn arith_rewrites(with_all_arith: bool) -> Vec<Rewrite<AstNode<MLIRLang>, GroupedAnalysis>> {
    
    let mut arith_rules = vec![
        // rw!("add-identity-rev"; "(?x)" => "(+ 0 ?x)" if is_for_loop_iter_var()), // What I can do here is only apply if this is the iter var of a loop body to prevent matching everything
        // rw!("and-identity-rev"; "(?x)" => "(& 1 ?x)" if is_conditon()), // What I can do here is only apply if this is the condition of an if statement to prevent matching everything
        // rw!("or-identity-rev"; "(?x)" => "(| 0 ?x)" if is_conditon()), // What I can do here is only apply if this is the condition of an if statement to prevent matching everything
        // rw!("const-propogate"; "(?x)" => {ConstPropagate{}}), // condition check in dynamic rewrite
        rw!("mult-zero"; "(* ?x 0)" => "(0)"),
        rw!("mult-identity"; "(* ?x 1)" => "(?x)"),
        rw!("mult-neg"; "(* ?x -1)" => "(- ?x)"),
        // rw!("sub-to-neg"; "(-- ?a ?b)" => "(+ ?a (- ?b))"),
        rw!("neg-to-sub"; "(+ ?a (- ?b))" => "(-- ?a ?b)"),
        rw!("mult-two"; "(* ?x 2)" => "(<< ?x 1)"),
        // rw!("add-commute"; "(+ ?x ?y)" => "(+ ?y ?x)"),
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
fn array_rewrites(with_array_rewrites:bool, with_expand_rewrites:bool) -> Vec<Rewrite<AstNode<MLIRLang>, GroupedAnalysis>> {
    
    let mut array_rules = vec![];
    
    if with_expand_rewrites {
        let expanded_rewrites = vec![
            rw!("add-identity-rev"; "(?x)" => "(+ 0 ?x)" if is_for_loop_iter_var()), // What I can do here is only apply if this is the iter var of a loop body to prevent matching everything

            // rw!("Load_with_add_identity_rev"; "(Load ?A ?i)" => {
            //     ChildAddZero {
            //         indexes : vec!["?i".parse().unwrap()],
            //     }
            // } 
            //     if idx_is_for_loop_iter_var("?i")
            // ), // Add with 0 for equality against affine accesses
            // rw!("Load2D_with_add_identity_rev"; "(Load2D ?A ?i ?j)" => {
            //     ChildAddZero {
            //         indexes : vec!["?i".parse().unwrap(), "?j".parse().unwrap()],
            //     }
            // }
            //     if idx_is_for_loop_iter_var("?i") 
            //     if idx_is_for_loop_iter_var("?j")
            // ), // Add with 0 for equality against affine accesses
            // rw!("Load3D_with_add_identity_rev"; "(Load3D ?A ?i ?j ?k)" => {
            //     ChildAddZero {
            //         indexes : vec!["?i".parse().unwrap(), "?j".parse().unwrap(), "?k".parse().unwrap()],
            //     }
            // }
            //     if idx_is_for_loop_iter_var("?i") 
            //     if idx_is_for_loop_iter_var("?j") 
            //     if idx_is_for_loop_iter_var("?k")
            // ), // Add with 0 for equality against affine accesses
            // rw!("Load4D_with_add_identity_rev"; "(Load4D ?A ?i ?j ?k ?l)" => {
            //     ChildAddZero {
            //         indexes : vec!["?i".parse().unwrap(), "?j".parse().unwrap(), "?k".parse().unwrap(), "?l".parse().unwrap()],
            //     }
            // }
            //     if idx_is_for_loop_iter_var("?i") 
            //     if idx_is_for_loop_iter_var("?j") 
            //     if idx_is_for_loop_iter_var("?k") 
            //     if idx_is_for_loop_iter_var("?l")
            // ), // Add with 0 for equality against affine accesses
                
            // rw!("Store_with_add_identity_rev"; "(Store ?A ?i ?v)" => {
            //     ChildAddZero {
            //         indexes : vec!["?i".parse().unwrap()],
            //     }
            // }
            //     if idx_is_for_loop_iter_var("?i")
            // ), // Add with 0 for equality against affine accesses
            // rw!("Store2D_with_add_identity_rev"; "(Store2D ?A ?i ?j ?v)" => {
            //     ChildAddZero {
            //         indexes : vec!["?i".parse().unwrap(), "?j".parse().unwrap()],
            //     }
            // }
            //     if idx_is_for_loop_iter_var("?i") 
            //     if idx_is_for_loop_iter_var("?j") 
            // ), // Add with 0 for equality against affine accesses
            // rw!("Store3D_with_add_identity_rev"; "(Store3D ?A ?i ?j ?k ?v)" => {
            //     ChildAddZero {
            //         indexes : vec!["?i".parse().unwrap(), "?j".parse().unwrap(), "?k".parse().unwrap()],
            //     }
            // }
            //     if idx_is_for_loop_iter_var("?i") 
            //     if idx_is_for_loop_iter_var("?j") 
            //     if idx_is_for_loop_iter_var("?k") 
            // ), // Add with 0 for equality against affine accesses
            // rw!("Store4D_with_add_identity_rev"; "(Store4D ?A ?i ?j ?k ?l ?v)" => {
            //     ChildAddZero {
            //         indexes : vec!["?i".parse().unwrap(), "?j".parse().unwrap(), "?k".parse().unwrap(), "?l".parse().unwrap()],
            //     }
            // }
            //     if idx_is_for_loop_iter_var("?i") 
            //     if idx_is_for_loop_iter_var("?j") 
            //     if idx_is_for_loop_iter_var("?k") 
            //     if idx_is_for_loop_iter_var("?l")
            // ), // Add with 0 for equality against affine accesses

        ];
        array_rules.extend(expanded_rewrites);
    }
    
    if with_array_rewrites{
        // println!("using array rewrites");
        let decomp_array_rws = vec![
            rw!("Load2D_with_1D"; "(Load2D ?A ?i ?j)" => "(Load (Load ?A ?i) ?j)"),
            rw!("Load3D_with_1D"; "(Load3D ?A ?i ?j ?k)" => "(Load (Load2D ?A ?i ?j) ?k)"),
            rw!("Load4D_with_1D"; "(Load4D ?A ?i ?j ?k ?l)" => "(Load (Load3D ?A ?i ?j ?k) ?l)"),

            rw!("Store2D_with_1D"; "(Store2D ?A ?i ?j ?v)" => "(Store (Load ?A ?i) ?j ?v)"), // this one is arguable lol
            rw!("Store3D_with_1D"; "(Store3D ?A ?i ?j ?k ?v)" => "(Store (Load2D ?A ?i ?j) ?k ?v)"),
            rw!("Store4D_with_1D"; "(Store4D ?A ?i ?j ?k ?l ?v)" => "(Store (Load3D ?A ?i ?j ?k) ?l ?v)"),
            
            // rw!("Load1D_to_2D"; "(Load ?A ?i)" => "(Load2D ?A 0 ?i)"), // Add singleton dimension
            // rw!("Store1D_to_2D"; "(Store ?A ?i ?v)" => "(Store2D ?A 0 ?i ?v)"), // Add singleton dimension
            rw!("Load2D_transpose"; "(Load2D ?A ?i ?j)" => "(Load2D (Tpose ?A) ?j ?i)"),
        ];
        array_rules.extend(decomp_array_rws);
    }

    array_rules 
        
}

fn cond_rewrites() -> Vec<Rewrite<AstNode<MLIRLang>, GroupedAnalysis>> {
        // println!("using array rewrites");
        vec![
            rw!("if-cond-expand-and"; "(IfThen ?cond ?then)" => "(IfThen (& 1 ?cond) ?then)" if is_conditon("?cond")),
            rw!("if-else-cond-expand-and"; "(IfThenElse ?cond ?then ?else)" => "(IfThenElse (& 1 ?cond) ?then ?else)" if is_conditon("?cond")),
            rw!("yield-if-cond-expand-and"; "(YieldIfThen ?cond ?body ?yield)" => "(YieldIfThen (& 1 ?cond) ?body ?yield)" if is_conditon("?cond")),
            rw!("yield-if-else-cond-expand-and"; "(YieldIfThenElse ?cond ?tbody ?tyield ?fbody ?fyield)" => "(YieldIfThenElse (& 1 ?cond) ?tbody ?tyield ?fbody ?fyield)" if is_conditon("?cond")),
        
            rw!("if-cond-expand-or"; "(IfThen ?cond ?then)" => "(IfThen (| 0 ?cond) ?then)" if is_conditon("?cond")),
            rw!("if-else-cond-expand-or"; "(IfThenElse ?cond ?then ?else)" => "(IfThenElse (| 0 ?cond) ?then ?else)" if is_conditon("?cond")),
            rw!("yield-if-cond-expand-or"; "(YieldIfThen ?cond ?body ?yield)" => "(YieldIfThen (| 0 ?cond) ?body ?yield)" if is_conditon("?cond")),
            rw!("yield-if-else-cond-expand-or"; "(YieldIfThenElse ?cond ?tbody ?tyield ?fbody ?fyield)" => "(YieldIfThenElse (| 0 ?cond) ?tbody ?tyield ?fbody ?fyield)" if is_conditon("?cond")),
        ]
}


fn function_rewrites() -> Vec<Rewrite<AstNode<MLIRLang>, GroupedAnalysis>> {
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
struct YieldIfThen {
    cond: Var,
    body: Var,
    yieldarg: Var,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct YieldIfThenElse {
    cond: Var,
    thenbody: Var,
    thenyieldarg: Var,
    elsebody: Var,
    elseyieldarg: Var,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct YieldForLoop {
    name: Var,
    iter_var: Var,
    lower_bound: Var,
    upper_bound: Var,
    step: Var,
    iterarg: Var,
    init_val: Var,
    body: Var,
    yieldarg: Var,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct YieldLikeForLoop {
    name: Var,
    iter_var: Var,
    lower_bound: Var,
    upper_bound: Var,
    step: Var,
    body: Var,
    tmp_arry: Var,
    init_val: Var,
    update_val: Var,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct JoinBlock {
    child_vars: Vec<Var>,
    new_var: Var,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct SplitBlock {
    child_vars: Vec<Var>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct ChildAddZero {
    indexes : Vec<Var>
}

impl Applier<AstNode<MLIRLang>,GroupedAnalysis> for JoinBlock{
    fn apply_one(&self, egraph: &mut MLIRLangEgraph, matched_id: Id, subst: &Subst, _searcher_pattern: Option<&PatternAst<AstNode<MLIRLang>>>, _rule_name: Symbol) -> Vec<Id> {
        let mut child_ids = self.child_vars.iter().map(|var| subst[*var]).collect_vec();
        let new_id = subst[self.new_var];

        child_ids.push(new_id); // the new block will be the last child of the joined block

        let new_block_id = add_ast_to_egraph(egraph, MLIRLang::new(MLIROps::Block), child_ids);
        if egraph.union(matched_id, new_block_id) {
            egraph.rebuild();
            vec![new_block_id]
        } else {
            vec![]
        }
    }
}

impl Applier<AstNode<MLIRLang>,GroupedAnalysis> for SplitBlock{
    fn apply_one(&self, egraph: &mut MLIRLangEgraph, matched_id: Id, subst: &Subst, _searcher_pattern: Option<&PatternAst<AstNode<MLIRLang>>>, _rule_name: Symbol) -> Vec<Id> {
        println!("Block Splitting!");
        let mut child_ids = self.child_vars.iter().map(|var| subst[*var]).collect_vec();
        let last_id = child_ids.pop().expect("Need at least one child to split a block");
        let inner_block_id = add_ast_to_egraph(egraph, MLIRLang::new(MLIROps::Block), child_ids);
        let new_block_id = add_ast_to_egraph(egraph, MLIRLang::new(MLIROps::Block), vec![inner_block_id, last_id]);

        if egraph.union(matched_id, new_block_id) {
            egraph.rebuild();
            vec![new_block_id]
        } else {
            vec![]
        }
    }
}

impl Applier<AstNode<MLIRLang>,GroupedAnalysis> for YieldIfThen{
    fn apply_one(&self, egraph: &mut MLIRLangEgraph, matched_id: Id, subst: &Subst, _searcher_pattern: Option<&PatternAst<AstNode<MLIRLang>>>, _rule_name: Symbol) -> Vec<Id> {
        
        // static mut COUNT:u32 = 0;
        // println!("Tiling!");
        let cond_id = subst[self.cond];
        let b_id = subst[self.body];
        let yield_id = subst[self.yieldarg];

        // the transform
        // in an if stament 
        // the init arg will become a new temporary value that we will update by storing in a single size array
        // this means we start by storing the init value into a tmp val
        // the loop body is then modified to then load this variable for the iter_arg
        // and at the end of each loop it needs to store the variable

        let zero_idx_id = add_ast_to_egraph(egraph, MLIRLang::new_const_index(0), vec![]);
        // when/if we make var names an analysis we can use that to get the name of the iter_arg_id and name the array
        // acctually we likely have to do it the stupid way ...

        let if_var_name = egraph[matched_id].nodes[0].operation().get_name().expect("The If statment is not attached to a named variable!"); // i expect that if statements with yields are tied to a variabe name?

        let array_id = add_ast_to_egraph(egraph, MLIRLang::new_with_name_and_type(MLIROps::Variable(format!("gen_tmp_{if_var_name}_array").into()), &format!("gen_tmp_{if_var_name}_array"), "memref<1xi32>"), vec![]);
        let init_store = add_ast_to_egraph(egraph, MLIRLang::new_with_type(MLIROps::Store, "memref<1xi32>"), vec![array_id, zero_idx_id, zero_idx_id]);

        // and the store ID at the end of every iteration
        let then_end_store = add_ast_to_egraph(egraph, MLIRLang::new_with_type(MLIROps::Store, "memref<1xi32>"), vec![array_id, zero_idx_id, yield_id]);

        // In the new loop the loop body needs to replace the iter_arg_id with the loop_load_id
        // Do not need a temporary replacement Id as loop_start is independant of the iter arg id
        // I dont think we need to replace anything in the body explicitly
        // let replaced_body_id = replace_arg_and_union(egraph, b_id, iter_arg_id, loop_start_load_id, None); 

        // Create the new Body as a Block (Block (_), expr) -> Block (_, expr) (rewrite)
        let new_inner_body_id = add_ast_to_egraph(egraph, MLIRLang::new(MLIROps::Block), vec![b_id, then_end_store]);

        // construct the new for loop
        let no_yield_if_loop_id = add_ast_to_egraph(egraph, MLIRLang::new(MLIROps::IfThen), vec![
            cond_id,
            new_inner_body_id
        ]);

        // the final eq still needs the intial store

        let eq_block_id = add_ast_to_egraph(egraph, MLIRLang::new_with_name(MLIROps::Block, if_var_name.as_str()), vec![
            init_store,
            no_yield_if_loop_id
        ]);

        if egraph.union(matched_id, eq_block_id) {
            egraph.rebuild();
            // let _ = egraph.dot().to_dot(format!("loop_tiled.dot"));
            vec![eq_block_id]
        } else {
            vec![]
        }

    }
}

impl Applier<AstNode<MLIRLang>,GroupedAnalysis> for YieldIfThenElse{
    fn apply_one(&self, egraph: &mut MLIRLangEgraph, matched_id: Id, subst: &Subst, _searcher_pattern: Option<&PatternAst<AstNode<MLIRLang>>>, _rule_name: Symbol) -> Vec<Id> {
        
        // static mut COUNT:u32 = 0;
        // println!("Tiling!");
        let cond_id = subst[self.cond];
        let then_b_id = subst[self.thenbody];
        let then_yield_id = subst[self.thenyieldarg];
        let else_b_id = subst[self.elsebody];
        let else_yield_id = subst[self.elseyieldarg];

        // the transform
        // in an if stament 
        // the init arg will become a new temporary value that we will update by storing in a single size array
        // this means we start by storing the init value into a tmp val
        // the loop body is then modified to then load this variable for the iter_arg
        // and at the end of each loop it needs to store the variable

        let zero_idx_id = add_ast_to_egraph(egraph, MLIRLang::new_const_index(0), vec![]);
        // when/if we make var names an analysis we can use that to get the name of the iter_arg_id and name the array
        // acctually we likely have to do it the stupid way ...

        let if_var_name = egraph[matched_id].nodes[0].operation().get_name().expect("The If statment is not attached to a named variable!"); // i expect that if statements with yields are tied to a variabe name?

        let array_id = add_ast_to_egraph(egraph, MLIRLang::new_with_name_and_type(MLIROps::Variable(format!("gen_tmp_{if_var_name}_array").into()), &format!("gen_tmp_{if_var_name}_array"), "memref<1xi32>"), vec![]);
        let init_store = add_ast_to_egraph(egraph, MLIRLang::new_with_type(MLIROps::Store, "memref<1xi32>"), vec![array_id, zero_idx_id, zero_idx_id]);

        // and the store ID at the end of every iteration
        let then_end_store = add_ast_to_egraph(egraph, MLIRLang::new_with_type(MLIROps::Store, "memref<1xi32>"), vec![array_id, zero_idx_id, then_yield_id]);
        let else_end_store = add_ast_to_egraph(egraph, MLIRLang::new_with_type(MLIROps::Store, "memref<1xi32>"), vec![array_id, zero_idx_id, else_yield_id]);

        // In the new loop the loop body needs to replace the iter_arg_id with the loop_load_id
        // Do not need a temporary replacement Id as loop_start is independant of the iter arg id
        // I dont think we need to replace anything in the body explicitly
        // let replaced_body_id = replace_arg_and_union(egraph, b_id, iter_arg_id, loop_start_load_id, None); 

        // Create the new Body as a Block (Block (_), expr) -> Block (_, expr) (rewrite)
        let new_then_body_id = add_ast_to_egraph(egraph, MLIRLang::new(MLIROps::Block), vec![then_b_id, then_end_store]);
        let new_else_body_id = add_ast_to_egraph(egraph, MLIRLang::new(MLIROps::Block), vec![else_b_id, else_end_store]);

        // construct the new for loop
        let no_yield_if_else_loop_id = add_ast_to_egraph(egraph, MLIRLang::new(MLIROps::IfThenElse), vec![
            cond_id,
            new_then_body_id,
            new_else_body_id
        ]);

        // the final eq still needs the intial store

        let eq_block_id = add_ast_to_egraph(egraph, MLIRLang::new_with_name(MLIROps::Block, if_var_name.as_str()), vec![
            init_store,
            no_yield_if_else_loop_id
        ]);

        if egraph.union(matched_id, eq_block_id) {
            egraph.rebuild();
            // let _ = egraph.dot().to_dot(format!("loop_tiled.dot"));
            vec![eq_block_id]
        } else {
            vec![]
        }


    }
}

impl Applier<AstNode<MLIRLang>,GroupedAnalysis> for YieldForLoop{
    fn apply_one(&self, egraph: &mut MLIRLangEgraph, matched_id: Id, subst: &Subst, _searcher_pattern: Option<&PatternAst<AstNode<MLIRLang>>>, _rule_name: Symbol) -> Vec<Id> {
        
        // static mut COUNT:u32 = 0;
        // println!("Tiling!");

        let loop_name_id = subst[self.name];
        let iter_var_id = subst[self.iter_var];
        let lb_id = subst[self.lower_bound];
        let ub_id = subst[self.upper_bound];
        let sp_id = subst[self.step];
        let b_id = subst[self.body];
        let iter_arg_id = subst[self.iterarg];
        let init_val_id = subst[self.init_val];
        let yield_id = subst[self.yieldarg];

        // the transform
        // the init arg will become a new temporary value that we will update by storing in a single size array
        // this means we start by storing the init value into a tmp val
        // the loop body is then modified to then load this variable for the iter_arg
        // and at the end of each loop it needs to store the variable

        let zero_idx_id = add_ast_to_egraph(egraph, MLIRLang::new_const_index(0), vec![]);
        // when/if we make var names an analysis we can use that to get the name of the iter_arg_id and name the array
        // acctually we likely have to do it the stupid way ...

        let iter_arg_node = egraph[iter_arg_id].nodes[0].operation().get_name().expect("The iter arg is not a named variable!");

        let array_id = add_ast_to_egraph(egraph, MLIRLang::new_with_name_and_type(MLIROps::Variable(format!("gen_tmp_{iter_arg_node}_array").into()), &format!("gen_tmp_{iter_arg_node}_array"), "memref<1xi32>"), vec![]);
        let init_store = add_ast_to_egraph(egraph, MLIRLang::new_with_type(MLIROps::Store, "memref<1xi32>"), vec![array_id, zero_idx_id, init_val_id]);

        // now create the load ID at the start of every iteration
        let loop_start_load_id = add_ast_to_egraph(egraph, MLIRLang::new_with_type(MLIROps::Load, "memref<1xi32>"), vec![array_id, zero_idx_id]);

        // and the store ID at the end of every iteration
        let loop_end_store = add_ast_to_egraph(egraph, MLIRLang::new_with_type(MLIROps::Store, "memref<1xi32>"), vec![array_id, zero_idx_id, yield_id]);

        // In the new loop the loop body needs to replace the iter_arg_id with the loop_load_id
        // Do not need a temporary replacement Id as loop_start is independant of the iter arg id
        let replaced_body_id = replace_arg_and_union(egraph, b_id, iter_arg_id, loop_start_load_id, None); 

        // Create the new Body as a Block (Block (_), expr) -> Block (_, expr) (rewrite)
        let new_inner_body_id = add_ast_to_egraph(egraph, MLIRLang::new(MLIROps::Block), vec![replaced_body_id, loop_end_store]);

        // construct the new for loop
        let no_yield_for_loop_id = add_ast_to_egraph(egraph, MLIRLang::new(MLIROps::ForLoop), vec![
            loop_name_id,
            iter_var_id,
            lb_id,
            ub_id,
            sp_id,
            new_inner_body_id
        ]);

        // the final eq still needs the intial store

        let eq_block_id = add_ast_to_egraph(egraph, MLIRLang::new_with_name(MLIROps::Block, iter_arg_node.as_str()), vec![
            init_store,
            no_yield_for_loop_id
        ]);

        if egraph.union(matched_id, eq_block_id) {
            egraph.rebuild();
            // let _ = egraph.dot().to_dot(format!("loop_tiled.dot"));
            vec![eq_block_id]
        } else {
            vec![]
        }

    }
}

impl Applier<AstNode<MLIRLang>,GroupedAnalysis> for YieldLikeForLoop{
    fn apply_one(&self, egraph: &mut MLIRLangEgraph, matched_id: Id, subst: &Subst, _searcher_pattern: Option<&PatternAst<AstNode<MLIRLang>>>, _rule_name: Symbol) -> Vec<Id> {
        
        // static mut COUNT:u32 = 0;
        // println!("Tiling!");

        let loop_name_id = subst[self.name];
        let iter_var_id = subst[self.iter_var];
        let lb_id = subst[self.lower_bound];
        let ub_id = subst[self.upper_bound];
        let sp_id = subst[self.step];
        let b_id = subst[self.body];
        let tmp_array_id = subst[self.tmp_arry];
        let init_val_id = subst[self.init_val];
        let update_id = subst[self.update_val];

        // the transform
        // we need to do the inverse of the above

        // so make an iter_arg from the tmp_array
        // use same init_val
        // replace the load in the loop body (we will have to do this check in this part of rw)
        // the update_id is actually the yield id (im like fairly sure about this)

        let zero_idx_id = add_ast_to_egraph(egraph, MLIRLang::new_const_index(0), vec![]); 
        // when/if we make var names an analysis we can use that to get the name of the iter_arg_id and name the array
        // acctually we likely have to do it the stupid way ...

        let tmp_array_node = egraph[tmp_array_id].nodes[0].operation().get_name().expect("The tmp array is not a named variable!");

        let iter_arg_id = add_ast_to_egraph(egraph, MLIRLang::new_var(format!("gen_{tmp_array_node}_iter_arg").as_str()), vec![]);
        // let init_store = add_ast_to_egraph(egraph, MLIRLang::new(MLIROps::Store), vec![array_id, zero_idx_id, init_val_id]);

        // now create the load ID at the start of every iteration
        let loop_start_load_id = add_ast_to_egraph(egraph, MLIRLang::new_with_type(MLIROps::Load, "memref<1xi32>"), vec![tmp_array_id, zero_idx_id]);

        // I think this may be fine? 
        // If the load_id is not in the body this probably just does nothing?
        // and therefore making it an iter arg is fine because it just inits it but its never used anyway?
        // We probably want to stop but I think its lowk fine if we dont
        let replaced_body_id = replace_arg_and_union(egraph, b_id, loop_start_load_id, iter_arg_id, None); 
        
        if replaced_body_id == b_id {
            return vec![] // probably
        }

        // 
        let yield_id = update_id; 

        // In the new loop the loop body needs to replace the iter_arg_id with the loop_load_id
        // Do not need a temporary replacement Id as loop_start is independant of the iter arg id

        // Create the new Body as a Block (Block (_), expr) -> Block (_, expr) (rewrite)
        // let new_inner_body_id = add_ast_to_egraph(egraph, MLIRLang::new(MLIROps::Block), vec![replaced_body_id, loop_end_store]);

        // construct the new for loop
        let no_yield_for_loop_id = add_ast_to_egraph(egraph, MLIRLang::new(MLIROps::YieldForLoop), vec![
            loop_name_id,
            iter_var_id,
            lb_id,
            ub_id,
            sp_id,
            iter_arg_id,
            init_val_id,
            replaced_body_id,
            yield_id
        ]);

        // the final eq still needs the intial store

        // let eq_block_id = add_ast_to_egraph(egraph, MLIRLang::new(MLIROps::Block), vec![
        //     init_store,
        //     no_yield_for_loop_id
        // ]);

        if egraph.union(matched_id, no_yield_for_loop_id) {
            egraph.rebuild();
            // let _ = egraph.dot().to_dot(format!("loop_tiled.dot"));
            vec![no_yield_for_loop_id]
        } else {
            vec![]
        }

    }
}

impl Applier<AstNode<MLIRLang>,GroupedAnalysis> for ChildAddZero {
    fn apply_one(
            &self,
            egraph: &mut egg::EGraph<AstNode<MLIRLang>, GroupedAnalysis>,
            eclass: Id,
            subst: &Subst,
            searcher_ast: Option<&PatternAst<AstNode<MLIRLang>>>,
            rule_name: Symbol,
        ) -> Vec<Id> {
        let index_ids = self.indexes.iter().map(|v| subst[*v]).collect_vec();
        // index_ids.iter().for_each(|id| egr);
        let zero_id = add_ast_to_egraph(egraph, MLIRLang::new_const(0), vec![]);

        let mut mod_ids = vec![];

        for idx_id in index_ids {
            let add_0 = add_ast_to_egraph(egraph, MLIRLang::new(MLIROps::Add), vec![zero_id, idx_id]);
            if egraph.union(idx_id, add_0) {
                egraph.rebuild();
                // let _ = egraph.dot().to_dot(format!("loop_reordered.dot"));
                mod_ids.push(idx_id);
            }
        }

        mod_ids
    }
}

// #[derive(Debug, Clone, PartialEq, Eq)]
// struct ConstPropagate {}

#[derive(Debug, Clone, PartialEq, Eq)]
struct FunctionRename {}


impl Applier<AstNode<MLIRLang>,GroupedAnalysis> for LoopReorder{
    fn apply_one(&self, egraph: &mut MLIRLangEgraph, matched_id: Id, subst: &Subst, _searcher_pattern: Option<&PatternAst<AstNode<MLIRLang>>>, _rule_name: Symbol) -> Vec<Id> {
        
        // static mut COUNT:u32 = 0;
        // println!("Reorder!");

        let loop_name_id = self.loop_names.iter().map(|v| subst[*v]).collect_vec();
        let iter_var_id = self.iter_vars.iter().map(|v| subst[*v]).collect_vec();
        let lb_id = self.lower_bounds.iter().map(|v| subst[*v]).collect_vec();
        let ub_id = self.upper_bounds.iter().map(|v| subst[*v]).collect_vec();
        let sp_id = self.steps.iter().map(|v| subst[*v]).collect_vec();
        let b_id = subst[self.body];

        let reorder_permutation = self.reorder.clone();
        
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

            nested_loop = add_ast_from_op_to_egraph(egraph, 
                MLIROps::ForLoop, nested_loop_children);
        }

        // nested loop ends as the top loop

        if egraph.union(matched_id, nested_loop) {
            egraph.rebuild();
            // let _ = egraph.dot().to_dot(format!("loop_reordered.dot"));
            vec![nested_loop]
        } else {
            vec![]
        }
    }
}

impl Applier<AstNode<MLIRLang>,GroupedAnalysis> for LoopTile{
    fn apply_one(&self, egraph: &mut MLIRLangEgraph, matched_id: Id, subst: &Subst, _searcher_pattern: Option<&PatternAst<AstNode<MLIRLang>>>, _rule_name: Symbol) -> Vec<Id> {
        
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
        let step_size_val = egraph[sp_id].data.const_folding.expect("Step Size does not have constant bound! - This should be caught by conditional applier!");
        let outer_step_size = tile_size * (step_size_val);
        let outer_step_id = add_ast_to_egraph(egraph, MLIRLang::new_const_index(outer_step_size), vec![]);
        // verify the analysis data is added:
        // println!("The new step id:{:?}", (&egraph[outer_step_id]).data.const_folding);

        // Set up the Inner Loop

        // Inner loop iterates from 0 to 0 + tile_size
        // Original iter var inside loop is replaced with outer loop var + inner loop var

        // let inner_loop_var_name = format!("i_tile_{}_{}_{}", tile_size, matched_id, unsafe {COUNT});
        let inner_loop_name = format!("inner_tiled_loop_{tile_size}_{matched_id}");
        let inner_loop_name_id = add_ast_to_egraph(egraph, MLIRLang::new_var(&inner_loop_name), vec![]);
        
        let inner_loop_var_name = format!("i_tile_{tile_size}_{matched_id}");
        let inner_loop_var_id = add_ast_to_egraph(egraph, MLIRLang::new_var(&inner_loop_var_name), vec![]);

        let inner_lower_bound_id = add_ast_to_egraph(egraph, MLIRLang::new_const_index(0), vec![]);
        let inner_upper_bound_id = add_ast_to_egraph(egraph, MLIRLang::new_const_index(tile_size), vec![]);
        let inner_step_id = sp_id;

        // Create the modified block for the inner loop
        // The original block with the iter_var replaced with (inner_iter + outer_iter)
        
        // let temporary_var_name = format!("i_outer_clone_{}_{}_{}", tile_size, matched_id, unsafe {COUNT}); // This is a placeholder to do the replacement with
        let temporary_var_name = format!("i_outer_clone_{tile_size}_{matched_id}"); // This is a placeholder to do the replacement with
        debug!("E-Nodes in the Outer Iter id({iter_var_id}): {:?}", egraph[iter_var_id].nodes);

        // stupid but make sure the temporary_var name?????
        debug!("{temporary_var_name}");
        let hidden_id = egraph.lookup(AstNode::leaf(MLIRLang::new_var(&temporary_var_name)));
        if let Some(real_temp_id) = hidden_id {
            debug!("This node is linked with {real_temp_id}!");
        } else {
            debug!("New ID!");
        }
        let temporary_outer_loop_var_id = add_ast_to_egraph(egraph, MLIRLang::new_var(&temporary_var_name), vec![]); // Previously I used an uncanonical add - is that needed rn?
        debug!("E-Nodes in the Temporary id({temporary_outer_loop_var_id}): {:?}", egraph[temporary_outer_loop_var_id].nodes);

        // create the sum variable:
        let tiled_arg_id = add_ast_from_op_to_egraph(egraph, MLIROps::Add, vec![temporary_outer_loop_var_id, inner_loop_var_id]);
        
        // Do the replacement:
        // Create a new body where we replace access to the original index with accesses to original index + inner_index
        // F(i) -> F(i + ii)

        debug!("Orignial Outer Iter id: {iter_var_id}, Inner Id: {inner_loop_var_id}, Temporary Id: {temporary_outer_loop_var_id}, Tiled Arg Id: {tiled_arg_id}");
        let inner_body_id = replace_arg_and_union(egraph, b_id, iter_var_id, tiled_arg_id, Some(temporary_outer_loop_var_id));
        
        // // Add the replacements to be done
        // let mut replacement_ids_map: HashMap<Id, (Id, Option<Id>)> = HashMap::default(); // Original Id -> (Replacement Id, Option<Temporary Id>)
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
        let inner_loop_id = add_ast_from_op_to_egraph(egraph, MLIROps::ForLoop, inner_loop_children);

        // Create the outer loop
        let outer_loop_children = vec![outer_loop_name_id, outer_loop_var_id, outer_lower_bound_id, outer_upper_bound_id, outer_step_id, inner_loop_id];
        let outer_loop_id = add_ast_from_op_to_egraph(egraph, MLIROps::ForLoop, outer_loop_children);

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

impl Applier<AstNode<MLIRLang>,GroupedAnalysis> for LoopUnroll{
    fn apply_one(&self, egraph: &mut MLIRLangEgraph, matched_id: Id, subst: &Subst, _searcher_pattern: Option<&PatternAst<AstNode<MLIRLang>>>, _rule_name: Symbol) -> Vec<Id> {
        
        // static mut COUNT:u32 = 0;

        let iter_var_id = subst[self.iter_var];
        let lb_id = subst[self.lower_bound];
        let ub_id = subst[self.upper_bound];
        let sp_id = subst[self.step];
        let b_id = subst[self.body];

        // for each x in the range lb .. up + sp_id
        // create a new id replacing iter_var_id with x
        // Block the vec of them 
        let lb_val = egraph[lb_id].data.const_folding.expect("Lower Bound does not have constant bound! - This should be caught by conditional applier!");
        let ub_val = egraph[ub_id].data.const_folding.expect("Upper Bound does not have constant bound! - This should be caught by conditional applier!");
        let step_size_val = egraph[sp_id].data.const_folding.expect("Step Size does not have constant bound! - This should be caught by conditional applier!");


        let mut unrolled_loop = vec![];
        for i in (lb_val..ub_val).step_by(step_size_val as usize) {
            let const_id = add_ast_to_egraph(egraph, MLIRLang::new_const(i), vec![]);
            // println!("const_id: {const_id}, iter_id: {iter_var_id}");
            let inner_body_id = replace_arg_and_union(egraph, b_id, iter_var_id, const_id, None); // I think there is an issue with constantly replacing iter_var_id
            // println!("old_b_id: {b_id}, iter_id: {inner_body_id}");

            unrolled_loop.push(inner_body_id);
        }

        let block_id = add_ast_from_op_to_egraph(egraph, MLIROps::Block,unrolled_loop);
        if egraph.union(matched_id, block_id) {
            egraph.rebuild();
            vec![block_id]
        } else {
            vec![]
        }
    }
}

impl Applier<AstNode<MLIRLang>,GroupedAnalysis> for FunctionRename {
    fn apply_one(&self, egraph: &mut MLIRLangEgraph, matched_id: Id, subst: &Subst, _searcher_pattern: Option<&PatternAst<AstNode<MLIRLang>>>, _rule_name: Symbol) -> Vec<Id>{
        
        // let eclass = egraph[matched_id].clone();
        // let fn_parents:Vec<(&AstNode<MLIRLang>, Id)> = eclass.parents().map(|x: (&AstNode<MLIRLang>, Id)| x).collect();
        let mut parent_libs = vec![];
        // let mut lib_calls = vec![];
        for (parent_node, parent_id) in egraph[matched_id].parents() { // if Function Definitions have LibID parents, this is the same function with multiple lib names.
            // functions of same name should be unioned
            if let MLIROps::Lib(lib_id) = parent_node.operation().get_op() {
                //  egraph.union(matched_id, parent_id);
                //  egraph.rebuild();
                parent_libs.push((parent_node, parent_id, lib_id));
                // let lib_var: AstNode<MLIRLang, Id> = MLIRLang::lib_var(*lib_id);

                // let eclass_id_of_lib = egraph.lookup(lib_var);
                // match eclass_id_of_lib {
                //     Some(x) => {lib_calls.push(x);},
                //     None => {println!("LibVar {lib_id} not in e-graph?")}
                // }
            }
        }

        egraph.rebuild();

        vec![]

    }
} 
