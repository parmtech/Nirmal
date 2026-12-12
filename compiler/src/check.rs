// SPDX-License-Identifier: Apache-2.0
//! Static checks for the single-module integer, bool, text and unit subset.
use crate::parser::{valid_storage_name, Expr, Function, Stmt, Storage, Ty};
use std::collections::{HashMap, HashSet};

/// Bound the total data reserved for zeroed arrays to 256 KiB per module.
pub const MAX_STORAGE_CELLS: usize = 65_536;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Builtin {
    Byte,
    Length,
    Write,
    Read,
}

/// The checker and code generator must agree on which calls are intrinsic.
/// A two-argument ਬਾਈਟ with a text first argument keeps its original meaning
/// even when a user has declared a numeric function of the same name.
pub(crate) fn builtin(name: &str, args: &[Ty], declared: bool) -> Option<Builtin> {
    match name {
        "ਬਾਈਟ" if !declared || matches!(args, [Ty::Text, _]) => Some(Builtin::Byte),
        "ਲੰਬਾਈ" if !declared => Some(Builtin::Length),
        "ਲਿਖੋ" if !declared => Some(Builtin::Write),
        "ਪੜ੍ਹੋ" if !declared => Some(Builtin::Read),
        _ => None,
    }
}

/// ਜਾਂਚਬਦਲੀ (alias ਪਰਖਬਦਲੀ) is the checked-conversion intrinsic. The
/// spelling is PROPOSED (the v0.3 spec leaves conversion spellings to an
/// RFC); both spellings resolve to one canonical meaning, per the dialect
/// alias layer. The target type comes from context (annotation,
/// assignment, return, argument, operand) and is never guessed: without
/// context the call is rejected. Failure traps, like safe overflow,
/// until ਨਤੀਜਾ (Result, v0.5) can carry it as a value.
pub(crate) fn is_checked_conversion(name: &str) -> bool {
    matches!(name, "ਜਾਂਚਬਦਲੀ" | "ਪਰਖਬਦਲੀ")
}

/// Allowed ਜਾਂਚਬਦਲੀ pairs. Float-to-int rejects NaN, infinity and
/// out-of-range values and truncates toward zero (v0.3-15). Int-to-ਅੱਖਰ
/// rejects surrogates and values above U+10FFFF (v0.3-14).
pub(crate) fn conversion_allowed(from: Ty, to: Ty) -> bool {
    (from.is_float() && (to.is_int() || to.is_float()))
        || (from.is_int() && (to.is_float() || to == Ty::Char))
        || (from == Ty::Char && to.is_int())
}

impl Builtin {
    pub(crate) fn signature(self) -> (&'static [(&'static str, Ty)], Ty) {
        match self {
            Self::Byte => (&[("text", Ty::Text), ("index", Ty::I32)], Ty::I32),
            Self::Length | Self::Write => (&[("text", Ty::Text)], Ty::I32),
            Self::Read => (&[], Ty::Text),
        }
    }
}

/// Collect signatures before checking bodies so forward and recursive calls work.
pub fn check(functions: &[Function]) -> Result<(), String> {
    check_module(functions, &[])
}

/// Check explicit single-core storage and the functions that can use it.
pub fn check_module(functions: &[Function], storage: &[Storage]) -> Result<(), String> {
    let mut arrays = HashSet::new();
    let mut remaining = MAX_STORAGE_CELLS;
    for array in storage {
        if !valid_storage_name(&array.name) {
            return Err(format!("invalid storage name '{}'", array.name));
        }
        if !arrays.insert(array.name.as_str()) {
            return Err(format!("duplicate storage '{}'", array.name));
        }
        if array.len == 0 || array.len > remaining {
            return Err(format!(
                "invalid storage length for '{}': expected 1..={MAX_STORAGE_CELLS} cells, {remaining} remaining",
                array.name
            ));
        }
        remaining -= array.len;
    }
    let mut signatures = HashMap::new();
    for f in functions {
        if arrays.contains(f.name.as_str()) {
            return Err(format!("function '{}' conflicts with storage", f.name));
        }
        if signatures.insert(f.name.as_str(), f).is_some() {
            return Err(format!("duplicate function '{}'", f.name));
        }
    }
    for f in functions {
        let mut body = Body {
            signatures: &signatures,
            arrays: &arrays,
            locals: HashMap::new(),
            result: f.result,
        };
        body.check_function(f)
            .map_err(|msg| format!("in function '{}': {msg}", f.name))?;
    }
    Ok(())
}

/// Resolve the host or freestanding wrapper's entry in a checked module.
pub fn entry_index(functions: &[Function], name: &str) -> Result<usize, String> {
    let index = functions
        .iter()
        .position(|f| f.name == name)
        .ok_or_else(|| format!("unknown entry function '{name}'"))?;
    let f = &functions[index];
    if !f.params.is_empty() || f.result != Ty::I32 {
        return Err(format!("entry must have signature ਕੰਮ {name}() -> ਪੂਰਨ੩੨"));
    }
    Ok(index)
}

struct Binding {
    ty: Ty,
    mutable: bool,
}

struct Body<'a> {
    signatures: &'a HashMap<&'a str, &'a Function>,
    arrays: &'a HashSet<&'a str>,
    locals: HashMap<&'a str, Binding>,
    result: Ty,
}

fn spelling(ty: Ty) -> &'static str {
    ty.spelling()
}

fn expect(what: &str, expected: Ty, actual: Ty) -> Result<(), String> {
    expect_span(what, expected, actual, 0)
}

fn expect_span(what: &str, expected: Ty, actual: Ty, span: usize) -> Result<(), String> {
    if expected != actual {
        let at = if span > 0 {
            format!(" at byte {span}")
        } else {
            String::new()
        };
        return Err(format!(
            "type mismatch for {what}: expected {}, found {}{at}। ਇੱਥੇ ਕਿਸਮ ਮੇਲ ਨਹੀਂ ਖਾਂਦੀ।",
            spelling(expected),
            spelling(actual)
        ));
    }
    Ok(())
}

