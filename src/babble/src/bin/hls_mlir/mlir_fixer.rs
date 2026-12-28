//! MLIR fixer: re-emits a well-formed arch MLIR module for a Lemonade group from:
//!   - `intermediate_lmd/<leaf>_arch.lmd` — structure + sharing (source of truth)
//!   - `pre_opt_mlir/*.mlir` (non pre_scale) — Polygeist output (types)
//!
//! Output: `func.func private @fn_N` per shared lib (one variant per call
//! signature: fn_N, fn_N_v1, ...) and one `@top_pM` per program, wrapped in
//! `module {}`.

use indexmap::IndexMap;
use lazy_static::lazy_static;
use regex::Regex;
use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::rc::Rc;

// ─── lmd AST ────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, PartialEq)]
pub enum Ast {
    Var(String),
    Num(i64),
    BinOp(String, Box<Ast>, Box<Ast>),
    Neg(Box<Ast>),
    Index(Box<Ast>, Box<Ast>),
    Transpose(Box<Ast>),
    Store(Box<Ast>, Box<Ast>),
    For {
        loopname: Box<Ast>,
        iv: Box<Ast>,
        lo: Box<Ast>,
        hi: Box<Ast>,
        step: Box<Ast>,
        body: Box<Ast>,
    },
    If {
        cond: Box<Ast>,
        body: Box<Ast>,
    },
    Apply(Box<Ast>, Vec<Ast>),
    Lambda(Vec<String>, Box<Ast>),
    Block(Vec<Ast>),
    Return,
    Select(Box<Ast>, Box<Ast>, Box<Ast>),
    Lib {
        name: String,
        func: Box<Ast>, // Lambda
        rest: Box<Ast>,
    },
}

// ─── tokenizer ──────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tk {
    Return,
    Select,
    LibKw,
    InKw,
    ForKw,
    IfKw,
    Lambda,
    Arrow,
    StoreOp,
    DotDot,
    Trans,
    Shift,
    Cmp,
    Num,
    Id,
    Punct,
    Eof,
}

#[derive(Debug, Clone)]
struct Tok {
    kind: Tk,
    val: String,
    start: usize,
    end: usize,
}

/// Keep libs that are applied only once as real `func.func`s instead of
/// inlining them into the caller. Off by default (inlining); set
/// `LEMONADE_MLIR_FIXER_KEEP_SINGLE_LIBS=1` for the synthesis flow, which
/// needs the arch module to keep the same decomposition as its base.
fn keep_single_libs() -> bool {
    std::env::var("LEMONADE_MLIR_FIXER_KEEP_SINGLE_LIBS").as_deref() == Ok("1")
}

fn is_word(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

fn is_id_char(c: char) -> bool {
    // Python: [\w.\-#]
    c.is_ascii_alphanumeric() || c == '_' || c == '.' || c == '-' || c == '#'
}

fn starts_with_at(chars: &[char], pos: usize, s: &str) -> bool {
    let mut i = pos;
    for c in s.chars() {
        if i >= chars.len() || chars[i] != c {
            return false;
        }
        i += 1;
    }
    true
}

fn tokenize(text: &str) -> Result<Vec<Tok>, String> {
    let chars: Vec<char> = text.chars().collect();
    let n = chars.len();
    let mut toks = Vec::new();
    let mut pos = 0;
    let cmps = [">=s", "<=s", ">s", "<s", ">=u", "<=u", "==", "!="];
    while pos < n {
        let c = chars[pos];
        if c.is_whitespace() {
            pos += 1;
            continue;
        }
        let start = pos;
        let mut push = |kind: Tk, len: usize, toks: &mut Vec<Tok>, pos: &mut usize| {
            let val: String = chars[start..start + len].iter().collect();
            toks.push(Tok {
                kind,
                val,
                start,
                end: start + len,
            });
            *pos = start + len;
        };
        // Return()
        if starts_with_at(&chars, pos, "Return()") {
            push(Tk::Return, 8, &mut toks, &mut pos);
            continue;
        }
        // word keywords with \b boundaries: Select, lib, in, If
        let mut matched_kw = false;
        for (kw, tk) in [
            ("Select", Tk::Select),
            ("lib", Tk::LibKw),
            ("in", Tk::InKw),
            ("If", Tk::IfKw),
        ] {
            if starts_with_at(&chars, pos, kw)
                && (pos == 0 || !is_word(chars[pos - 1]))
                && (pos + kw.len() == n || !is_word(chars[pos + kw.len()]))
            {
                push(tk, kw.len(), &mut toks, &mut pos);
                matched_kw = true;
                break;
            }
        }
        if matched_kw {
            continue;
        }
        if starts_with_at(&chars, pos, "For:") {
            push(Tk::ForKw, 4, &mut toks, &mut pos);
            continue;
        }
        if c == 'λ' {
            push(Tk::Lambda, 1, &mut toks, &mut pos);
            continue;
        }
        if starts_with_at(&chars, pos, "\\lambda") {
            push(Tk::Lambda, 7, &mut toks, &mut pos);
            continue;
        }
        if starts_with_at(&chars, pos, "->") {
            push(Tk::Arrow, 2, &mut toks, &mut pos);
            continue;
        }
        if starts_with_at(&chars, pos, "<-") {
            push(Tk::StoreOp, 2, &mut toks, &mut pos);
            continue;
        }
        if starts_with_at(&chars, pos, "..") {
            push(Tk::DotDot, 2, &mut toks, &mut pos);
            continue;
        }
        if starts_with_at(&chars, pos, "^T") {
            push(Tk::Trans, 2, &mut toks, &mut pos);
            continue;
        }
        if starts_with_at(&chars, pos, "<<") || starts_with_at(&chars, pos, ">>") {
            push(Tk::Shift, 2, &mut toks, &mut pos);
            continue;
        }
        let mut matched_cmp = false;
        for cmp in cmps {
            if starts_with_at(&chars, pos, cmp) {
                push(Tk::Cmp, cmp.len(), &mut toks, &mut pos);
                matched_cmp = true;
                break;
            }
        }
        if matched_cmp {
            continue;
        }
        // NUM: -?\d+
        if c.is_ascii_digit() || (c == '-' && pos + 1 < n && chars[pos + 1].is_ascii_digit()) {
            let mut end = pos + 1;
            while end < n && chars[end].is_ascii_digit() {
                end += 1;
            }
            push(Tk::Num, end - pos, &mut toks, &mut pos);
            continue;
        }
        // ID: %[\w.\-#]+ | [A-Za-z_][\w.\-#]*
        if c == '%' && pos + 1 < n && is_id_char(chars[pos + 1]) {
            let mut end = pos + 1;
            while end < n && is_id_char(chars[end]) {
                end += 1;
            }
            push(Tk::Id, end - pos, &mut toks, &mut pos);
            continue;
        }
        if c.is_ascii_alphabetic() || c == '_' {
            let mut end = pos + 1;
            while end < n && is_id_char(chars[end]) {
                end += 1;
            }
            push(Tk::Id, end - pos, &mut toks, &mut pos);
            continue;
        }
        if "[](){},;=&|+*/-".contains(c) {
            push(Tk::Punct, 1, &mut toks, &mut pos);
            continue;
        }
        let ctx: String = chars[pos..(pos + 40).min(n)].iter().collect();
        return Err(format!("lmd tokenize error at {pos}: {ctx:?}"));
    }
    toks.push(Tok {
        kind: Tk::Eof,
        val: String::new(),
        start: n,
        end: n,
    });
    Ok(toks)
}

// ─── parser ─────────────────────────────────────────────────────────────────

type PResult<T> = Result<T, String>;

struct LmdParser {
    toks: Vec<Tok>,
    i: usize,
}

impl LmdParser {
    fn peek(&self, k: usize) -> (Tk, &str) {
        let t = &self.toks[(self.i + k).min(self.toks.len() - 1)];
        (t.kind, t.val.as_str())
    }

    /// True if the next token starts exactly where the previous one ended.
    fn peek_adjacent(&self) -> bool {
        if self.i == 0 {
            return false;
        }
        self.toks[self.i.min(self.toks.len() - 1)].start == self.toks[self.i - 1].end
    }

    fn next_tok(&mut self) -> (Tk, String) {
        let t = &self.toks[self.i.min(self.toks.len() - 1)];
        let out = (t.kind, t.val.clone());
        self.i += 1;
        out
    }

    fn expect(&mut self, val: &str) -> PResult<()> {
        let (k, v) = self.next_tok();
        if v != val && !(val == ".." && k == Tk::DotDot) {
            return Err(format!("expected {val:?}, got {v:?} (tok {})", self.i));
        }
        Ok(())
    }

    // program := lib chain | expr
    fn parse_program(&mut self) -> PResult<Ast> {
        let (k, _) = self.peek(0);
        if k == Tk::LibKw {
            self.next_tok();
            let (_, name) = self.next_tok();
            self.expect("=")?;
            let func = self.parse_expr()?;
            if !matches!(func, Ast::Lambda(..)) {
                return Err(format!("lib {name} bound to non-lambda"));
            }
            let (kin, vin) = self.next_tok();
            if kin != Tk::InKw {
                return Err(format!("expected 'in' after lib {name}, got {vin:?}"));
            }
            let rest = self.parse_program()?;
            return Ok(Ast::Lib {
                name,
                func: Box::new(func),
                rest: Box::new(rest),
            });
        }
        self.parse_expr()
    }

    // precedence: cmp < & | < + - < shift < * / < application < postfix
    fn parse_expr(&mut self) -> PResult<Ast> {
        self.parse_cmp()
    }

    fn parse_cmp(&mut self) -> PResult<Ast> {
        let mut lhs = self.parse_bitop()?;
        loop {
            let (k, _) = self.peek(0);
            if k == Tk::Cmp {
                let (_, v) = self.next_tok();
                let rhs = self.parse_bitop()?;
                lhs = Ast::BinOp(v, Box::new(lhs), Box::new(rhs));
            } else {
                return Ok(lhs);
            }
        }
    }

    fn parse_bitop(&mut self) -> PResult<Ast> {
        let mut lhs = self.parse_addsub()?;
        loop {
            let (_, v) = self.peek(0);
            if v == "&" || v == "|" {
                let (_, v) = self.next_tok();
                let rhs = self.parse_addsub()?;
                lhs = Ast::BinOp(v, Box::new(lhs), Box::new(rhs));
            } else {
                return Ok(lhs);
            }
        }
    }

    fn parse_addsub(&mut self) -> PResult<Ast> {
        let mut lhs = self.parse_shift()?;
        loop {
            let (_, v) = self.peek(0);
            if v == "+" || v == "-" {
                let (_, v) = self.next_tok();
                let rhs = self.parse_shift()?;
                lhs = Ast::BinOp(v, Box::new(lhs), Box::new(rhs));
            } else {
                return Ok(lhs);
            }
        }
    }

    fn parse_shift(&mut self) -> PResult<Ast> {
        let mut lhs = self.parse_muldiv()?;
        loop {
            let (k, _) = self.peek(0);
            if k == Tk::Shift {
                let (_, v) = self.next_tok();
                let rhs = self.parse_muldiv()?;
                lhs = Ast::BinOp(v, Box::new(lhs), Box::new(rhs));
            } else {
                return Ok(lhs);
            }
        }
    }

    fn parse_muldiv(&mut self) -> PResult<Ast> {
        let mut lhs = self.parse_app()?;
        loop {
            let (_, v) = self.peek(0);
            if v == "*" || v == "/" {
                let (_, v) = self.next_tok();
                let rhs = self.parse_app()?;
                lhs = Ast::BinOp(v, Box::new(lhs), Box::new(rhs));
            } else {
                return Ok(lhs);
            }
        }
    }

    // application by juxtaposition; store on postfix chains
    fn parse_app(&mut self) -> PResult<Ast> {
        let head = self.parse_postfix()?;
        let mut args = Vec::new();
        while self.at_atom_start() {
            args.push(self.parse_postfix()?);
        }
        let e = if args.is_empty() {
            head
        } else {
            Ast::Apply(Box::new(head), args)
        };
        let (k, _) = self.peek(0);
        if k == Tk::StoreOp {
            self.next_tok();
            let val = self.parse_expr()?;
            return Ok(Ast::Store(Box::new(e), Box::new(val)));
        }
        Ok(e)
    }

    fn at_atom_start(&self) -> bool {
        let (k, v) = self.peek(0);
        matches!(
            k,
            Tk::Num | Tk::Id | Tk::Return | Tk::Lambda | Tk::IfKw | Tk::ForKw | Tk::Select
        ) || v == "("
            || v == "["
    }

    fn parse_postfix(&mut self) -> PResult<Ast> {
        let mut e = self.parse_atom()?;
        loop {
            let (k, v) = self.peek(0);
            if v == "[" && self.peek_adjacent() {
                self.next_tok();
                let idx = self.parse_expr()?;
                self.expect("]")?;
                e = Ast::Index(Box::new(e), Box::new(idx));
            } else if k == Tk::Trans {
                self.next_tok();
                e = Ast::Transpose(Box::new(e));
            } else {
                return Ok(e);
            }
        }
    }

    fn parse_atom(&mut self) -> PResult<Ast> {
        let (k, v) = self.peek(0);
        match k {
            Tk::Return => {
                self.next_tok();
                return Ok(Ast::Return);
            }
            Tk::Select => {
                self.next_tok();
                self.expect("(")?;
                let cond = self.parse_expr()?;
                self.expect(",")?;
                let a = self.parse_expr()?;
                self.expect(",")?;
                let b = self.parse_expr()?;
                self.expect(")")?;
                return Ok(Ast::Select(Box::new(cond), Box::new(a), Box::new(b)));
            }
            Tk::Lambda => {
                self.next_tok();
                let mut params = Vec::new();
                while self.peek(0).0 == Tk::Id {
                    params.push(self.next_tok().1);
                }
                self.expect("->")?;
                let body = self.parse_expr_or_block()?;
                return Ok(Ast::Lambda(params, Box::new(body)));
            }
            Tk::ForKw => return self.parse_for(),
            Tk::IfKw => return self.parse_if(),
            Tk::Num => {
                let (_, v) = self.next_tok();
                return Ok(Ast::Num(v.parse().map_err(|e| format!("bad num {v}: {e}"))?));
            }
            Tk::Id => {
                let (_, v) = self.next_tok();
                return Ok(Ast::Var(v));
            }
            _ => {}
        }
        if v == "(" {
            self.next_tok();
            let e;
            if self.peek(0).1 == "-" {
                self.next_tok();
                let inner = self.parse_expr()?;
                self.expect(")")?;
                e = Ast::Neg(Box::new(inner));
            } else if self.peek(0).1 == "[" {
                let inner = self.parse_block()?;
                self.expect(")")?;
                e = inner;
            } else {
                let inner = self.parse_expr()?;
                self.expect(")")?;
                e = inner;
            }
            // ^T postfix binds after parens
            if self.peek(0).0 == Tk::Trans {
                self.next_tok();
                return Ok(Ast::Transpose(Box::new(e)));
            }
            return Ok(e);
        }
        if v == "[" {
            return self.parse_block();
        }
        Err(format!("unexpected token {v:?} (tok {})", self.i))
    }

    fn parse_expr_or_block(&mut self) -> PResult<Ast> {
        if self.peek(0).1 == "[" {
            return self.parse_block();
        }
        self.parse_expr()
    }

    fn parse_block(&mut self) -> PResult<Ast> {
        self.expect("[")?;
        let mut items = Vec::new();
        loop {
            items.push(self.parse_expr()?);
            let (_, v) = self.peek(0);
            if v == "," {
                self.next_tok();
                continue;
            }
            self.expect("]")?;
            return Ok(Ast::Block(items));
        }
    }

    fn parse_for(&mut self) -> PResult<Ast> {
        self.next_tok(); // For:
        let loopname = self.parse_tight_atom()?;
        self.expect("(")?;
        let iv = self.parse_tight_atom()?;
        self.expect("=")?;
        let lo = self.parse_expr()?;
        self.expect("..")?;
        let hi = self.parse_expr()?;
        self.expect(";")?;
        let step = self.parse_expr()?;
        self.expect(")")?;
        let body = self.parse_braced_body()?;
        Ok(Ast::For {
            loopname: Box::new(loopname),
            iv: Box::new(iv),
            lo: Box::new(lo),
            hi: Box::new(hi),
            step: Box::new(step),
            body: Box::new(body),
        })
    }

    /// Parse `{ body }` where body is usually `( ... )`-wrapped but may be
    /// bare (e.g. `{ x1 }`), and a leading `(` may be part of the expression
    /// itself (e.g. `{ (x6 x10)[i] <- v }`). Uses backtracking.
    fn parse_braced_body(&mut self) -> PResult<Ast> {
        self.expect("{")?;
        if self.peek(0).1 == "(" {
            let save = self.i;
            let attempt = (|| -> PResult<Ast> {
                self.next_tok(); // consume '('
                let body = self.parse_expr_or_block()?;
                self.expect(")")?;
                self.expect("}")?;
                Ok(body)
            })();
            match attempt {
                Ok(b) => return Ok(b),
                Err(_) => self.i = save,
            }
        }
        let body = self.parse_expr_or_block()?;
        self.expect("}")?;
        Ok(body)
    }

    // atom that may be "(x8 x10)" (application), "(x5 + (x4 + x3))"
    // (expression IV), or a plain var/number
    fn parse_tight_atom(&mut self) -> PResult<Ast> {
        let (k, v) = self.peek(0);
        if v == "(" {
            self.next_tok();
            let e = self.parse_expr()?;
            self.expect(")")?;
            return Ok(e);
        }
        if k == Tk::Id {
            let (_, v) = self.next_tok();
            return Ok(Ast::Var(v));
        }
        if k == Tk::Num {
            let (_, v) = self.next_tok();
            return Ok(Ast::Num(v.parse().map_err(|e| format!("bad num {v}: {e}"))?));
        }
        Err(format!("bad tight atom {v:?}"))
    }

    fn parse_if(&mut self) -> PResult<Ast> {
        self.next_tok(); // If
        self.expect("(")?;
        let cond = self.parse_expr()?;
        self.expect(")")?;
        let body = self.parse_braced_body()?;
        Ok(Ast::If {
            cond: Box::new(cond),
            body: Box::new(body),
        })
    }
}

pub fn parse_lmd(text: &str) -> Result<Ast, String> {
    let toks = tokenize(text)?;
    LmdParser { toks, i: 0 }.parse_program()
}

/// Return ({libname: Lambda}, toplevel) by unwinding the Lib chain.
pub fn split_libs(ast: Ast) -> (IndexMap<String, Ast>, Ast) {
    let mut libs = IndexMap::new();
    let mut node = ast;
    loop {
        match node {
            Ast::Lib { name, func, rest } => {
                libs.insert(name, *func);
                node = *rest;
            }
            other => return (libs, other),
        }
    }
}

// ─── lmd helpers ────────────────────────────────────────────────────────────

/// Flatten (nested) Blocks into a statement list (borrowed).
fn body_items(b: &Ast) -> Vec<&Ast> {
    match b {
        Ast::Block(items) => {
            let mut out = Vec::new();
            for x in items {
                out.extend(body_items(x));
            }
            out
        }
        other => vec![other],
    }
}

/// Flatten (nested) Blocks into a statement list (owned).
fn body_items_owned(b: Ast) -> Vec<Ast> {
    match b {
        Ast::Block(items) => {
            let mut out = Vec::new();
            for x in items {
                out.extend(body_items_owned(x));
            }
            out
        }
        other => vec![other],
    }
}

/// Pre-order walk mirroring the Python fixer's field order exactly
/// (notably: If yields body before cond).
fn walk<'a>(node: &'a Ast, out: &mut Vec<&'a Ast>) {
    out.push(node);
    match node {
        Ast::BinOp(_, l, r) => {
            walk(l, out);
            walk(r, out);
        }
        Ast::Neg(e) | Ast::Transpose(e) => walk(e, out),
        Ast::Index(b, i) => {
            walk(b, out);
            walk(i, out);
        }
        Ast::Store(t, v) => {
            walk(t, out);
            walk(v, out);
        }
        Ast::For {
            loopname,
            iv,
            lo,
            hi,
            step,
            body,
        } => {
            walk(loopname, out);
            walk(iv, out);
            walk(lo, out);
            walk(hi, out);
            walk(step, out);
            walk(body, out);
        }
        Ast::If { cond, body } => {
            walk(body, out);
            walk(cond, out);
        }
        Ast::Select(c, a, b) => {
            walk(c, out);
            walk(a, out);
            walk(b, out);
        }
        Ast::Apply(f, args) => {
            walk(f, out);
            for a in args {
                walk(a, out);
            }
        }
        Ast::Lambda(_, body) => walk(body, out),
        Ast::Block(items) => {
            for x in items {
                walk(x, out);
            }
        }
        Ast::Var(_) | Ast::Num(_) | Ast::Return => {}
        Ast::Lib { func, rest, .. } => {
            walk(func, out);
            walk(rest, out);
        }
    }
}

