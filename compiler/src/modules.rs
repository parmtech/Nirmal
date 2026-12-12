// SPDX-License-Identifier: Apache-2.0
//! v0.5 modules subset: link several parsed files (one logical
//! module per file) into one whole-program Module.
//!
//! Syntax PROPOSED (spec leaves grammar to an RFC): `ਮੋਡੀਊਲ ਨਾਂ;`
//! (alias ਇਕਾਈ), `ਵਰਤ ਨਾਂ;` (alias ਲਿਆਓ), `ਜਨਤਕ ਕੰਮ ...`
//! (alias ਸਾਂਝਾ), qualified call `ਮੋਡੀਊਲ::ਕੰਮ(...)`. Canonical and
//! alias spellings resolve to one meaning (dialect alias layer);
//! module names are compared after normalize_name, so two spellings
//! that normalize alike are one module (v0.5-14).
//!
//! Rules enforced here: explicit imports only, no wildcards;
//! missing import diagnosed (v0.5-13); private items cannot be
//! reached through qualification (v0.5-12); public exports are
//! accessible (v0.5-11); cyclic imports rejected in this subset
//! (v0.5-15). Linking is whole-program: functions are renamed to
//! `ਮੋਡੀਊਲ::ਕੰਮ` internally and calls rewritten, so codegen is the
//! existing native path — no runtime dispatch, no allocation.
//! Separate compilation (v0.5-20) is not claimed.
use crate::normalize_name;
use crate::parser::{Expr, Function, Module, Stmt, Ty};
use std::collections::{HashMap, HashSet};

fn remap_ty(ty: Ty, structs: &[usize], enums: &[usize]) -> Ty {
    match ty {
        Ty::Struct(i) => Ty::Struct(structs[i as usize] as u8),
        Ty::Enum(i) => Ty::Enum(enums[i as usize] as u8),
        other => other,
    }
}

struct Linker<'a> {
    /// module name -> index
    modules: HashMap<String, usize>,
    /// (module, function) -> public
    functions: HashMap<(String, String), bool>,
    /// current module being rewritten
    current: &'a str,
    imports: &'a [String],
    local: HashSet<String>,
}

impl Linker<'_> {
    fn qualified(&self, module: &str, name: &str) -> Result<String, String> {
        if module != self.current && !self.imports.iter().any(|i| i == module) {
            return Err(format!(
                "missing import: module '{}' uses '{module}::{name}' without ਵਰਤ {module}; (v0.5-13)",
                self.current
            ));
        }
        match self
            .functions
            .get(&(module.to_owned(), name.to_owned()))
        {
            None => Err(format!(
                "unknown function '{name}' in module '{module}'"
            )),
            Some(false) if module != self.current => Err(format!(
                "private item '{module}::{name}' is not accessible from module '{}'; mark it ਜਨਤਕ to export (v0.5-12)",
                self.current
            )),
            Some(_) => Ok(format!("{module}::{name}")),
        }
    }

    fn expr(&self, expr: &mut Expr) -> Result<(), String> {
        match expr {
            Expr::Call(name, args, _) => {
                if self.local.contains(name.as_str()) {
                    *name = format!("{}::{name}", self.current);
                }
                for arg in args {
                    self.expr(arg)?;
                }
            }
            Expr::QualifiedCall(module, name, args, span) => {
                let target = self.qualified(module, name)?;
                let span = *span;
                let mut args = std::mem::take(args);
                for arg in &mut args {
                    self.expr(arg)?;
                }
                *expr = Expr::Call(target, args, span);
            }
            Expr::Variant(module, name, payload) => {
                // Single-argument qualified call parses as Variant;
                // it is a module call only when the head names a
                // known module. Otherwise it stays an enum variant.
                if self.modules.contains_key(module.as_str()) {
                    let target = self.qualified(module, name)?;
                    let arg = payload.take().ok_or_else(|| {
                        format!("module call '{module}::{name}' requires arguments")
                    })?;
                    let mut arg = *arg;
                    self.expr(&mut arg)?;
                    *expr = Expr::Call(target, vec![arg], 0);
                } else if let Some(payload) = payload {
                    self.expr(payload)?;
                }
            }
            Expr::Borrow(..)
            | Expr::NullPtr
            | Expr::Bool(_)
            | Expr::Text(_)
            | Expr::Int(_)
            | Expr::Float(_)
            | Expr::Char(_)
            | Expr::LayoutSize(_)
            | Expr::LayoutOffset(..)
            | Expr::Name(..) => {}
            Expr::Index(_, index, _) => self.expr(index)?,
            Expr::Unary(_, arg) => self.expr(arg)?,
            Expr::Binary(_, lhs, rhs) => {
                self.expr(lhs)?;
                self.expr(rhs)?;
            }
            Expr::Field(base, _) => self.expr(base)?,
            Expr::StructLit(_, inits) => {
                for (_, value) in inits {
                    self.expr(value)?;
                }
            }
        }
        Ok(())
    }

    fn stmts(&self, stmts: &mut [Stmt]) -> Result<(), String> {
        for stmt in stmts {
            match stmt {
                Stmt::Bind(_, _, _, e, _)
                | Stmt::Assign(_, e, _)
                | Stmt::DerefAssign(_, e)
                | Stmt::Eval(e) => self.expr(e)?,
                Stmt::Store(_, index, value, _) => {
                    self.expr(index)?;
                    self.expr(value)?;
                }
                Stmt::Return(Some(e), _) => self.expr(e)?,
                Stmt::Return(None, _) | Stmt::Break | Stmt::Continue => {}
                Stmt::If(cond, then, otherwise) => {
                    self.expr(cond)?;
                    self.stmts(then)?;
                    self.stmts(otherwise)?;
                }
                Stmt::While(cond, body) => {
                    self.expr(cond)?;
                    self.stmts(body)?;
                }
                Stmt::Unsafe(body) => self.stmts(body)?,
                Stmt::FieldAssign(_, _, e) => self.expr(e)?,
                Stmt::Match(scrutinee, arms) => {
                    self.expr(scrutinee)?;
                    for (_, _, body) in arms {
                        self.stmts(body)?;
                    }
                }
            }
        }
        Ok(())
    }
}

