// SPDX-License-Identifier: Apache-2.0
//! Linter slice 1 (docs/TOOLING.md): `nirmal lint` warnings W001–W004.
//! Warnings, never errors: a lint-clean program and a warned program
//! compile identically. Every rule is fail-closed — when a span or a
//! fact is not certain, the rule stays silent instead of guessing,
//! so a warning is always a real finding (no false positives by
//! design; a missed warning is acceptable, a wrong one is not).
//! Codes are stable like the E-codes in docs/DIAGNOSTICS.md: a code
//! never changes meaning and is never reused.
use crate::parser::{Expr, Function, Module, Stmt};
use std::collections::HashSet;

/// One lint warning: stable W-code + Punjabi hint + byte span +
/// message (English detail first for searchability, Punjabi after,
/// matching the checker's message style).
#[derive(Debug, PartialEq, Eq)]
pub struct Lint {
    pub code: &'static str,
    pub byte: usize,
    pub message: String,
    pub hint: &'static str,
}

/// Names read anywhere inside an expression. Assignment targets are
/// writes, not reads, and are collected separately by the caller.
fn reads_expr(expr: &Expr, reads: &mut HashSet<String>, calls: &mut HashSet<String>) {
    match expr {
        Expr::Name(name, _) => {
            reads.insert(name.clone());
        }
        Expr::Borrow(name, _, _) => {
            reads.insert(name.clone());
        }
        Expr::Index(name, index, _) => {
            reads.insert(name.clone());
            reads_expr(index, reads, calls);
        }
        Expr::Call(name, args, _) => {
            calls.insert(name.clone());
            for arg in args {
                reads_expr(arg, reads, calls);
            }
        }
        Expr::QualifiedCall(_, name, args, _) => {
            calls.insert(name.clone());
            for arg in args {
                reads_expr(arg, reads, calls);
            }
        }
        Expr::ClosurePair(worker, captures, _) => {
            calls.insert(worker.clone());
            for capture in captures {
                reads_expr(capture, reads, calls);
            }
        }
        Expr::StructLit(_, fields) => {
            for (_, value) in fields {
                reads_expr(value, reads, calls);
            }
        }
        Expr::Variant(_, _, payload) => {
            if let Some(payload) = payload {
                reads_expr(payload, reads, calls);
            }
        }
        Expr::Field(inner, _) | Expr::Unary(_, inner) => reads_expr(inner, reads, calls),
        Expr::Binary(_, left, right) => {
            reads_expr(left, reads, calls);
            reads_expr(right, reads, calls);
        }
        _ => {}
    }
}

fn reads_stmt(stmt: &Stmt, reads: &mut HashSet<String>, calls: &mut HashSet<String>) {
    match stmt {
        Stmt::Bind(_, _, _, value, _) => reads_expr(value, reads, calls),
        Stmt::Assign(_, value, _) => reads_expr(value, reads, calls),
        // Writing through a pointer/reference reads the pointer.
        Stmt::DerefAssign(name, value) => {
            reads.insert(name.clone());
            reads_expr(value, reads, calls);
        }
        Stmt::Store(_, index, value, _) => {
            reads_expr(index, reads, calls);
            reads_expr(value, reads, calls);
        }
        Stmt::Return(value, _) => {
            if let Some(value) = value {
                reads_expr(value, reads, calls);
            }
        }
        Stmt::If(cond, then, otherwise) => {
            reads_expr(cond, reads, calls);
            for stmt in then.iter().chain(otherwise) {
                reads_stmt(stmt, reads, calls);
            }
        }
        Stmt::While(cond, body) => {
            reads_expr(cond, reads, calls);
            for stmt in body {
                reads_stmt(stmt, reads, calls);
            }
        }
        Stmt::Eval(expr) => reads_expr(expr, reads, calls),
        Stmt::Unsafe(body) => {
            for stmt in body {
                reads_stmt(stmt, reads, calls);
            }
        }
        Stmt::FieldAssign(name, _, value) => {
            reads.insert(name.clone());
            reads_expr(value, reads, calls);
        }
        Stmt::Match(scrutinee, arms) => {
            reads_expr(scrutinee, reads, calls);
            for (_, _, body) in arms {
                for stmt in body {
                    reads_stmt(stmt, reads, calls);
                }
            }
        }
        Stmt::Break | Stmt::Continue => {}
    }
}