fn walked(node: &Ast) -> Vec<&Ast> {
    let mut out = Vec::new();
    walk(node, &mut out);
    out
}

thread_local! {
    static GENSYM: Cell<u64> = const { Cell::new(0) };
}

fn gensym(base: &str) -> String {
    GENSYM.with(|g| {
        g.set(g.get() + 1);
        format!("{}#{}", base, g.get())
    })
}

fn free_vars_into(node: &Ast, bound: &HashSet<String>, out: &mut HashSet<String>) {
    match node {
        Ast::Var(name) => {
            if !bound.contains(name) {
                out.insert(name.clone());
            }
        }
        Ast::Lambda(params, body) => {
            let mut inner = bound.clone();
            inner.extend(params.iter().cloned());
            free_vars_into(body, &inner, out);
        }
        Ast::Num(_) | Ast::Return => {}
        Ast::BinOp(_, l, r) => {
            free_vars_into(l, bound, out);
            free_vars_into(r, bound, out);
        }
        Ast::Neg(e) | Ast::Transpose(e) => free_vars_into(e, bound, out),
        Ast::Index(b, i) => {
            free_vars_into(b, bound, out);
            free_vars_into(i, bound, out);
        }
        Ast::Store(t, v) => {
            free_vars_into(t, bound, out);
            free_vars_into(v, bound, out);
        }
        Ast::For {
            loopname,
            iv,
            lo,
            hi,
            step,
            body,
        } => {
            free_vars_into(loopname, bound, out);
            free_vars_into(iv, bound, out);
            free_vars_into(lo, bound, out);
            free_vars_into(hi, bound, out);
            free_vars_into(step, bound, out);
            free_vars_into(body, bound, out);
        }
        Ast::If { cond, body } => {
            free_vars_into(body, bound, out);
            free_vars_into(cond, bound, out);
        }
        Ast::Select(c, a, b) => {
            free_vars_into(c, bound, out);
            free_vars_into(a, bound, out);
            free_vars_into(b, bound, out);
        }
        Ast::Apply(f, args) => {
            free_vars_into(f, bound, out);
            for a in args {
                free_vars_into(a, bound, out);
            }
        }
        Ast::Block(items) => {
            for x in items {
                free_vars_into(x, bound, out);
            }
        }
        Ast::Lib { func, rest, .. } => {
            free_vars_into(func, bound, out);
            free_vars_into(rest, bound, out);
        }
    }
}

fn free_vars(node: &Ast) -> HashSet<String> {
    let mut out = HashSet::new();
    free_vars_into(node, &HashSet::new(), &mut out);
    out
}

/// Capture-avoiding substitution of Var(name) -> AST node per env.
fn subst(node: &Ast, env: &HashMap<String, Ast>) -> Ast {
    match node {
        Ast::Var(name) => env.get(name).cloned().unwrap_or_else(|| node.clone()),
        Ast::Num(_) | Ast::Return => node.clone(),
        Ast::BinOp(op, l, r) => Ast::BinOp(op.clone(), Box::new(subst(l, env)), Box::new(subst(r, env))),
        Ast::Neg(e) => Ast::Neg(Box::new(subst(e, env))),
        Ast::Index(b, i) => Ast::Index(Box::new(subst(b, env)), Box::new(subst(i, env))),
        Ast::Transpose(e) => Ast::Transpose(Box::new(subst(e, env))),
        Ast::Store(t, v) => Ast::Store(Box::new(subst(t, env)), Box::new(subst(v, env))),
        Ast::For {
            loopname,
            iv,
            lo,
            hi,
            step,
            body,
        } => Ast::For {
            loopname: Box::new(subst(loopname, env)),
            iv: Box::new(subst(iv, env)),
            lo: Box::new(subst(lo, env)),
            hi: Box::new(subst(hi, env)),
            step: Box::new(subst(step, env)),
            body: Box::new(subst(body, env)),
        },
        Ast::If { cond, body } => Ast::If {
            cond: Box::new(subst(cond, env)),
            body: Box::new(subst(body, env)),
        },
        Ast::Select(c, a, b) => Ast::Select(
            Box::new(subst(c, env)),
            Box::new(subst(a, env)),
            Box::new(subst(b, env)),
        ),
        Ast::Apply(f, args) => Ast::Apply(
            Box::new(subst(f, env)),
            args.iter().map(|a| subst(a, env)).collect(),
        ),
        Ast::Lambda(params, body) => {
            let inner: HashMap<String, Ast> = env
                .iter()
                .filter(|(k, _)| !params.contains(k))
                .map(|(k, v)| (k.clone(), v.clone()))
                .collect();
            // alpha-rename params that would capture free vars of the replacements
            let mut incoming = HashSet::new();
            for v in inner.values() {
                incoming.extend(free_vars(v));
            }
            let mut params = params.clone();
            let mut body_owned = (**body).clone();
            let mut renames = HashMap::new();
            for p in params.iter_mut() {
                if incoming.contains(p) {
                    let fresh = gensym(p);
                    renames.insert(p.clone(), Ast::Var(fresh.clone()));
                    *p = fresh;
                }
            }
            if !renames.is_empty() {
                body_owned = subst(&body_owned, &renames);
            }
            Ast::Lambda(params, Box::new(subst(&body_owned, &inner)))
        }
        Ast::Block(items) => Ast::Block(items.iter().map(|x| subst(x, env)).collect()),
        Ast::Lib { .. } => panic!("subst: unexpected Lib node"),
    }
}

/// Normalize: apply lambdas, flatten curried Apply(Apply(...)).
fn beta_reduce(node: Ast) -> Ast {
    match node {
        Ast::Apply(f, args) => {
            let mut fun = beta_reduce(*f);
            let mut args: Vec<Ast> = args.into_iter().map(beta_reduce).collect();
            if let Ast::Apply(inner_f, inner_args) = fun {
                fun = *inner_f;
                let mut all = inner_args;
                all.extend(args);
                args = all;
            }
            if let Ast::Lambda(params, body) = fun {
                let n = params.len().min(args.len());
                let env: HashMap<String, Ast> = params[..n]
                    .iter()
                    .cloned()
                    .zip(args[..n].iter().cloned())
                    .collect();
                let body = subst(&body, &env);
                if n < params.len() {
                    return beta_reduce(Ast::Lambda(params[n..].to_vec(), Box::new(body)));
                }
                let body = beta_reduce(body);
                let rest = args[n..].to_vec();
                if !rest.is_empty() {
                    return beta_reduce(Ast::Apply(Box::new(body), rest));
                }
                return body;
            }
            Ast::Apply(Box::new(fun), args)
        }
        Ast::Var(_) | Ast::Num(_) | Ast::Return => node,
        Ast::BinOp(op, l, r) => Ast::BinOp(op, Box::new(beta_reduce(*l)), Box::new(beta_reduce(*r))),
        Ast::Neg(e) => Ast::Neg(Box::new(beta_reduce(*e))),
        Ast::Index(b, i) => Ast::Index(Box::new(beta_reduce(*b)), Box::new(beta_reduce(*i))),
        Ast::Transpose(e) => Ast::Transpose(Box::new(beta_reduce(*e))),
        Ast::Store(t, v) => Ast::Store(Box::new(beta_reduce(*t)), Box::new(beta_reduce(*v))),
        Ast::For {
            loopname,
            iv,
            lo,
            hi,
            step,
            body,
        } => Ast::For {
            loopname: Box::new(beta_reduce(*loopname)),
            iv: Box::new(beta_reduce(*iv)),
            lo: Box::new(beta_reduce(*lo)),
            hi: Box::new(beta_reduce(*hi)),
            step: Box::new(beta_reduce(*step)),
            body: Box::new(beta_reduce(*body)),
        },
        Ast::If { cond, body } => Ast::If {
            cond: Box::new(beta_reduce(*cond)),
            body: Box::new(beta_reduce(*body)),
        },
        Ast::Select(c, a, b) => Ast::Select(
            Box::new(beta_reduce(*c)),
            Box::new(beta_reduce(*a)),
            Box::new(beta_reduce(*b)),
        ),
        Ast::Lambda(params, body) => Ast::Lambda(params, Box::new(beta_reduce(*body))),
        Ast::Block(items) => Ast::Block(items.into_iter().map(beta_reduce).collect()),
        Ast::Lib { .. } => panic!("beta_reduce: unexpected Lib node"),
    }
}

/// Rebuild a node applying `f` to each direct child (same field order as walk).
fn map_children(node: Ast, f: &mut dyn FnMut(Ast) -> Ast) -> Ast {
    match node {
        Ast::BinOp(op, l, r) => Ast::BinOp(op, Box::new(f(*l)), Box::new(f(*r))),
        Ast::Neg(e) => Ast::Neg(Box::new(f(*e))),
        Ast::Index(b, i) => Ast::Index(Box::new(f(*b)), Box::new(f(*i))),
        Ast::Transpose(e) => Ast::Transpose(Box::new(f(*e))),
        Ast::Store(t, v) => Ast::Store(Box::new(f(*t)), Box::new(f(*v))),
        Ast::For {
            loopname,
            iv,
            lo,
            hi,
            step,
            body,
        } => Ast::For {
            loopname: Box::new(f(*loopname)),
            iv: Box::new(f(*iv)),
            lo: Box::new(f(*lo)),
            hi: Box::new(f(*hi)),
            step: Box::new(f(*step)),
            body: Box::new(f(*body)),
        },
        Ast::If { cond, body } => {
            // mirror walk order (body before cond) for determinism
            let body = f(*body);
            let cond = f(*cond);
            Ast::If {
                cond: Box::new(cond),
                body: Box::new(body),
            }
        }
        Ast::Select(c, a, b) => Ast::Select(Box::new(f(*c)), Box::new(f(*a)), Box::new(f(*b))),
        Ast::Apply(fun, args) => Ast::Apply(Box::new(f(*fun)), args.into_iter().map(&mut *f).collect()),
        Ast::Lambda(params, body) => Ast::Lambda(params, Box::new(f(*body))),
        Ast::Block(items) => Ast::Block(items.into_iter().map(&mut *f).collect()),
        Ast::Var(_) | Ast::Num(_) | Ast::Return | Ast::Lib { .. } => node,
    }
}

/// Stable structural serialization for expression-alias lookups.
/// (Superset of the Python version: statement nodes also get structural keys
/// instead of identity-based ones; IV alias expressions are always pure
/// arithmetic, so behavior is identical there.)
fn ast_key(node: &Ast) -> String {
    match node {
        Ast::Var(n) => format!("V:{n}"),
        Ast::Num(v) => format!("N:{v}"),
        Ast::BinOp(op, l, r) => format!("({}{}{})", ast_key(l), op, ast_key(r)),
        Ast::Neg(e) => format!("(-{})", ast_key(e)),
        Ast::Index(b, i) => format!("{}[{}]", ast_key(b), ast_key(i)),
        Ast::Transpose(e) => format!("{}^T", ast_key(e)),
        Ast::Apply(f, args) => {
            let a: Vec<String> = args.iter().map(ast_key).collect();
            format!("({} {})", ast_key(f), a.join(" "))
        }
        Ast::Store(t, v) => format!("?S({}<-{})", ast_key(t), ast_key(v)),
        Ast::For {
            loopname,
            iv,
            lo,
            hi,
            step,
            body,
        } => format!(
            "?F({},{},{},{},{},{})",
            ast_key(loopname),
            ast_key(iv),
            ast_key(lo),
            ast_key(hi),
            ast_key(step),
            ast_key(body)
        ),
        Ast::If { cond, body } => format!("?I({},{})", ast_key(cond), ast_key(body)),
        Ast::Select(c, a, b) => format!("?C({},{},{})", ast_key(c), ast_key(a), ast_key(b)),
        Ast::Lambda(p, b) => format!("?L({},{})", p.join(","), ast_key(b)),
        Ast::Block(items) => {
            let a: Vec<String> = items.iter().map(ast_key).collect();
            format!("?B({})", a.join(","))
        }
        Ast::Return => "?R".to_string(),
        Ast::Lib { name, .. } => format!("?Lib({name})"),
    }
}

fn stmt_like(x: &Ast) -> bool {
    matches!(
        x,
        Ast::Store(..) | Ast::For { .. } | Ast::If { .. } | Ast::Return | Ast::Block(..) | Ast::Lambda(..)
    )
}

fn call_is_higher_order(args: &[Ast]) -> bool {
    args.iter().any(stmt_like)
}

// ─── pre_opt reading ────────────────────────────────────────────────────────

lazy_static! {
    static ref MEMREF_RE: Regex = Regex::new(r"^memref<([\dx]+)xi(\d+)>$").unwrap();
    static ref INT_RE: Regex = Regex::new(r"^i\d+$").unwrap();
    static ref FUNC_RE: Regex = Regex::new(
        r"func\.func @(\w+)\((.*?)\)(\s*->\s*[^\{]+?)?(\s*attributes\s*\{[^}]*\})?\s*\{"
    )
    .unwrap();
    static ref ALLOCA_RE: Regex =
        Regex::new(r"%(\w+) = memref\.alloca\(\) : (memref<[\dx]+xi\d+>)").unwrap();
    static ref NUMSSA_RE: Regex = Regex::new(r"^%\d+_").unwrap();
    static ref ARGMETA_PREFIX_RE: Regex = Regex::new(r"^%arg\d+_").unwrap();
    static ref ARGMETA_FULL_RE: Regex = Regex::new(r"^%arg\d+_(top|f_\d+)_p\d+$").unwrap();
    static ref ALLOCA_SUFFIX_RE: Regex = Regex::new(r"_(top|f_\d+)_p\d+$").unwrap();
}

#[derive(Debug, Clone, PartialEq)]
enum Ty {
    Memref(Vec<i64>, String),
    Int(String),
    Index,
    Other(String),
}

fn parse_type(t: &str) -> Ty {
    let t = t.trim();
    if let Some(m) = MEMREF_RE.captures(t) {
        let dims: Vec<i64> = m[1].split('x').map(|d| d.parse().unwrap_or(0)).collect();
        return Ty::Memref(dims, format!("i{}", &m[2]));
    }
    if INT_RE.is_match(t) {
        return Ty::Int(t.to_string());
    }
    if t == "index" {
        return Ty::Index;
    }
    Ty::Other(t.to_string())
}

/// Split "a: T, b: T2" respecting <> nesting.
fn split_args(s: &str) -> Vec<String> {
    let mut parts = Vec::new();
    let mut depth = 0i32;
    let mut cur = String::new();
    for ch in s.chars() {
        if ch == '<' {
            depth += 1;
        } else if ch == '>' {
            depth -= 1;
        }
        if ch == ',' && depth == 0 {
            parts.push(cur.clone());
            cur.clear();
        } else {
            cur.push(ch);
        }
    }
    if !cur.trim().is_empty() {
        parts.push(cur);
    }
    parts
}

