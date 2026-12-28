use babble::{
    ast_node::{Arity, AstNode, Expr, Precedence, Printable, Printer},
    learn::{LibId, ParseLibIdError},
    teachable::{BindingExpr, DeBruijnIndex, Teachable},
};
use egg::{Id, Symbol, EGraph, Analysis};
use std::{
    convert::Infallible, fmt::{self, format, Debug, Display, Formatter, Write}, str::FromStr
};


#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum MLIROps {
    // Primatives in MLIR (Variables, Constant - Look Like %0, %1, %c_32 ...)
    Constant(i32),
    Variable(Symbol),

    // Minimal Set Of Predefine Arithmetic Functions
    Add,
    Sub,
    Mult,
    Div,  // arith.divsi (signed integer division)
    And,
    Or,
    LeftShift,

    Neg, // -a
    Not, // ~a

    // Integer Comparison (arith.cmpi predicates)
    CmpEq,  // eq  — equal
    CmpNe,  // ne  — not equal
    CmpSlt, // slt — signed less than
    CmpSle, // sle — signed less than or equal
    CmpSgt, // sgt — signed greater than
    CmpSge, // sge — signed greater than or equal
    CmpUlt, // ult — unsigned less than
    CmpUle, // ule — unsigned less than or equal
    CmpUgt, // ugt — unsigned greater than
    CmpUge, // uge — unsigned greater than or equal

    // Selection
    Select, // arith.select condition, true_val, false_val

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

    ForLoop, // For Loop construct -> this has an iterator, start, end, step, and body
                                // String for Loop Name/ID,
                                // Vec of Loop Name/IDs that this loop can be reordered with
                                // The tile size for this loop

    YieldForLoop, // For Loop with a Yield and Iterator Arguments
    // Not 100% sure I need this yet maybe i can just have it implicity as child of the YieldForLoop
    // Yield, // A Yield Node 
    // IteratingVar, // Iterator Arg in a YieldingForLoop

    IfThen,
    IfThenElse,

    YieldingIfThen,
    YieldingIfThenElse,

    Block, // Group of instructions

    ProgList, // Group of programs

    Call, // Function Call
    FDef(LibId), // Function Defn

    FReturn, // Return from a function 

    /// A library function binding
    Lib(LibId),
    /// A reference to a lib var
    LibVar(LibId),
    // DeBruijnIndex - no clue what this is but needed?
    DBVar(DeBruijnIndex),
}

#[derive(Clone, Hash)]
pub struct MLIRLang {
    op : MLIROps,
    var_name : Option<String>,
    ty : Option<String>,
}

impl Debug for MLIRLang {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let var_name = self.var_name.as_ref().map_or("", |s| s.as_str());
        let ty = self.ty.as_ref().map_or("", |s| s.as_str());
        let op = self.op;
        write!(f, "{var_name}-{op}:{ty}")
    }
}

impl MLIRLang {
    // ── Explicit constructors (use when type info is available) ───────

    #[must_use]
    pub fn new_with_name_and_type(op: MLIROps, var_name: &str, ty: &str) -> Self {
        Self { op, var_name: None, ty: None }
    }

    #[must_use]
    pub fn new_with_type(op: MLIROps, ty: &str) -> Self {
        Self { op, var_name: None, ty: None }
    }

    // ── Auto-typing constructors (infer default type from op) ────────

    #[must_use]
    pub fn new_node(op: MLIROps) -> Self {
        let ty = Self::default_type_for_op(&op);
        Self { op, var_name: None, ty: None}
    }

    #[must_use]
    pub fn new_node_named(op: MLIROps, var_name: &str) -> Self {
        let ty = Self::default_type_for_op(&op);
        Self { op, var_name: None, ty: None }
    }

    // ── Legacy constructors (no type, backward compatible) ───────────

    #[must_use] 
    pub fn new_with_name(op: MLIROps, var_name: &str) -> Self {
        Self { op, var_name: None, ty: None }
    } 

    #[must_use] 
    pub fn new(op: MLIROps) -> Self {
        Self { op, var_name: None, ty: None }
    }

    #[must_use] 
    pub fn new_const(val: i32) -> Self {
        let const_name = format!("%c{val}");
        let ty = "i32";
        Self::new_with_name_and_type(MLIROps::Constant(val), const_name.as_str(), ty)
    }

    #[must_use] 
    pub fn new_const_index(val: i32) -> Self {
            let const_name = format!("%c{val}");
            let ty = "index";
            Self::new_with_name_and_type(MLIROps::Constant(val), const_name.as_str(), ty)

    }