/// W002: `x < x` / `x > x` is false for every value, floats and NaN
/// included. `x == x` / `x != x` are deliberately not linted: they
/// are the NaN test for floats, so warning would be a false positive.
fn lint_expr(expr: &Expr, out: &mut Vec<Lint>) {
    match expr {
        Expr::Binary(op, left, right) => {
            if matches!(op.as_str(), "<" | ">") {
                if let (Expr::Name(a, span), Expr::Name(b, _)) = (&**left, &**right) {
                    if a == b {
                        out.push(Lint {
                            code: "W002",
                            byte: *span,
                            message: format!(
                                "self-comparison '{a} {op} {a}' is always false। \
                                 ਇੱਕੋ ਚੀਜ਼ ਆਪਣੇ ਆਪ ਤੋਂ ਛੋਟੀ/ਵੱਡੀ ਨਹੀਂ ਹੁੰਦੀ।"
                            ),
                            hint: "ਦੋਵੇਂ ਪਾਸੇ ਇੱਕੋ ਨਾਂ ਹੈ — ਸ਼ਾਇਦ ਇੱਕ ਪਾਸੇ ਕੋਈ ਹੋਰ ਨਾਂ ਹੋਣਾ ਸੀ।",
                        });
                    }
                }
            }
            lint_expr(left, out);
            lint_expr(right, out);
        }
        Expr::Call(_, args, _) | Expr::QualifiedCall(_, _, args, _) => {
            for arg in args {
                lint_expr(arg, out);
            }
        }
        Expr::ClosurePair(_, captures, _) => {
            for capture in captures {
                lint_expr(capture, out);
            }
        }
        Expr::StructLit(_, fields) => {
            for (_, value) in fields {
                lint_expr(value, out);
            }
        }
        Expr::Variant(_, _, payload) => {
            if let Some(payload) = payload {
                lint_expr(payload, out);
            }
        }
        Expr::Index(_, index, _) => lint_expr(index, out),
        Expr::Field(inner, _) | Expr::Unary(_, inner) => lint_expr(inner, out),
        _ => {}
    }
}

fn lint_block(body: &[Stmt], binds: &mut Vec<(String, usize)>, out: &mut Vec<Lint>) {
    for stmt in body {
        lint_stmt(stmt, binds, out);
    }
}

fn lint_stmt(stmt: &Stmt, binds: &mut Vec<(String, usize)>, out: &mut Vec<Lint>) {
    match stmt {
        Stmt::Bind(_, name, _, value, span) => {
            binds.push((name.clone(), *span));
            lint_expr(value, out);
        }
        Stmt::Assign(name, value, span) => {
            // W003: `x = x;` changes nothing.
            if let Expr::Name(other, _) = value {
                if other == name {
                    out.push(Lint {
                        code: "W003",
                        byte: *span,
                        message: format!(
                            "self-assignment '{name} = {name}' does nothing। \
                             ਇੱਕੋ ਮੁੱਲ ਮੁੜ ਰੱਖਣ ਨਾਲ ਕੁਝ ਨਹੀਂ ਬਦਲਦਾ।"
                        ),
                        hint: "ਇਹ ਲਾਈਨ ਹਟਾਓ, ਜਾਂ ਸੱਜੇ ਪਾਸੇ ਸਹੀ ਮੁੱਲ ਲਿਖੋ।",
                    });
                }
            }
            lint_expr(value, out);
        }
        Stmt::DerefAssign(_, value) | Stmt::FieldAssign(_, _, value) => lint_expr(value, out),
        Stmt::Store(_, index, value, _) => {
            lint_expr(index, out);
            lint_expr(value, out);
        }
        Stmt::Return(value, _) => {
            if let Some(value) = value {
                lint_expr(value, out);
            }
        }
        Stmt::If(cond, then, otherwise) => {
            lint_expr(cond, out);
            lint_block(then, binds, out);
            lint_block(otherwise, binds, out);
        }
        Stmt::While(cond, body) => {
            lint_expr(cond, out);
            lint_block(body, binds, out);
        }
        Stmt::Eval(expr) => lint_expr(expr, out),
        Stmt::Unsafe(body) => lint_block(body, binds, out),
        Stmt::Match(scrutinee, arms) => {
            lint_expr(scrutinee, out);
            for (_, _, body) in arms {
                lint_block(body, binds, out);
            }
        }
        Stmt::Break | Stmt::Continue => {}
    }
}