#[derive(Debug, Clone)]
struct PreOptFn {
    name: String,
    /// de Bruijn binder tag this function's params carry in the lambda IR
    /// (`top_p0`, `f_1_p2`). `None` when the function was scraped from the
    /// pre_opt MLIR text instead of recorded at lowering time.
    tag: Option<String>,
    args: Vec<Ty>,
    allocas: HashMap<String, Ty>,
}

// ─── dataflow footprints (program param binding) ───────────────────────────
//
// Library learning re-numbers a program's binders, so which `%argN` each
// lambda param stands for has to be inferred. Types and index bounds alone tie
// whenever several params share a shape (3mm: seven memref<64x64>), and a tie
// silently picks the wrong order. The footprint breaks the tie with dataflow:
// for every top-level statement, which params are read (1) and written (2).
// Learning keeps the statement sequence (a tiled or modularised nest is still
// one statement), so the right binding makes the two footprints agree.

/// Per top-level statement, the read/write role of each `%argN` of `fname`.
fn mlir_fn_footprint(text: &str, fname: &str, depth: usize) -> Option<Vec<Vec<u8>>> {
    lazy_static! {
        static ref SIG_ARG: Regex = Regex::new(r"%arg(\d+)\s*:").unwrap();
        static ref LOAD: Regex = Regex::new(r"(?:memref|affine)\.load %arg(\d+)\[").unwrap();
        static ref STORE: Regex =
            Regex::new(r"(?:memref|affine)\.store [^,]+, %arg(\d+)\[").unwrap();
        static ref CALL: Regex =
            Regex::new(r"(?:^|\s)(?:func\.)?call @([\w$.]+)\(([^)]*)\)").unwrap();
    }
    if depth > 8 {
        return None;
    }
    let lines: Vec<&str> = text.lines().collect();
    let head = lines.iter().position(|l| {
        l.contains("func.func") && (l.contains(&format!("@{fname}(")))
    })?;
    let nargs = SIG_ARG
        .captures_iter(lines[head])
        .filter_map(|c| c[1].parse::<usize>().ok())
        .max()
        .map_or(0, |m| m + 1);
    let indent = |l: &str| l.len() - l.trim_start().len();
    let fn_indent = indent(lines[head]);
    // group body lines into top-level statements (one indent level in)
    let mut stmts: Vec<Vec<&str>> = Vec::new();
    let mut body_indent: Option<usize> = None;
    for l in &lines[head + 1..] {
        if l.trim().is_empty() {
            continue;
        }
        let ind = indent(l);
        if ind <= fn_indent {
            break;
        }
        let bi = *body_indent.get_or_insert(ind);
        if ind == bi && !l.trim_start().starts_with('}') {
            stmts.push(vec![l]);
        } else if let Some(cur) = stmts.last_mut() {
            cur.push(l);
        }
    }
    let mut out: Vec<Vec<u8>> = Vec::new();
    for st in stmts {
        let first = st[0].trim_start();
        // a top-level call expands into the callee's statements
        if let Some(c) = CALL.captures(first).filter(|_| st.len() == 1) {
            let callee = c[1].to_string();
            let operands: Vec<Option<usize>> = c[2]
                .split(',')
                .map(|o| o.trim().strip_prefix("%arg").and_then(|n| n.parse().ok()))
                .collect();
            if let Some(sub) = mlir_fn_footprint(text, &callee, depth + 1) {
                for row in sub {
                    let mut r = vec![0u8; nargs];
                    for (i, role) in row.iter().enumerate() {
                        if let Some(Some(k)) = operands.get(i) {
                            if *k < nargs {
                                r[*k] |= role;
                            }
                        }
                    }
                    if r.iter().any(|&x| x != 0) {
                        out.push(r);
                    }
                }
                continue;
            }
        }
        let mut r = vec![0u8; nargs];
        for l in &st {
            for c in LOAD.captures_iter(l) {
                if let Ok(k) = c[1].parse::<usize>() {
                    if k < nargs {
                        r[k] |= 1;
                    }
                }
            }
            for c in STORE.captures_iter(l) {
                if let Ok(k) = c[1].parse::<usize>() {
                    if k < nargs {
                        r[k] |= 2;
                    }
                }
            }
            // a call nested in a loop: fold the callee's roles into this one
            if let Some(c) = CALL.captures(l) {
                let operands: Vec<Option<usize>> = c[2]
                    .split(',')
                    .map(|o| o.trim().strip_prefix("%arg").and_then(|n| n.parse().ok()))
                    .collect();
                if let Some(sub) = mlir_fn_footprint(text, &c[1], depth + 1) {
                    for row in sub {
                        for (i, role) in row.iter().enumerate() {
                            if let Some(Some(k)) = operands.get(i) {
                                if *k < nargs {
                                    r[*k] |= role;
                                }
                            }
                        }
                    }
                }
            }
        }
        if r.iter().any(|&x| x != 0) {
            out.push(r);
        }
    }
    Some(out)
}

/// Base variable of an index/transpose chain.
fn index_base(e: &Ast) -> Option<&str> {
    match e {
        Ast::Index(b, _) | Ast::Transpose(b) => index_base(b),
        Ast::Var(n) => Some(n.as_str()),
        _ => None,
    }
}

/// Read/write roles of `params` per top-level statement of a lib-expanded body.
fn ast_footprint(body: &Ast, params: &[String]) -> Vec<Vec<u8>> {
    fn leaves<'a>(n: &'a Ast, out: &mut Vec<&'a Ast>) {
        match n {
            Ast::Block(items) => items.iter().for_each(|i| leaves(i, out)),
            Ast::Num(_) | Ast::Return | Ast::Var(_) => {}
            other => out.push(other),
        }
    }
    fn roles(n: &Ast, pos: &HashMap<&str, usize>, r: &mut [u8], target: bool) {
        match n {
            Ast::Store(t, v) => {
                roles(t, pos, r, true);
                roles(v, pos, r, false);
            }
            Ast::Index(b, i) => {
                if let Some(name) = index_base(n) {
                    if let Some(&k) = pos.get(name) {
                        r[k] |= if target { 2 } else { 1 };
                    }
                }
                // indices are always reads; descend into a non-var base too
                roles(i, pos, r, false);
                if index_base(b).is_none() {
                    roles(b, pos, r, false);
                } else if let Ast::Index(..) = b.as_ref() {
                    roles_indices(b, pos, r);
                }
            }
            Ast::Transpose(e) | Ast::Neg(e) => roles(e, pos, r, target),
            Ast::BinOp(_, a, b) => {
                roles(a, pos, r, false);
                roles(b, pos, r, false);
            }
            Ast::Select(a, b, c) => {
                roles(a, pos, r, false);
                roles(b, pos, r, false);
                roles(c, pos, r, false);
            }
            Ast::For { lo, hi, step, body, .. } => {
                roles(lo, pos, r, false);
                roles(hi, pos, r, false);
                roles(step, pos, r, false);
                roles(body, pos, r, false);
            }
            Ast::If { cond, body } => {
                roles(cond, pos, r, false);
                roles(body, pos, r, false);
            }
            Ast::Block(items) => items.iter().for_each(|i| roles(i, pos, r, false)),
            Ast::Apply(f, args) => {
                // an unexpanded call: its array arguments are touched both ways
                roles(f, pos, r, false);
                for a in args {
                    if let Ast::Var(name) = a {
                        if let Some(&k) = pos.get(name.as_str()) {
                            r[k] |= 3;
                        }
                    } else {
                        roles(a, pos, r, false);
                    }
                }
            }
            Ast::Lambda(_, b) => roles(b, pos, r, false),
            Ast::Lib { func, rest, .. } => {
                roles(func, pos, r, false);
                roles(rest, pos, r, false);
            }
            Ast::Var(_) | Ast::Num(_) | Ast::Return => {}
        }
    }
    fn roles_indices(n: &Ast, pos: &HashMap<&str, usize>, r: &mut [u8]) {
        if let Ast::Index(b, i) = n {
            roles(i, pos, r, false);
            roles_indices(b, pos, r);
        }
    }
    let pos: HashMap<&str, usize> = params.iter().enumerate().map(|(k, p)| (p.as_str(), k)).collect();
    let mut ls = Vec::new();
    leaves(body, &mut ls);
    ls.into_iter()
        .map(|l| {
            let mut r = vec![0u8; params.len()];
            roles(l, &pos, &mut r, false);
            r
        })
        .filter(|r| r.iter().any(|&x| x != 0))
        .collect()
}

/// Disagreements between a program's footprint and the pre-opt function's,
/// under `order[k]` = the `%arg` that param `k` binds to. When the statement
/// counts differ, falls back to per-param (ever read, ever written, order of
/// first write).
fn footprint_mismatch(arch: &[Vec<u8>], pre: &[Vec<u8>], order: &[usize]) -> i64 {
    let n = order.len();
    if arch.len() == pre.len() {
        let mut m = 0i64;
        for (a, p) in arch.iter().zip(pre.iter()) {
            for k in 0..n {
                let pk = p.get(order[k]).copied().unwrap_or(0);
                if a.get(k).copied().unwrap_or(0) != pk {
                    m += 1;
                }
            }
        }
        return m;
    }
    let agg = |fp: &[Vec<u8>], idx: usize| -> (u8, Option<usize>) {
        let mut acc = 0u8;
        let mut first_w = None;
        for (s, row) in fp.iter().enumerate() {
            let v = row.get(idx).copied().unwrap_or(0);
            acc |= v;
            if v & 2 != 0 && first_w.is_none() {
                first_w = Some(s);
            }
        }
        (acc, first_w)
    };
    let mut m = 0i64;
    let mut aw: Vec<(usize, usize)> = Vec::new();
    let mut pw: Vec<(usize, usize)> = Vec::new();
    for k in 0..n {
        let (ar, af) = agg(arch, k);
        let (pr, pf) = agg(pre, order[k]);
        if ar != pr {
            m += 1;
        }
        if let (Some(a), Some(p)) = (af, pf) {
            aw.push((a, k));
            pw.push((p, k));
        }
    }
    aw.sort_unstable();
    pw.sort_unstable();
    m + aw.iter().zip(pw.iter()).filter(|(a, p)| a.1 != p.1).count() as i64
}

#[derive(Debug, Clone)]
struct PreOptFile {
    path: PathBuf,
    funcs: Vec<PreOptFn>,
}

// ─── recorded lowering facts ────────────────────────────────────────────────

/// What a single pre_opt MLIR function contributed to the lambda IR, recorded
/// when it was lowered. Replaces re-deriving the same facts downstream by
/// scraping `pre_opt_mlir/*.mlir` and score-guessing which program came from
/// which function with which binder order.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct RecordedFn {
    /// binder tag carried by this function's de Bruijn params (`top_p0`)
    pub tag: String,
    /// pre_opt MLIR file this function was lowered from
    pub source: String,
    pub name: String,
    /// MLIR type of each argument, in `%arg0..%argN` order
    pub args: Vec<String>,
    /// `memref.alloca` results in the body: (name without `%`, MLIR type)
    pub allocas: Vec<(String, String)>,
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct Recorded {
    pub funcs: Vec<RecordedFn>,
}

impl Recorded {
    /// Regroup into the per-file view the emitter works with. Functions keep
    /// their source order, so candidate iteration matches the scraped path.
    fn to_pre_opt(&self) -> Vec<PreOptFile> {
        let mut files: Vec<PreOptFile> = Vec::new();
        for r in &self.funcs {
            let f = PreOptFn {
                name: r.name.clone(),
                tag: Some(r.tag.clone()),
                args: r.args.iter().map(|t| parse_type(t)).collect(),
                // only memref allocas name a buffer the emitter can bind;
                // other locals are plain SSA values
                allocas: r
                    .allocas
                    .iter()
                    .filter_map(|(n, t)| match parse_type(t) {
                        ty @ Ty::Memref(..) => Some((n.clone(), ty)),
                        _ => None,
                    })
                    .collect(),
            };
            match files.iter_mut().find(|pf| pf.path == Path::new(&r.source)) {
                Some(pf) => pf.funcs.push(f),
                None => files.push(PreOptFile {
                    path: PathBuf::from(&r.source),
                    funcs: vec![f],
                }),
            }
        }
        files
    }
}

impl PreOptFile {
    fn parse(path: &Path) -> Result<Self, String> {
        let text = fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
        let mut funcs = Vec::new();
        for m in FUNC_RE.captures_iter(&text) {
            let name = m[1].to_string();
            let mut args = Vec::new();
            let argstr = m.get(2).map_or("", |g| g.as_str());
            if !argstr.trim().is_empty() {
                for a in split_args(argstr) {
                    let ty = a.splitn(2, ':').nth(1).unwrap_or("");
                    args.push(parse_type(ty));
                }
            }
            let body_start = m.get(0).unwrap().end();
            let body = &text[body_start..];
            let mut brace = 1i32;
            let mut end = body.len();
            for (i, ch) in body.char_indices() {
                if ch == '{' {
                    brace += 1;
                } else if ch == '}' {
                    brace -= 1;
                    if brace == 0 {
                        end = i;
                        break;
                    }
                }
            }
            let mut allocas = HashMap::new();
            for am in ALLOCA_RE.captures_iter(&body[..end]) {
                allocas.insert(am[1].to_string(), parse_type(&am[2]));
            }
            funcs.push(PreOptFn {
                name,
                tag: None,
                args,
                allocas,
            });
        }
        if funcs.is_empty() {
            return Err(format!("no functions in {}", path.display()));
        }
        Ok(PreOptFile {
            path: path.to_path_buf(),
            funcs,
        })
    }
}

// ─── shape / value descriptors ──────────────────────────────────────────────

const MEMREF: &str = "memref";
const I32: &str = "i32";
const INDEX: &str = "index";

/// Descriptor for a bound lmd variable. Shared via Rc so mutations (e.g.
/// padding a shape) are visible everywhere the binding appears, matching the
/// Python fixer's object-sharing semantics.
#[derive(Debug, Clone)]
struct D {
    kind: &'static str,
    shape: Vec<i64>,
    ssa: Option<String>,
    select: Option<(&'static str, String)>, // ("row"|"col", idx ssa)
    transposed: bool,
    pending_iv: Option<String>,
}

type Dr = Rc<RefCell<D>>;

fn new_d(kind: &'static str, shape: Vec<i64>, ssa: Option<String>) -> Dr {
    Rc::new(RefCell::new(D {
        kind,
        shape,
        ssa,
        select: None,
        transposed: false,
        pending_iv: None,
    }))
}

fn mlir_type(d: &D) -> String {
    if d.kind == MEMREF {
        let dims: Vec<String> = d.shape.iter().map(|x| x.to_string()).collect();
        format!("memref<{}xi32>", dims.join("x"))
    } else {
        d.kind.to_string()
    }
}

fn d_ssa(d: &D) -> String {
    d.ssa.clone().unwrap_or_else(|| "None".to_string())
}

type Env = HashMap<String, Dr>;

#[derive(Debug)]
struct EmitError(String);

impl std::fmt::Display for EmitError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

type EResult<T> = Result<T, EmitError>;

fn err<T>(msg: impl Into<String>) -> EResult<T> {
    Err(EmitError(msg.into()))
}

/// Per-function emission state (SSA counter, lines, constant cache).
#[derive(Debug)]
struct FnEmitter {
    lines: Vec<String>,
    n: usize,
    consts: HashMap<(i64, &'static str), String>,
    indent: usize,
    allocas_done: HashMap<String, Dr>,
}

impl FnEmitter {
    fn new() -> Self {
        FnEmitter {
            lines: Vec::new(),
            n: 0,
            consts: HashMap::new(),
            indent: 2,
            allocas_done: HashMap::new(),
        }
    }

    fn ssa(&mut self, prefix: &str) -> String {
        self.n += 1;
        format!("%{}{}", prefix, self.n)
    }

    fn emit(&mut self, line: String) {
        self.lines.push(format!("{}{}", " ".repeat(self.indent), line));
    }

    fn cst(&mut self, val: i64, ty: &'static str) -> String {
        if let Some(s) = self.consts.get(&(val, ty)) {
            return s.clone();
        }
        let name = if ty == I32 {
            format!("%c{val}_i32")
        } else {
            format!("%c{val}")
        }
        .replace('-', "m");
        self.consts.insert((val, ty), name.clone());
        // constants always live at the top of the function body so they
        // dominate every use
        self.lines.insert(
            0,
            format!(
                "  {} = arith.constant {} : {}",
                name,
                val,
                if ty == I32 { "i32" } else { "index" }
            ),
        );
        name
    }