    #[must_use] 
    pub fn new_var(var_name: &str) -> Self {
        Self::new(MLIROps::Variable(var_name.into()))
    }

    // ── Getters ──────────────────────────────────────────────────────

    #[must_use] 
    pub fn get_op(&self) -> MLIROps {
        self.op
    }

    #[must_use] 
    pub fn get_name(&self) -> Option<String> {
        self.var_name.clone()
    }

    #[must_use]
    pub fn get_ty(&self) -> Option<&str> {
        self.ty.as_deref()
    }

    pub fn set_ty(&mut self, ty: Option<String>) {
        self.ty = ty;
    }

    #[must_use]
    pub fn new_full(op: MLIROps, var_name: Option<String>, ty: Option<String>) -> Self {
        Self { op, var_name: None, ty: None }
    }

    /// Sensible default MLIR type for each op kind.
    /// Returns `None` for structural ops that carry no type annotation.
    #[must_use]
    pub fn default_type_for_op(op: &MLIROps) -> Option<String> {
        // match op {
        //     MLIROps::Constant(_)
        //     | MLIROps::Add | MLIROps::Sub | MLIROps::Mult | MLIROps::Div
        //     | MLIROps::And | MLIROps::Or | MLIROps::LeftShift
        //     | MLIROps::Neg | MLIROps::Not
        //     | MLIROps::Select => Some("i32".into()),

        //     MLIROps::CmpEq | MLIROps::CmpNe
        //     | MLIROps::CmpSlt | MLIROps::CmpSle
        //     | MLIROps::CmpSgt | MLIROps::CmpSge
        //     | MLIROps::CmpUlt | MLIROps::CmpUle
        //     | MLIROps::CmpUgt | MLIROps::CmpUge => Some("i1".into()),

        //     _ => None,
        // }
        None
    }
}

impl PartialEq for MLIRLang {
    fn eq(&self, other: &Self) -> bool {
        self.get_op() == other.get_op()
    }
}

impl Eq for MLIRLang {}

impl Ord for MLIRLang {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.op.cmp(&other.op)
    }
}

impl PartialOrd for MLIRLang {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

#[allow(clippy::match_same_arms)]
impl Arity for MLIRLang {
    fn min_arity(&self) -> usize {
        match self.op {
            MLIROps::Constant(_) // Constant Value
            | MLIROps::Variable(_) // Variable Name
            | MLIROps::DBVar(_) // De Bruijn Index Variable
            | MLIROps::LibVar(_) => 0, // The function reference ID id{x} -> Lib{x}

            MLIROps::FDef(_) // This is the Function Definition (Fn (+ $1 $2)), Chained together for multiple arguments
            | MLIROps::Transpose // Tranpose An Array
            | MLIROps::Neg | MLIROps::Not
            | MLIROps::ProgList => 1, // This Froms a list of independent programs, must have at least one child
            // Seq will be added here in the future, as a sequential list of expressions withing a program

            MLIROps::IfThen => 2, //  If (Cond) Then (Body) - 2 args 
            MLIROps::IfThenElse => 3, //  If (Cond) Then (Body) Else (Body) - 3 args 

            MLIROps::YieldingIfThen => 3, //  If (Cond) Then (Body) (Yield) - 2 args 
            MLIROps::YieldingIfThenElse => 5, //  If (Cond) Then (Body) (True Yield) Else (Body) (False Yield) - 3 args 

            MLIROps::Add // arith
            | MLIROps::Sub // arith
            | MLIROps::Div // arith
            | MLIROps::LeftShift
            | MLIROps::And | MLIROps::Or | MLIROps::Mult
            | MLIROps::CmpEq | MLIROps::CmpNe
            | MLIROps::CmpSlt | MLIROps::CmpSle
            | MLIROps::CmpSgt | MLIROps::CmpSge
            | MLIROps::CmpUlt | MLIROps::CmpUle
            | MLIROps::CmpUgt | MLIROps::CmpUge => 2, // arith & compare

            MLIROps::Select => 3, // condition, true_val, false_val

            MLIROps::Load => 2, // Array, Addr
            MLIROps::Load2D => 3, // Array, Addr1, Addr2
            MLIROps::Load3D => 4, // Array, Addr1, Addr2, Addr3
            MLIROps::Load4D => 5, // Array, Addr1, Addr2, Addr3, Addr4
            
            MLIROps::Store => 3, // variable, Array, Addr
            MLIROps::Store2D => 4, // variable, Array, Addr1, Addr2
            MLIROps::Store3D => 5, // variable, Array, Addr1, Addr2, Addr3
            MLIROps::Store4D => 6, // variable, Array, Addr1, Addr2, Addr3, Addr4

            MLIROps::Block => 1, // Atleast 1 instruction
            MLIROps::FReturn => 0, // Return may have no children
            MLIROps::Lib(_) // This is the Function Name Lib{x}, one child is call arguments (@ (@ 1 id{x}) 2), other is Function Body (Fn (Fn (+ $1 $2)))
            |MLIROps::Call => 2, // Func Call + Arg
            |MLIROps::ForLoop => 6, // For Loop - 6 children: name, iterator, start, end, step, body
            |MLIROps::YieldForLoop => 9, // For Loop - 9 children: name, iterator, start, end, step, itervar, init, body, yieldvar
        }
    }