fn lint_function(function: &Function, out: &mut Vec<Lint>) {
    let mut reads = HashSet::new();
    let mut calls = HashSet::new();
    for stmt in &function.body {
        reads_stmt(stmt, &mut reads, &mut calls);
    }
    let mut binds = Vec::new();
    lint_block(&function.body, &mut binds, out);
    // W001: a ਰੱਖ/ਬਦਲ binding that is never read. Shadowing is an
    // error (E107), so a name read anywhere in the function can only
    // be this binding or a same-named binding in a disjoint scope —
    // the latter only ever hides a warning, never invents one.
    // `_`-prefixed names are the deliberate "unused on purpose" mark.
    for (name, span) in binds {
        if !name.starts_with('_') && !reads.contains(&name) {
            out.push(Lint {
                code: "W001",
                byte: span,
                message: format!(
                    "unused local '{name}' is never read। \
                     '{name}' ਬਣਾਇਆ ਪਰ ਕਿਤੇ ਵਰਤਿਆ ਨਹੀਂ।"
                ),
                hint: "ਇਸਨੂੰ ਹਟਾਓ, ਵਰਤੋ, ਜਾਂ ਜਾਣ-ਬੁੱਝ ਕੇ ਰੱਖਣਾ ਹੈ ਤਾਂ ਨਾਂ '_' ਨਾਲ ਸ਼ੁਰੂ ਕਰੋ।",
            });
        }
    }
}

/// Byte offset of a function declaration's name in the source, for
/// W004 (the AST carries no declaration span). Only a `ਕੰਮ` keyword
/// directly before the name counts; anything else stays silent.
fn declaration_byte(source: &str, name: &str) -> Option<usize> {
    let mut from = 0;
    while let Some(found) = source[from..].find(name) {
        let byte = from + found;
        let before = source[..byte].trim_end();
        if before.ends_with("ਕੰਮ") {
            return Some(byte);
        }
        from = byte + name.len();
    }
    None
}