    fn cast(&mut self, v: String, frm: &str, to: &str) -> String {
        if frm == to {
            return v;
        }
        let r = self.ssa("v");
        self.emit(format!("{r} = arith.index_cast {v} : {frm} to {to}"));
        r
    }
}

// ─── call-signature entries ─────────────────────────────────────────────────

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum SigE {
    Meta,
    IvRef(String),
    Mem(Vec<i64>),
    Row(Vec<i64>),
    Col(Vec<i64>),
    Trans(Vec<i64>),
    Idx,
    I32V,
    Val,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum PadKind {
    Mem(usize),
    Meta,
    View,
    Scalar,
}

#[derive(Debug, Clone)]
struct LibInfo {
    higher_order: bool,
    is_void: bool,
}

// ─── the module emitter ─────────────────────────────────────────────────────

pub struct ModuleEmitter {
    verbose: bool,
    libs_raw: IndexMap<String, Ast>, // name -> Lambda
    lib_info: IndexMap<String, LibInfo>,
    programs: Vec<Ast>,
    pre_opt: Rc<Vec<PreOptFile>>,
    fn_bodies: Vec<String>,
    emitted_variants: HashMap<(String, Vec<SigE>, bool), (String, bool)>,
    call_count: HashMap<String, usize>,
    ho_callsite: HashSet<String>,
    local_shapes: HashMap<String, Vec<i64>>,
    pad: HashMap<(usize, String), Vec<i64>>,
    cur_prog: Option<usize>,
    prog_file: Vec<Option<ProgBind>>,
    /// per program, per lambda param: the `(tag, arg_pos)` its de Bruijn
    /// binder carries — recorded by the RecExpr bridge, empty on the .lmd
    /// text path (which has already thrown this away)
    bind_meta: Vec<Vec<Option<(String, usize)>>>,
    used_candidates: HashSet<(usize, usize)>,
    candidates: Vec<(usize, usize)>,
    /// (programs bound from recorded facts, programs total)
    pub recorded_stats: (usize, usize),
    pub warnings: Vec<String>,
    /// lib params that received a row/column slice of a 2-D array (seen)
    slice_seen: HashSet<(String, usize)>,
    /// lib params that received a whole 1-D array (seen)
    whole_seen: HashSet<(String, usize)>,
    /// lib params whose slices are copied into a 1-D buffer (second pass)
    slice_adapt: HashSet<(String, usize)>,
}

/// Which pre_opt function a program came from, and which of its arguments
/// each lambda param stands for.
#[derive(Debug, Clone)]
struct ProgBind {
    fi: usize,
    qi: usize,
    /// `order[k]` = index into the function's `%arg` list for param `k`
    order: Vec<usize>,
}

impl std::fmt::Debug for ModuleEmitter {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ModuleEmitter").finish_non_exhaustive()
    }
}

impl ModuleEmitter {
    pub fn new(group_dir: &Path, verbose: bool) -> Result<Self, String> {
        let leaf = group_dir
            .file_name()
            .and_then(|s| s.to_str())
            .ok_or_else(|| format!("bad group dir {}", group_dir.display()))?;
        let lmd_path = group_dir
            .join("intermediate_lmd")
            .join(format!("{leaf}_arch.lmd"));
        let text = fs::read_to_string(&lmd_path)
            .map_err(|e| format!("{}: {e}", lmd_path.display()))?;
        let ast = parse_lmd(&text)?;
        Self::new_with_ast(group_dir, ast, verbose)
    }

    /// Like [`Self::new`] but takes the lmd AST directly (natural pipeline
    /// path: the AST comes from the in-memory RecExpr, not from re-parsing
    /// the printed .lmd text).
    pub fn new_with_ast(group_dir: &Path, ast: Ast, verbose: bool) -> Result<Self, String> {
        Self::build(group_dir, ast, Vec::new(), None, verbose)
    }

    fn build(
        group_dir: &Path,
        ast: Ast,
        prog_meta: Vec<(String, Vec<Option<(String, usize)>>)>,
        recorded: Option<&Recorded>,
        verbose: bool,
    ) -> Result<Self, String> {
        let (mut libs_raw, top) = split_libs(ast);
        let programs = body_items_owned(top);

        let mut warnings = Vec::new();
        // types come from the recording made when pre_opt MLIR was lowered;
        // only fall back to scraping the MLIR text when nothing was recorded
        let mut pre_opt = match recorded {
            Some(r) => r.to_pre_opt(),
            None => Vec::new(),
        };
        // recorded sources are stored relative to the group dir
        for pf in pre_opt.iter_mut() {
            if pf.path.is_relative() {
                pf.path = group_dir.join(&pf.path);
            }
        }
        if pre_opt.is_empty() {
            let d = group_dir.join("pre_opt_mlir");
            let mut paths: Vec<PathBuf> = fs::read_dir(&d)
                .map_err(|e| format!("{}: {e}", d.display()))?
                .filter_map(|e| e.ok().map(|e| e.path()))
                .filter(|p| p.extension().is_some_and(|x| x == "mlir"))
                .filter(|p| {
                    !p.file_name()
                        .is_some_and(|f| f.to_string_lossy().contains("pre_scale"))
                })
                .collect();
            paths.sort();
            for p in paths {
                match PreOptFile::parse(&p) {
                    Ok(f) => pre_opt.push(f),
                    Err(e) => {
                        eprintln!("  [warn] {e}");
                        warnings.push(e);
                    }
                }
            }
        }

        // Two binder conventions meet in the learned expression. A library
        // created by learning binds its first argument to its first binder
        // (`l53 x3 .. loop-3` names the outermost loop `For:x14`). A library
        // the frontend made from a source *function* binds its first
        // argument to its LAST binder: `l1_batchnorm(T, B)` lowers to
        // `l0 = λx5 x6 -> x5[0][0] <- x6[0][0]` with T = x6, and the caller
        // applies it as `l0 T B`. Beta-reduction and emission here assume the
        // first convention, so function libraries are flipped once, now.
        // Frontend library ids: function i of a pre_opt file gets offset + i
        // (the entry function's slot counts, though the entry becomes the
        // program), and the next file starts after this file's extent, which
        // includes the entry (`count_lib_id_extent` in mlir_lang.rs).
        if std::env::var("LEMONADE_MLIR_FIXER_FNLIB_ORDER").as_deref() != Ok("legacy") {
            let mut fn_lib_ids: HashSet<usize> = HashSet::new();
            let mut offset = 0usize;
            for file in pre_opt.iter() {
                let entry = file
                    .funcs
                    .iter()
                    .position(|f| f.name.contains("top"))
                    .unwrap_or(file.funcs.len().saturating_sub(1));
                let lib_idx: Vec<usize> = (0..file.funcs.len()).filter(|&i| i != entry).collect();
                for &i in &lib_idx {
                    fn_lib_ids.insert(offset + i);
                }
                // the extent counts the entry's FDef too (count_lib_id_extent)
                offset += file.funcs.len();
            }
            for (name, f) in libs_raw.iter_mut() {
                let is_fn_lib = name
                    .strip_prefix('l')
                    .and_then(|n| n.parse::<usize>().ok())
                    .is_some_and(|id| fn_lib_ids.contains(&id));
                if let (true, Ast::Lambda(params, _)) = (is_fn_lib, f) {
                    params.reverse();
                }
            }
        }

        // pair each program with the binder metadata harvested for it
        let mut pool = prog_meta;
        let bind_meta: Vec<Vec<Option<(String, usize)>>> = programs
            .iter()
            .map(|p| {
                let key = ast_key(p);
                match pool.iter().position(|(k, _)| *k == key) {
                    Some(i) => pool.remove(i).1,
                    None => Vec::new(),
                }
            })
            .collect();

        let lib_info: IndexMap<String, LibInfo> = libs_raw
            .iter()
            .map(|(n, f)| (n.clone(), Self::lib_info_of(f)))
            .collect();

        let mut me = ModuleEmitter {
            verbose,
            libs_raw,
            lib_info,
            programs,
            pre_opt: Rc::new(pre_opt),
            fn_bodies: Vec::new(),
            emitted_variants: HashMap::new(),
            call_count: HashMap::new(),
            ho_callsite: HashSet::new(),
            local_shapes: HashMap::new(),
            pad: HashMap::new(),
            cur_prog: None,
            prog_file: Vec::new(),
            bind_meta,
            used_candidates: HashSet::new(),
            candidates: Vec::new(),
            recorded_stats: (0, 0),
            warnings,
            slice_seen: HashSet::new(),
            whole_seen: HashSet::new(),
            slice_adapt: HashSet::new(),
        };
        me.resolve_voidness();
        me.count_calls();
        me.match_programs();
        Ok(me)
    }

    fn warn(&mut self, msg: String) {
        eprintln!("  [warn] {msg}");
        self.warnings.push(msg);
    }

    fn lib_info_of(f: &Ast) -> LibInfo {
        let (params, body): (&[String], &Ast) = match f {
            Ast::Lambda(p, b) => (p, b),
            other => (&[], other),
        };
        let pset: HashSet<&String> = params.iter().collect();
        let mut higher_order = false;
        for n in walked(body) {
            if let Ast::Apply(fun, _) = n {
                if let Ast::Var(name) = fun.as_ref() {
                    if pset.contains(name) {
                        higher_order = true;
                    }
                }
            }
            if let Ast::For { iv, loopname, .. } = n {
                if matches!(iv.as_ref(), Ast::Apply(..)) || matches!(loopname.as_ref(), Ast::Apply(..)) {
                    higher_order = true;
                }
            }
        }
        // provisional voidness; resolve_voidness refines it
        let items = body_items(body);
        let is_void = items.last().is_some_and(|last| {
            matches!(last, Ast::Return | Ast::Store(..) | Ast::For { .. } | Ast::If { .. })
        });
        LibInfo {
            higher_order,
            is_void,
        }
    }

    /// A lib whose body ends in a call to another lib inherits its voidness.
    fn resolve_voidness(&mut self) {
        fn voidness(
            lib: &str,
            libs_raw: &IndexMap<String, Ast>,
            memo: &mut HashMap<String, bool>,
            seen: &mut HashSet<String>,
        ) -> bool {
            if let Some(v) = memo.get(lib) {
                return *v;
            }
            if seen.contains(lib) {
                return true;
            }
            let body = match &libs_raw[lib] {
                Ast::Lambda(_, b) => b.as_ref(),
                other => other,
            };
            let items = body_items(body);
            let last = *items.last().expect("empty lib body");
            let v = match last {
                Ast::Return | Ast::Store(..) | Ast::For { .. } | Ast::If { .. } => true,
                Ast::Apply(fun, _) => {
                    if let Ast::Var(name) = fun.as_ref() {
                        if libs_raw.contains_key(name) {
                            seen.insert(lib.to_string());
                            let v = voidness(&name.clone(), libs_raw, memo, seen);
                            seen.remove(lib);
                            v
                        } else {
                            false
                        }
                    } else {
                        false
                    }
                }
                _ => false,
            };
            memo.insert(lib.to_string(), v);
            v
        }
        let mut memo = HashMap::new();
        let names: Vec<String> = self.libs_raw.keys().cloned().collect();
        for n in names {
            let mut seen = HashSet::new();
            let v = voidness(&n, &self.libs_raw, &mut memo, &mut seen);
            self.lib_info[&n].is_void = v;
        }
    }

    /// How many times each lib is applied anywhere (and which call sites carry
    /// statement-valued args).
    fn count_calls(&mut self) {
        let mut allnodes: Vec<&Ast> = Vec::new();
        for f in self.libs_raw.values() {
            let body = match f {
                Ast::Lambda(_, b) => b.as_ref(),
                other => other,
            };
            allnodes.extend(walked(body));
        }
        for p in &self.programs {
            allnodes.extend(walked(p));
        }
        let mut counts: HashMap<String, usize> = HashMap::new();
        let mut ho = HashSet::new();
        for n in allnodes {
            if let Ast::Apply(fun, args) = n {
                if let Ast::Var(name) = fun.as_ref() {
                    if self.libs_raw.contains_key(name) {
                        *counts.entry(name.clone()).or_insert(0) += 1;
                        if call_is_higher_order(args) {
                            ho.insert(name.clone());
                        }
                    }
                }
            }
        }
        self.call_count = counts;
        self.ho_callsite = ho;
    }

    fn is_higher_order(&self, lib: &str) -> bool {
        let info = &self.lib_info[lib];
        if info.higher_order || self.ho_callsite.contains(lib) {
            return true;
        }
        let body = match &self.libs_raw[lib] {
            Ast::Lambda(_, b) => b.as_ref(),
            other => other,
        };
        walked(body).iter().any(|n| matches!(n, Ast::Lambda(..)))
    }

    /// Higher-order libs *must* be inlined (a lambda-valued arg has no MLIR
    /// function form). Singly-applied libs are inlined only by policy: it
    /// keeps the output tight, but it also erases the input program's own
    /// decomposition, which the encoder ground truth
    /// (`vitis_synth/encoder/hls_files/encoder_arch`) preserves as
    /// `fn_0..fn_8`. `LEMONADE_MLIR_FIXER_KEEP_SINGLE_LIBS=1` keeps them so
    /// the arch module stays structurally comparable to its base.
    fn should_inline(&self, lib: &str) -> bool {
        if self.is_higher_order(lib) {
            return true;
        }
        if keep_single_libs() {
            return false;
        }
        self.call_count.get(lib).copied().unwrap_or(0) <= 1
    }

    fn bind_order<T: Clone>(args: &[T], rev: bool) -> Vec<T> {
        if rev {
            args.iter().rev().cloned().collect()
        } else {
            args.to_vec()
        }
    }

    /// Fully lib-inlined copy of a body, for type-scoring only.
    fn scoring_body(&self, prog: &Ast) -> Ast {
        let body = match prog {
            Ast::Lambda(_, b) => (**b).clone(),
            other => other.clone(),
        };
        self.expand_all(body, 0)
    }

    fn expand_all(&self, node: Ast, depth: usize) -> Ast {
        if depth > 12 {
            return node;
        }
        let node = beta_reduce(node);
        if let Ast::Apply(f, args) = &node {
            if let Ast::Var(name) = f.as_ref() {
                if let Some(libfn) = self.libs_raw.get(name) {
                    let inner = beta_reduce(Ast::Apply(Box::new(libfn.clone()), args.clone()));
                    return self.expand_all(inner, depth + 1);
                }
            }
        }
        map_children(node, &mut |c| self.expand_all(c, depth))
    }

    /// None = rank mismatch; else count of bound violations (lower better).
    fn match_score(params: &[String], sbody: &Ast, f: &PreOptFn, rev: bool) -> Option<i64> {
        let mut env: HashMap<&str, &Ty> = HashMap::new();
        let order = Self::bind_order(&f.args, rev);
        for (name, ty) in params.iter().zip(order.iter()) {
            env.insert(name.as_str(), ty);
        }
        let mut violations = 0i64;

        // largest value each loop variable actually takes. Tiled loops step
        // by the tile size, so `hi - 1` badly overestimates them and makes
        // in-bounds accesses look like violations.
        let mut bounds: HashMap<String, i64> = HashMap::new();
        for n in walked(sbody) {
            if let Ast::For { iv, lo, hi, step, .. } = n {
                if let (Ast::Var(name), Ast::Num(h)) = (iv.as_ref(), hi.as_ref()) {
                    let l = match lo.as_ref() {
                        Ast::Num(l) => *l,
                        _ => 0,
                    };
                    let s = match step.as_ref() {
                        Ast::Num(s) if *s > 0 => *s,
                        _ => 1,
                    };
                    let last = if *h > l { l + s * ((*h - l - 1) / s) } else { l };
                    bounds.insert(name.clone(), last);
                }
            }
        }
        fn max_of(e: &Ast, bounds: &HashMap<String, i64>) -> i64 {
            match e {
                Ast::Num(v) => *v,
                Ast::Var(name) => bounds.get(name).copied().unwrap_or(0),
                Ast::BinOp(op, l, r) => {
                    let a = max_of(l, bounds);
                    let b = max_of(r, bounds);
                    match op.as_str() {
                        "+" => a + b,
                        "-" => a,
                        "*" => {
                            let m = a * b;
                            if m != 0 {
                                m
                            } else {
                                a
                            }
                        }
                        _ => a,
                    }
                }
                _ => 0,
            }
        }

        for n in walked(sbody) {
            if matches!(n, Ast::Index(..)) {
                let mut depth = 0usize;
                let mut cur = n;
                let mut idxs: Vec<&Ast> = Vec::new();
                loop {
                    match cur {
                        Ast::Index(b, i) => {
                            idxs.push(i);
                            depth += 1;
                            cur = b;
                        }
                        Ast::Transpose(e) => cur = e,
                        _ => break,
                    }
                }
                if let Ast::Var(name) = cur {
                    if let Some(ty) = env.get(name.as_str()) {
                        let Ty::Memref(shape, _) = ty else {
                            return None;
                        };
                        if depth > shape.len() {
                            return None;
                        }
                        idxs.reverse();
                        for (dim, ie) in shape.iter().zip(idxs.iter()) {
                            if max_of(ie, &bounds) >= *dim {
                                violations += 1;
                            }
                        }
                    }
                }
            }
            // a memref bound var must never appear as a scalar operand
            if let Ast::BinOp(_, l, r) = n {
                for side in [l.as_ref(), r.as_ref()] {
                    if let Ast::Var(name) = side {
                        if matches!(env.get(name.as_str()), Some(Ty::Memref(..))) {
                            return None;
                        }
                    }
                }
            }
            if let Ast::Store(_, v) = n {
                if let Ast::Var(name) = v.as_ref() {
                    if matches!(env.get(name.as_str()), Some(Ty::Memref(..))) {
                        return None;
                    }
                }
            }
        }
        // alloca free vars must exist in the file when the program uses them
        for n in walked(sbody) {
            if let Ast::Var(name) = n {
                if name.starts_with("%alloca") {
                    let base = name
                        .split("_top_")
                        .next()
                        .unwrap()
                        .split("_f_")
                        .next()
                        .unwrap()
                        .trim_start_matches('%');
                    if !f.allocas.contains_key(base) {
                        violations += 5;
                    }
                }
            }
        }
        Some(violations)
    }