    fn max_arity(&self) -> Option<usize> {
        match self.op {
            MLIROps::ProgList | MLIROps::Block | MLIROps::FReturn => None, // ProgList/Block can have any number of children -- I think Returns in MLIR also can return multiple variables
            _other => Some(self.min_arity()),
        }
    }
}

// impl HasDiscriminant for MLIRLang {
//     type Discriminant = Discriminant<Self>;

//     fn discriminant(&self) -> Self::Discriminant {
//         std::mem::discriminant(self)
//     }
// }

//     pub fn add_tilesize(&mut self, new_tile_size : u64) {
//         match self {
//             Self::ForLoop(_, _, tile_size) => {
//                 *tile_size = new_tile_size;
//             }
//             _ => panic!("Expected Loop Statment for tile_size information!")
//         }
//     }
// }

impl Display for MLIROps {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let op = match self {
            MLIROps::Add => "+",
            MLIROps::Sub => "--",
            MLIROps::Mult => "*",
            MLIROps::Div => "/",
            MLIROps::And => "&",
            MLIROps::Or => "|",
            MLIROps::LeftShift => "<<",
            MLIROps::Neg => "-",
            MLIROps::Not => "~",
            MLIROps::CmpEq  => "CmpEq",
            MLIROps::CmpNe  => "CmpNe",
            MLIROps::CmpSlt => "CmpSlt",
            MLIROps::CmpSle => "CmpSle",
            MLIROps::CmpSgt => "CmpSgt",
            MLIROps::CmpSge => "CmpSge",
            MLIROps::CmpUlt => "CmpUlt",
            MLIROps::CmpUle => "CmpUle",
            MLIROps::CmpUgt => "CmpUgt",
            MLIROps::CmpUge => "CmpUge",
            MLIROps::Select => "Select",
            MLIROps::Load => "Load",
            MLIROps::Load2D => "Load2D",
            MLIROps::Load3D => "Load3D",
            MLIROps::Load4D => "Load4D",
            MLIROps::Store => "Store",
            MLIROps::Store2D => "Store2D",
            MLIROps::Store3D => "Store3D",
            MLIROps::Store4D => "Store4D",
            MLIROps::ForLoop => "For",
            MLIROps::YieldForLoop => "YieldFor",
            
            MLIROps::IfThen => "IfThen",
            MLIROps::IfThenElse => "IfThenElse",
            MLIROps::YieldingIfThen => "YieldIfThen",
            MLIROps::YieldingIfThenElse => "YieldIfThenElse",

            
            MLIROps::Transpose => "Tpose",
            MLIROps::Block => "Block",
            MLIROps::FReturn => "Return",
            MLIROps::Call => "@",
            MLIROps::ProgList => "ProgList",
            
            // MLIROps::ForLoop(name) => {
                //     return write!(f, "For:{name}");
                // }
            MLIROps::FDef(ix) => {
                return write!(f, "Fn-{ix}");
            }
            MLIROps::Lib(ix) => {
                return write!(f, "lib-{ix}");
            }
            MLIROps::LibVar(ix) => {
                return write!(f, "{ix}");
            }

            MLIROps::Constant(val) => {
                return write!(f, "{val}");
            }

            MLIROps::Variable(name) => {
                return write!(f, "{name}");
            }

            MLIROps::DBVar(index) => {
                return write!(f, "{index}");
            }
        };

        // let name = self.var_name.as_str();

        write!(f, "{op}")
    }
}

impl Display for MLIRLang {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {

        // let name = self.var_name.as_str();

        write!(f, "{}", self.op)
    }
}