/// Link parsed modules into one whole-program module.
pub fn link(modules: Vec<Module>) -> Result<Module, String> {
    let mut names: Vec<String> = Vec::new();
    let mut index: HashMap<String, usize> = HashMap::new();
    for module in &modules {
        let raw = module
            .name
            .as_deref()
            .ok_or("every linked file needs a ਮੋਡੀਊਲ declaration (v0.5 modules)")?;
        let name = normalize_name(raw);
        if index.insert(name.clone(), names.len()).is_some() {
            return Err(format!(
                "duplicate module '{name}' after normalization (v0.5-14)"
            ));
        }
        names.push(name);
    }
    // Imports: exist, no self-import, no duplicates, acyclic.
    for (i, module) in modules.iter().enumerate() {
        let mut seen = HashSet::new();
        for import in &module.imports {
            let import = normalize_name(import);
            if import == names[i] {
                return Err(format!("module '{}' imports itself", names[i]));
            }
            if !seen.insert(import.clone()) {
                return Err(format!(
                    "duplicate import '{import}' in module '{}'",
                    names[i]
                ));
            }
            // Separate compilation (v0.5-20): an import is also
            // satisfied by ਬਾਹਰੀ interface declarations naming
            // that module — its object is linked later.
            let extern_satisfied = modules.iter().any(|m| {
                m.functions.iter().any(|f| {
                    f.extern_decl
                        && f.name
                            .split_once("::")
                            .is_some_and(|(module, _)| normalize_name(module) == import)
                })
            });
            if !index.contains_key(&import) && !extern_satisfied {
                return Err(format!(
                    "missing import: module '{}' imports unknown module '{import}' (v0.5-13)",
                    names[i]
                ));
            }
        }
    }
    fn visit(
        node: usize,
        modules: &[Module],
        names: &[String],
        index: &HashMap<String, usize>,
        state: &mut [u8],
    ) -> Result<(), String> {
        state[node] = 1;
        for import in &modules[node].imports {
            let Some(&next) = index.get(&normalize_name(import)) else {
                continue; // extern-satisfied import (v0.5-20)
            };
            if state[next] == 1 {
                return Err(format!(
                    "cyclic import: '{}' -> '{}' closes a cycle; cycles are rejected in this subset (v0.5-15)",
                    names[node], names[next]
                ));
            }
            if state[next] == 0 {
                visit(next, modules, names, index, state)?;
            }
        }
        state[node] = 2;
        Ok(())
    }
    let mut state = vec![0_u8; modules.len()];
    for i in 0..modules.len() {
        if state[i] == 0 {
            visit(i, &modules, &names, &index, &mut state)?;
        }
    }

    let mut functions_map: HashMap<(String, String), bool> = HashMap::new();
    for (i, module) in modules.iter().enumerate() {
        for f in &module.functions {
            if f.extern_decl {
                if let Some((module_name, fn_name)) = f.name.split_once("::") {
                    functions_map.insert((normalize_name(module_name), fn_name.to_owned()), true);
                }
            } else {
                functions_map.insert((names[i].clone(), f.name.clone()), f.public);
            }
        }
    }

    let mut linked = Module {
        name: None,
        imports: Vec::new(),
        storage: Vec::new(),
        structs: Vec::new(),
        enums: Vec::new(),
        functions: Vec::new(),
    };
    let mut storage_names = HashSet::new();
    for (i, module) in modules.into_iter().enumerate() {
        // Merge declarations, remapping nominal type indices.
        // Same-named types in different modules are rejected in
        // this subset rather than guessed apart.
        let mut struct_map = Vec::new();
        for decl in module.structs {
            if linked.structs.iter().any(|d| d.name == decl.name)
                || linked.enums.iter().any(|d| d.name == decl.name)
            {
                return Err(format!(
                    "duplicate type '{}' across modules (subset limit)",
                    decl.name
                ));
            }
            struct_map.push(linked.structs.len());
            linked.structs.push(decl);
        }
        let mut enum_map = Vec::new();
        for decl in module.enums {
            if linked.enums.iter().any(|d| d.name == decl.name)
                || linked.structs.iter().any(|d| d.name == decl.name)
            {
                return Err(format!(
                    "duplicate type '{}' across modules (subset limit)",
                    decl.name
                ));
            }
            enum_map.push(linked.enums.len());
            linked.enums.push(decl);
        }
        if linked.structs.len() > 256 || linked.enums.len() > 256 {
            return Err("type declaration limit (256, u8 type index) across modules".into());
        }
        for storage in module.storage {
            if !storage_names.insert(storage.name.clone()) {
                return Err(format!(
                    "duplicate storage '{}' across modules",
                    storage.name
                ));
            }
            linked.storage.push(storage);
        }
        let imports: Vec<String> = module.imports.iter().map(|i| normalize_name(i)).collect();
        let linker = Linker {
            modules: index.clone(),
            functions: functions_map.clone(),
            current: &names[i],
            imports: &imports,
            local: module.functions.iter().map(|f| f.name.clone()).collect(),
        };
        for mut f in module.functions {
            if f.extern_decl {
                // Keep the qualified interface name as-is; the
                // stable symbol derives from it (v0.5-20).
                remap_function_tys(&mut f, &struct_map, &enum_map);
                if !linked
                    .functions
                    .iter()
                    .any(|g| g.extern_decl && g.name == f.name)
                {
                    linked.functions.push(f);
                }
                continue;
            }
            linker.stmts(&mut f.body)?;
            remap_function_tys(&mut f, &struct_map, &enum_map);
            f.name = format!("{}::{}", names[i], f.name);
            linked.functions.push(f);
        }
    }
    // Whole-program link: a ਬਾਹਰੀ declaration whose definition is
    // present is dropped after signature verification; a mismatch
    // is an error, never guessed (v0.5-20).
    let mut kept = Vec::new();
    for f in linked.functions.iter().filter(|f| f.extern_decl) {
        if let Some(def) = linked
            .functions
            .iter()
            .find(|g| !g.extern_decl && g.name == f.name)
        {
            let same = def.result == f.result
                && def.params.len() == f.params.len()
                && def
                    .params
                    .iter()
                    .zip(&f.params)
                    .all(|((_, a), (_, b))| a == b);
            if !same {
                return Err(format!(
                    "ਬਾਹਰੀ declaration '{}' signature does not match its definition (v0.5-20)",
                    f.name
                ));
            }
        } else {
            kept.push(f.name.clone());
        }
    }
    linked
        .functions
        .retain(|f| !f.extern_decl || kept.contains(&f.name));
    Ok(linked)
}

