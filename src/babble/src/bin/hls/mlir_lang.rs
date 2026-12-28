/*

In here I will write a way to parse MLIR into my very basic IR
The plan
first every variable should be padded with p_i (to make sure unique across programs I think)

MLIR will look like:
f(%x, %y)
%c = %x op %y
%d = %c op %c
...

We will parse this into a RecExpr (which is basically our ast)
For each assign we will get the ir add to the recexpr and then save a mapping to the its recexpr id
when callin to_ir on a binop(x, y) we will effceitvely look up the the id for x and y and create a recexpr with binop(id_x1, id_x2)
when assigning this will be added the recexpr, get an id, and c will map to it

Figure out:

Function Defs/Calls
For Loops
Returns

We technically have IR support for all except returns,
In IR land function application is like a lambda so I think the returns should be ok

if I remember MLIR for loops use some sort of yield to say a value is prodcued or something
so in my gemm cases we need to think abt that


*/

use std::collections::HashMap;

use babble::ast_node::AstNode;
use egg::{RecExpr, Id};
use itertools::Itertools;
use serde::Serialize;

use crate::{
    lang::MLIRLang,
    mlir_ast::{parse_mlir, ArithOpKind, MLIRFunction, MLIRModule, MLIRStatement},
};

type HLSIR = AstNode<MLIRLang>;
type HLSAST = RecExpr<HLSIR>;

// I think this is more of a stitching of all the functions
// Could probably do the scoping here --
// oh slotted egraphs...
pub fn mlir_to_expr(mlir_text: &str) -> HLSAST {
    let module = parse_mlir(&mlir_text).expect("Error Parsing MLIR!");
    for func in module.functions {
        todo!();
    }
    todo!()
}

// Wrap the statements into a lambda function
fn mlir_function_to_expr(mlir_function: MLIRFunction) -> HLSAST {
    // Function header - args - etc here ...
    // almost def needed bc of debruijn indices in Fdef
    // build recexpr mapping var strings to db indices
    // pass this rec_expr down the line...
    let mut function_expr: HLSAST = RecExpr::default();
    let mut mlir_to_expr_id_map: HashMap<String, Id> = HashMap::new();

    todo!("Create the function header and insert to function_expr");
    todo!("This should add to the mapping");

    let function_body_as_expr =
        mlir_block_to_expr(mlir_function.body.as_slice(), &mut function_expr, &mut mlir_to_expr_id_map);
    function_expr
}

fn mlir_block_to_expr(
    mlir_statements: &[MLIRStatement],
    eg_ir_rec_expr: &mut HLSAST,
    mlir_to_expr_id_map: &mut HashMap<String, Id>,
) -> Vec<Id> {
    let mut expr_ids = vec![];
    for s in mlir_statements.iter() {
        let x = mlir_statement_to_expr(s, eg_ir_rec_expr, mlir_to_expr_id_map);
        let x_id = eg_ir_rec_expr.add(x);
        expr_ids.push(x_id);
        if let Some(var_assign) = s.get_var_assign() {
            // map the exor id to the varible its assigned to
            mlir_to_expr_id_map.insert(var_assign, x_id);
        }
    }
    expr_ids
}

fn mlir_statement_to_expr(
    mlir_statement: &MLIRStatement,
    eg_ir_rec_expr: &mut HLSAST,
    mlir_to_expr_id_map: &mut HashMap<String, Id>,
) -> HLSIR {
    // Where the real mapping will happen! - This only needs to be recurssive with For loops I think
    let str_to_id  = |s : &String| mlir_to_expr_id_map.get(s).expect(format!("Variable {s} not in Var-Expr ID Map!").as_str()).to_owned();
    match mlir_statement {
        MLIRStatement::ArithOp {
            result : _,
            op,
            lhs,
            rhs,
            ty : _,
        } => {
            let left_id = str_to_id(lhs);
            let right_id = str_to_id(rhs);
            
            match op {
                ArithOpKind::Addi => AstNode::new(MLIRLang::Add, vec![left_id, right_id]),
                ArithOpKind::Muli => AstNode::new(MLIRLang::Mult, vec![left_id, right_id]),
                ArithOpKind::Subi => AstNode::new(MLIRLang::Sub, vec![left_id, right_id]),
            }
        },
        MLIRStatement::Load { result : _, memref, indices, ty : _ } => {
            let array_id = str_to_id(memref);
            let indices_ids = indices.iter().map(&str_to_id).collect_vec();
            let load_args = vec![array_id].into_iter().chain(indices_ids).collect_vec();
            match indices.len() {
                0 => panic!("Load Word with 0 Index Vars!"),
                1 => AstNode::new(MLIRLang::Load, load_args),
                2 => AstNode::new(MLIRLang::Load2D, load_args),
                3 => AstNode::new(MLIRLang::Load3D, load_args),
                4 => AstNode::new(MLIRLang::Load4D, load_args),
                _ => panic!("Does not suport Loads of over 4 dims!"),
            }
        },
        MLIRStatement::Store { value, memref, indices, ty : _ } => {
            let value_id = str_to_id(value);
            let array_id = str_to_id(memref);
            let indices_ids = indices.iter().map(str_to_id).collect_vec();
            let store_args = vec![array_id].into_iter().chain(indices_ids).chain(vec![value_id]).collect_vec();
                      
            match indices.len() {
                0 => panic!("Load Word with 0 Index Vars!"),
                1 => AstNode::new(MLIRLang::Store, store_args),
                2 => AstNode::new(MLIRLang::Store2D, store_args),
                3 => AstNode::new(MLIRLang::Store3D, store_args),
                4 => AstNode::new(MLIRLang::Store4D, store_args),
                _ => panic!("Does not suport Stores of over 4 dims!"),
            }
        },
        MLIRStatement::ForLoop { iterator, lower, upper, body } => {
            
            let lb_const = AstNode::new(MLIRLang::Constant(lower.to_owned()), vec![]);
            let ub_const = AstNode::new(MLIRLang::Constant(upper.to_owned()), vec![]);
            let stp_const = AstNode::new(MLIRLang::Constant(1), vec![]);
            
            let arg_expr = AstNode::new(MLIRLang::Variable(iterator.into()), vec![]);

            let loop_name: String = todo!();
            let loop_name_expr = AstNode::new(MLIRLang::Variable(loop_name.into()), vec![]);


            // The constants may exist also...
            // but assume they dont I guess..
            let loop_name_id = eg_ir_rec_expr.add(loop_name_expr);
            let arg_id = eg_ir_rec_expr.add(arg_expr);
            let lb_id = eg_ir_rec_expr.add(lb_const);
            let ub_id = eg_ir_rec_expr.add(ub_const);
            let stp_id = eg_ir_rec_expr.add(stp_const);
            

            // for scoping:
            // This would allow multiple for loops to use the same var name
            // Is that even smthn that may happen in mlir...
            let mut for_mapping = mlir_to_expr_id_map.clone();
            for_mapping.insert(iterator.to_owned(), arg_id);

            let body_exprs = mlir_block_to_expr(body, eg_ir_rec_expr, &mut for_mapping);
            let body_block = AstNode::new(MLIRLang::Block,  body_exprs);
            let body_id = eg_ir_rec_expr.add(body_block);

            AstNode::new(MLIRLang::ForLoop, vec![loop_name_id, arg_id, lb_id, ub_id, stp_id, body_id])
        },
        MLIRStatement::Return => AstNode::new(todo!(), vec![]),
        // MLIRStatement::Constant => RecExpr::default()
        _ => panic!("Not Implemented"), 
        
    }
}