// Assuming input str do not have var assigns
impl FromStr for MLIRLang {
    type Err = Infallible;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        // println!("Calling From Str : {input}");
        // expect input in the form var_name := op ...
        
        // let parts: Vec<&str> = input.split(":=").collect();

        // if parts.len() != 2 {
        //     panic!("Expected format 'var_name := op', got: {}", input);
        // }

        // let var_name = parts[0].trim().to_string();
        // let op_str = parts[1].trim();

        let op = match input {
            "+" => MLIROps::Add,
            "--" => MLIROps::Sub,
            "&" => MLIROps::And,
            "|" => MLIROps::Or,
            "*" => MLIROps::Mult,
            "/" => MLIROps::Div,
            "-" => MLIROps::Neg,
            "~" => MLIROps::Not,
            "<<" => MLIROps::LeftShift,
            "CmpEq"  => MLIROps::CmpEq,
            "CmpNe"  => MLIROps::CmpNe,
            "CmpSlt" => MLIROps::CmpSlt,
            "CmpSle" => MLIROps::CmpSle,
            "CmpSgt" => MLIROps::CmpSgt,
            "CmpSge" => MLIROps::CmpSge,
            "CmpUlt" => MLIROps::CmpUlt,
            "CmpUle" => MLIROps::CmpUle,
            "CmpUgt" => MLIROps::CmpUgt,
            "CmpUge" => MLIROps::CmpUge,
            "Select" => MLIROps::Select,
            "Load" => MLIROps::Load,
            "Load2D" => MLIROps::Load2D,
            "Load3D" => MLIROps::Load3D,
            "Load4D" => MLIROps::Load4D,
            "Store" => MLIROps::Store,
            "Store2D" => MLIROps::Store2D,
            "Store3D" => MLIROps::Store3D,
            "Store4D" => MLIROps::Store4D,
            "For" => MLIROps::ForLoop,
            "YieldFor" => MLIROps::YieldForLoop,
            
            "IfThen" => MLIROps::IfThen,
            "IfThenElse" => MLIROps::IfThenElse,
            "YieldIfThen" => MLIROps::YieldingIfThen,
            "YieldIfThenElse" => MLIROps::YieldingIfThenElse,
            
            "Tpose" => MLIROps::Transpose,
            "Block" => MLIROps::Block,
            "Call" | "@" => MLIROps::Call,
            // "Fn" => MLIROps::FDef,
            "Return" => MLIROps::FReturn,
            "ProgList" => MLIROps::ProgList,
            // "For" => MLIROps::ForLoop,

            input => {
                input
                .parse()
                .map(MLIROps::Constant)
                .or_else(|_| input.parse().map(MLIROps::DBVar))
                .or_else(|_| input.parse().map(MLIROps::LibVar))
                .or_else(|_| {
                    // println!("input {} -> {:?}", input, input.strip_prefix("lib-"));
                    input
                    .strip_prefix("lib-")
                    .ok_or(ParseLibIdError::NoLeadingL)
                    .and_then(|x| x.parse().map(MLIROps::Lib))
                    // let i = input.strip_prefix("lib ");
                    // match i {
                    //     Some(x) => {
                    //         println!("{x}");
                    //         x.parse().map(MLIROps::Lib)
                    //     },
                    //     None => {panic!("Not a libid {input} : {}", ParseLibIdError::NoLeadingL)}
                    // }
                })
                .or_else(|_| {
                    // println!("input {} -> {:?}", input, input.strip_prefix("lib-"));
                    input.strip_prefix("Fn-").ok_or(ParseLibIdError::NoLeadingL).and_then(|x| x.parse().map(MLIROps::FDef))
                })
                .unwrap_or_else(|_| MLIROps::Variable(input.into()))
                // .unwrap(),
            }
        };

        Ok(Self::new_node(op))
    }
}

impl Teachable for MLIRLang {
    fn from_binding_expr<T>(binding_expr: BindingExpr<T>) -> AstNode<Self, T> {
        match binding_expr {
            
            // These are fine with no name
            BindingExpr::Lambda(ix, body) => AstNode::new(Self::new(MLIROps::FDef(ix)), [body]),
            BindingExpr::Apply(fun, arg) => AstNode::new(Self::new(MLIROps::Call), [fun, arg]),
            
            // DB var names can be arg_i
            BindingExpr::Var(index) => AstNode::leaf(Self::new_with_name(MLIROps::DBVar(index), index.lib_name.into())),
            
            // I think the name here is 
            // fn-lib_id
            BindingExpr::Lib(ix, bound_value, body) => {
                AstNode::new(Self::new_with_name(MLIROps::Lib(ix), format!("fn_{ix}").as_str()), [bound_value, body])
            }
            BindingExpr::LibVar(ix) => AstNode::leaf(Self::new_with_name(MLIROps::LibVar(ix), format!("fn_{ix}").as_str())),
        }
    }

