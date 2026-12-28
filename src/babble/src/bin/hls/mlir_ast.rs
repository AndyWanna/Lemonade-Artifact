use nom::{
    branch::alt,
    bytes::complete::{tag, take_until, take_while, take_while1},
    character::complete::{char, digit1, multispace0, multispace1},
    combinator::{map, opt, recognize},
    multi::{many0, separated_list0},
    sequence::{delimited, preceded, tuple},
    IResult,
};

// ============================================================================
// AST Data Structures
// ============================================================================

#[derive(Debug, Clone, PartialEq)]
pub struct MLIRModule {
    pub functions: Vec<MLIRFunction>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct MLIRFunction {
    pub name: String,
    pub arguments: Vec<MLIRArgument>,
    pub body: Vec<MLIRStatement>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct MLIRArgument {
    pub name: String,
    pub ty: String, // We'll store the type as a string for simplicity
}

#[derive(Debug, Clone, PartialEq)]
pub enum MLIRStatement {
    ForLoop {
        iterator: String,
        lower: i32,
        upper: i32,
        body: Vec<MLIRStatement>,
    },
    Load {
        result: String,
        memref: String,
        indices: Vec<String>,
        ty: String,
    },
    Store {
        value: String,
        memref: String,
        indices: Vec<String>,
        ty: String,
    },
    ArithOp {
        result: String,
        op: ArithOpKind,
        lhs: String,
        rhs: String,
        ty: String,
    },
    Return,
}

impl MLIRStatement {
    pub fn get_var_assign(&self) -> Option<String> {
        match &self {
            Self::ArithOp { result, op, lhs, rhs, ty } => Some(result.to_owned()),
            Self::Load { result, memref, indices, ty } => Some(result.to_owned()),
            _ => None
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum ArithOpKind {
    Muli,
    Addi,
    Subi,
}

// ============================================================================
// Lexer / Token Parsers
// ============================================================================

// Parse whitespace (including newlines)
fn ws<'a, F, O>(inner: F) -> impl FnMut(&'a str) -> IResult<&'a str, O>
where
    F: FnMut(&'a str) -> IResult<&'a str, O>,
{
    delimited(multispace0, inner, multispace0)
}

// Parse a variable name (starts with %)
fn variable(input: &str) -> IResult<&str, String> {
    map(
        recognize(tuple((
            char('%'),
            alt((
                take_while1(|c: char| c.is_alphanumeric() || c == '_'),
                digit1,
            )),
        ))),
        |s: &str| s.to_string(),
    )(input)
}

// Parse an identifier (alphanumeric + underscore, no % prefix)
fn identifier(input: &str) -> IResult<&str, String> {
    map(
        take_while1(|c: char| c.is_alphanumeric() || c == '_' || c == '-'),
        |s: &str| s.to_string(),
    )(input)
}

// Parse an integer literal
fn integer(input: &str) -> IResult<&str, i32> {
    map(
        recognize(tuple((opt(char('-')), digit1))),
        |s: &str| s.parse().unwrap(),
    )(input)
}

// Parse a symbol starting with @ (MLIRfunction names)
fn symbol(input: &str) -> IResult<&str, String> {
    map(
        recognize(tuple((
            char('@'),
            take_while1(|c: char| c.is_alphanumeric() || c == '_'),
        ))),
        |s: &str| s.to_string(),
    )(input)
}

// Parse a type (simplified - just take until space, comma, or closing paren)
fn mlir_type(input: &str) -> IResult<&str, String> {
    map(
        take_while1(|c: char| {
            c.is_alphanumeric() || c == '<' || c == '>' || c == '?' || c == 'x' || c == '_'
        }),
        |s: &str| s.to_string(),
    )(input)
}

// ============================================================================
// MLIRStatement Parsers
// ============================================================================

// Parse affine.for loop
// affine.for %arg3 = 0 to 96 { ... }
fn parse_for_loop(input: &str) -> IResult<&str, MLIRStatement> {
    let (input, _) = ws(tag("affine.for"))(input)?;
    let (input, iterator) = ws(variable)(input)?;
    let (input, _) = ws(char('='))(input)?;
    let (input, lower) = ws(integer)(input)?;
    let (input, _) = ws(tag("to"))(input)?;
    let (input, upper) = ws(integer)(input)?;
    let (input, _) = ws(char('{'))(input)?;
    let (input, body) = many0(ws(parse_MLIRStatement))(input)?;
    let (input, _) = ws(char('}'))(input)?;

    Ok((
        input,
        MLIRStatement::ForLoop {
            iterator,
            lower,
            upper,
            body,
        },
    ))
}

// Parse affine.load
// %0 = affine.load %arg1[%arg3, %arg5] : memref<?x128xi32>
fn parse_affine_load(input: &str) -> IResult<&str, MLIRStatement> {
    let (input, result) = ws(variable)(input)?;
    let (input, _) = ws(char('='))(input)?;
    let (input, _) = ws(tag("affine.load"))(input)?;
    let (input, memref) = ws(variable)(input)?;
    let (input, _) = ws(char('['))(input)?;
    let (input, indices) = separated_list0(ws(char(',')), variable)(input)?;
    let (input, _) = ws(char(']'))(input)?;
    let (input, _) = ws(char(':'))(input)?;
    let (input, ty) = ws(mlir_type)(input)?;

    Ok((
        input,
        MLIRStatement::Load {
            result,
            memref,
            indices,
            ty,
        },
    ))
}

// Parse affine.store
// affine.store %4, %arg0[%arg3, %arg4] : memref<?x192xi32>
fn parse_affine_store(input: &str) -> IResult<&str, MLIRStatement> {
    let (input, _) = ws(tag("affine.store"))(input)?;
    let (input, value) = ws(variable)(input)?;
    let (input, _) = ws(char(','))(input)?;
    let (input, memref) = ws(variable)(input)?;
    let (input, _) = ws(char('['))(input)?;
    let (input, indices) = separated_list0(ws(char(',')), variable)(input)?;
    let (input, _) = ws(char(']'))(input)?;
    let (input, _) = ws(char(':'))(input)?;
    let (input, ty) = ws(mlir_type)(input)?;

    Ok((
        input,
        MLIRStatement::Store {
            value,
            memref,
            indices,
            ty,
        },
    ))
}

// Parse arith operation
// %2 = arith.muli %0, %1 : i32
fn parse_arith_op(input: &str) -> IResult<&str, MLIRStatement> {
    let (input, result) = ws(variable)(input)?;
    let (input, _) = ws(char('='))(input)?;
    let (input, op_str) = ws(alt((tag("arith.muli"), tag("arith.addi"), tag("arith.subi"))))(input)?;

    let op = match op_str {
        "arith.muli" => ArithOpKind::Muli,
        "arith.addi" => ArithOpKind::Addi,
        "arith.subi" => ArithOpKind::Subi,
        _ => unreachable!(),
    };

    let (input, lhs) = ws(variable)(input)?;
    let (input, _) = ws(char(','))(input)?;
    let (input, rhs) = ws(variable)(input)?;
    let (input, _) = ws(char(':'))(input)?;
    let (input, ty) = ws(mlir_type)(input)?;

    Ok((
        input,
        MLIRStatement::ArithOp {
            result,
            op,
            lhs,
            rhs,
            ty,
        },
    ))
}

// Parse return MLIRStatement
fn parse_return(input: &str) -> IResult<&str, MLIRStatement> {
    let (input, _) = ws(tag("return"))(input)?;
    Ok((input, MLIRStatement::Return))
}

// Parse any MLIRStatement
fn parse_MLIRStatement(input: &str) -> IResult<&str, MLIRStatement> {
    alt((
        parse_for_loop,
        parse_affine_load,
        parse_affine_store,
        parse_arith_op,
        parse_return,
    ))(input)
}

// ============================================================================
// MLIRFunction Parser
// ============================================================================

// Parse MLIRfunction MLIRargument: %arg0: memref<?x192xi32>
fn parse_MLIRargument(input: &str) -> IResult<&str, MLIRArgument> {
    let (input, name) = ws(variable)(input)?;
    let (input, _) = ws(char(':'))(input)?;
    let (input, ty) = ws(mlir_type)(input)?;

    Ok((input, MLIRArgument { name, ty }))
}

// Skip attributes block: attributes { ... }
fn skip_attributes(input: &str) -> IResult<&str, ()> {
    let (input, _) = ws(tag("attributes"))(input)?;
    let (input, _) = ws(char('{'))(input)?;
    let (input, _) = take_until("}")(input)?;
    let (input, _) = char('}')(input)?;
    Ok((input, ()))
}

// Parse a MLIRfunction definition
// func.func @name(%arg0: type, ...) attributes {...} { body }
fn parse_MLIRfunction(input: &str) -> IResult<&str, MLIRFunction> {
    let (input, _) = ws(tag("func.func"))(input)?;
    let (input, name) = ws(symbol)(input)?;
    let (input, _) = ws(char('('))(input)?;
    let (input, arguments) = separated_list0(ws(char(',')), parse_MLIRargument)(input)?;
    let (input, _) = ws(char(')'))(input)?;

    // Optionally skip attributes
    let (input, _) = opt(skip_attributes)(input)?;

    let (input, _) = ws(char('{'))(input)?;
    let (input, body) = many0(ws(parse_MLIRStatement))(input)?;
    let (input, _) = ws(char('}'))(input)?;

    Ok((
        input,
        MLIRFunction {
            name,
            arguments,
            body,
        },
    ))
}

// ============================================================================
// Module Parser
// ============================================================================

// Skip module header: module attributes { ... } {
fn skip_module_header(input: &str) -> IResult<&str, ()> {
    let (input, _) = ws(tag("module"))(input)?;
    // Skip optional attributes
    let (input, _) = opt(skip_attributes)(input)?;
    let (input, _) = ws(char('{'))(input)?;
    Ok((input, ()))
}

// Parse an MLIR module
pub fn parse_mlir_module(input: &str) -> IResult<&str, MLIRModule> {
    let (input, _) = skip_module_header(input)?;
    let (input, functions) = many0(ws(parse_MLIRfunction))(input)?;
    let (input, _) = ws(char('}'))(input)?;

    Ok((input, MLIRModule { functions }))
}

// ============================================================================
// Public API
// ============================================================================

pub fn parse_mlir(input: &str) -> Result<MLIRModule, String> {
    match parse_mlir_module(input) {
        Ok((_, module)) => Ok(module),
        Err(e) => Err(format!("Parse error: {:?}", e)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_variable_parser() {
        assert_eq!(variable("%arg0"), Ok(("", "%arg0".to_string())));
        assert_eq!(variable("%0"), Ok(("", "%0".to_string())));
        assert_eq!(variable("%arg_123"), Ok(("", "%arg_123".to_string())));
    }

    #[test]
    fn test_integer_parser() {
        assert_eq!(integer("42"), Ok(("", 42)));
        assert_eq!(integer("0"), Ok(("", 0)));
        assert_eq!(integer("128"), Ok(("", 128)));
    }

    #[test]
    fn test_parse_arith_op() {
        let input = "%2 = arith.muli %0, %1 : i32";
        let result = parse_arith_op(input);
        assert!(result.is_ok());
        let (_, stmt) = result.unwrap();
        match stmt {
            MLIRStatement::ArithOp { result, op, lhs, rhs, ty } => {
                assert_eq!(result, "%2");
                assert_eq!(op, ArithOpKind::Muli);
                assert_eq!(lhs, "%0");
                assert_eq!(rhs, "%1");
                assert_eq!(ty, "i32");
            }
            _ => panic!("Expected ArithOp"),
        }
    }

    #[test]
    fn test_parse_affine_load() {
        let input = "%0 = affine.load %arg1[%arg3, %arg5] : memref<?x128xi32>";
        let result = parse_affine_load(input);
        assert!(result.is_ok());
        let (_, stmt) = result.unwrap();
        match stmt {
            MLIRStatement::Load { result, memref, indices, ty } => {
                assert_eq!(result, "%0");
                assert_eq!(memref, "%arg1");
                assert_eq!(indices, vec!["%arg3", "%arg5"]);
                assert_eq!(ty, "memref<?x128xi32>");
            }
            _ => panic!("Expected Load"),
        }
    }

    #[test]
    fn test_parse_for_loop() {
        let input = "affine.for %i = 0 to 10 { }";
        let result = parse_for_loop(input);
        assert!(result.is_ok());
        let (_, stmt) = result.unwrap();
        match stmt {
            MLIRStatement::ForLoop { iterator, lower, upper, body } => {
                assert_eq!(iterator, "%i");
                assert_eq!(lower, 0);
                assert_eq!(upper, 10);
                assert_eq!(body.len(), 0);
            }
            _ => panic!("Expected ForLoop"),
        }
    }
}