/// Unreachable code is not a lint: the checker already rejects it
/// as error E119, so a warning for it could never fire.
///
/// Lint one parsed module. `dead_functions` enables W004 and must
/// only be set when this module is the whole program (single input,
/// no imports): a private function in one file of a multi-file
/// program may be called from a sibling file of the same module,
/// and the LSP's single open document cannot prove otherwise.
pub fn lint_module(
    module: &Module,
    source: &str,
    dead_functions: bool,
    entry: Option<&str>,
) -> Vec<Lint> {
    let mut out = Vec::new();
    for function in &module.functions {
        lint_function(function, &mut out);
    }
    if dead_functions {
        let mut reads = HashSet::new();
        let mut calls = HashSet::new();
        for function in &module.functions {
            for stmt in &function.body {
                reads_stmt(stmt, &mut reads, &mut calls);
            }
        }
        for function in &module.functions {
            // Entry, public, extern, interrupt and destructor
            // functions are called from outside this file's text.
            if function.public
                || function.extern_decl
                || function.interrupt
                || function.drop_for.is_some()
                || function.name == "ਮੁੱਖ"
                || entry == Some(function.name.as_str())
                || calls.contains(&function.name)
                || reads.contains(&function.name)
            {
                continue;
            }
            if let Some(byte) = declaration_byte(source, &function.name) {
                out.push(Lint {
                    code: "W004",
                    byte,
                    message: format!(
                        "unused private function '{}' is never called। \
                         ਇਹ ਕੰਮ ਕਿਤੇ ਵਰਤਿਆ ਨਹੀਂ ਜਾਂਦਾ।",
                        function.name
                    ),
                    hint: "ਇਸਨੂੰ ਹਟਾਓ, ਵਰਤੋ, ਜਾਂ ਬਾਹਰੋਂ ਵਰਤਣਾ ਹੈ ਤਾਂ ਜਨਤਕ ਬਣਾਓ।",
                });
            }
        }
    }
    out.sort_by_key(|lint| (lint.byte, lint.code));
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parser::parse_module;

    fn codes(source: &str, dead: bool) -> Vec<&'static str> {
        let module = parse_module(source).expect("parse");
        lint_module(&module, source, dead, None)
            .iter()
            .map(|lint| lint.code)
            .collect()
    }

    #[test]
    fn unused_local_warns_and_underscore_silences() {
        assert_eq!(
            codes("ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ x = 1; ਵਾਪਸ 42; }", false),
            ["W001"]
        );
        assert_eq!(
            codes("ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ _x = 1; ਵਾਪਸ 42; }", false),
            Vec::<&str>::new()
        );
        assert_eq!(
            codes("ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ x = 41; ਵਾਪਸ x + 1; }", false),
            Vec::<&str>::new()
        );
        // Assigned but never read is still unused.
        assert_eq!(
            codes("ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ x = 1; x = 2; ਵਾਪਸ 42; }", false),
            ["W001"]
        );
    }

    #[test]
    fn self_comparison_and_self_assignment_warn() {
        assert_eq!(
            codes(
                "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ x = 1; ਜੇ x < x { ਵਾਪਸ 1; } ਵਾਪਸ 42; }",
                false
            ),
            ["W002"]
        );
        // x == x is the float NaN test: never linted.
        assert_eq!(
            codes(
                "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ x = 1; ਜੇ x == x { ਵਾਪਸ 42; } ਵਾਪਸ 1; }",
                false
            ),
            Vec::<&str>::new()
        );
        assert_eq!(
            codes("ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ x = 42; x = x; ਵਾਪਸ x; }", false),
            ["W003"]
        );
    }

    #[test]
    fn dead_private_function_warns_only_when_whole_program() {
        let source = "ਕੰਮ ਮਦਦ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 1; } \
                      ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 42; }";
        assert_eq!(codes(source, true), ["W004"]);
        assert_eq!(codes(source, false), Vec::<&str>::new());
        let used = "ਕੰਮ ਮਦਦ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 41; } \
                    ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਮਦਦ() + 1; }";
        assert_eq!(codes(used, true), Vec::<&str>::new());
        let public = "ਜਨਤਕ ਕੰਮ ਮਦਦ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 1; } \
                      ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 42; }";
        assert_eq!(codes(public, true), Vec::<&str>::new());
    }

    #[test]
    fn clean_program_is_silent() {
        assert_eq!(
            codes(
                "ਕੰਮ ਜੋੜ(ਅ: ਪੂਰਨ੩੨, ਬ: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਅ + ਬ; } \
                 ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ ਨਤੀਜਾ = ਜੋੜ(40, 2); ਵਾਪਸ ਨਤੀਜਾ; }",
                true
            ),
            Vec::<&str>::new()
        );
    }
}