    fn match_programs(&mut self) {
        let pre_opt = self.pre_opt.clone();
        let mut candidates = Vec::new();
        for (fi, f) in pre_opt.iter().enumerate() {
            for qi in 0..f.funcs.len() {
                candidates.push((fi, qi));
            }
        }
        let mut mapping: Vec<Option<ProgBind>> = Vec::new();
        let mut used: HashSet<(usize, usize)> = HashSet::new();
        let programs = self.programs.clone();
        for (pi, prog) in programs.iter().enumerate() {
            let params: Vec<String> = match prog {
                Ast::Lambda(p, _) => p.clone(),
                _ => Vec::new(),
            };
            let sbody = self.scoring_body(prog);
            let arch_fp = ast_footprint(&sbody, &params);
            // the recording names the function; only its param order is left
            // to infer, so search just that one candidate when we have it
            let recorded = self.recorded_fn(pi, params.len());
            let search: Vec<(usize, usize)> = match recorded {
                Some(c) => vec![c],
                None => candidates.clone(),
            };
            let mut best: Option<(usize, usize, bool)> = None;
            let mut best_score: Option<(i64, i64, u8, u8)> = None;
            for &(fi, qi) in &search {
                if recorded.is_none() && used.contains(&(fi, qi)) {
                    continue;
                }
                let f = &pre_opt[fi].funcs[qi];
                if f.args.len() != params.len() {
                    continue;
                }
                let pre_fp = fs::read_to_string(&pre_opt[fi].path)
                    .ok()
                    .and_then(|t| mlir_fn_footprint(&t, &f.name, 0));
                for rev in [false, true] {
                    let Some(score) = Self::match_score(&params, &sbody, f, rev) else {
                        continue;
                    };
                    let n = params.len();
                    let order: Vec<usize> =
                        (0..n).map(|k| if rev { n - 1 - k } else { k }).collect();
                    let fp = pre_fp
                        .as_ref()
                        .map_or(0, |p| footprint_mismatch(&arch_fp, p, &order));
                    // then dataflow agreement, then top-ish names, then forward order
                    let score = (
                        score,
                        fp,
                        u8::from(!f.name.contains("top")),
                        u8::from(rev),
                    );
                    if best_score.is_none() || score < best_score.unwrap() {
                        best = Some((fi, qi, rev));
                        best_score = Some(score);
                    }
                }
            }
            match best {
                None => {
                    self.warn(format!(
                        "program p{pi}: no matching pre_opt function (arity {})",
                        params.len()
                    ));
                    mapping.push(None);
                }
                Some((fi, qi, rev)) => {
                    if recorded.is_some() {
                        self.recorded_stats.0 += 1;
                    }
                    used.insert((fi, qi));
                    let n = pre_opt[fi].funcs[qi].args.len();
                    let order = (0..n).map(|k| if rev { n - 1 - k } else { k }).collect();
                    mapping.push(Some(ProgBind { fi, qi, order }));
                    if self.verbose {
                        println!(
                            "  p{pi} -> {}::{} ({}, {}, score {:?})",
                            pre_opt[fi]
                                .path
                                .file_name()
                                .map(|f| f.to_string_lossy().to_string())
                                .unwrap_or_default(),
                            pre_opt[fi].funcs[qi].name,
                            if recorded.is_some() { "recorded fn" } else { "searched" },
                            if rev { "rev" } else { "fwd" },
                            best_score.unwrap()
                        );
                    }
                }
            }
        }
        self.recorded_stats.1 = programs.len();
        self.used_candidates = used;
        self.candidates = candidates;
        self.prog_file = mapping;
    }

    /// Which pre_opt function a program came from, from the binder tag its
    /// params carry (`top_p0` — the tag survives library learning because it
    /// travels with the node).
    ///
    /// Only the *function* is recoverable this way. The de Bruijn `arg_pos`
    /// alongside it is **not** a record of which `%arg` a param stands for:
    /// anti-unification re-abstracts the program and re-indexes the binders,
    /// so what reaches here is babble's own numbering of a fresh lambda
    /// chain. The param permutation is created after any record the lowering
    /// could make, so it is still inferred — but now only among orders of
    /// one known function instead of across every candidate.
    fn recorded_fn(&self, pi: usize, nparams: usize) -> Option<(usize, usize)> {
        let metas = self.bind_meta.get(pi)?;
        if metas.len() != nparams || nparams == 0 {
            return None;
        }
        let tag = metas.iter().flatten().next()?.0.clone();
        if metas.iter().flatten().any(|(t, _)| *t != tag) {
            return None;
        }
        let (fi, qi) = self.pre_opt.iter().enumerate().find_map(|(fi, f)| {
            f.funcs
                .iter()
                .position(|q| q.tag.as_deref() == Some(tag.as_str()))
                .map(|qi| (fi, qi))
        })?;
        (self.pre_opt[fi].funcs[qi].args.len() == nparams).then_some((fi, qi))
    }

    fn matched_fn(&self, pi: usize) -> Option<PreOptFn> {
        let b = self.prog_file.get(pi)?.as_ref()?;
        Some(self.pre_opt[b.fi].funcs[b.qi].clone())
    }

    /// `order[k]` = which `%arg` of the matched function param `k` binds to.
    fn matched_order(&self, pi: usize) -> Vec<usize> {
        self.prog_file
            .get(pi)
            .and_then(|b| b.as_ref())
            .map(|b| b.order.clone())
            .unwrap_or_default()
    }

    // ── free variable resolution (allocas, loop names, lost SSA)
    fn free_var(&mut self, fem: &mut FnEmitter, env: &mut Env, name: &str) -> EResult<Dr> {
        if name.starts_with("%alloca") {
            let d = self.alloca_desc(fem, name)?;
            env.insert(name.to_string(), d.clone());
            return Ok(d);
        }
        if NUMSSA_RE.is_match(name) {
            self.warn(format!("undefined SSA {name} -> constant 1 : i32"));
            let c = fem.cst(1, I32);
            let d = new_d(I32, Vec::new(), Some(c));
            env.insert(name.to_string(), d.clone());
            return Ok(d);
        }
        if name.starts_with("loop-")
            || name.starts_with("i_tile")
            || name.starts_with("inner_tiled")
            || ARGMETA_PREFIX_RE.is_match(name)
        {
            // loop metadata that leaked into a value position
            self.warn(format!(
                "loop-metadata var {name} in value position -> constant 0 : index"
            ));
            let c = fem.cst(0, INDEX);
            let d = new_d(INDEX, Vec::new(), Some(c));
            env.insert(name.to_string(), d.clone());
            return Ok(d);
        }
        err(format!("unresolvable free var {name}"))
    }

    fn alloca_desc(&mut self, fem: &mut FnEmitter, name: &str) -> EResult<Dr> {
        let base = name.trim_start_matches('%').to_string();
        let base_short = ALLOCA_SUFFIX_RE.replace(&base, "").to_string();
        let mut shape: Option<Vec<i64>> = None;
        let mfn = self.cur_prog.and_then(|pi| self.matched_fn(pi));
        if let Some(mfn) = &mfn {
            if let Some(Ty::Memref(dims, _)) = mfn.allocas.get(&base_short) {
                shape = Some(dims.clone());
            }
        }
        if shape.is_none() {
            let pre_opt = self.pre_opt.clone();
            'outer: for f in pre_opt.iter() {
                for fun in &f.funcs {
                    if let Some(Ty::Memref(dims, _)) = fun.allocas.get(&base_short) {
                        shape = Some(dims.clone());
                        break 'outer;
                    }
                }
            }
        }
        if shape.is_none() {
            shape = self.local_shapes.get(name).cloned();
        }
        let Some(mut shape) = shape else {
            return err(format!("alloca {name}: unknown shape"));
        };
        if let Some(pi) = self.cur_prog {
            if let Some(p) = self.pad.get(&(pi, name.to_string())) {
                shape = p.clone();
            }
        }
        let ssa = format!("%{base}");
        if let Some(d) = fem.allocas_done.get(&ssa) {
            return Ok(d.clone());
        }
        let dims: Vec<String> = shape.iter().map(|x| x.to_string()).collect();
        fem.lines.insert(
            0,
            format!("  {ssa} = memref.alloca() : memref<{}xi32>", dims.join("x")),
        );
        let d = new_d(MEMREF, shape, Some(ssa.clone()));
        fem.allocas_done.insert(ssa, d.clone());
        Ok(d)
    }

    /// Infer shapes of %alloca_f_* / %N_f_* locals from max index extents.
    fn infer_local_shapes(&mut self, body: &Ast) {
        let mut bounds: HashMap<String, i64> = HashMap::new();
        for n in walked(body) {
            if let Ast::For { iv, hi, .. } = n {
                if let (Ast::Var(name), Ast::Num(h)) = (iv.as_ref(), hi.as_ref()) {
                    bounds.insert(name.clone(), *h);
                }
            }
        }
        fn max_of(e: &Ast, bounds: &HashMap<String, i64>) -> i64 {
            match e {
                Ast::Num(v) => *v,
                Ast::Var(name) => (bounds.get(name).copied().unwrap_or(1) - 1).max(0),
                Ast::BinOp(op, l, r) => {
                    let a = max_of(l, bounds);
                    let b = max_of(r, bounds);
                    match op.as_str() {
                        "+" => a + b,
                        "*" => a * b,
                        _ => a,
                    }
                }
                _ => 0,
            }
        }
        for n in walked(body) {
            let mut cur = n;
            let mut idxs: Vec<&Ast> = Vec::new();
            while let Ast::Index(b, i) = cur {
                idxs.push(i);
                cur = b;
            }
            if let Ast::Var(name) = cur {
                if (name.starts_with("%alloca") || NUMSSA_RE.is_match(name)) && !idxs.is_empty() {
                    idxs.reverse();
                    let dims: Vec<i64> = idxs.iter().map(|i| max_of(i, &bounds) + 1).collect();
                    match self.local_shapes.get(name) {
                        None => {
                            self.local_shapes.insert(name.clone(), dims);
                        }
                        Some(old) if old.len() < dims.len() => {
                            self.local_shapes.insert(name.clone(), dims);
                        }
                        Some(old) if old.len() == dims.len() => {
                            let merged: Vec<i64> =
                                old.iter().zip(dims.iter()).map(|(a, b)| *a.max(b)).collect();
                            self.local_shapes.insert(name.clone(), merged);
                        }
                        _ => {}
                    }
                }
            }
        }
    }

    /// Classify a call arg for signature building.
    fn arg_desc(&mut self, fem: &mut FnEmitter, a: &Ast, env: &mut Env) -> EResult<SigE> {
        if let Ast::Var(name) = a {
            if env.contains_key(name) || name.starts_with("%alloca") {
                let d = match env.get(name) {
                    Some(d) => d.clone(),
                    None => self.free_var(fem, env, name)?,
                };
                let db = d.borrow();
                if db.kind == MEMREF {
                    return Ok(SigE::Mem(db.shape.clone()));
                }
                return Ok(if db.kind == INDEX { SigE::Idx } else { SigE::I32V });
            }
            if name.starts_with("loop-")
                || name.starts_with("i_tile")
                || name.starts_with("inner_tiled")
                || ARGMETA_FULL_RE.is_match(name)
            {
                return Ok(SigE::Meta);
            }
        }
        if matches!(a, Ast::Num(_)) {
            // bare numeric call args are index-ish; cast as needed
            return Ok(SigE::Idx);
        }
        if let Ast::Index(base, _) = a {
            if let Ast::Transpose(e) = base.as_ref() {
                if let Ast::Var(name) = e.as_ref() {
                    let d = match env.get(name) {
                        Some(d) => d.clone(),
                        None => self.free_var(fem, env, name)?,
                    };
                    let shape = d.borrow().shape.clone();
                    return Ok(SigE::Col(shape));
                }
            }
            if let Ast::Var(name) = base.as_ref() {
                let d = match env.get(name) {
                    Some(d) => d.clone(),
                    None => self.free_var(fem, env, name)?,
                };
                let db = d.borrow();
                if db.kind == MEMREF && db.shape.len() >= 2 {
                    return Ok(SigE::Row(db.shape.clone()));
                }
                return Ok(SigE::Val);
            }
            return Ok(SigE::Val);
        }
        if let Ast::Transpose(e) = a {
            if let Ast::Var(name) = e.as_ref() {
                let d = match env.get(name) {
                    Some(d) => d.clone(),
                    None => self.free_var(fem, env, name)?,
                };
                let shape = d.borrow().shape.clone();
                return Ok(SigE::Trans(shape));
            }
        }
        Ok(SigE::Val) // arbitrary scalar expression
    }

    // ── expression evaluation → (ssa, kind) where kind is "i32" or "index"
    fn eval(
        &mut self,
        fem: &mut FnEmitter,
        e: &Ast,
        env: &mut Env,
        want: Option<&'static str>,
    ) -> EResult<(String, &'static str)> {
        // an expression structurally equal to an enclosing loop's IV expression
        // (e.g. `(x5 + (x4 + x3))` used both as For IV and as index) IS that IV
        if !matches!(e, Ast::Num(_) | Ast::Var(_)) {
            let key = format!("__ivexpr__{}", ast_key(e));
            if let Some(alias) = env.get(&key) {
                let ab = alias.borrow();
                return Ok((d_ssa(&ab), ab.kind));
            }
        }
        match e {
            Ast::Num(v) => {
                let ty = want.unwrap_or(I32);
                Ok((fem.cst(*v, ty), ty))
            }
            Ast::Var(name) => {
                let d = match env.get(name) {
                    Some(d) => d.clone(),
                    None => self.free_var(fem, env, name)?,
                };
                let db = d.borrow();
                if db.kind == MEMREF {
                    return err(format!("memref {name} used as scalar"));
                }
                Ok((d_ssa(&db), db.kind))
            }
            Ast::Neg(inner) => {
                let (v, k) = self.eval(fem, inner, env, want)?;
                let zero = fem.cst(0, k);
                let r = fem.ssa("v");
                fem.emit(format!("{r} = arith.subi {zero}, {v} : {k}"));
                Ok((r, k))
            }
            Ast::BinOp(..) => self.eval_binop(fem, e, env, want),
            Ast::Select(c, a, b) => {
                let (cv, _) = self.eval_cond(fem, c, env)?;
                let (av, ka) = self.eval(fem, a, env, want)?;
                let (bv, _kb) = self.eval(fem, b, env, Some(ka))?;
                let r = fem.ssa("v");
                fem.emit(format!("{r} = arith.select {cv}, {av}, {bv} : {ka}"));
                Ok((r, ka))
            }
            Ast::Index(..) => {
                let acc = self.access_indices(fem, e, env);
                match acc {
                    Err(errv) => {
                        self.warn(format!("mangled load -> constant 0 ({errv})"));
                        let ty = want.unwrap_or(I32);
                        Ok((fem.cst(0, ty), ty))
                    }
                    Ok((d, iv)) => {
                        let r = fem.ssa("v");
                        let (ssa, mt) = {
                            let db = d.borrow();
                            (d_ssa(&db), mlir_type(&db))
                        };
                        fem.emit(format!("{r} = memref.load {ssa}[{iv}] : {mt}"));
                        Ok((r, I32))
                    }
                }
            }
            Ast::Apply(..) => match self.emit_call(fem, e, env, true)? {
                Some(rk) => Ok(rk),
                None => err("call in value position returned nothing"),
            },
            _ => err(format!("eval: cannot evaluate {e:?}")),
        }
    }

    fn eval_binop(
        &mut self,
        fem: &mut FnEmitter,
        e: &Ast,
        env: &mut Env,
        want: Option<&'static str>,
    ) -> EResult<(String, &'static str)> {
        let Ast::BinOp(op, lhs, rhs) = e else {
            return err("eval_binop: not a binop");
        };
        let cmpops = ["==", "!=", ">=s", "<=s", ">s", "<s", ">=u", "<=u"];
        if cmpops.contains(&op.as_str()) {
            return err("comparison outside condition context");
        }
        let (mut a, mut ka) = self.eval(fem, lhs, env, want)?;
        let (mut b, kb) = self.eval(fem, rhs, env, want)?;
        if ka != kb {
            // unify: prefer the wanted kind, else i32
            let tgt = want.unwrap_or(I32);
            a = fem.cast(a, ka, tgt);
            b = fem.cast(b, kb, tgt);
            ka = tgt;
        }
        let opname = match op.as_str() {
            "+" => "addi",
            "-" => "subi",
            "*" => "muli",
            "/" => "divsi",
            "&" => "andi",
            "|" => "ori",
            "<<" => "shli",
            ">>" => "shrsi",
            other => return err(format!("unknown binop {other}")),
        };
        let r = fem.ssa("v");
        fem.emit(format!("{r} = arith.{opname} {a}, {b} : {ka}"));
        Ok((r, ka))
    }

    fn eval_cond(
        &mut self,
        fem: &mut FnEmitter,
        e: &Ast,
        env: &mut Env,
    ) -> EResult<(String, &'static str)> {
        let cmpmap = [
            ("==", "eq"),
            ("!=", "ne"),
            (">=s", "sge"),
            ("<=s", "sle"),
            (">s", "sgt"),
            ("<s", "slt"),
            (">=u", "uge"),
            ("<=u", "ule"),
        ];
        if let Ast::BinOp(op, lhs, rhs) = e {
            if let Some((_, mnem)) = cmpmap.iter().find(|(o, _)| o == op) {
                let (a, ka) = self.eval(fem, lhs, env, None)?;
                let (mut b, kb) = self.eval(fem, rhs, env, None)?;
                if ka != kb {
                    b = fem.cast(b, kb, ka);
                }
                let r = fem.ssa("v");
                fem.emit(format!("{r} = arith.cmpi {mnem}, {a}, {b} : {ka}"));
                return Ok((r, "i1"));
            }
            if op == "&" || op == "|" {
                let (a, _) = self.eval_cond(fem, lhs, env)?;
                let (b, _) = self.eval_cond(fem, rhs, env)?;
                let r = fem.ssa("v");
                fem.emit(format!(
                    "{r} = arith.{} {a}, {b} : i1",
                    if op == "&" { "andi" } else { "ori" }
                ));
                return Ok((r, "i1"));
            }
        }
        // generic truthiness: x != 0
        let (a, ka) = self.eval(fem, e, env, None)?;
        let z = fem.cst(0, ka);
        let r = fem.ssa("v");
        fem.emit(format!("{r} = arith.cmpi ne, {a}, {z} : {ka}"));
        Ok((r, "i1"))
    }