fn check_args<'a>(
    name: &str,
    span: usize,
    params: impl ExactSizeIterator<Item = (&'a str, Ty)>,
    args: &[Ty],
) -> Result<(), String> {
    if params.len() != args.len() {
        return Err(format!(
            "wrong argument count for '{name}': expected {}, found {} at byte {span}",
            params.len(),
            args.len()
        ));
    }
    for ((param, ty), &arg) in params.zip(args) {
        expect_span(param, ty, arg, span).map_err(|msg| format!("call to '{name}': {msg}"))?;
    }
    Ok(())
}

impl<'a> Body<'a> {
    fn check_function(&mut self, f: &'a Function) -> Result<(), String> {
        for (name, ty) in &f.params {
            self.declare(name, *ty, false, 0)?;
        }
        let stops = self.block(&f.body, false)?;
        if !stops && self.result != Ty::Unit {
            return Err(format!(
                "missing return of type {}। ਹਰ ਰਾਹ ਉੱਤੇ ਵਾਪਸ ਨਾਲ ਜਵਾਬ ਦਿਓ।",
                spelling(self.result)
            ));
        }
        Ok(())
    }

    fn declare(&mut self, name: &'a str, ty: Ty, mutable: bool, span: usize) -> Result<(), String> {
        if self.arrays.contains(name) {
            return Err(format!("local '{name}' shadows storage at byte {span}"));
        }
        if ty == Ty::Unit {
            return Err(format!("'{name}' cannot have unit type ਖਾਲੀ at byte {span}"));
        }
        if self.locals.insert(name, Binding { ty, mutable }).is_some() {
            return Err(format!("duplicate or shadowed local '{name}' at byte {span}"));
        }
        Ok(())
    }

    fn lookup(&self, name: &str, span: usize) -> Result<&Binding, String> {
        if self.arrays.contains(name) {
            return Err(format!("storage '{name}' requires an index at byte {span}"));
        }
        self.locals
            .get(name)
            .ok_or_else(|| format!("unknown local '{name}' at byte {span}"))
    }

    fn index(&self, name: &str, index: &Expr, span: usize) -> Result<(), String> {
        if !self.arrays.contains(name) {
            return Err(format!("unknown storage '{name}' at byte {span}"));
        }
        // Even constant indices use the same runtime bounds guard as variables.
        expect_span(
            "storage index",
            Ty::I32,
            self.expr_ctx(index, Some(Ty::I32))?,
            span,
        )
    }

    // True if execution cannot fall through to the next statement.
    // A loop might never execute, so only a fully terminating if or a direct
    // control transfer guarantees that the enclosing block stops.
    fn block(&mut self, stmts: &'a [Stmt], in_loop: bool) -> Result<bool, String> {
        let mut stops = false;
        for stmt in stmts {
            if stops {
                return Err("unreachable statement".into());
            }
            match stmt {
                Stmt::Bind(mutable, name, annotation, init, span) => {
                    let ty = self.expr_ctx(init, *annotation)?;
                    if let Some(expected) = annotation {
                        expect_span(name, *expected, ty, *span)?;
                    }
                    self.declare(name, ty, *mutable, *span)?;
                }
                Stmt::Assign(name, value, span) => {
                    let target = self.lookup(name, *span)?;
                    if !target.mutable {
                        return Err(format!(
                            "cannot assign to immutable '{name}' at byte {span}। ਮੁੱਲ ਬਦਲਣ ਲਈ ਬਦਲ ਨਾਲ ਨਵਾਂ ਨਾਂ ਰੱਖੋ।"
                        ));
                    }
                    expect_span(name, target.ty, self.expr_ctx(value, Some(target.ty))?, *span)?;
                }
                Stmt::Store(name, index, value, span) => {
                    self.index(name, index, *span)?;
                    expect_span(name, Ty::I32, self.expr_ctx(value, Some(Ty::I32))?, *span)?;
                }
                Stmt::Return(value, span) => {
                    if let Some(expr) = value {
                        if self.result == Ty::Unit {
                            return Err("function with unit return type requires bare ਵਾਪਸ;".into());
                        }
                        expect_span(
                            "return",
                            self.result,
                            self.expr_ctx(expr, Some(self.result))?,
                            *span,
                        )?;
                    } else if self.result != Ty::Unit {
                        return Err(format!(
                            "missing return value of type {} at byte {span}",
                            spelling(self.result)
                        ));
                    }
                    stops = true;
                }
                Stmt::If(cond, then_block, else_block) => {
                    expect("ਜੇ", Ty::Bool, self.expr(cond)?)?;
                    let then_stops = self.block(then_block, in_loop)?;
                    let else_stops = self.block(else_block, in_loop)?;
                    stops = then_stops && else_stops;
                }
                Stmt::While(cond, body) => {
                    expect("ਜਦਤੱਕ", Ty::Bool, self.expr(cond)?)?;
                    self.block(body, true)?;
                }
                Stmt::Break | Stmt::Continue => {
                    if !in_loop {
                        let keyword = if matches!(stmt, Stmt::Break) {
                            "ਰੋਕ"
                        } else {
                            "ਜਾਰੀ"
                        };
                        return Err(format!(
                            "{keyword} outside loop। {keyword} ਸਿਰਫ਼ ਜਦਤੱਕ ਦੇ ਅੰਦਰ ਵਰਤੋ।"
                        ));
                    }
                    stops = true;
                }
                Stmt::Eval(value) => {
                    self.expr(value)?;
                }
            }
        }
        // Shadowing is forbidden, so dropping this block's declarations
        // restores the outer scope without cloning its symbol table.
        for stmt in stmts {
            if let Stmt::Bind(_, name, _, _, _) = stmt {
                self.locals.remove(name.as_str());
            }
        }
        Ok(stops)
    }

