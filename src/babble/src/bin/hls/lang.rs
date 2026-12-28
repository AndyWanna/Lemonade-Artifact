use babble::{
    ast_node::{Arity, AstNode, Expr, Precedence, Printable, Printer},
    learn::{LibId, ParseLibIdError},
    teachable::{BindingExpr, DeBruijnIndex, Teachable},
};
use babble_macros::rewrite_rules;
use egg::{Id, Rewrite, Symbol, EGraph, Analysis};
use lazy_static::lazy_static;
use std::{
    convert::Infallible,
    fmt::{self, Display, Formatter, Write},
    str::FromStr,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum SimpleIR {
    // Primatives in MLIR (Variables, Constant - Look Like %0, %1, %c_32 ...)
    Constant(i32),
    Variable(Symbol),

    // Minimal Set Of Predefine Arithmetic Functions
    Add,
    Sub,
    Mult,
    And,
    LeftShift,

    Neg, // -a
    Not, // ~a

    // Load Store operations 1D/2D/3D/4D
    Load, // Array, Addr
    Load2D, // Array, Addr1, Addr2
    Load3D, // Array, Addr1, Addr2, Addr3
    Load4D, // Array, Addr1, Addr2, Addr3, Addr4
    Store, // variable, Array, Addr
    Store2D, // variable, Array, Addr1, Addr2
    Store3D, // variable, Array, Addr1, Addr2, Addr3
    Store4D, // variable, Array, Addr1, Addr2, Addr3, Addr4
    
    
    Transpose, // Array // To learn more general load patterns

    // SEQ for consecutive operations?

    Loop, // Loop construct -> this has no iterator, just a start, end, step, and body

    ForLoop, // For Loop construct -> this has an iterator, start, end, step, and body
                                // String for Loop Name/ID,
                                // Vec of Loop Name/IDs that this loop can be reordered with
                                // The tile size for this loop

    Block, // Group of instructions, potentially executed in pll
    // Need a way to group stuff
    ProgList,
    // Assign to another variable? Needed?
    // Assign,
    Call, // Function Call
    FDef, // Function Defn?

    /// A library function binding
    Lib(LibId),
    /// A reference to a lib var
    LibVar(LibId),
    // DeBruijnIndex - no clue what this is but needed?
    DBVar(DeBruijnIndex),
}

impl Arity for SimpleIR {
    fn min_arity(&self) -> usize {
        match self {
            Self::Constant(_) // Constant Value
            | Self::Variable(_) // Variable Name
            | Self::DBVar(_) // De Bruijn Index Variable
            | Self::LibVar(_) => 0, // The function reference ID id{x} -> Lib{x}

            Self::FDef // This is the Function Definition (Fn (+ $1 $2)), Chained together for multiple arguments
            | Self::Transpose // Tranpose An Array
            | Self::Neg | Self::Not
            | Self::ProgList => 1, // This Froms a list of independent programs, must have at least one child
            // Seq will be added here in the future, as a sequential list of expressions withing a program


            Self::Add // arith
            | Self::Sub // arith
            | Self::LeftShift
            | Self::And | Self::Mult => 2, // arith

            Self::Load => 2, // Array, Addr
            Self::Load2D => 3, // Array, Addr1, Addr2
            Self::Load3D => 4, // Array, Addr1, Addr2, Addr3
            Self::Load4D => 5, // Array, Addr1, Addr2, Addr3, Addr4
            
            Self::Store => 3, // variable, Array, Addr
            Self::Store2D => 4, // variable, Array, Addr1, Addr2
            Self::Store3D => 5, // variable, Array, Addr1, Addr2, Addr3
            Self::Store4D => 6, // variable, Array, Addr1, Addr2, Addr3, Addr4

            Self::Block => 2, // Atleast 2 instructions

            Self::Lib(_) // This is the Function Name Lib{x}, one child is call arguments (@ (@ 1 id{x}) 2), other is Function Body (Fn (Fn (+ $1 $2)))
            | Self::Call => 2, // Func Call + Arg
            |Self::Loop => 4, // Loop - 4 children: start, end, step, body
            |Self::ForLoop => 6, // For Loop - 6 children: name, iterator, start, end, step, body
        }
    }

    fn max_arity(&self) -> Option<usize> {
        match self {
            Self::ProgList | Self::Block => None, // ProgList can have any number of children, When Seq is added we will do the same thing
            other => Some(other.min_arity()),
        }
    }
}

// impl SimpleIR {
//     pub fn add_reorderloops(&mut self, reorder_loop_name : String) {
//         match self {
//             Self::ForLoop(_, reorder, _) => {
//                 reorder.push(reorder_loop_name);
//             }
//             _ => panic!("Expected Loop Statment for reorder information!")
//         }
//     }


//     pub fn add_tilesize(&mut self, new_tile_size : u64) {
//         match self {
//             Self::ForLoop(_, _, tile_size) => {
//                 *tile_size = new_tile_size;
//             }
//             _ => panic!("Expected Loop Statment for tile_size information!")
//         }
//     }
// }

impl Display for SimpleIR {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Add => "+",
            Self::Sub => "-",
            Self::Mult => "*",
            Self::And => "&",
            Self::LeftShift => "<<",
            Self::Neg => "-.",
            Self::Not => "~",
            Self::Load => "Load",
            Self::Load2D => "Load2D",
            Self::Load3D => "Load3D",
            Self::Load4D => "Load4D",
            Self::Store => "Store",
            Self::Store2D => "Store2D",
            Self::Store3D => "Store3D",
            Self::Store4D => "Store4D",
            Self::Loop => "Loop",
            Self::ForLoop => "For",
            Self::Transpose => "Tpose",
            Self::Block => "Block",
            Self::FDef => "Fn",
            Self::Call => "@",
            Self::ProgList => "ProgList",
            
            // Self::ForLoop(name) => {
            //     return write!(f, "For:{name}");
            // }
            Self::Lib(ix) => {
                return write!(f, "lib-{ix}");
            }
            Self::LibVar(ix) => {
                return write!(f, "{ix}");
            }

            Self::Constant(val) => {
                return write!(f, "{val}");
            }

            Self::Variable(name) => {
                return write!(f, "{name}");
            }

            Self::DBVar(index) => {
                return write!(f, "{index}");
            }
        };

        f.write_str(s)
    }
}

