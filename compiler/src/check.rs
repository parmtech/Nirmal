// SPDX-License-Identifier: Apache-2.0
//! Static checks for the single-module i32, bool and unit subset.
use crate::parser::{valid_storage_name, Expr, Function, Stmt, Storage, Ty};
use std::collections::{HashMap, HashSet};

/// Bound the total data reserved for zeroed arrays to 256 KiB per module.
pub const MAX_STORAGE_CELLS: usize = 65_536;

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
    match ty {
        Ty::I32 => "ਪੂਰਨ੩੨",
        Ty::Bool => "ਤਰਕ",
        Ty::Unit => "ਖਾਲੀ",
    }
}

fn expect(what: &str, expected: Ty, actual: Ty) -> Result<(), String> {
    if expected != actual {
        return Err(format!(
            "type mismatch for {what}: expected {}, found {}। ਇੱਥੇ ਕਿਸਮ ਮੇਲ ਨਹੀਂ ਖਾਂਦੀ।",
            spelling(expected),
            spelling(actual)
        ));
    }
    Ok(())
}

impl<'a> Body<'a> {
    fn check_function(&mut self, f: &'a Function) -> Result<(), String> {
        for (name, ty) in &f.params {
            self.declare(name, *ty, false)?;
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

    fn declare(&mut self, name: &'a str, ty: Ty, mutable: bool) -> Result<(), String> {
        if self.arrays.contains(name) {
            return Err(format!("local '{name}' shadows storage"));
        }
        if ty == Ty::Unit {
            return Err(format!("'{name}' cannot have unit type ਖਾਲੀ"));
        }
        if self.locals.insert(name, Binding { ty, mutable }).is_some() {
            return Err(format!("duplicate or shadowed local '{name}'"));
        }
        Ok(())
    }

    fn lookup(&self, name: &str) -> Result<&Binding, String> {
        if self.arrays.contains(name) {
            return Err(format!("storage '{name}' requires an index"));
        }
        self.locals
            .get(name)
            .ok_or_else(|| format!("unknown local '{name}'"))
    }

    fn index(&self, name: &str, index: &Expr) -> Result<(), String> {
        if !self.arrays.contains(name) {
            return Err(format!("unknown storage '{name}'"));
        }
        // Even constant indices use the same runtime bounds guard as variables.
        expect("storage index", Ty::I32, self.expr(index)?)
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
                Stmt::Bind(mutable, name, annotation, init) => {
                    let ty = self.expr(init)?;
                    if let Some(expected) = annotation {
                        expect(name, *expected, ty)?;
                    }
                    self.declare(name, ty, *mutable)?;
                }
                Stmt::Assign(name, value) => {
                    let target = self.lookup(name)?;
                    if !target.mutable {
                        return Err(format!(
                            "cannot assign to immutable '{name}'। ਮੁੱਲ ਬਦਲਣ ਲਈ ਬਦਲ ਨਾਲ ਨਵਾਂ ਨਾਂ ਰੱਖੋ।"
                        ));
                    }
                    expect(name, target.ty, self.expr(value)?)?;
                }
                Stmt::Store(name, index, value) => {
                    self.index(name, index)?;
                    expect(name, Ty::I32, self.expr(value)?)?;
                }
                Stmt::Return(value) => {
                    if let Some(expr) = value {
                        if self.result == Ty::Unit {
                            return Err("function with unit return type requires bare ਵਾਪਸ;".into());
                        }
                        expect("return", self.result, self.expr(expr)?)?;
                    } else if self.result != Ty::Unit {
                        return Err(format!(
                            "missing return value of type {}",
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
            if let Stmt::Bind(_, name, _, _) = stmt {
                self.locals.remove(name.as_str());
            }
        }
        Ok(stops)
    }

    fn expr(&self, expr: &Expr) -> Result<Ty, String> {
        match expr {
            Expr::Int(n) => i32::try_from(*n)
                .map(|_| Ty::I32)
                .map_err(|_| format!("integer literal {n} out of range for ਪੂਰਨ੩੨")),
            Expr::Bool(_) => Ok(Ty::Bool),
            Expr::Name(name) => Ok(self.lookup(name)?.ty),
            Expr::Index(name, index) => {
                self.index(name, index)?;
                Ok(Ty::I32)
            }
            Expr::TextByte(_, index) => {
                expect("ਬਾਈਟ index", Ty::I32, self.expr(index)?)?;
                Ok(Ty::I32)
            }
            Expr::Call(name, args) => {
                let f = self
                    .signatures
                    .get(name.as_str())
                    .ok_or_else(|| format!("unknown function '{name}'"))?;
                if f.params.len() != args.len() {
                    return Err(format!(
                        "wrong argument count for '{name}': expected {}, found {}",
                        f.params.len(),
                        args.len()
                    ));
                }
                for ((param, ty), arg) in f.params.iter().zip(args) {
                    expect(param, *ty, self.expr(arg)?)
                        .map_err(|msg| format!("call to '{name}': {msg}"))?;
                }
                Ok(f.result)
            }
            Expr::Unary(op, arg) => {
                // The positive magnitude of i32::MIN is not an i32 on its own.
                if op == "-" && matches!(**arg, Expr::Int(2_147_483_648)) {
                    return Ok(Ty::I32);
                }
                let ty = match op.as_str() {
                    "-" => Ty::I32,
                    "!" => Ty::Bool,
                    _ => return Err(format!("unknown unary operator '{op}'")),
                };
                expect(op, ty, self.expr(arg)?)?;
                Ok(ty)
            }
            Expr::Binary(op, lhs, rhs) => {
                let left = self.expr(lhs)?;
                let (operand, result) = match op.as_str() {
                    "+" | "-" | "*" | "/" | "%" => (Ty::I32, Ty::I32),
                    "<" | "<=" | ">" | ">=" => (Ty::I32, Ty::Bool),
                    "&&" | "||" => (Ty::Bool, Ty::Bool),
                    "==" | "!=" if left != Ty::Unit => (left, Ty::Bool),
                    "==" | "!=" => return Err("cannot compare values of unit type".into()),
                    _ => return Err(format!("unknown binary operator '{op}'")),
                };
                expect(op, operand, left)?;
                expect(op, operand, self.expr(rhs)?)?;
                Ok(result)
            }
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