    fn expr(&self, expr: &Expr) -> Result<Ty, String> {
        self.expr_ctx(expr, None)
    }

    // Unsuffixed integer literals take the expected integer type when the
    // context provides one (annotation, assignment, return, argument, or
    // the other operand), otherwise ਪੂਰਨ੩੨. The value is range-checked
    // against that type; no width or signedness conversion is implicit.
    fn literal(&self, value: i128, expected: Option<Ty>) -> Result<Ty, String> {
        // An unsuffixed integer literal also adopts a float context type;
        // that is literal typing, not an implicit conversion of a value.
        if let Some(ty) = expected.filter(|t| t.is_float()) {
            return Ok(ty);
        }
        let ty = expected.filter(|t| t.is_int()).unwrap_or(Ty::I32);
        let (lo, hi) = ty.int_range().expect("integer type");
        if value < lo || value > hi {
            return Err(format!(
                "integer literal {value} out of range for {}",
                spelling(ty)
            ));
        }
        Ok(ty)
    }

    fn float_literal(&self, bits: u64, expected: Option<Ty>) -> Result<Ty, String> {
        let ty = match expected {
            Some(t) if t.is_float() => t,
            Some(t) => {
                return Err(format!(
                    "type mismatch: expected {}, found ਦਸ਼ਮਲਵ੬੪। ਇੱਥੇ ਕਿਸਮ ਮੇਲ ਨਹੀਂ ਖਾਂਦੀ।",
                    spelling(t)
                ))
            }
            None => Ty::F64,
        };
        if ty == Ty::F32 {
            let value = f64::from_bits(bits);
            if value.is_finite() && value.abs() > f64::from(f32::MAX) {
                return Err("float literal out of range for ਦਸ਼ਮਲਵ੩੨".into());
            }
        }
        Ok(ty)
    }

    fn expr_ctx(&self, expr: &Expr, expected: Option<Ty>) -> Result<Ty, String> {
        match expr {
            Expr::Int(n) => self.literal(*n, expected),
            Expr::Float(bits) => self.float_literal(*bits, expected),
            Expr::Char(_) => Ok(Ty::Char),
            Expr::Bool(_) => Ok(Ty::Bool),
            Expr::Text(text) => i32::try_from(text.len())
                .map(|_| Ty::Text)
                .map_err(|_| "text literal byte length out of range for ਪੂਰਨ੩੨".into()),
            Expr::Name(name, span) => Ok(self.lookup(name, *span)?.ty),
            Expr::Index(name, index, span) => {
                self.index(name, index, *span)?;
                Ok(Ty::I32)
            }
            Expr::Call(name, args, span) => {
                if is_checked_conversion(name) {
                    let target = expected.ok_or_else(|| {
                        "ਜਾਂਚਬਦਲੀ needs a target type from context (annotation, assignment, return or argument); the target is never guessed".to_string()
                    })?;
                    if args.len() != 1 {
                        return Err(format!(
                            "wrong argument count for '{name}': expected 1, found {} at byte {span}",
                            args.len()
                        ));
                    }
                    let from = self.expr(&args[0])?;
                    if !conversion_allowed(from, target) {
                        return Err(format!(
                            "type mismatch for ਜਾਂਚਬਦਲੀ: cannot convert {} to {}। ਇੱਥੇ ਕਿਸਮ ਮੇਲ ਨਹੀਂ ਖਾਂਦੀ।",
                            spelling(from),
                            spelling(target)
                        ));
                    }
                    return Ok(target);
                }
                let declared = self.signatures.get(name.as_str()).copied();
                // Argument literals adopt the parameter type, so decide the
                // signature before checking arguments. ਬਾਈਟ with a text
                // first argument is the intrinsic even if a numeric
                // namesake is declared (see builtin()).
                let byte_intrinsic = name == "ਬਾਈਟ"
                    && args
                        .first()
                        .is_some_and(|a| self.expr(a).is_ok_and(|t| t == Ty::Text));
                let params: Option<Vec<Ty>> = if byte_intrinsic {
                    Some(vec![Ty::Text, Ty::I32])
                } else if let Some(f) = declared {
                    Some(f.params.iter().map(|(_, t)| *t).collect())
                } else {
                    builtin(name, &[], false)
                        .map(|b| b.signature().0.iter().map(|(_, t)| *t).collect())
                };
                let types = args
                    .iter()
                    .enumerate()
                    .map(|(i, arg)| {
                        self.expr_ctx(arg, params.as_ref().and_then(|p| p.get(i).copied()))
                    })
                    .collect::<Result<Vec<_>, _>>()?;
                if let Some(intrinsic) = builtin(name, &types, declared.is_some()) {
                    let (params, result) = intrinsic.signature();
                    check_args(name, *span, params.iter().copied(), &types)?;
                    return Ok(result);
                }
                let f = declared.ok_or_else(|| format!("unknown function '{name}' at byte {span}"))?;
                check_args(name, *span, f.params.iter().map(|(p, t)| (p.as_str(), *t)), &types)?;
                Ok(f.result)
            }
            Expr::Unary(op, arg) => match op.as_str() {
                "-" => {
                    // Negative literals are range-checked as signed values,
                    // so -128 fits ਪੂਰਨ੮ and -1 never fits an unsigned type.
                    if let Expr::Int(magnitude) = **arg {
                        return self.literal(-magnitude, expected);
                    }
                    if let Expr::Float(bits) = **arg {
                        return self.float_literal(bits, expected);
                    }
                    let ty = self.expr_ctx(arg, expected)?;
                    if ty.is_float() || matches!(ty.int_info(), Some((true, _))) {
                        Ok(ty)
                    } else {
                        Err(format!(
                            "type mismatch for -: expected a signed integer or float type, found {}। ਇੱਥੇ ਕਿਸਮ ਮੇਲ ਨਹੀਂ ਖਾਂਦੀ।",
                            spelling(ty)
                        ))
                    }
                }
                "!" => {
                    expect(op, Ty::Bool, self.expr(arg)?)?;
                    Ok(Ty::Bool)
                }
                _ => Err(format!("unknown unary operator '{op}'")),
            },
            Expr::Binary(op, lhs, rhs) => {
                if matches!(op.as_str(), "&&" | "||") {
                    expect(op, Ty::Bool, self.expr(lhs)?)?;
                    expect(op, Ty::Bool, self.expr(rhs)?)?;
                    return Ok(Ty::Bool);
                }
                let arithmetic = matches!(op.as_str(), "+" | "-" | "*" | "/" | "%");
                let ordering = matches!(op.as_str(), "<" | "<=" | ">" | ">=");
                let equality = matches!(op.as_str(), "==" | "!=");
                if !arithmetic && !ordering && !equality {
                    return Err(format!("unknown binary operator '{op}'"));
                }
                // A literal operand adopts the other operand's integer type
                // (or the expected result type for arithmetic). Two
                // non-literal operands must already agree exactly: mixed
                // signed/unsigned or mixed widths are rejected.
                let literal_side = |e: &Expr| {
                    matches!(e, Expr::Int(_) | Expr::Float(_))
                        || matches!(e, Expr::Unary(o, a) if o == "-" && matches!(**a, Expr::Int(_) | Expr::Float(_)))
                };
                let operand = if arithmetic {
                    expected.filter(|t| t.is_numeric())
                } else {
                    None
                };
                let left = if literal_side(lhs) && !literal_side(rhs) {
                    let right = self.expr(rhs)?;
                    let ty = self.expr_ctx(lhs, Some(right))?;
                    expect(op, right, ty)?;
                    return self.binary_result(op, right, arithmetic);
                } else {
                    self.expr_ctx(lhs, operand)?
                };
                let right = self.expr_ctx(rhs, Some(left))?;
                if equality && left == Ty::Unit {
                    return Err("cannot compare values of unit type".into());
                }
                if arithmetic && !left.is_numeric() {
                    return Err(format!(
                        "type mismatch for {op}: expected a numeric type, found {}। ਇੱਥੇ ਕਿਸਮ ਮੇਲ ਨਹੀਂ ਖਾਂਦੀ।",
                        spelling(left)
                    ));
                }
                if ordering && !left.is_numeric() && left != Ty::Char {
                    return Err(format!(
                        "type mismatch for {op}: expected a numeric or ਅੱਖਰ type, found {}। ਇੱਥੇ ਕਿਸਮ ਮੇਲ ਨਹੀਂ ਖਾਂਦੀ।",
                        spelling(left)
                    ));
                }
                expect(op, left, right)?;
                self.binary_result(op, left, arithmetic)
            }
        }
    }