    /// Flatten an Index/Transpose chain to (base memref desc, [index exprs], transposed).
    fn resolve_access<'a>(
        &mut self,
        fem: &mut FnEmitter,
        e: &'a Ast,
        env: &mut Env,
    ) -> EResult<(Dr, Vec<&'a Ast>, bool)> {
        let mut idxs: Vec<&'a Ast> = Vec::new();
        let mut cur = e;
        let mut trans = false;
        loop {
            match cur {
                Ast::Index(b, i) => {
                    idxs.push(i);
                    cur = b;
                }
                Ast::Transpose(inner) => {
                    trans = !trans;
                    cur = inner;
                }
                Ast::Var(name) => {
                    let d = match env.get(name) {
                        Some(d) => d.clone(),
                        None => self.free_var(fem, env, name)?,
                    };
                    if d.borrow().kind != MEMREF {
                        return err(format!("indexing non-memref {name}"));
                    }
                    idxs.reverse();
                    return Ok((d, idxs, trans));
                }
                other => return err(format!("resolve_access: {other:?}")),
            }
        }
    }

    /// Return (base desc, "i, j" ssa string) for a full access, applying
    /// row/col view params and transposition.
    fn access_indices(
        &mut self,
        fem: &mut FnEmitter,
        e: &Ast,
        env: &mut Env,
    ) -> EResult<(Dr, String)> {
        let (d, idxs, mut trans) = self.resolve_access(fem, e, env)?;
        let mut vals: Vec<String> = Vec::new();
        for i in idxs {
            vals.push(self.eval(fem, i, env, Some(INDEX))?.0);
        }
        let (sel, transposed, shape_len, ssa) = {
            let db = d.borrow();
            (db.select.clone(), db.transposed, db.shape.len(), d_ssa(&db))
        };
        if let Some((kind, idx_ssa)) = sel {
            if kind == "row" {
                vals.insert(0, idx_ssa);
            } else {
                // col view: v[k] == base[k, col]
                vals.push(idx_ssa);
            }
        }
        if transposed {
            trans = !trans;
        }
        if trans {
            vals.reverse();
        }
        if vals.len() != shape_len {
            return err(format!(
                "access rank {} != shape {:?} for {}",
                vals.len(),
                d.borrow().shape,
                ssa
            ));
        }
        Ok((d, vals.join(", ")))
    }

    // ── statements
    fn stmt(&mut self, fem: &mut FnEmitter, s: &Ast, env: &mut Env) -> EResult<()> {
        match s {
            Ast::Return => Ok(()),
            Ast::Store(target, value) => {
                let attempt = (|| -> EResult<(String, Dr, String)> {
                    let (mut val, kv) = self.eval(fem, value, env, Some(I32))?;
                    if kv != I32 {
                        val = fem.cast(val, kv, I32);
                    }
                    let (base, iv) = self.access_indices(fem, target, env)?;
                    Ok((val, base, iv))
                })();
                match attempt {
                    Err(e) => {
                        self.warn(format!("dropping mangled store ({e})"));
                        Ok(())
                    }
                    Ok((val, base, iv)) => {
                        let (ssa, mt) = {
                            let db = base.borrow();
                            (d_ssa(&db), mlir_type(&db))
                        };
                        fem.emit(format!("memref.store {val}, {ssa}[{iv}] : {mt}"));
                        Ok(())
                    }
                }
            }
            Ast::For {
                iv, lo, hi, step, body, ..
            } => {
                let iv_name = match iv.as_ref() {
                    Ast::Var(n) => Some(n.clone()),
                    _ => None,
                };
                let (lov, _) = self.eval(fem, lo, env, Some(INDEX))?;
                let (hiv, _) = self.eval(fem, hi, env, Some(INDEX))?;
                let (stv, _) = self.eval(fem, step, env, Some(INDEX))?;
                let ssa_iv = fem.ssa("i");
                fem.emit(format!("scf.for {ssa_iv} = {lov} to {hiv} step {stv} {{"));
                fem.indent += 2;
                let mut inner: Env = env.clone();
                if let Some(iv_name) = iv_name {
                    inner.insert(iv_name.clone(), new_d(INDEX, Vec::new(), Some(ssa_iv.clone())));
                    let pend: Vec<String> = inner
                        .iter()
                        .filter(|(_, v)| v.borrow().pending_iv.as_deref() == Some(iv_name.as_str()))
                        .map(|(k, _)| k.clone())
                        .collect();
                    for k in pend {
                        inner.insert(k, new_d(INDEX, Vec::new(), Some(ssa_iv.clone())));
                    }
                } else {
                    // expression-valued IV: alias the whole expression to the loop var
                    inner.insert(
                        format!("__ivexpr__{}", ast_key(iv)),
                        new_d(INDEX, Vec::new(), Some(ssa_iv.clone())),
                    );
                }
                for item in body_items(body) {
                    self.stmt(fem, item, &mut inner)?;
                }
                fem.indent -= 2;
                fem.emit("}".to_string());
                Ok(())
            }
            Ast::If { cond, body } => {
                let (c, _) = self.eval_cond(fem, cond, env)?;
                fem.emit(format!("scf.if {c} {{"));
                fem.indent += 2;
                for item in body_items(body) {
                    self.stmt(fem, item, env)?;
                }
                fem.indent -= 2;
                fem.emit("}".to_string());
                Ok(())
            }
            Ast::Apply(..) => {
                self.emit_call(fem, s, env, false)?;
                Ok(())
            }
            Ast::Num(_)
            | Ast::Var(_)
            | Ast::BinOp(..)
            | Ast::Index(..)
            | Ast::Transpose(..)
            | Ast::Neg(..)
            | Ast::Select(..) => Ok(()), // dead pure expression at statement level — drop
            Ast::Block(items) => {
                for item in items {
                    self.stmt(fem, item, env)?;
                }
                Ok(())
            }
            other => err(format!("stmt: {other:?}")),
        }
    }

    // ── emit a lib call (creating the variant fn on demand)
    fn emit_call(
        &mut self,
        fem: &mut FnEmitter,
        call: &Ast,
        env: &mut Env,
        want_result: bool,
    ) -> EResult<Option<(String, &'static str)>> {
        let Ast::Apply(fun, args) = call else {
            return err(format!("emit_call: not an Apply: {call:?}"));
        };
        let Ast::Var(lib) = fun.as_ref() else {
            return err(format!("emit_call: callee is not a var: {fun:?}"));
        };
        let lib = lib.clone();
        // a call site carrying statement-valued args (produced by earlier
        // inlining) cannot become a func.call — inline it here instead
        if args.iter().any(stmt_like) {
            let body = self.inline_call(&lib, args)?;
            let items = body_items_owned(body);
            if !want_result {
                for item in &items {
                    self.stmt(fem, item, env)?;
                }
                return Ok(None);
            }
            for item in &items[..items.len() - 1] {
                self.stmt(fem, item, env)?;
            }
            let last = items.last().expect("empty inlined body");
            if matches!(last, Ast::Return) {
                self.warn(format!("{lib}: inlined value call has no result -> constant 0"));
                return Ok(Some((fem.cst(0, I32), I32)));
            }
            return Ok(Some(self.eval(fem, last, env, None)?));
        }
        if !self.lib_info.contains_key(&lib) {
            return err(format!("emit_call: unknown lib {lib}"));
        }

        // params of the lib that are loop-iv names inside its own body
        let body_ivs: HashSet<String> = {
            let body = match &self.libs_raw[&lib] {
                Ast::Lambda(_, b) => b.as_ref(),
                other => other,
            };
            walked(body)
                .iter()
                .filter_map(|n| match n {
                    Ast::For { iv, .. } => match iv.as_ref() {
                        Ast::Var(name) => Some(name.clone()),
                        _ => None,
                    },
                    _ => None,
                })
                .collect()
        };
        let mut sig: Vec<SigE> = Vec::new();
        for a in args {
            if let Ast::Var(name) = a {
                if !env.contains_key(name) && body_ivs.contains(name) {
                    sig.push(SigE::IvRef(name.clone()));
                    continue;
                }
            }
            sig.push(self.arg_desc(fem, a, env)?);
        }

        for (k, s) in sig.iter().enumerate() {
            match s {
                SigE::Row(sh) | SigE::Col(sh) if sh.len() == 2 => {
                    self.slice_seen.insert((lib.clone(), k));
                }
                SigE::Mem(sh) if sh.len() == 1 => {
                    self.whole_seen.insert((lib.clone(), k));
                }
                _ => {}
            }
        }

        // A row/column slice where another call passes a whole 1-D array:
        // learning applied one library to both, but a slice is emitted as
        // (2-D memref, index) and so gets a variant of a different rank,
        // which cannot share hardware with the 1-D one. Copy the slice into
        // a local 1-D buffer (back again if the library writes it) and call
        // the 1-D variant; prep_arch.py then pads the variants to one
        // signature. Only parameters found mixed by a first emission pass
        // (`mixed_slice_params`) are adapted, so other designs are unchanged.
        // LEMONADE_MLIR_FIXER_SLICES=variant keeps the old behaviour.
        let mut args_sliced: Vec<Ast> = args.to_vec();
        let mut after_call: Vec<String> = Vec::new();
        for k in 0..sig.len() {
            if !self.slice_adapt.contains(&(lib.clone(), k)) {
                continue;
            }
            let (is_row, shape) = match &sig[k] {
                SigE::Row(sh) if sh.len() == 2 => (true, sh.clone()),
                SigE::Col(sh) if sh.len() == 2 => (false, sh.clone()),
                _ => continue,
            };
            let Ast::Index(base, idx) = &args[k] else { continue };
            let vn = match base.as_ref() {
                Ast::Var(v) if is_row => v.clone(),
                Ast::Transpose(e) if !is_row => match e.as_ref() {
                    Ast::Var(v) => v.clone(),
                    _ => continue,
                },
                _ => continue,
            };
            let d = match env.get(&vn) {
                Some(d) => d.clone(),
                None => self.free_var(fem, env, &vn)?,
            };
            let src = d_ssa(&d.borrow());
            let (r, c) = (shape[0], shape[1]);
            let n = if is_row { c } else { r };
            let (iv, _) = self.eval(fem, idx, env, Some(INDEX))?;
            let get = self.slice_helper(true, is_row, r, c);
            let tmp = fem.ssa("sl");
            fem.lines.insert(0, format!("  {tmp} = memref.alloca() : memref<{n}xi32>"));
            fem.emit(format!(
                "func.call @{get}({src}, {iv}, {tmp}) : (memref<{r}x{c}xi32>, index, memref<{n}xi32>) -> ()"
            ));
            let written = match &self.libs_raw[&lib] {
                Ast::Lambda(p, b) => p.get(k).is_some_and(|pn| {
                    walked(b).iter().any(|nd| {
                        matches!(nd, Ast::Store(t, _) if index_base(t) == Some(pn.as_str()))
                    })
                }),
                _ => false,
            };
            if written {
                let put = self.slice_helper(false, is_row, r, c);
                after_call.push(format!(
                    "func.call @{put}({tmp}, {iv}, {src}) : (memref<{n}xi32>, index, memref<{r}x{c}xi32>) -> ()"
                ));
            }
            let fresh = format!("__slice_{}", &tmp[1..]);
            env.insert(fresh.clone(), new_d(MEMREF, vec![n], Some(tmp)));
            args_sliced[k] = Ast::Var(fresh);
            sig[k] = SigE::Mem(vec![n]);
        }
        let args: &[Ast] = &args_sliced;

        // A transposed operand: learning applied the same library to `x^T`.
        // Copy it into a local buffer through a shared transpose helper and
        // call the plain variant, so every orientation shares one module (the
        // structure of the validated designs). LEMONADE_MLIR_FIXER_TRANSPOSE=variant
        // keeps the old behaviour: a separate library variant that indexes
        // its operand transposed.
        let mut args_used: Vec<Ast> = args.to_vec();
        let mut copy_back: Vec<(String, String, i64, i64)> = Vec::new();
        if std::env::var("LEMONADE_MLIR_FIXER_TRANSPOSE").as_deref() != Ok("variant") {
            let lib_params: Vec<String> = match &self.libs_raw[&lib] {
                Ast::Lambda(p, _) => p.clone(),
                _ => Vec::new(),
            };
            let lib_body = match &self.libs_raw[&lib] {
                Ast::Lambda(_, b) => (**b).clone(),
                other => other.clone(),
            };
            for k in 0..sig.len() {
                let SigE::Trans(shape) = sig[k].clone() else { continue };
                if shape.len() != 2 {
                    continue;
                }
                let Ast::Transpose(e) = &args[k] else { continue };
                let Ast::Var(vn) = e.as_ref() else { continue };
                let d = match env.get(vn) {
                    Some(d) => d.clone(),
                    None => self.free_var(fem, env, vn)?,
                };
                let src = d_ssa(&d.borrow());
                let (r, c) = (shape[0], shape[1]);
                let fwd = self.transpose_helper(r, c);
                let tmp = fem.ssa("tr");
                fem.lines.insert(0, format!("  {tmp} = memref.alloca() : memref<{c}x{r}xi32>"));
                fem.emit(format!(
                    "func.call @{fwd}({src}, {tmp}) : (memref<{r}x{c}xi32>, memref<{c}x{r}xi32>) -> ()"
                ));
                let fresh = format!("__transposed_{}", &tmp[1..]);
                env.insert(fresh.clone(), new_d(MEMREF, vec![c, r], Some(tmp.clone())));
                args_used[k] = Ast::Var(fresh);
                sig[k] = SigE::Mem(vec![c, r]);
                let written = lib_params.get(k).is_some_and(|pn| {
                    walked(&lib_body).iter().any(|n| {
                        matches!(n, Ast::Store(t, _) if index_base(t) == Some(pn.as_str()))
                    })
                });
                if written {
                    copy_back.push((tmp, src, c, r));
                }
            }
        }
        let args: &[Ast] = &args_used;

        let key = (lib.clone(), sig.clone(), want_result);
        let (name, ret_i32) = match self.emitted_variants.get(&key) {
            Some(v) => v.clone(),
            None => self.make_variant(&lib, &sig, want_result)?,
        };

        // build actual call operands
        let mut operands: Vec<String> = Vec::new();
        let mut types: Vec<String> = Vec::new();
        for (a, s) in args.iter().zip(sig.iter()) {
            match s {
                SigE::Meta | SigE::IvRef(_) => continue,
                SigE::Mem(_) => {
                    let Ast::Var(vn) = a else {
                        return err("mem arg is not a var");
                    };
                    let d = match env.get(vn) {
                        Some(d) => d.clone(),
                        None => self.free_var(fem, env, vn)?,
                    };
                    let db = d.borrow();
                    operands.push(d_ssa(&db));
                    types.push(mlir_type(&db));
                }
                SigE::Row(_) | SigE::Col(_) => {
                    let Ast::Index(base, idx) = a else {
                        return err("row/col arg is not an index");
                    };
                    let base_name = if matches!(s, SigE::Col(_)) {
                        let Ast::Transpose(e) = base.as_ref() else {
                            return err("col arg base is not a transpose");
                        };
                        let Ast::Var(vn) = e.as_ref() else {
                            return err("col arg base is not a var");
                        };
                        vn.clone()
                    } else {
                        let Ast::Var(vn) = base.as_ref() else {
                            return err("row arg base is not a var");
                        };
                        vn.clone()
                    };
                    let d = match env.get(&base_name) {
                        Some(d) => d.clone(),
                        None => self.free_var(fem, env, &base_name)?,
                    };
                    {
                        let db = d.borrow();
                        operands.push(d_ssa(&db));
                        types.push(mlir_type(&db));
                    }
                    let (iv, _) = self.eval(fem, idx, env, Some(INDEX))?;
                    operands.push(iv);
                    types.push("index".to_string());
                }
                SigE::Trans(_) => {
                    let Ast::Transpose(e) = a else {
                        return err("trans arg is not a transpose");
                    };
                    let Ast::Var(vn) = e.as_ref() else {
                        return err("trans arg is not a var");
                    };
                    let d = match env.get(vn) {
                        Some(d) => d.clone(),
                        None => self.free_var(fem, env, vn)?,
                    };
                    let db = d.borrow();
                    operands.push(d_ssa(&db));
                    types.push(mlir_type(&db));
                }
                SigE::Idx => {
                    let (v, _) = self.eval(fem, a, env, Some(INDEX))?;
                    operands.push(v);
                    types.push("index".to_string());
                }
                SigE::I32V | SigE::Val => {
                    let (mut v, k) = self.eval(fem, a, env, None)?;
                    if k == INDEX {
                        v = fem.cast(v, INDEX, I32);
                    }
                    operands.push(v);
                    types.push("i32".to_string());
                }
            }
        }

        let callee_types = types.join(", ");
        if ret_i32 {
            let r = fem.ssa("v");
            fem.emit(format!(
                "{r} = func.call @{name}({}) : ({callee_types}) -> i32",
                operands.join(", ")
            ));
            for (tmp, src, rr, cc) in &copy_back {
                let back = self.transpose_helper(*rr, *cc);
                fem.emit(format!(
                    "func.call @{back}({tmp}, {src}) : (memref<{rr}x{cc}xi32>, memref<{cc}x{rr}xi32>) -> ()"
                ));
            }
            for line in &after_call {
                fem.emit(line.clone());
            }
            return Ok(if want_result { Some((r, I32)) } else { None });
        }
        fem.emit(format!(
            "func.call @{name}({}) : ({callee_types}) -> ()",
            operands.join(", ")
        ));
        for (tmp, src, rr, cc) in &copy_back {
            let back = self.transpose_helper(*rr, *cc);
            fem.emit(format!(
                "func.call @{back}({tmp}, {src}) : (memref<{rr}x{cc}xi32>, memref<{cc}x{rr}xi32>) -> ()"
            ));
        }
        for line in &after_call {
            fem.emit(line.clone());
        }
        if want_result {
            return err(format!("void lib {lib} used in value position"));
        }
        Ok(None)
    }