impl FromStr for SimpleIR {
    type Err = Infallible;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        // println!("Calling From Str : {input}");
        let op = match input {
            "+" => Self::Add,
            "-" => Self::Sub,
            "&" => Self::And,
            "*" => Self::Mult,
            "-." => Self::Neg,
            "~" => Self::Not,
            "<<" => Self::LeftShift,
            "Load" => Self::Load,
            "Load2D" => Self::Load2D,
            "Load3D" => Self::Load3D,
            "Load4D" => Self::Load4D,
            "Store" => Self::Store,
            "Store2D" => Self::Store2D,
            "Store3D" => Self::Store3D,
            "Store4D" => Self::Store4D,
            "Loop" => Self::Loop,
            "For" => Self::ForLoop,
            "Tpose" => Self::Transpose,
            "Block" => Self::Block,
            "Call" | "@" => Self::Call,
            "Fn" => Self::FDef,
            "ProgList" => Self::ProgList,
            // "For" => Self::ForLoop,

            input => input
                .parse()
                .map(Self::Constant)
                .or_else(|_| input.parse().map(Self::DBVar))
                .or_else(|_| input.parse().map(Self::LibVar))
                .or_else(|_| {
                    // println!("input {} -> {:?}", input, input.strip_prefix("lib-"));
                    input
                    .strip_prefix("lib-")
                    .ok_or(ParseLibIdError::NoLeadingL)
                    .and_then(|x| x.parse().map(Self::Lib))
                    // let i = input.strip_prefix("lib ");
                    // match i {
                    //     Some(x) => {
                    //         println!("{x}");
                    //         x.parse().map(Self::Lib)
                    //     },
                    //     None => {panic!("Not a libid {input} : {}", ParseLibIdError::NoLeadingL)}
                    // }
                })
                // .or_else(|_| {
                //     // println!("input {} -> {:?}", input, input.strip_prefix("lib-"));
                //     let i = input.strip_prefix("For:").ok_or(ParseLibIdError::NoLeadingL);
                //     // println!("{i:?}");
                //     match i {
                //         Ok(name) => Ok(SimpleIR::ForLoop(name.into())),
                //         Err(e) => Err(e),
                //     }
                // })
                .unwrap_or_else(|_| Self::Variable(input.into()))
                // .unwrap(),
        };
        Ok(op)
    }
}

impl Teachable for SimpleIR {
    fn from_binding_expr<T>(binding_expr: BindingExpr<T>) -> AstNode<Self, T> {
        match binding_expr {
            BindingExpr::Lambda(body) => AstNode::new(Self::FDef, [body]),
            BindingExpr::Apply(fun, arg) => AstNode::new(Self::Call, [fun, arg]),
            BindingExpr::Var(index) => AstNode::leaf(Self::DBVar(index)),
            BindingExpr::Lib(ix, bound_value, body) => {
                AstNode::new(Self::Lib(ix), [bound_value, body])
            }
            BindingExpr::LibVar(ix) => AstNode::leaf(Self::LibVar(ix)),
        }
    }