    fn as_binding_expr<T>(node: &AstNode<Self, T>) -> Option<BindingExpr<&T>> {
        let binding_expr = match (node.as_parts().0.op, node.as_parts().1) {
            (MLIROps::FDef(ix), [body]) => BindingExpr::Lambda(ix, body),
            (MLIROps::Call, [fun, arg]) => BindingExpr::Apply(fun, arg),
            (MLIROps::DBVar(index), []) => BindingExpr::Var(index),
            (MLIROps::Lib(ix), [bound_value, body]) => BindingExpr::Lib(ix, bound_value, body),
            (MLIROps::LibVar(ix), []) => BindingExpr::LibVar(ix),
            _ => return None,
        };
        Some(binding_expr)
    }

    fn list() -> Self {
        Self::new(MLIROps::ProgList)
    }
}

impl MLIRLang {
    fn print_named<W: Write>(expr: &Expr<Self>, printer: &mut Printer<W>) -> fmt::Result {
        let mlir_lang = expr.0.operation();
        // let _op = &mlir_lang.op;
        let var_name = &mlir_lang.var_name;
        let _args = expr.0.args();

        match var_name {
            Some(name) => write!(printer.writer, "{name}"),
            None => printer.print(expr)
        }
    }
}

impl Printable for MLIRLang {
    #[allow(clippy::match_same_arms)]
    fn precedence(&self) -> Precedence {
        match self.op {
            MLIROps::Variable(_) | MLIROps::Constant(_) | MLIROps::DBVar(_) | MLIROps::LibVar(_) | MLIROps::Transpose => 70,
            MLIROps::ForLoop | MLIROps::YieldForLoop => 60,
            MLIROps::IfThen | MLIROps::IfThenElse | MLIROps::YieldingIfThen | MLIROps::YieldingIfThenElse => 60,
            MLIROps::ProgList => 50,
            MLIROps::Block => 50,
            MLIROps::Call => 40,
            MLIROps::Load | MLIROps::Load2D | MLIROps::Load3D | MLIROps::Load4D | MLIROps::Store | MLIROps::Store2D | MLIROps::Store3D | MLIROps::Store4D => 30,
            MLIROps::Mult | MLIROps::Div | MLIROps::Add | MLIROps::Sub | MLIROps::And | MLIROps::Or | MLIROps::LeftShift
            | MLIROps::CmpEq | MLIROps::CmpNe | MLIROps::CmpSlt | MLIROps::CmpSle
            | MLIROps::CmpSgt | MLIROps::CmpSge | MLIROps::CmpUlt | MLIROps::CmpUle
            | MLIROps::CmpUgt | MLIROps::CmpUge | MLIROps::Select => 20,
            MLIROps::Neg  | MLIROps::Not => 10,
            MLIROps::FDef(_) | MLIROps::Lib(_) | MLIROps::FReturn => 10,
        }
    }