fn remap_function_tys(f: &mut Function, structs: &[usize], enums: &[usize]) {
    for (_, ty) in &mut f.params {
        *ty = remap_ty(*ty, structs, enums);
    }
    f.result = remap_ty(f.result, structs, enums);
    if let Some(index) = f.drop_for {
        f.drop_for = Some(structs[index as usize] as u8);
    }
    fn walk(stmts: &mut [Stmt], structs: &[usize], enums: &[usize]) {
        for stmt in stmts {
            match stmt {
                Stmt::Bind(_, _, Some(ty), _, _) => *ty = remap_ty(*ty, structs, enums),
                Stmt::If(_, a, b) => {
                    walk(a, structs, enums);
                    walk(b, structs, enums);
                }
                Stmt::While(_, body) | Stmt::Unsafe(body) => walk(body, structs, enums),
                Stmt::Match(_, arms) => {
                    for (_, _, body) in arms {
                        walk(body, structs, enums);
                    }
                }
                _ => {}
            }
        }
    }
    walk(&mut f.body, structs, enums);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parser::parse_module;

    fn linked(sources: &[&str]) -> Result<Module, String> {
        link(
            sources
                .iter()
                .map(|s| parse_module(s))
                .collect::<Result<_, _>>()?,
        )
    }

    const MATH: &str = "ਮੋਡੀਊਲ ਗਣਿਤ;\n\
        ਜਨਤਕ ਕੰਮ ਜੋੜ(ਅ: ਪੂਰਨ੩੨, ਬ: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਅ + ਬ; }\n\
        ਕੰਮ ਲੁਕਿਆ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 1; }";

    #[test]
    fn v05_modules_subset() {
        // v0.5-11: public export accessible (aliases ਵੀ).
        let m = linked(&[
            MATH,
            "ਇਕਾਈ ਪਰਖ; ਲਿਆਓ ਗਣਿਤ;\n\
             ਸਾਂਝਾ ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਗਣਿਤ::ਜੋੜ(20, 22); }",
        ])
        .unwrap();
        crate::check::check_module(&m.functions, &m.storage, &m.structs, &m.enums).unwrap();
        let ir = crate::llvm::emit_module(
            &m.functions,
            &m.storage,
            &m.structs,
            &m.enums,
            Some("ਪਰਖ::ਮੁੱਖ"),
            &[],
        )
        .unwrap();
        assert!(ir.contains("nirmal_entry"), "{ir}");
        // v0.5-12: private item rejected.
        let err = linked(&[
            MATH,
            "ਮੋਡੀਊਲ ਪਰਖ; ਵਰਤ ਗਣਿਤ;\n\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਗਣਿਤ::ਲੁਕਿਆ(); }",
        ])
        .unwrap_err();
        assert!(err.contains("private"), "{err}");
        // v0.5-13: missing import diagnosed (use without ਵਰਤ,
        // and import of an unknown module).
        let err = linked(&[
            MATH,
            "ਮੋਡੀਊਲ ਪਰਖ;\nਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਗਣਿਤ::ਜੋੜ(1, 2); }",
        ])
        .unwrap_err();
        assert!(err.contains("missing import"), "{err}");
        let err = linked(&["ਮੋਡੀਊਲ ਪਰਖ; ਵਰਤ ਨਹੀਂਹੈ;\nਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 0; }"]).unwrap_err();
        assert!(err.contains("missing import"), "{err}");
        // v0.5-14: duplicate normalized module name rejected
        // (ਸ਼ precomposed vs ਸ + nukta normalize alike).
        let err = linked(&[
            "ਮੋਡੀਊਲ ਸ਼ਬਦ;\nਕੰਮ ਅ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 1; }",
            "ਮੋਡੀਊਲ ਸ\u{0a3c}ਬਦ;\nਕੰਮ ਬ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 2; }",
        ])
        .unwrap_err();
        assert!(err.contains("duplicate module"), "{err}");
        // v0.5-15: cyclic imports rejected.
        let err = linked(&[
            "ਮੋਡੀਊਲ ਅ; ਵਰਤ ਬ;\nਕੰਮ f() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 1; }",
            "ਮੋਡੀਊਲ ਬ; ਵਰਤ ਅ;\nਕੰਮ g() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 2; }",
        ])
        .unwrap_err();
        assert!(err.contains("cyclic"), "{err}");
        // Single-argument qualified call (Variant-shaped) links too.
        let m = linked(&[
            "ਮੋਡੀਊਲ ਗਣਿਤ;\nਜਨਤਕ ਕੰਮ ਦੁੱਗਣਾ(ਅ: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਅ + ਅ; }",
            "ਮੋਡੀਊਲ ਪਰਖ; ਵਰਤ ਗਣਿਤ;\nਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਗਣਿਤ::ਦੁੱਗਣਾ(21); }",
        ])
        .unwrap();
        crate::check::check_module(&m.functions, &m.storage, &m.structs, &m.enums).unwrap();
    }
}