    fn as_binding_expr<T>(node: &AstNode<Self, T>) -> Option<BindingExpr<&T>> {
        let binding_expr = match node.as_parts() {
            (Self::FDef, [body]) => BindingExpr::Lambda(body),
            (Self::Call, [fun, arg]) => BindingExpr::Apply(fun, arg),
            (&Self::DBVar(index), []) => BindingExpr::Var(index),
            (Self::Lib(ix), [bound_value, body]) => BindingExpr::Lib(*ix, bound_value, body),
            (Self::LibVar(ix), []) => BindingExpr::LibVar(*ix),
            _ => return None,
        };
        Some(binding_expr)
    }

    fn list() -> Self {
        Self::ProgList
    }
}

impl Printable for SimpleIR {
    fn precedence(&self) -> Precedence {
        match self {
            Self::Variable(_) | Self::Constant(_) | Self::DBVar(_) | Self::LibVar(_) | Self::Transpose => 70,
            Self::Loop | Self::ForLoop => 60,
            Self::ProgList => 50,
            Self::Block => 50,
            Self::Call => 40,
            Self::Load | Self::Load2D | Self::Load3D | Self::Load4D | Self::Store | Self::Store2D | Self::Store3D | Self::Store4D => 30,
            Self::Mult | Self::Add | Self::Sub | Self::And | Self::LeftShift => 20,
            Self::Neg  | Self::Not => 10,
            Self::FDef | Self::Lib(_) => 10,
        }
    }