    /// Row/column copy helper for slice adapters, emitted once per shape:
    /// `@{row,col}_get_RxC(src: RxC, i, dst: N)` or `@{row,col}_put_RxC(src: N, i, dst: RxC)`.
    fn slice_helper(&mut self, get: bool, is_row: bool, r: i64, c: i64) -> String {
        let kind = if is_row { "row" } else { "col" };
        let n = if is_row { c } else { r };
        let at = if is_row { "%i, %t" } else { "%t, %i" };
        let name = format!("{kind}_{}_{r}x{c}", if get { "get" } else { "put" });
        let head = format!("func.func private @{name}(");
        if self.fn_bodies.iter().any(|b| b.contains(&head)) {
            return name;
        }
        let (a0, a2, ld, st) = if get {
            let (a0, a2) = (format!("memref<{r}x{c}xi32>"), format!("memref<{n}xi32>"));
            let ld = format!("memref.load %arg0[{at}] : {a0}");
            let st = format!("memref.store %v, %arg2[%t] : {a2}");
            (a0, a2, ld, st)
        } else {
            let (a0, a2) = (format!("memref<{n}xi32>"), format!("memref<{r}x{c}xi32>"));
            let ld = format!("memref.load %arg0[%t] : {a0}");
            let st = format!("memref.store %v, %arg2[{at}] : {a2}");
            (a0, a2, ld, st)
        };
        self.fn_bodies.push(format!(
            "  func.func private @{name}(%arg0: {a0}, %i: index, %arg2: {a2}) {{
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %cn = arith.constant {n} : index
    scf.for %t = %c0 to %cn step %c1 {{
      %v = {ld}
      {st}
    }}
    return
  }}"
        ));
        name
    }

    /// Lib params that got both a row/column slice and a whole 1-D array in
    /// the last emission pass (see the slice adapter in `emit_call`).
    pub fn mixed_slice_params(&self) -> HashSet<(String, usize)> {
        self.slice_seen.intersection(&self.whole_seen).cloned().collect()
    }

    /// `@transpose_RxC(src: RxC, dst: CxR)`, emitted once per shape.
    fn transpose_helper(&mut self, r: i64, c: i64) -> String {
        let name = format!("transpose_{r}x{c}");
        let head = format!("func.func private @{name}(");
        if !self.fn_bodies.iter().any(|b| b.contains(&head)) {
            self.fn_bodies.push(format!(
                "  func.func private @{name}(%arg0: memref<{r}x{c}xi32>, %arg1: memref<{c}x{r}xi32>) {{
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %cr = arith.constant {r} : index
    %cc = arith.constant {c} : index
    scf.for %i = %c0 to %cr step %c1 {{
      scf.for %j = %c0 to %cc step %c1 {{
        %v = memref.load %arg0[%i, %j] : memref<{r}x{c}xi32>
        memref.store %v, %arg1[%j, %i] : memref<{c}x{r}xi32>
      }}
    }}
    return
  }}"
            ));
        }
        name
    }

    fn make_variant(&mut self, lib: &str, sig: &[SigE], as_value: bool) -> EResult<(String, bool)> {
        let (params, body) = match &self.libs_raw[lib] {
            Ast::Lambda(p, b) => (p.clone(), (**b).clone()),
            other => (Vec::new(), other.clone()),
        };
        let is_void = self.lib_info[lib].is_void;
        let n_prev = self
            .emitted_variants
            .keys()
            .filter(|(l, _, _)| l == lib)
            .count();
        let base_name = format!("fn_{}", &lib[1..]);
        let name = if n_prev == 0 {
            base_name
        } else {
            format!("{base_name}_v{n_prev}")
        };
        let ret_i32 = as_value || !is_void;

        if sig.len() != params.len() {
            return err(format!(
                "{lib}: call arity {} != params {}",
                sig.len(),
                params.len()
            ));
        }
        let mut arg_descs: Vec<Dr> = Vec::new();
        let mut env: Env = HashMap::new();
        let mut fem = FnEmitter::new();
        let mut ai = 0usize;
        for (p, s) in params.iter().zip(sig.iter()) {
            match s {
                SigE::Meta => continue,
                SigE::IvRef(ivn) => {
                    let d = new_d(INDEX, Vec::new(), None);
                    d.borrow_mut().pending_iv = Some(ivn.clone());
                    env.insert(p.clone(), d);
                    continue;
                }
                SigE::Mem(shape) | SigE::Trans(shape) => {
                    let d = new_d(MEMREF, shape.clone(), Some(format!("%arg{ai}")));
                    if matches!(s, SigE::Trans(_)) {
                        d.borrow_mut().transposed = true;
                    }
                    env.insert(p.clone(), d.clone());
                    arg_descs.push(d);
                    ai += 1;
                }
                SigE::Row(shape) | SigE::Col(shape) => {
                    let d = new_d(MEMREF, shape.clone(), Some(format!("%arg{ai}")));
                    let idx_ssa = format!("%arg{}", ai + 1);
                    d.borrow_mut().select = Some((
                        if matches!(s, SigE::Row(_)) { "row" } else { "col" },
                        idx_ssa.clone(),
                    ));
                    env.insert(p.clone(), d.clone());
                    arg_descs.push(d);
                    arg_descs.push(new_d(INDEX, Vec::new(), Some(idx_ssa)));
                    ai += 2;
                }
                SigE::Idx => {
                    let d = new_d(INDEX, Vec::new(), Some(format!("%arg{ai}")));
                    env.insert(p.clone(), d.clone());
                    arg_descs.push(d);
                    ai += 1;
                }
                SigE::I32V | SigE::Val => {
                    let d = new_d(I32, Vec::new(), Some(format!("%arg{ai}")));
                    env.insert(p.clone(), d.clone());
                    arg_descs.push(d);
                    ai += 1;
                }
            }
        }

        // register the variant before emitting the body (recursion guard)
        self.emitted_variants.insert(
            (lib.to_string(), sig.to_vec(), as_value),
            (name.clone(), ret_i32),
        );

        self.infer_local_shapes(&body);
        let items = body_items(&body);
        // for a value-returning variant, the result is the last pure expression
        let mut ret_idx: Option<usize> = None;
        if ret_i32 {
            for (i, it) in items.iter().enumerate().rev() {
                if !matches!(
                    it,
                    Ast::Return | Ast::Store(..) | Ast::For { .. } | Ast::If { .. }
                ) {
                    ret_idx = Some(i);
                    break;
                }
            }
        }
        let mut ret_val: Option<String> = None;
        for (i, item) in items.iter().enumerate() {
            if ret_idx == Some(i) {
                let (mut v, k) = self.eval(&mut fem, item, &mut env, None)?;
                if k == INDEX {
                    v = fem.cast(v, INDEX, I32);
                }
                ret_val = Some(v);
            } else {
                self.stmt(&mut fem, item, &mut env)?;
            }
        }
        if ret_i32 && ret_val.is_none() {
            self.warn(format!("{lib}: value variant has no pure result expr -> constant 0"));
            ret_val = Some(fem.cst(0, I32));
        }

        let params_str: Vec<String> = arg_descs
            .iter()
            .map(|d| {
                let db = d.borrow();
                format!("{}: {}", d_ssa(&db), mlir_type(&db))
            })
            .collect();
        let header = format!(
            "  func.func private @{name}({}){}",
            params_str.join(", "),
            if ret_i32 { " -> i32 {" } else { " {" }
        );
        let tail = if ret_i32 {
            format!("    return {} : i32", ret_val.unwrap())
        } else {
            "    return".to_string()
        };
        let body_txt: Vec<String> = fem.lines.iter().map(|l| format!("  {l}")).collect();
        self.fn_bodies
            .push(format!("{header}\n{}\n{tail}\n  }}", body_txt.join("\n")));
        Ok((name, ret_i32))
    }

    // ── inline expansion of a lib call
    fn inline_call(&self, lib: &str, args: &[Ast]) -> EResult<Ast> {
        let Some(f) = self.libs_raw.get(lib) else {
            return err(format!("inline_call: unknown lib {lib}"));
        };
        Ok(beta_reduce(Ast::Apply(Box::new(f.clone()), args.to_vec())))
    }

    /// Recursively replace calls to inlinable libs with their bodies.
    fn expand_inlines(&self, node: Ast) -> Ast {
        if let Ast::Apply(f, args) = &node {
            if let Ast::Var(name) = f.as_ref() {
                if self.libs_raw.contains_key(name) && self.should_inline(name) {
                    let expanded = self
                        .inline_call(name, args)
                        .expect("inline_call of known lib");
                    return self.expand_inlines(expanded);
                }
            }
        }
        map_children(node, &mut |c| self.expand_inlines(c))
    }

    /// Padding pre-pass: unify same-kind lib call sites that differ only in
    /// memref extents by padding the underlying buffers to per-dim max
    /// (mirrors the goal cpps' *_MAX arrays).
    fn compute_padding(&self, bodies: &[Ast]) -> HashMap<(usize, String), Vec<i64>> {
        // symbolic env per program: param/alloca name -> shape
        let mut prog_shapes: Vec<HashMap<String, Vec<i64>>> = Vec::new();
        for pi in 0..bodies.len() {
            let mut shapes: HashMap<String, Vec<i64>> = HashMap::new();
            if let Some(mfn) = self.matched_fn(pi) {
                let params: Vec<String> = match &self.programs[pi] {
                    Ast::Lambda(p, _) => p.clone(),
                    _ => Vec::new(),
                };
                let order = self.matched_order(pi);
                for (p, &ai) in params.iter().zip(order.iter()) {
                    if let Ty::Memref(dims, _) = &mfn.args[ai] {
                        shapes.insert(p.clone(), dims.clone());
                    }
                }
                for (aname, ty) in &mfn.allocas {
                    if let Ty::Memref(dims, _) = ty {
                        shapes.insert(format!("%{aname}_top_p{pi}"), dims.clone());
                    }
                }
            }
            prog_shapes.push(shapes);
        }

        // collect full-mem args per (lib, kinds-signature, position)
        type Site = HashMap<usize, (usize, String, Vec<i64>)>;
        let mut groups: HashMap<(String, Vec<PadKind>), Vec<Site>> = HashMap::new();
        for (pi, body) in bodies.iter().enumerate() {
            for n in walked(body) {
                let Ast::Apply(f, args) = n else { continue };
                let Ast::Var(lib) = f.as_ref() else { continue };
                if !self.libs_raw.contains_key(lib) || self.should_inline(lib) {
                    continue;
                }
                let mut kinds: Vec<PadKind> = Vec::new();
                let mut mems: Site = HashMap::new();
                for (pos, a) in args.iter().enumerate() {
                    match a {
                        Ast::Var(name) if prog_shapes[pi].contains_key(name) => {
                            let sh = prog_shapes[pi][name].clone();
                            kinds.push(PadKind::Mem(sh.len()));
                            mems.insert(pos, (pi, name.clone(), sh));
                        }
                        Ast::Var(name)
                            if name.starts_with("loop-")
                                || name.starts_with("i_tile")
                                || name.starts_with("inner_tiled")
                                || ARGMETA_FULL_RE.is_match(name) =>
                        {
                            kinds.push(PadKind::Meta);
                        }
                        Ast::Index(..) | Ast::Transpose(..) => kinds.push(PadKind::View),
                        _ => kinds.push(PadKind::Scalar),
                    }
                }
                groups.entry((lib.clone(), kinds)).or_default().push(mems);
            }
        }

        let mut pad: HashMap<(usize, String), Vec<i64>> = HashMap::new();
        for sites in groups.values() {
            if sites.len() < 2 {
                continue;
            }
            let positions: Vec<usize> = sites[0].keys().copied().collect();
            for pos in positions {
                let shapes: Vec<&Vec<i64>> = sites
                    .iter()
                    .filter_map(|s| s.get(&pos).map(|(_, _, sh)| sh))
                    .collect();
                let distinct: HashSet<&Vec<i64>> = shapes.iter().copied().collect();
                if distinct.len() <= 1 {
                    continue;
                }
                // elementwise max, truncated to the shortest rank (zip semantics)
                let minrank = shapes.iter().map(|s| s.len()).min().unwrap_or(0);
                let maxsh: Vec<i64> = (0..minrank)
                    .map(|i| shapes.iter().map(|s| s[i]).max().unwrap())
                    .collect();
                for s in sites {
                    if let Some((pi, name, _)) = s.get(&pos) {
                        let key = (*pi, name.clone());
                        let merged = match pad.get(&key) {
                            Some(prev) => prev
                                .iter()
                                .zip(maxsh.iter())
                                .map(|(a, b)| *a.max(b))
                                .collect(),
                            None => maxsh.clone(),
                        };
                        pad.insert(key, merged);
                    }
                }
            }
        }
        pad
    }

    // ── main entry
    pub fn emit_module(&mut self) -> Result<String, String> {
        self.emit_module_inner().map_err(|e| e.0)
    }

    fn emit_module_inner(&mut self) -> EResult<String> {
        let mut out: Vec<String> = vec!["module {".to_string()];
        let mut top_blocks: Vec<String> = Vec::new();
        let programs = self.programs.clone();
        let mut bodies: Vec<Ast> = Vec::new();
        for prog in &programs {
            let body = match prog {
                Ast::Lambda(_, b) => (**b).clone(),
                other => other.clone(),
            };
            bodies.push(self.expand_inlines(beta_reduce(body)));
        }
        let pad = self.compute_padding(&bodies);
        self.pad = pad.clone();
        for (pi, prog) in programs.iter().enumerate() {
            let params: Vec<String> = match prog {
                Ast::Lambda(p, _) => p.clone(),
                _ => Vec::new(),
            };
            let body = &bodies[pi];
            self.cur_prog = Some(pi);
            self.infer_local_shapes(body);

            let mut env: Env = HashMap::new();
            let mut arg_descs: Vec<Dr> = Vec::new();
            if let Some(mfn) = self.matched_fn(pi) {
                let order = self.matched_order(pi);
                let mut descs: Vec<Dr> = Vec::new();
                for (i, ty) in mfn.args.iter().enumerate() {
                    let ssa = format!("%arg{i}");
                    let d = match ty {
                        Ty::Memref(dims, _) => new_d(MEMREF, dims.clone(), Some(ssa)),
                        Ty::Int(_) => new_d(I32, Vec::new(), Some(ssa)),
                        _ => new_d(INDEX, Vec::new(), Some(ssa)),
                    };
                    descs.push(d);
                }
                arg_descs.extend(descs.iter().cloned());
                for (k, p) in params.iter().enumerate() {
                    let d = descs[order[k]].clone();
                    {
                        let mut db = d.borrow_mut();
                        if db.kind == MEMREF {
                            if let Some(sh) = pad.get(&(pi, p.clone())) {
                                db.shape = sh.clone();
                            }
                        }
                    }
                    env.insert(p.clone(), d);
                }
            } else {
                for (i, p) in params.iter().enumerate() {
                    let d = new_d(I32, Vec::new(), Some(format!("%arg{i}")));
                    env.insert(p.clone(), d.clone());
                    arg_descs.push(d);
                }
            }

            let mut fem = FnEmitter::new();
            for item in body_items(body) {
                self.stmt(&mut fem, item, &mut env)?;
            }
            let params_str: Vec<String> = arg_descs
                .iter()
                .map(|d| {
                    let db = d.borrow();
                    format!("{}: {}", d_ssa(&db), mlir_type(&db))
                })
                .collect();
            let header = format!(
                "  func.func @top_p{pi}({}) attributes {{llvm.linkage = #llvm.linkage<external>}} {{",
                params_str.join(", ")
            );
            let btxt: Vec<String> = fem.lines.iter().map(|l| format!("  {l}")).collect();
            top_blocks.push(format!("{header}\n{}\n    return\n  }}", btxt.join("\n")));
        }

        // ── dead libs: lost programs or dead private fns. The lmd records
        // sharing through them (user convention: DNN_Blocks l3 -> top_p1,
        // flow_gnn l0 -> dead private fn_0), so they must be emitted.
        let dead: Vec<String> = self
            .libs_raw
            .keys()
            .filter(|n| {
                self.call_count.get(*n).copied().unwrap_or(0) == 0 && !self.is_higher_order(n)
            })
            .cloned()
            .collect();
        let mut extra_top_idx = programs.len();
        let pre_opt = self.pre_opt.clone();
        for lib in dead {
            let (fn_params, fn_body) = match &self.libs_raw[&lib] {
                Ast::Lambda(p, b) => (p.clone(), (**b).clone()),
                other => (Vec::new(), other.clone()),
            };
            let sbody = self.scoring_body(&self.libs_raw[&lib].clone());
            let mut best: Option<(usize, usize)> = None;
            let mut best_score: Option<(i64, u8)> = None;
            let mut best_rev = false;
            let candidates = self.candidates.clone();
            for (fi, qi) in candidates {
                if self.used_candidates.contains(&(fi, qi)) {
                    continue;
                }
                let pfn = &pre_opt[fi].funcs[qi];
                if pfn.args.len() != fn_params.len() {
                    continue;
                }
                for rev in [false, true] {
                    let Some(score) = Self::match_score(&fn_params, &sbody, pfn, rev) else {
                        continue;
                    };
                    let score = (score, u8::from(rev));
                    if best_score.is_none() || score < best_score.unwrap() {
                        best = Some((fi, qi));
                        best_score = Some(score);
                        best_rev = rev;
                    }
                }
            }
            let Some((fi, qi)) = best else {
                self.warn(format!(
                    "dead lib {lib}: no type source, skipping (sharing may drop)"
                ));
                continue;
            };
            self.used_candidates.insert((fi, qi));
            let pfn = pre_opt[fi].funcs[qi].clone();
            let as_top = pfn.name.contains("top");
            let mut env: Env = HashMap::new();
            let mut arg_descs: Vec<Dr> = Vec::new();
            for (i, ty) in pfn.args.iter().enumerate() {
                let ssa = format!("%arg{i}");
                let d = match ty {
                    Ty::Memref(dims, _) => new_d(MEMREF, dims.clone(), Some(ssa)),
                    Ty::Int(_) => new_d(I32, Vec::new(), Some(ssa)),
                    _ => new_d(INDEX, Vec::new(), Some(ssa)),
                };
                arg_descs.push(d);
            }
            let n = pfn.args.len();
            for (k, p) in fn_params.iter().enumerate() {
                let d = if best_rev {
                    arg_descs[n - 1 - k].clone()
                } else {
                    arg_descs[k].clone()
                };
                env.insert(p.clone(), d);
            }
            let name = if as_top {
                let nm = format!("top_p{extra_top_idx}");
                extra_top_idx += 1;
                nm
            } else {
                format!("fn_{}", &lib[1..])
            };
            self.cur_prog = None;
            let mut fem = FnEmitter::new();
            let body = self.expand_inlines(beta_reduce(fn_body));
            for item in body_items(&body) {
                self.stmt(&mut fem, item, &mut env)?;
            }
            let params_str: Vec<String> = arg_descs
                .iter()
                .map(|d| {
                    let db = d.borrow();
                    format!("{}: {}", d_ssa(&db), mlir_type(&db))
                })
                .collect();
            let header = if as_top {
                format!(
                    "  func.func @{name}({}) attributes {{llvm.linkage = #llvm.linkage<external>}} {{",
                    params_str.join(", ")
                )
            } else {
                format!("  func.func private @{name}({}) {{", params_str.join(", "))
            };
            let btxt: Vec<String> = fem.lines.iter().map(|l| format!("  {l}")).collect();
            let block = format!("{header}\n{}\n    return\n  }}", btxt.join("\n"));
            if as_top {
                top_blocks.push(block);
            } else {
                self.fn_bodies.push(block);
            }
            if self.verbose {
                let kind = if as_top { "lost top" } else { "dead fn" };
                println!("  dead lib {lib} -> {name} ({kind}, from {})", pfn.name);
            }
        }

        out.extend(self.fn_bodies.iter().cloned());
        out.extend(top_blocks);
        out.push("}".to_string());
        Ok(out.join("\n") + "\n")
    }
}