    #[allow(clippy::too_many_lines)]
    fn print_naked<W: Write>(expr: &Expr<Self>, printer: &mut Printer<W>) -> fmt::Result {
        let mlir_lang = expr.0.operation();
        let op = &mlir_lang.op;
        let var_name = &mlir_lang.var_name;
        let args = expr.0.args();
        
        match (op, args) {
            (MLIROps::Constant(val), []) => {
                if let Some(name) = var_name {
                    write!(printer.writer, "{name} := {val}")
                } else {
                    write!(printer.writer, "{val}")
                }
            }

            (MLIROps::Variable(name), []) => {
                write!(printer.writer, "{name}")
            }

            (MLIROps::Add, [op1, op2]) => {
                // write!(printer.writer, "{op1} + {op2}")
                // println!("{mlir_lang:?}");
                if let Some(name) = var_name {
                    write!(printer.writer, "{name} := ")?;
                }
                Self::print_named(op1, printer)?;
                printer.writer.write_str(" + ")?;
                Self::print_named(op2, printer)
                // printer.print(op2)
            }

            (&MLIROps::And, [op1, op2]) => {
                // write!(printer.writer, "{op1} + {op2}")
                if let Some(name) = var_name {
                    write!(printer.writer, "{name} := ")?;
                }
                Self::print_named(op1, printer)?;
                printer.writer.write_str(" & ")?;
                Self::print_named(op2, printer)
            }

            (&MLIROps::Or, [op1, op2]) => {
                if let Some(name) = var_name {
                    write!(printer.writer, "{name} := ")?;
                }
                Self::print_named(op1, printer)?;
                printer.writer.write_str(" | ")?;
                Self::print_named(op2, printer)
            }

            (&MLIROps::LeftShift, [op1, op2]) => {
                if let Some(name) = var_name {
                    write!(printer.writer, "{name} := ")?;
                }                // write!(printer.writer, "{op1} + {op2}")
                Self::print_named(op1, printer)?;
                printer.writer.write_str(" << ")?;
                Self::print_named(op2, printer)
            }

            (&MLIROps::Sub, [op1, op2]) => {
                if let Some(name) = var_name {
                    write!(printer.writer, "{name} := ")?;
                }
                Self::print_named(op1, printer)?;
                printer.writer.write_str(" - ")?;
                Self::print_named(op2, printer)
            }

            (&MLIROps::Mult, [op1, op2]) => {
                if let Some(name) = var_name {
                    write!(printer.writer, "{name} := ")?;
                }
                Self::print_named(op1, printer)?;
                printer.writer.write_str(" * ")?;
                Self::print_named(op2, printer)
            }

            (&MLIROps::Div, [op1, op2]) => {
                if let Some(name) = var_name {
                    write!(printer.writer, "{name} := ")?;
                }
                Self::print_named(op1, printer)?;
                printer.writer.write_str(" / ")?;
                Self::print_named(op2, printer)
            }

            (&MLIROps::CmpEq, [op1, op2]) => {
                if let Some(name) = var_name { write!(printer.writer, "{name} := ")?; }
                Self::print_named(op1, printer)?;
                printer.writer.write_str(" == ")?;
                Self::print_named(op2, printer)
            }
            (&MLIROps::CmpNe, [op1, op2]) => {
                if let Some(name) = var_name { write!(printer.writer, "{name} := ")?; }
                Self::print_named(op1, printer)?;
                printer.writer.write_str(" != ")?;
                Self::print_named(op2, printer)
            }
            (&MLIROps::CmpSlt, [op1, op2]) => {
                if let Some(name) = var_name { write!(printer.writer, "{name} := ")?; }
                Self::print_named(op1, printer)?;
                printer.writer.write_str(" <s ")?;
                Self::print_named(op2, printer)
            }
            (&MLIROps::CmpSle, [op1, op2]) => {
                if let Some(name) = var_name { write!(printer.writer, "{name} := ")?; }
                Self::print_named(op1, printer)?;
                printer.writer.write_str(" <=s ")?;
                Self::print_named(op2, printer)
            }
            (&MLIROps::CmpSgt, [op1, op2]) => {
                if let Some(name) = var_name { write!(printer.writer, "{name} := ")?; }
                Self::print_named(op1, printer)?;
                printer.writer.write_str(" >s ")?;
                Self::print_named(op2, printer)
            }
            (&MLIROps::CmpSge, [op1, op2]) => {
                if let Some(name) = var_name { write!(printer.writer, "{name} := ")?; }
                Self::print_named(op1, printer)?;
                printer.writer.write_str(" >=s ")?;
                Self::print_named(op2, printer)
            }
            (&MLIROps::CmpUlt, [op1, op2]) => {
                if let Some(name) = var_name { write!(printer.writer, "{name} := ")?; }
                Self::print_named(op1, printer)?;
                printer.writer.write_str(" <u ")?;
                Self::print_named(op2, printer)
            }
            (&MLIROps::CmpUle, [op1, op2]) => {
                if let Some(name) = var_name { write!(printer.writer, "{name} := ")?; }
                Self::print_named(op1, printer)?;
                printer.writer.write_str(" <=u ")?;
                Self::print_named(op2, printer)
            }
            (&MLIROps::CmpUgt, [op1, op2]) => {
                if let Some(name) = var_name { write!(printer.writer, "{name} := ")?; }
                Self::print_named(op1, printer)?;
                printer.writer.write_str(" >u ")?;
                Self::print_named(op2, printer)
            }
            (&MLIROps::CmpUge, [op1, op2]) => {
                if let Some(name) = var_name { write!(printer.writer, "{name} := ")?; }
                Self::print_named(op1, printer)?;
                printer.writer.write_str(" >=u ")?;
                Self::print_named(op2, printer)
            }

            (&MLIROps::Select, [cond, true_val, false_val]) => {
                if let Some(name) = var_name {
                    write!(printer.writer, "{name} := ")?;
                }
                write!(printer.writer, "Select(")?;
                Self::print_named(cond, printer)?;
                printer.writer.write_str(", ")?;
                Self::print_named(true_val, printer)?;
                printer.writer.write_str(", ")?;
                Self::print_named(false_val, printer)?;
                printer.writer.write_str(")")
            }

            (&MLIROps::Neg, [op1]) => {
                if let Some(name) = var_name {
                    write!(printer.writer, "{name} := ")?;
                }
                printer.writer.write_str(" - ")?;
                Self::print_named(op1, printer)
            }

            (&MLIROps::Not, [op1]) => {
                if let Some(name) = var_name {
                    write!(printer.writer, "{name} := ")?;
                }                
                printer.writer.write_str(" ~ ")?;
                Self::print_named(op1, printer)
            }

            (&MLIROps::Load, [array, index]) => {
                if let Some(name) = var_name {
                    write!(printer.writer, "{name} := ")?;
                }
                Self::print_named(array, printer)?;
                printer.writer.write_str("[")?;
                Self::print_named(index, printer)?;
                printer.writer.write_str("]")
            }

            (&MLIROps::Store, [array, index, variable]) => {
                Self::print_named(array, printer)?;
                printer.writer.write_str("[")?;
                Self::print_named(index, printer)?;
                printer.writer.write_str("] <- ")?;
                Self::print_named(variable, printer)
            }

            (&MLIROps::Load2D, [array, index, index2]) => {
                if let Some(name) = var_name {
                    write!(printer.writer, "{name} := ")?;
                }
                Self::print_named(array, printer)?;
                printer.writer.write_str("[")?;
                Self::print_named(index, printer)?;
                printer.writer.write_str("][")?;
                Self::print_named(index2, printer)?;
                printer.writer.write_str("]")
            }

            (&MLIROps::Store2D, [array, index, index2, variable]) => {
                Self::print_named(array, printer)?;
                printer.writer.write_str("[")?;
                Self::print_named(index, printer)?;
                printer.writer.write_str("][")?;
                Self::print_named(index2, printer)?;
                printer.writer.write_str("] <- ")?;
                Self::print_named(variable, printer)
            }

            (&MLIROps::Load3D, [array, index, index2, index3]) => {
                if let Some(name) = var_name {
                    write!(printer.writer, "{name} := ")?;
                }
                Self::print_named(array, printer)?;
                printer.writer.write_str("[")?;
                Self::print_named(index, printer)?;
                printer.writer.write_str("][")?;
                Self::print_named(index2, printer)?;
                printer.writer.write_str("][")?;
                Self::print_named(index3, printer)?;
                printer.writer.write_str("]")
            }

            (&MLIROps::Store3D, [array, index, index2, index3, variable]) => {
                Self::print_named(array, printer)?;
                printer.writer.write_str("[")?;
                Self::print_named(index, printer)?;
                printer.writer.write_str("][")?;
                Self::print_named(index2, printer)?;
                printer.writer.write_str("][")?;
                Self::print_named(index3, printer)?;
                printer.writer.write_str("] <- ")?;
                Self::print_named(variable, printer)
            }

            (&MLIROps::Load4D, [array, index, index2, index3, index4]) => {
                if let Some(name) = var_name {
                    write!(printer.writer, "{name} := ")?;
                }
                Self::print_named(array, printer)?;
                printer.writer.write_str("[")?;
                Self::print_named(index, printer)?;
                printer.writer.write_str("][")?;
                Self::print_named(index2, printer)?;
                printer.writer.write_str("][")?;
                Self::print_named(index3, printer)?;
                printer.writer.write_str("][")?;
                Self::print_named(index4, printer)?;
                printer.writer.write_str("]")
            }

            (&MLIROps::Store4D, [array, index, index2, index3, index4, variable]) => {
                Self::print_named(array, printer)?;
                printer.writer.write_str("[")?;
                Self::print_named(index, printer)?;
                printer.writer.write_str("][")?;
                Self::print_named(index2, printer)?;
                printer.writer.write_str("][")?;
                Self::print_named(index3, printer)?;
                printer.writer.write_str("][")?;
                Self::print_named(index4, printer)?;
                printer.writer.write_str("] <- ")?;
                Self::print_named(variable, printer)
            }

            (&MLIROps::Transpose, [array]) => {
                if let Some(name) = var_name {
                    write!(printer.writer, "{name} := ")?;
                }
                Self::print_named(array, printer)?;
                printer.writer.write_str("^T")
            }
            

            // (&MLIROps::Variable(name), [])
            (&MLIROps::ForLoop, [name, iterator, start, end, step, body]) => {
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

            (&MLIROps::YieldForLoop, [name, iterator, start, end, step, iterarg, initval, body, yieldexpr]) => {
                if let Some(name) = var_name {
                    write!(printer.writer, "{name} := ")?;
                }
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
                printer.writer.write_str(") (init ")?;
                printer.print(iterarg)?;
                printer.writer.write_str("=")?;
                printer.print(initval)?;
                printer.writer.write_str(") { ")?;
                printer.print(body)?;
                printer.writer.write_str("\n yield ")?;
                printer.print(yieldexpr)?;
                printer.writer.write_str(" }")
            }

            (&MLIROps::IfThen, [cond, body]) => {
                write!(printer.writer, "If (")?;
                printer.print(cond)?;
                printer.writer.write_str(") { ")?;
                printer.print(body)?;
                printer.writer.write_str(" }")
            }

            (&MLIROps::IfThenElse, [cond, true_body, false_body]) => {
                write!(printer.writer, "If (")?;
                printer.print(cond)?;
                printer.writer.write_str(") { ")?;
                printer.print(true_body)?;
                printer.writer.write_str(" } else {")?;
                printer.print(false_body)?;
                printer.writer.write_str(" }")
            }

            (&MLIROps::YieldingIfThen, [cond, body, yield_expr]) => {
                write!(printer.writer, "If (")?;
                printer.print(cond)?;
                printer.writer.write_str(") { ")?;
                printer.print(body)?;
                printer.writer.write_str("\n yield ")?;
                printer.print(yield_expr)?;
                printer.writer.write_str(" }")
            }

            (&MLIROps::YieldingIfThenElse, [cond, true_body, true_yield, false_body, false_yield]) => {
                write!(printer.writer, "If (")?;
                printer.print(cond)?;
                printer.writer.write_str(") { ")?;
                printer.print(true_body)?;
                printer.writer.write_str("\n yield ")?;
                printer.print(true_yield)?;
                printer.writer.write_str(" } else {")?;
                printer.print(false_body)?;
                printer.writer.write_str("\n yield ")?;
                printer.print(false_yield)?;
                printer.writer.write_str(" }")
            }


            (&MLIROps::ProgList, ts) => {
                // printer.writer.write_str("ProgList (\n")?;
                // for expr in ts {
                //     MLIROps::print_naked(expr, printer)?;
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

            (&MLIROps::Block, ts) => {
                // printer.writer.write_str("ProgList (\n")?;
                // for expr in ts {
                //     MLIROps::print_naked(expr, printer)?;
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

            (&MLIROps::FReturn, ts) => {
                // printer.writer.write_str("ProgList (\n")?;
                // for expr in ts {
                //     Self::print_naked(expr, printer)?;
                //     printer.writer.write_str(",\n")?;
                // }
                // printer.writer.write_str(" )")
                let elem = |p: &mut Printer<W>, i: usize| {
                    p.print_in_context(&ts[i], 0) // children do not need parens
                };
                printer.writer.write_str("Return")?;
                printer.in_parens(|p| p.indented(|p| p.vsep(elem, ts.len(), ",")))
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

pub fn add_ast_to_egraph<T: Analysis<AstNode<MLIRLang>> > (egraph: &mut EGraph<AstNode<MLIRLang>, T>, node: MLIRLang, children: Vec<Id>) -> Id {
    egraph.add(AstNode::new(node, children))
}

pub fn add_ast_from_op_to_egraph<T: Analysis<AstNode<MLIRLang>> > (egraph: &mut EGraph<AstNode<MLIRLang>, T>, node: MLIROps, children: Vec<Id>) -> Id {
    let mlir_node = MLIRLang::new(node);
    egraph.add(AstNode::new(mlir_node, children))
}


// pub fn add_uncanonical_ast_to_egraph<T: Analysis<AstNode<MLIRLang>> > (egraph: &mut EGraph<AstNode<MLIRLang>, T>, node: MLIRLang, children: Vec<Id>) -> Id {
//     egraph.add_internal(AstNode::new(node, children))
// }