    fn print_naked<W: Write>(expr: &Expr<Self>, printer: &mut Printer<W>) -> fmt::Result {
        match (expr.0.operation(), expr.0.args()) {
            (&Self::Constant(val), []) => {
                write!(printer.writer, "{val}")
            }

            (&Self::Variable(name), []) => {
                write!(printer.writer, "{name}")
            }

            (&Self::Add, [op1, op2]) => {
                // write!(printer.writer, "{op1} + {op2}")
                printer.print(op1)?;
                printer.writer.write_str(" + ")?;
                printer.print(op2)
            }

            (&Self::And, [op1, op2]) => {
                // write!(printer.writer, "{op1} + {op2}")
                printer.print(op1)?;
                printer.writer.write_str(" & ")?;
                printer.print(op2)
            }

            (&Self::LeftShift, [op1, op2]) => {
                // write!(printer.writer, "{op1} + {op2}")
                printer.print(op1)?;
                printer.writer.write_str(" << ")?;
                printer.print(op2)
            }


            (&Self::Sub, [op1, op2]) => {
                printer.print(op1)?;
                printer.writer.write_str(" - ")?;
                printer.print(op2)
            }

            (&Self::Mult, [op1, op2]) => {
                printer.print(op1)?;
                printer.writer.write_str(" * ")?;
                printer.print(op2)
            }

            (&Self::Neg, [op1]) => {
                printer.writer.write_str("-")?;
                printer.print(op1)
            }

            (&Self::Not, [op1]) => {
                printer.writer.write_str("~")?;
                printer.print(op1)
            }

            (&Self::Loop, [start, end, step, body]) => {
                printer.writer.write_str("Loop (")?;
                printer.print(start)?;
                printer.writer.write_str("..")?;
                printer.print(end)?;
                printer.writer.write_str("; ")?;
                printer.print(step)?;
                printer.writer.write_str(") {\n\t")?;
                printer.print(body)?;
                printer.writer.write_str("\n}")
            }

            // (&Self::Variable(name), [])
            (&Self::ForLoop, [name, iterator, start, end, step, body]) => {
                write!(printer.writer, "For:")?;
                printer.print(name)?;
                write!(printer.writer, " (")?;
                printer.print(iterator)?;
                printer.writer.write_str("=")?;
                printer.print(start)?;
                printer.writer.write_str("..")?;
                printer.print(end)?;
                printer.writer.write_str("; ")?;
                printer.print(step)?;
                printer.writer.write_str(") { ")?;
                printer.print(body)?;
                printer.writer.write_str(" }")
            }

            (&Self::Load, [array, index]) => {
                printer.print(array)?;
                printer.writer.write_str("[")?;
                printer.print(index)?;
                printer.writer.write_str("]")
            }

            (&Self::Store, [array, index, variable]) => {
                printer.print(array)?;
                printer.writer.write_str("[")?;
                printer.print(index)?;
                printer.writer.write_str("] <- ")?;
                printer.print(variable)
            }

            (&Self::Load2D, [array, index, index2]) => {
                printer.print(array)?;
                printer.writer.write_str("[")?;
                printer.print(index)?;
                printer.writer.write_str("][")?;
                printer.print(index2)?;
                printer.writer.write_str("]")
            }

            (&Self::Store2D, [array, index, index2, variable]) => {
                printer.print(array)?;
                printer.writer.write_str("[")?;
                printer.print(index)?;
                printer.writer.write_str("][")?;
                printer.print(index2)?;
                printer.writer.write_str("] <- ")?;
                printer.print(variable)
            }

            (&Self::Load3D, [array, index, index2, index3]) => {
                printer.print(array)?;
                printer.writer.write_str("[")?;
                printer.print(index)?;
                printer.writer.write_str("][")?;
                printer.print(index2)?;
                printer.writer.write_str("][")?;
                printer.print(index3)?;
                printer.writer.write_str("]")
            }

            (&Self::Store3D, [array, index, index2, index3, variable]) => {
                printer.print(array)?;
                printer.writer.write_str("[")?;
                printer.print(index)?;
                printer.writer.write_str("][")?;
                printer.print(index2)?;
                printer.writer.write_str("][")?;
                printer.print(index3)?;
                printer.writer.write_str("] <- ")?;
                printer.print(variable)
            }

            (&Self::Load4D, [array, index, index2, index3, index4]) => {
                printer.print(array)?;
                printer.writer.write_str("[")?;
                printer.print(index)?;
                printer.writer.write_str("][")?;
                printer.print(index2)?;
                printer.writer.write_str("][")?;
                printer.print(index3)?;
                printer.writer.write_str("][")?;
                printer.print(index4)?;
                printer.writer.write_str("]")
            }

            (&Self::Store4D, [array, index, index2, index3, index4, variable]) => {
                printer.print(array)?;
                printer.writer.write_str("[")?;
                printer.print(index)?;
                printer.writer.write_str("][")?;
                printer.print(index2)?;
                printer.writer.write_str("][")?;
                printer.print(index3)?;
                printer.writer.write_str("][")?;
                printer.print(index4)?;
                printer.writer.write_str("] <- ")?;
                printer.print(variable)
            }

            (&Self::Transpose, [array]) => {
                printer.print(array)?;
                printer.writer.write_str("^T")
            }
            
            (&Self::ProgList, ts) => {
                // printer.writer.write_str("ProgList (\n")?;
                // for expr in ts {
                //     Self::print_naked(expr, printer)?;
                //     printer.writer.write_str(",\n")?;
                // }
                // printer.writer.write_str(" )")
                let elem = |p: &mut Printer<W>, i: usize| {
                    p.print_in_context(&ts[i], 0) // children do not need parens
                };
                printer.in_brackets(|p| p.indented(|p| p.vsep(elem, ts.len(), ",")))
                // let elem = |p: &mut Printer<W>, i: usize| {
                //     p.print_in_context(&ts[i], 0) // children do not need parens
                // };
                // printer.in_brackets(|p| p.indented(|p| p.vsep(elem, ts.len(), ",")))
            }

            (&Self::Block, ts) => {
                // printer.writer.write_str("ProgList (\n")?;
                // for expr in ts {
                //     Self::print_naked(expr, printer)?;
                //     printer.writer.write_str(",\n")?;
                // }
                // printer.writer.write_str(" )")
                let elem = |p: &mut Printer<W>, i: usize| {
                    p.print_in_context(&ts[i], 0) // children do not need parens
                };
                printer.in_brackets(|p| p.indented(|p| p.vsep(elem, ts.len(), ",")))
                // let elem = |p: &mut Printer<W>, i: usize| {
                //     p.print_in_context(&ts[i], 0) // children do not need parens
                // };
                // printer.in_brackets(|p| p.indented(|p| p.vsep(elem, ts.len(), ",")))
            }

            (op, _) => write!(printer.writer, "{op} ???"),
        }
    }
}

// helper fun to add SimpleIR to an egraph

pub fn add_ast_to_egraph<T: Analysis<AstNode<SimpleIR>> > (egraph: &mut EGraph<AstNode<SimpleIR>, T>, node: SimpleIR, children: Vec<Id>) -> Id {
    egraph.add(AstNode::new(node, children))
}

pub fn add_uncanonical_ast_to_egraph<T: Analysis<AstNode<SimpleIR>> > (egraph: &mut EGraph<AstNode<SimpleIR>, T>, node: SimpleIR, children: Vec<Id>) -> Id {
    egraph.add_internal(AstNode::new(node, children))
}