    fn binary_result(&self, op: &str, operand: Ty, arithmetic: bool) -> Result<Ty, String> {
        if arithmetic {
            if !operand.is_numeric() {
                return Err(format!(
                    "type mismatch for {op}: expected a numeric type, found {}। ਇੱਥੇ ਕਿਸਮ ਮੇਲ ਨਹੀਂ ਖਾਂਦੀ।",
                    spelling(operand)
                ));
            }
            Ok(operand)
        } else {
            if operand == Ty::Unit {
                return Err("cannot compare values of unit type".into());
            }
            Ok(Ty::Bool)
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::parser::{parse, parse_module};

    fn check_source(source: &str) -> Result<(), String> {
        let module = parse_module(source)?;
        check_module(&module.functions, &module.storage)
    }

    #[test]
    fn byte_lookup_and_numeric_namesake_coexist() {
        valid(
            r#"ਕੰਮ ਬਾਈਟ(i: ਪੂਰਨ32) -> ਪੂਰਨ32 { ਵਾਪਸ i; }
                 ਕੰਮ f() -> ਪੂਰਨ32 { ਵਾਪਸ ਬਾਈਟ("ਅ", ਬਾਈਟ(0)); }"#,
        );
        reject(r#"ਕੰਮ f() { ਬਾਈਟ("ਅ", ਸੱਚ); }"#, "type");
        reject(r#"ਕੰਮ f() { ਬਾਈਟ("", f()); }"#, "type");
        reject(r#"ਕੰਮ f() { ਜੇ ਬਾਈਟ("ਅ", 0) {} }"#, "type");
        valid(
            r#"ਕੰਮ ਬਾਈਟ(x: ਪੂਰਨ32, y: ਪੂਰਨ32) -> ਤਰਕ { ਵਾਪਸ x == y; }
               ਕੰਮ f(x: ਲਿਖਤ) -> ਤਰਕ { ਵਾਪਸ ਬਾਈਟ(ਬਾਈਟ(x, 0), ਬਾਈਟ(ਪੜ੍ਹੋ(), 1)); }"#,
        );
        reject(
            r#"ਕੰਮ ਬਾਈਟ(x: ਲਿਖਤ, y: ਤਰਕ) {} ਕੰਮ f() { ਬਾਈਟ("", ਸੱਚ); }"#,
            "index",
        );
    }

    #[test]
    fn user_functions_override_text_builtins() {
        valid(
            "ਕੰਮ ਪੜ੍ਹੋ() -> ਤਰਕ { ਵਾਪਸ ਸੱਚ; }
             ਕੰਮ ਲਿਖੋ(x: ਤਰਕ) -> ਪੂਰਨ32 { ਜੇ x { ਵਾਪਸ 1; } ਵਾਪਸ 0; }
             ਕੰਮ ਲੰਬਾਈ(n: ਪੂਰਨ32) -> ਤਰਕ { ਵਾਪਸ n == 0; }
             ਕੰਮ f() -> ਤਰਕ { ਵਾਪਸ ਲੰਬਾਈ(ਲਿਖੋ(ਪੜ੍ਹੋ())); }",
        );
        reject(r#"ਕੰਮ ਲਿਖੋ(x: ਤਰਕ) {} ਕੰਮ f() { ਲਿਖੋ("ਅ"); }"#, "type");
        reject("ਕੰਮ ਪੜ੍ਹੋ(x: ਤਰਕ) {} ਕੰਮ f() { ਪੜ੍ਹੋ(); }", "argument count");
    }

    #[test]
    fn text_can_be_passed_returned_compared_and_rebound() {
        valid(
            r#"ਕੰਮ echo(x: ਲਿਖਤ) -> ਲਿਖਤ { ਵਾਪਸ x; }
               ਕੰਮ f() -> ਪੂਰਨ32 {
                   ਬਦਲ s: ਲਿਖਤ = "ਅ";
                   ਰੱਖ old = s;
                   s = echo(ਪੜ੍ਹੋ());
                   ਜੇ s != old && echo(s) == "" { ਵਾਪਸ ਲੰਬਾਈ(old); }
                   ਵਾਪਸ ਲਿਖੋ(s) + ਬਾਈਟ(old, ੦);
               }"#,
        );
    }

    #[test]
    fn text_builtin_signatures_are_strict() {
        for call in [
            r#"ਬਾਈਟ("ਅ")"#,
            r#"ਬਾਈਟ("ਅ", 0, 1)"#,
            "ਲੰਬਾਈ()",
            r#"ਲਿਖੋ("ਅ", "")"#,
            "ਪੜ੍ਹੋ(0)",
        ] {
            reject(&format!("ਕੰਮ f() {{ {call}; }}"), "argument count");
        }
        for call in [
            r#"ਬਾਈਟ("ਅ", "0")"#,
            "ਬਾਈਟ(0, 0)",
            "ਲੰਬਾਈ(1)",
            "ਲਿਖੋ(ਸੱਚ)",
            "ਲੰਬਾਈ(f())",
        ] {
            reject(&format!("ਕੰਮ f() {{ {call}; }}"), "type");
        }
    }

    #[test]
    fn text_is_immutable_and_has_no_implicit_conversions() {
        for stmt in [
            "ਰੱਖ y: ਲਿਖਤ = 0;",
            "ਬਦਲ y = x; y = ਸੱਚ;",
            "f(0);",
            "ਜੇ x {}",
            "-x;",
            "!x;",
            "x + x;",
            "x < x;",
            "x && x;",
            "x == ਸੱਚ;",
            "1 != x;",
        ] {
            reject(&format!("ਕੰਮ f(x: ਲਿਖਤ) {{ {stmt} }}"), "type");
        }
        reject("ਕੰਮ f() -> ਲਿਖਤ { ਵਾਪਸ 0; }", "type");
        reject(r#"ਕੰਮ f() { ਰੱਖ x = ""; x = "ਅ"; }"#, "immutable");
        reject(r#"ਕੰਮ f() { ਬਦਲ x = ""; x[0] = 1; }"#, "unknown storage");
        let f = parse(r#"ਕੰਮ f() -> ਲਿਖਤ { ਵਾਪਸ ""; }"#).unwrap();
        assert!(entry_index(&f, "f").is_err());
    }

    #[test]
    fn storage_visibility_and_budget() {
        check_source(
            "ਕੰਮ f(i: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ {
            a[i + 1] = b[a[i]]; ਵਾਪਸ a[i + 1];
        }
        ਅਸੁਰੱਖਿਅਤ ਬਦਲ a: [ਪੂਰਨ੩੨; 65535];
        ਅਸੁਰੱਖਿਅਤ ਬਦਲ b: [ਪੂਰਨ32; 1];",
        )
        .unwrap();
        check_source("ਅਸੁਰੱਖਿਅਤ ਬਦਲ a: [ਪੂਰਨ੩੨; 65536];").unwrap();
        for source in [
            "ਅਸੁਰੱਖਿਅਤ ਬਦਲ a: [ਪੂਰਨ੩੨; 0];",
            "ਅਸੁਰੱਖਿਅਤ ਬਦਲ a: [ਪੂਰਨ੩੨; 65537];",
            "ਅਸੁਰੱਖਿਅਤ ਬਦਲ a: [ਪੂਰਨ੩੨; 65536]; ਅਸੁਰੱਖਿਅਤ ਬਦਲ b: [ਪੂਰਨ੩੨; 1];",
        ] {
            assert!(
                check_source(source).unwrap_err().contains("storage length"),
                "{source}"
            );
        }
    }

    #[test]
    fn storage_names_do_not_alias_other_declarations() {
        let source = "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਖ਼: [ਪੂਰਨ32; 4];";
        for conflict in [
            "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਖ਼: [ਪੂਰਨ੩੨; 1];",
            "ਕੰਮ ਖ਼() {}",
            "ਕੰਮ f(ਖ਼: ਪੂਰਨ੩੨) {}",
            "ਕੰਮ f() { ਜੇ ਸੱਚ { ਰੱਖ ਖ਼ = 0; } }",
        ] {
            let err = check_source(&format!("{source} {conflict}")).unwrap_err();
            assert!(err.contains("storage"), "{conflict}: {err}");
        }
    }

    #[test]
    fn storage_index_and_value_types() {
        for (stmt, error) in [
            ("a[ਸੱਚ];", "storage index"),
            ("a[ਝੂਠ] = 2;", "storage index"),
            ("a[0] = ਸੱਚ;", "type"),
            ("a[0] = f();", "type"),
            ("a[ਪੜ੍ਹੋ()];", "storage index"),
            (r#"a[0] = "ਅ";"#, "type"),
            ("a = 0;", "requires an index"),
            ("ਰੱਖ x = a;", "requires an index"),
            ("ਬਦਲ x = 3; x[0];", "unknown storage"),
            ("b[0] = 3;", "unknown storage"),
        ] {
            let source = format!("ਅਸੁਰੱਖਿਅਤ ਬਦਲ a: [ਪੂਰਨ32; 1]; ਕੰਮ f() {{ {stmt} }}");
            let err = check_source(&source).unwrap_err();
            assert!(err.contains(error), "{stmt}: {err}");
        }
    }

    #[test]
    fn direct_storage_ast_obeys_identifier_and_capacity_rules() {
        for (name, len) in [("", 1), ("ਜੇ", 1), ("a b", 1), ("x//", 1), ("a", usize::MAX)] {
            let array = Storage {
                name: name.into(),
                len,
            };
            assert!(check_module(&[], &[array]).is_err());
        }
    }

    fn valid(source: &str) {
        check(&parse(source).unwrap()).unwrap();
    }

    fn reject(source: &str, expected: &str) {
        let err = check(&parse(source).unwrap()).unwrap_err();
        assert!(
            err.contains(expected),
            "{source} => {err}, expected {expected:?}"
        );
    }

    #[test]
    fn forward_calls_recursion_and_return_paths() {
        valid(
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਗਿਣ(੩); }
               ਕੰਮ ਗਿਣ(x: ਪੂਰਨ32) -> ਪੂਰਨ੩੨ {
                  ਜੇ x <= 0 { ਵਾਪਸ 0; } ਨਹੀਂਤਾਂ { ਵਾਪਸ 1 + ਗਿਣ(x - 1); }
               }",
        );
        valid("ਕੰਮ f(x: ਤਰਕ) -> ਤਰਕ { ਜੇ x { ਵਾਪਸ ਸੱਚ; } ਵਾਪਸ ਝੂਠ; }");
        reject("ਕੰਮ f(x: ਤਰਕ) -> ਤਰਕ { ਜੇ x { ਵਾਪਸ ਸੱਚ; } }", "missing return");
        reject("ਕੰਮ f() -> ਤਰਕ { ਜਦਤੱਕ ਝੂਠ { ਵਾਪਸ ਸੱਚ; } }", "missing return");
        reject("ਕੰਮ f() -> ਤਰਕ { ਵਾਪਸ; }", "missing return");
        reject("ਕੰਮ f() -> ਤਰਕ { ਵਾਪਸ 1; }", "type");
    }

    #[test]
    fn duplicate_names_and_scope() {
        reject("ਕੰਮ f() {} ਕੰਮ f() {}", "duplicate function");
        reject("ਕੰਮ f(x: ਤਰਕ, x: ਤਰਕ) {}", "duplicate");
        reject("ਕੰਮ f(x: ਤਰਕ) { ਜੇ x { ਰੱਖ x = 1; } }", "shadowed");
        reject("ਕੰਮ f() { ਰੱਖ x = x; }", "unknown local");
        reject("ਕੰਮ f() { ਜੇ ਸੱਚ { ਰੱਖ x = 1; } x; }", "unknown local");
        reject("ਕੰਮ f() { x = 1; }", "unknown local");
        valid("ਕੰਮ f() { ਜੇ ਸੱਚ { ਰੱਖ x = 1; } ਨਹੀਂਤਾਂ { ਰੱਖ x = ਝੂਠ; } ਰੱਖ x = 0; }");
    }

    #[test]
    fn immutable_and_mutable_bindings() {
        reject("ਕੰਮ f() { ਰੱਖ ਨਾਮ = 42; ਨਾਮ = 15; }", "immutable 'ਨਾਮ'");
        reject("ਕੰਮ f(x: ਤਰਕ) { x = ਝੂਠ; }", "immutable");
        reject("ਕੰਮ f() { ਬਦਲ x = 1; x = ਸੱਚ; }", "type");
        reject("ਕੰਮ f() { ਰੱਖ x: ਤਰਕ = 1; }", "type");
        valid("ਕੰਮ f() { ਬਦਲ x = 1; ਜੇ ਸੱਚ { x = x + 2; } }");
    }

    #[test]
    fn signatures_and_unit() {
        reject("ਕੰਮ f() { g(); }", "unknown function");
        reject("ਕੰਮ f() { f(1); }", "argument count");
        reject("ਕੰਮ f(x: ਤਰਕ) { f(1); }", "type");
        reject("ਕੰਮ f(x: ਖਾਲੀ) {}", "unit");
        reject("ਕੰਮ f() { ਰੱਖ x = f(); }", "unit");
        reject("ਕੰਮ f() { ਵਾਪਸ f(); }", "unit");
        reject("ਕੰਮ f() { f() == f(); }", "unit");
        valid("ਕੰਮ f() -> ਖਾਲੀ { ਵਾਪਸ; } ਕੰਮ g() { f(); }");
    }

    #[test]
    fn loop_control_and_unreachable_code() {
        reject("ਕੰਮ f() { ਰੋਕ; }", "outside loop");
        reject("ਕੰਮ f() { ਜੇ ਸੱਚ { ਜਾਰੀ; } }", "outside loop");
        reject("ਕੰਮ f() { ਜਦਤੱਕ ਸੱਚ { ਜਾਰੀ; ਰੋਕ; } }", "unreachable");
        reject(
            "ਕੰਮ f() { ਜੇ ਸੱਚ { ਵਾਪਸ; } ਨਹੀਂਤਾਂ { ਵਾਪਸ; } ਵਾਪਸ; }",
            "unreachable",
        );
        valid("ਕੰਮ f(x: ਤਰਕ) { ਜਦਤੱਕ ਸੱਚ { ਜੇ x { ਰੋਕ; } ਨਹੀਂਤਾਂ { ਜਾਰੀ; } } ਵਾਪਸ; }");
    }

    #[test]
    fn operator_domains_and_conditions() {
        for expr in [
            "!1",
            "-ਸੱਚ",
            "ਸੱਚ + 1",
            "1 == ਸੱਚ",
            "ਸੱਚ < ਝੂਠ",
            "ਸੱਚ || 1",
            "1 && ਸੱਚ",
        ] {
            reject(&format!("ਕੰਮ f() {{ {expr}; }}"), "type");
        }
        reject("ਕੰਮ f() { ਜੇ 1 {} }", "type");
        reject("ਕੰਮ f() { ਜਦਤੱਕ 1 {} }", "type");
        reject("ਕੰਮ f() { ਜੇ ਸੱਚ {} ਨਹੀਂਤਾਂ { !1; } }", "type");
        valid("ਕੰਮ f() { ਰੱਖ b: ਤਰਕ = !(1 < 2) || ਸੱਚ == ਝੂਠ; }");
    }

    #[test]
    fn i32_literal_boundary_and_runtime_overflow() {
        valid("ਕੰਮ f() { -2147483648; 2147483647; 2147483647 + 1; -(-2147483648); }");
        reject("ਕੰਮ f() { 2147483648; }", "out of range");
        reject("ਕੰਮ f() { -2147483649; }", "out of range");
    }

    #[test]
    fn v03_integer_widths_and_literal_ranges() {
        // v0.3-01..04: 8-bit literal boundaries in context.
        valid("ਕੰਮ f() { ਰੱਖ x: ਪੂਰਨ੮ = 127; ਰੱਖ y: ਪੂਰਨ8 = -128; }");
        reject("ਕੰਮ f() { ਰੱਖ x: ਪੂਰਨ੮ = 128; }", "out of range for ਪੂਰਨ੮");
        reject("ਕੰਮ f() { ਰੱਖ x: ਪੂਰਨ੮ = -129; }", "out of range");
        valid("ਕੰਮ f() { ਰੱਖ x: ਕੁਦਰਤੀ੮ = 255; }");
        reject("ਕੰਮ f() { ਰੱਖ x: ਕੁਦਰਤੀ੮ = -1; }", "out of range for ਕੁਦਰਤੀ੮");
        reject("ਕੰਮ f() { ਰੱਖ x: ਕੁਦਰਤੀ8 = 256; }", "out of range");
        // Every width, both spellings, exact boundaries.
        valid(
            "ਕੰਮ f(a: ਪੂਰਨ੧੬, b: ਕੁਦਰਤੀ16, c: ਪੂਰਨ64, d: ਕੁਦਰਤੀ੩੨) -> ਕੁਦਰਤੀ੬੪ {
                ਰੱਖ lo: ਪੂਰਨ੬੪ = -9223372036854775808;
                ਰੱਖ hi: ਕੁਦਰਤੀ64 = 18446744073709551615;
                ਵਾਪਸ hi;
            }",
        );
        reject(
            "ਕੰਮ f() { ਰੱਖ x: ਪੂਰਨ੬੪ = 9223372036854775808; }",
            "out of range",
        );
        reject("ਕੰਮ f() { ਰੱਖ x: ਕੁਦਰਤੀ੧੬ = 65536; }", "out of range");
        // Literal adoption through arguments, returns, assignment, operands.
        valid(
            "ਕੰਮ g(x: ਕੁਦਰਤੀ੮) -> ਪੂਰਨ੮ { ਵਾਪਸ -128; }
             ਕੰਮ f() { ਬਦਲ x: ਕੁਦਰਤੀ੮ = 1; x = 255; ਰੱਖ y = g(200) + 1; }",
        );
        reject("ਕੰਮ g(x: ਕੁਦਰਤੀ੮) {} ਕੰਮ f() { g(256); }", "out of range");
        reject("ਕੰਮ f() -> ਪੂਰਨ੮ { ਵਾਪਸ 128; }", "out of range");
        reject("ਕੰਮ f() { ਬਦਲ x: ਪੂਰਨ੮ = 1; x = 128; }", "out of range");
        reject("ਕੰਮ f(x: ਪੂਰਨ੮) -> ਪੂਰਨ੮ { ਵਾਪਸ x + 128; }", "out of range");
        // Defaults stay ਪੂਰਨ੩੨ without context.
        reject("ਕੰਮ f() { ਰੱਖ x = 2147483648; }", "out of range for ਪੂਰਨ੩੨");
    }

    #[test]
    fn v03_no_implicit_width_or_signedness_conversion() {
        // v0.3-06: mixed signed/unsigned addition is rejected.
        reject(
            "ਕੰਮ f(a: ਪੂਰਨ੩੨, b: ਕੁਦਰਤੀ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ a + b; }",
            "type mismatch",
        );
        reject("ਕੰਮ f(a: ਪੂਰਨ੮, b: ਪੂਰਨ੧੬) { ਰੱਖ x = a + b; }", "type mismatch");
        reject("ਕੰਮ f(a: ਕੁਦਰਤੀ੮) { ਰੱਖ x: ਪੂਰਨ੩੨ = a; }", "type mismatch");
        valid("ਕੰਮ f(a: ਪੂਰਨ੬੪) -> ਤਰਕ { ਵਾਪਸ a < 5000000000; }");
        // Ordering/equality adopt literals but not other integer types.
        valid("ਕੰਮ f(a: ਕੁਦਰਤੀ੬੪) -> ਤਰਕ { ਵਾਪਸ a > 18446744073709551614; }");
        reject(
            "ਕੰਮ f(a: ਪੂਰਨ੩੨, b: ਕੁਦਰਤੀ੩੨) -> ਤਰਕ { ਵਾਪਸ a < b; }",
            "type mismatch",
        );
        // Unary minus needs a signed operand.
        reject("ਕੰਮ f(a: ਕੁਦਰਤੀ੩੨) { ਰੱਖ x = -a; }", "signed");
        valid("ਕੰਮ f(a: ਪੂਰਨ੮) -> ਪੂਰਨ੮ { ਵਾਪਸ -a; }");
    }

    #[test]
    fn v03_pointer_width_types_are_distinct_64_bit() {
        // v0.3-18: x86-64 target, pointer-width is 64-bit.
        valid(
            "ਕੰਮ f(a: ਪੂਰਨਆਕਾਰ, b: ਕੁਦਰਤੀਆਕਾਰ) -> ਕੁਦਰਤੀਆਕਾਰ {
                ਰੱਖ lo: ਪੂਰਨਆਕਾਰ = -9223372036854775808;
                ਵਾਪਸ 18446744073709551615;
            }",
        );
        reject(
            "ਕੰਮ f(a: ਪੂਰਨਆਕਾਰ, b: ਪੂਰਨ੬੪) { ਰੱਖ x = a + b; }",
            "type mismatch",
        );
        reject("ਕੰਮ f() { ਰੱਖ x: ਕੁਦਰਤੀਆਕਾਰ = -1; }", "out of range");
    }

    #[test]
    fn v03_float_and_char_types() {
        // ਦਸ਼ਮਲਵ੩੨/੬੪ + ਅੱਖਰ, Gurmukhi and ASCII width spellings.
        valid(
            "ਕੰਮ f(a: ਦਸ਼ਮਲਵ੩੨, b: ਦਸ਼ਮਲਵ64, c: ਅੱਖਰ) -> ਦਸ਼ਮਲਵ੬੪ {
                ਰੱਖ x: ਦਸ਼ਮਲਵ32 = 1.5;
                ਰੱਖ y = 2.5;
                ਰੱਖ z: ਦਸ਼ਮਲਵ੬੪ = 3;
                ਜੇ c == 'ਅ' && a < 2.0 { ਵਾਪਸ b + y + z; }
                ਵਾਪਸ -b;
            }",
        );
        // No implicit int/float/width conversion of values.
        reject("ਕੰਮ f(a: ਪੂਰਨ੩੨) { ਰੱਖ x: ਦਸ਼ਮਲਵ੬੪ = a; }", "type mismatch");
        reject(
            "ਕੰਮ f(a: ਦਸ਼ਮਲਵ੩੨, b: ਦਸ਼ਮਲਵ੬੪) { ਰੱਖ x = a + b; }",
            "type mismatch",
        );
        reject("ਕੰਮ f(a: ਦਸ਼ਮਲਵ੬੪) { ਰੱਖ x: ਪੂਰਨ੩੨ = a; }", "type mismatch");
        reject("ਕੰਮ f() { ਰੱਖ x: ਪੂਰਨ੩੨ = 1.5; }", "type mismatch");
        reject(
            "ਕੰਮ f() { ਰੱਖ x: ਦਸ਼ਮਲਵ੩੨ = 3.5e38; }",
            "out of range for ਦਸ਼ਮਲਵ੩੨",
        );
        reject("ਕੰਮ f(a: ਅੱਖਰ) { ਰੱਖ x = a + a; }", "numeric");
        reject("ਕੰਮ f(a: ਅੱਖਰ) { ਰੱਖ x: ਪੂਰਨ੩੨ = a; }", "type mismatch");
        valid("ਕੰਮ f(a: ਅੱਖਰ, b: ਅੱਖਰ) -> ਤਰਕ { ਵਾਪਸ a < b; }");
        // ਅੱਖਰ stays usable as an ordinary identifier (kernel/user.nirmal
        // names a function ਅੱਖਰ); it is a type only in type position.
        valid(
            "ਕੰਮ ਅੱਖਰ(ਕੋਡ: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਕੋਡ; }
             ਕੰਮ f() -> ਪੂਰਨ੩੨ { ਰੱਖ ਅੱਖਰ: ਅੱਖਰ = 'ਅ'; ਵਾਪਸ ਅੱਖਰ(1); }",
        );
    }

    #[test]
    fn v03_checked_conversion_rules() {
        // v0.3-15 (checker side): float-to-int via ਜਾਂਚਬਦਲੀ, target from
        // context; the alias spelling resolves to the same meaning.
        valid(
            "ਕੰਮ f(a: ਦਸ਼ਮਲਵ੬੪) -> ਪੂਰਨ੩੨ {
                ਰੱਖ x: ਕੁਦਰਤੀ੮ = ਜਾਂਚਬਦਲੀ(a);
                ਰੱਖ c: ਅੱਖਰ = ਪਰਖਬਦਲੀ(0xA05);
                ਵਾਪਸ ਜਾਂਚਬਦਲੀ(a) + ਜਾਂਚਬਦਲੀ(c);
            }",
        );
        // Target is never guessed.
        reject("ਕੰਮ f(a: ਦਸ਼ਮਲਵ੬੪) { ਰੱਖ x = ਜਾਂਚਬਦਲੀ(a); }", "never guessed");
        reject(
            "ਕੰਮ f(a: ਲਿਖਤ) { ਰੱਖ x: ਪੂਰਨ੩੨ = ਜਾਂਚਬਦਲੀ(a); }",
            "cannot convert",
        );
        reject(
            "ਕੰਮ f(a: ਦਸ਼ਮਲਵ੬੪) { ਰੱਖ x: ਅੱਖਰ = ਜਾਂਚਬਦਲੀ(a); }",
            "cannot convert",
        );
        reject(
            "ਕੰਮ f() { ਰੱਖ x: ਪੂਰਨ੩੨ = ਜਾਂਚਬਦਲੀ(1.5, 2.5); }",
            "argument count",
        );
    }

    #[test]
    fn explicit_entry_signature() {
        let functions = parse(
            "ਕੰਮ a() {} ਕੰਮ b() -> ਪੂਰਨ32 { ਵਾਪਸ 0; }
                               ਕੰਮ c(x: ਪੂਰਨ32) -> ਪੂਰਨ32 { ਵਾਪਸ x; }",
        )
        .unwrap();
        check(&functions).unwrap();
        assert_eq!(entry_index(&functions, "b"), Ok(1));
        for name in ["a", "c", "missing"] {
            assert!(entry_index(&functions, name).is_err());
        }
    }
}