/// Re-emit well-formed arch MLIR for a Lemonade group dir, from the printed
/// `.lmd` text.
///
/// Types come from scraping `pre_opt_mlir/*.mlir` unless
/// `LEMONADE_MLIR_FIXER_RECORDED=1` and the group has a
/// `intermediate_lmd/<leaf>_recorded.json` written by a pipeline run — the
/// text path cannot recover binder identities either way, so program matching
/// still falls back to scoring here.
pub fn fix_group(group_dir: &Path, verbose: bool) -> Result<String, String> {
    let leaf = group_dir
        .file_name()
        .and_then(|s| s.to_str())
        .ok_or_else(|| format!("bad group dir {}", group_dir.display()))?;
    let lmd_path = group_dir
        .join("intermediate_lmd")
        .join(format!("{leaf}_arch.lmd"));
    let text =
        fs::read_to_string(&lmd_path).map_err(|e| format!("{}: {e}", lmd_path.display()))?;
    let ast = parse_lmd(&text)?;

    let recorded = if std::env::var("LEMONADE_MLIR_FIXER_RECORDED").as_deref() == Ok("1") {
        let p = group_dir
            .join("intermediate_lmd")
            .join(format!("{leaf}_recorded.json"));
        fs::read_to_string(&p)
            .ok()
            .and_then(|t| serde_json::from_str::<Recorded>(&t).ok())
    } else {
        None
    };

    let verbose = verbose || std::env::var("LEMONADE_MLIR_FIXER_VERBOSE").as_deref() == Ok("1");
    emit_two_pass(|| ModuleEmitter::build(group_dir, ast.clone(), Vec::new(), recorded.as_ref(), verbose))
        .map(|(_, out)| out)
}

/// Emit once; if some library got both a row/column slice and a whole 1-D
/// array (`mixed_slice_params`), emit again from scratch with slice adapters
/// for exactly those parameters. Otherwise the first output stands.
fn emit_two_pass(
    build: impl Fn() -> Result<ModuleEmitter, String>,
) -> Result<(ModuleEmitter, String), String> {
    GENSYM.with(|g| g.set(0));
    let mut me = build()?;
    let out = me.emit_module()?;
    let mixed = me.mixed_slice_params();
    if mixed.is_empty() || std::env::var("LEMONADE_MLIR_FIXER_SLICES").as_deref() == Ok("variant") {
        return Ok((me, out));
    }
    GENSYM.with(|g| g.set(0));
    let mut me2 = build()?;
    me2.slice_adapt = mixed;
    let out2 = me2.emit_module()?;
    Ok((me2, out2))
}

// ─── RecExpr bridge (natural pipeline path) ─────────────────────────────────
//
// Converts the learned RecExpr directly into the fixer's `Ast`, producing the
// exact tree that `parse_lmd(Pretty(expr).to_string())` would: binder names
// are `x{depth}` / `f{depth}` (libs shift the depth), curried Calls flatten
// into one `Apply`, `LoadND`/`StoreND` become nested `Index` chains, and
// `ProgList`/`Block` both become `Block` — because that is what the printed
// text parses back to. Constructs the lmd tokenizer cannot represent (`~`,
// `<u`, `>u`, yielding loops, if-else) are errors here, mirroring the file
// path's failure on them.

use crate::lang::{MLIRLang, MLIROps};
use babble::ast_node::{AstNode, Expr as BExpr};
use babble::teachable::BindingExpr;
use egg::RecExpr;

/// Would `name` survive a print → tokenize round trip as a single Id token?
fn lmd_var_ok(name: &str) -> bool {
    let mut cs = name.chars();
    let ok = match cs.next() {
        Some('%') => {
            let rest: Vec<char> = cs.collect();
            !rest.is_empty() && rest.into_iter().all(is_id_char)
        }
        Some(c) if c.is_ascii_alphabetic() || c == '_' => cs.all(is_id_char),
        _ => false,
    };
    if !ok {
        return false;
    }
    // keyword tokens win over Id when followed by a non-word char (or EOF)
    for kw in ["lib", "in", "If", "Select"] {
        if let Some(rest) = name.strip_prefix(kw) {
            match rest.chars().next() {
                None => return false,
                Some(c) if !is_word(c) => return false,
                _ => {}
            }
        }
    }
    true
}

fn binop_str(op: MLIROps) -> Option<&'static str> {
    Some(match op {
        MLIROps::Add => "+",
        MLIROps::Sub => "-",
        MLIROps::Mult => "*",
        MLIROps::Div => "/",
        MLIROps::And => "&",
        MLIROps::Or => "|",
        MLIROps::LeftShift => "<<",
        MLIROps::CmpEq => "==",
        MLIROps::CmpNe => "!=",
        MLIROps::CmpSlt => "<s",
        MLIROps::CmpSle => "<=s",
        MLIROps::CmpSgt => ">s",
        MLIROps::CmpSge => ">=s",
        MLIROps::CmpUle => "<=u",
        MLIROps::CmpUge => ">=u",
        _ => return None,
    })
}

/// Conversion state: the binder stack the printer would have built, plus the
/// de Bruijn payload observed for each binder (which the printed text drops).
#[derive(Default)]
struct Bridge {
    b: Vec<String>,
    meta: Vec<Option<(String, usize)>>,
    /// (structural key of a lambda, metadata of its params), one entry per
    /// lambda closed — programs are picked out of this by key
    harvest: Vec<(String, Vec<Option<(String, usize)>>)>,
}

fn conv(expr: &BExpr<MLIRLang>, b: &mut Vec<String>) -> Result<Ast, String> {
    Bridge::default().conv(expr, b)
}

impl Bridge {
    fn conv(&mut self, expr: &BExpr<MLIRLang>, b: &mut Vec<String>) -> Result<Ast, String> {
    let bx = Box::new;
    if let Some(be) = expr.0.as_binding_expr() {
        return match be {
            BindingExpr::Lambda(_, body0) => {
                let mut params = Vec::new();
                let mut body = body0;
                let base = b.len();
                loop {
                    let name = format!("x{}", b.len());
                    b.push(name.clone());
                    self.meta.push(None);
                    params.push(name);
                    match body.0.as_binding_expr() {
                        Some(BindingExpr::Lambda(_, inner)) => body = inner,
                        _ => break,
                    }
                }
                let r = self.conv(body, b);
                let metas: Vec<Option<(String, usize)>> = self.meta[base..].to_vec();
                for _ in 0..params.len() {
                    b.pop();
                    self.meta.pop();
                }
                let lam = Ast::Lambda(params, bx(r?));
                self.harvest.push((ast_key(&lam), metas));
                Ok(lam)
            }
            BindingExpr::Apply(fun, arg) => {
                // the left spine of curried Calls prints flat: `f a b c`
                let mut rev_args = vec![arg];
                let mut f = fun;
                while let Some(BindingExpr::Apply(f2, a2)) = f.0.as_binding_expr() {
                    rev_args.push(a2);
                    f = f2;
                }
                let head = self.conv(f, b)?;
                let mut args = Vec::with_capacity(rev_args.len());
                for a in rev_args.into_iter().rev() {
                    args.push(self.conv(a, b)?);
                }
                Ok(Ast::Apply(bx(head), args))
            }
            BindingExpr::Var(index) => {
                let pos = b
                    .len()
                    .checked_sub(1 + index.arg_pos)
                    .ok_or_else(|| format!("unbound de Bruijn var ${}", index.arg_pos))?;
                // the binder learns which source argument it stands for; the
                // printed .lmd keeps only the name, which is why the text
                // path has to guess this back
                let seen = (index.lib_name.to_string(), index.arg_pos);
                match &self.meta[pos] {
                    Some(prev) if *prev != seen => {
                        return Err(format!(
                            "binder {} bound to both {prev:?} and {seen:?}",
                            b[pos]
                        ))
                    }
                    _ => self.meta[pos] = Some(seen),
                }
                Ok(Ast::Var(b[pos].clone()))
            }
            BindingExpr::Lib(ix, def, body) => {
                b.push(format!("f{}", b.len()));
                self.meta.push(None);
                let func = self.conv(def, b);
                let rest = self.conv(body, b);
                b.pop();
                self.meta.pop();
                let func = func?;
                if !matches!(func, Ast::Lambda(..)) {
                    return Err(format!("lib {ix} bound to non-lambda"));
                }
                Ok(Ast::Lib {
                    name: format!("{ix}"),
                    func: bx(func),
                    rest: bx(rest?),
                })
            }
            BindingExpr::LibVar(ix) => Ok(Ast::Var(format!("{ix}"))),
        };
    }

    let op = expr.0.operation().get_op();
    let args = expr.0.args();
    match op {
        MLIROps::Constant(v) => Ok(Ast::Num(i64::from(v))),
        MLIROps::Variable(s) => {
            let name = s.to_string();
            if lmd_var_ok(&name) {
                Ok(Ast::Var(name))
            } else {
                Err(format!("variable {name:?} does not tokenize as an lmd Id"))
            }
        }
        MLIROps::Neg => Ok(Ast::Neg(bx(self.conv(&args[0], b)?))),
        MLIROps::Select => Ok(Ast::Select(bx(self.conv(&args[0], b)?), bx(self.conv(&args[1], b)?), bx(self.conv(&args[2], b)?))),
        MLIROps::Transpose => Ok(Ast::Transpose(bx(self.conv(&args[0], b)?))),
        MLIROps::Load | MLIROps::Load2D | MLIROps::Load3D | MLIROps::Load4D => {
            let mut e = self.conv(&args[0], b)?;
            for i in 1..args.len() {
                e = Ast::Index(bx(e), bx(self.conv(&args[i], b)?));
            }
            Ok(e)
        }
        MLIROps::Store | MLIROps::Store2D | MLIROps::Store3D | MLIROps::Store4D => {
            let mut e = self.conv(&args[0], b)?;
            for i in 1..args.len() - 1 {
                e = Ast::Index(bx(e), bx(self.conv(&args[i], b)?));
            }
            let val = self.conv(&args[args.len() - 1], b)?;
            Ok(Ast::Store(bx(e), bx(val)))
        }
        MLIROps::ForLoop => Ok(Ast::For {
            loopname: bx(self.conv(&args[0], b)?),
            iv: bx(self.conv(&args[1], b)?),
            lo: bx(self.conv(&args[2], b)?),
            hi: bx(self.conv(&args[3], b)?),
            step: bx(self.conv(&args[4], b)?),
            body: bx(self.conv(&args[5], b)?),
        }),
        MLIROps::IfThen => Ok(Ast::If {
            cond: bx(self.conv(&args[0], b)?),
            body: bx(self.conv(&args[1], b)?),
        }),
        MLIROps::Block | MLIROps::ProgList => {
            let mut items = Vec::with_capacity(args.len());
            for i in 0..args.len() {
                items.push(self.conv(&args[i], b)?);
            }
            Ok(Ast::Block(items))
        }
        MLIROps::FReturn => match args.len() {
            0 => Ok(Ast::Return),
            // `Return(x)` tokenizes as Id "Return" applied to (x)
            1 => Ok(Ast::Apply(bx(Ast::Var("Return".into())), vec![self.conv(&args[0], b)?])),
            n => Err(format!("{n}-value Return is not representable in lmd")),
        },
        op @ (MLIROps::Add
        | MLIROps::Sub
        | MLIROps::Mult
        | MLIROps::Div
        | MLIROps::And
        | MLIROps::Or
        | MLIROps::LeftShift
        | MLIROps::CmpEq
        | MLIROps::CmpNe
        | MLIROps::CmpSlt
        | MLIROps::CmpSle
        | MLIROps::CmpSgt
        | MLIROps::CmpSge
        | MLIROps::CmpUle
        | MLIROps::CmpUge) => {
            let s = binop_str(op).expect("binop arm");
            Ok(Ast::BinOp(s.to_string(), bx(self.conv(&args[0], b)?), bx(self.conv(&args[1], b)?)))
        }
        MLIROps::Not
        | MLIROps::CmpUlt
        | MLIROps::CmpUgt
        | MLIROps::YieldForLoop
        | MLIROps::IfThenElse
        | MLIROps::YieldingIfThen
        | MLIROps::YieldingIfThenElse => {
            Err(format!("op {op:?} has no lmd-tokenizable printed form"))
        }
        MLIROps::Call | MLIROps::FDef(_) | MLIROps::Lib(_) | MLIROps::LibVar(_) | MLIROps::DBVar(_) => {
            unreachable!("binding expr handled above")
        }
    }
    }
}

/// Convert the learned RecExpr into the fixer's lmd AST, keeping the binder
/// metadata that printing to text would discard.
pub fn recexpr_to_ast_with_meta(
    recexpr: &RecExpr<AstNode<MLIRLang>>,
) -> Result<(Ast, Vec<(String, Vec<Option<(String, usize)>>)>), String> {
    let expr = BExpr::from(recexpr.clone());
    let mut br = Bridge::default();
    let ast = br.conv(&expr, &mut Vec::new())?;
    Ok((ast, br.harvest))
}

/// Convert the learned RecExpr into the fixer's lmd AST.
pub fn recexpr_to_ast(recexpr: &RecExpr<AstNode<MLIRLang>>) -> Result<Ast, String> {
    Ok(recexpr_to_ast_with_meta(recexpr)?.0)
}

/// Re-emit well-formed arch MLIR from the in-memory learned RecExpr and the
/// facts recorded when the pre_opt MLIR was lowered — the natural pipeline
/// path (no .lmd text re-parsing, no type scraping, no binder-order guessing).
///
/// With `LEMONADE_MLIR_FIXER_VALIDATE=1` the old path (printed .lmd + scraped
/// types + scored program matching) is run too and the two outputs must match
/// byte-for-byte — the guardrail while inputs are still lossy.
pub fn fix_group_from_recexpr(
    group_dir: &Path,
    recexpr: &RecExpr<AstNode<MLIRLang>>,
    recorded: Option<&Recorded>,
    verbose: bool,
) -> Result<String, String> {
    let (ast, meta) = recexpr_to_ast_with_meta(recexpr)?;
    let verbose = verbose || std::env::var("LEMONADE_MLIR_FIXER_VERBOSE").as_deref() == Ok("1");
    let (me, out) =
        emit_two_pass(|| ModuleEmitter::build(group_dir, ast.clone(), meta.clone(), recorded, verbose))?;
    let (bound, total) = me.recorded_stats;
    let mode = std::env::var("LEMONADE_MLIR_FIXER_VALIDATE").unwrap_or_default();
    if mode == "1" || mode == "warn" {
        eprintln!("[validate] {bound}/{total} programs bound from recorded facts");
        match fix_group(group_dir, false) {
            Ok(file_out) if file_out == out => {
                eprintln!("[validate] recorded/recexpr output == scraped/.lmd output");
            }
            Ok(file_out) => {
                // keep both for inspection; the scraped path is the old
                // behaviour, the recorded path is what the facts say
                if let Some(leaf) = group_dir.file_name().and_then(|s| s.to_str()) {
                    let d = group_dir.join("intermediate_lmd");
                    let _ = fs::write(d.join(format!("{leaf}_recorded.debug.mlir")), &out);
                    let _ = fs::write(d.join(format!("{leaf}_scraped.debug.mlir")), &file_out);
                }
                if mode == "1" {
                    return Err("recorded/recexpr output differs from scraped/.lmd output".into());
                }
                eprintln!("[validate] recorded/recexpr output DIFFERS from scraped/.lmd output");
            }
            Err(e) => eprintln!("[validate] scraped/.lmd path failed ({e}); recorded path succeeded"),
        }
    }
    Ok(out)
}
