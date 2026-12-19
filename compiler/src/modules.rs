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
//!
//! Cross-module generics (E91, v0.5-25): a public generic
//! function template, and generic struct/enum templates, in one
//! module can be used qualified from an importing module —
//! explicit `ਮੋਡ::ਨਾਂ<ਕਿਸਮ>(args)` / `ਮੋਡ::ਨਾਂ<ਕਿਸਮ> { ... }` /
//! `ਮੋਡ::ਨਾਂ<ਕਿਸਮ>::ਰੂਪ(x)` / type `ਮੋਡ::ਨਾਂ<ਕਿਸਮ>`, and bare
//! forms inferred only from exact-typed values (E90 rules,
//! never guessed). The linker monomorphizes by re-parsing the
//! defining module with the instantiation request, so the
//! template body resolves its own module's names exactly as a
//! local instantiation would; same type arguments reuse one
//! instantiation. Private generic functions, missing imports,
//! unknown modules/templates and wrong type-argument counts
//! are explicit errors. Qualified ordinary nominal types
//! `ਮੋਡ::ਨਾਂ` resolve the same way.
use crate::normalize_name;
use crate::parser::{
    parse_module_seeded, EnumDecl, Expr, Function, GenericTemplate, Module, Stmt, StructDecl, Ty,
};
use std::collections::{HashMap, HashSet};


/// Placeholder qualified name `ਮੋਡ::ਨਾਂ...`: the `::` comes
/// before any `<`. A mangled instantiation with a qualified
/// type argument (`ਜੋੜਾ<ਗਣਿਤ::ਬਿੰਦੂ>`) is not a placeholder.
fn is_placeholder(name: &str) -> bool {
    match name.split_once("::") {
        Some((head, _)) => !head.contains('<'),
        None => false,
    }
}

fn remap_ty(ty: Ty, structs: &[Ty], enums: &[Ty]) -> Ty {
    match ty {
        Ty::Struct(i) => structs.get(i as usize).copied().unwrap_or(Ty::Unit),
        Ty::Enum(i) => enums.get(i as usize).copied().unwrap_or(Ty::Unit),
        // v0.12-36: a raw pointer to a plain ਬਣਤਰ carries the
        // struct index in its packed code, so it must follow
        // the same remap or a qualified *ਮੋਡ::ਬਿੰਦੂ would point
        // at the wrong aggregate after linking. An unresolved
        // placeholder maps to the Unit sentinel and fails
        // checking, never a guessed aggregate.
        other if other.is_raw() => match other.raw_inner() {
            Some(Ty::Struct(i)) => match structs.get(i as usize) {
                Some(Ty::Struct(pos)) => {
                    if other.is_exclusive_ptr() {
                        Ty::raw_exclusive(Ty::Struct(*pos)).unwrap_or(Ty::Unit)
                    } else {
                        Ty::raw_shared(Ty::Struct(*pos)).unwrap_or(Ty::Unit)
                    }
                }
                _ => Ty::Unit,
            },
            _ => other,
        },
        other => other,
    }
}

/// Split `ਨਾਂ<args>` into (name, type-argument spellings).
fn split_generic(name: &str) -> Option<(&str, Vec<String>)> {
    let lt = name.find('<')?;
    if !name.ends_with('>') {
        return None;
    }
    let inner = &name[lt + 1..name.len() - 1];
    let mut args = Vec::new();
    let mut depth = 0isize;
    let mut start = 0;
    for (i, c) in inner.char_indices() {
        match c {
            '<' => depth += 1,
            '>' => depth -= 1,
            ',' if depth == 0 => {
                args.push(inner[start..i].to_owned());
                start = i + 1;
            }
            _ => {}
        }
    }
    args.push(inner[start..].to_owned());
    Some((&name[..lt], args))
}

/// Canonicalize ASCII width spellings inside a type-argument
/// spelling so mangled names match the defining re-parse.
fn normalize_spelling(s: &str) -> String {
    let mut out = s.to_owned();
    for (ascii, gurmukhi) in [
        ("ਪੂਰਨ੧੬", "ਪੂਰਨ੧੬"),
        ("ਪੂਰਨ16", "ਪੂਰਨ੧੬"),
        ("ਪੂਰਨ32", "ਪੂਰਨ੩੨"),
        ("ਪੂਰਨ64", "ਪੂਰਨ੬੪"),
        ("ਪੂਰਨ8", "ਪੂਰਨ੮"),
        ("ਕੁਦਰਤੀ16", "ਕੁਦਰਤੀ੧੬"),
        ("ਕੁਦਰਤੀ32", "ਕੁਦਰਤੀ੩੨"),
        ("ਕੁਦਰਤੀ64", "ਕੁਦਰਤੀ੬੪"),
        ("ਕੁਦਰਤੀ8", "ਕੁਦਰਤੀ੮"),
        ("ਦਸ਼ਮਲਵ32", "ਦਸ਼ਮਲਵ੩੨"),
        ("ਦਸ਼ਮਲਵ64", "ਦਸ਼ਮਲਵ੬੪"),
    ] {
        out = out.replace(ascii, gurmukhi);
    }
    out
}

/// Exact type spelling of a value for E90 inference, if the
/// value carries syntactic proof (ਤਰਕ/ਲਿਖਤ/ਅੱਖਰ literal,
/// ordinary/qualified struct or enum construction).
fn exact_spelling(expr: &Expr, module_names: &HashSet<String>) -> Option<String> {
    match expr {
        Expr::Bool(_) => Some("ਤਰਕ".into()),
        Expr::Text(_) => Some("ਲਿਖਤ".into()),
        Expr::Char(_) => Some("ਅੱਖਰ".into()),
        Expr::StructLit(name, _) => Some(name.clone()),
        Expr::Variant(name, _, _) if !module_names.contains(name.as_str()) => {
            Some(name.clone())
        }
        _ => None,
    }
}

struct State {
    names: Vec<String>,
    imports: Vec<Vec<String>>,
    modules: Vec<Module>,
    /// (module, function) -> public, ordinary functions only.
    functions: HashMap<(String, String), bool>,
    linked: Module,
    cache: HashMap<String, String>,
    in_progress: Vec<String>,
}

impl State {
    fn module_index(&self, name: &str) -> Option<usize> {
        let normalized = normalize_name(name);
        self.names.iter().position(|n| n == &normalized)
    }
    fn check_access(
        &self,
        caller: usize,
        defining: usize,
        item: &str,
        public: bool,
    ) -> Result<(), String> {
        if caller == defining {
            return Ok(());
        }
        if !self.imports[caller].iter().any(|i| i == &self.names[defining]) {
            return Err(format!(
                "missing import: module '{}' uses '{}::{item}' without ਵਰਤ {}; (v0.5-13)",
                self.names[caller], self.names[defining], self.names[defining]
            ));
        }
        if !public {
            return Err(format!(
                "private item '{}::{item}' is not accessible from module '{}'; mark it ਜਨਤਕ to export (v0.5-12)",
                self.names[defining], self.names[caller]
            ));
        }
        Ok(())
    }
    fn template(&self, defining: usize, kind: u8, name: &str) -> Option<GenericTemplate> {
        self.modules[defining]
            .generic_templates
            .iter()
            .find(|g| g.kind == kind && g.name == name)
            .cloned()
    }
    /// E90 inference against a template's patterns.
    fn infer(
        &self,
        template: &GenericTemplate,
        display: &str,
        pairs: &[(Option<usize>, Option<String>)],
    ) -> Result<Vec<String>, String> {
        let mut bound: Vec<Option<String>> = vec![None; template.type_params.len()];
        for (pattern, exact) in pairs {
            if let (Some(k), Some(spelling)) = (pattern, exact) {
                match &bound[*k] {
                    None => bound[*k] = Some(spelling.clone()),
                    Some(prev) if prev == spelling => {}
                    Some(_) => {
                        return Err(format!(
                            "cannot infer type arguments for '{display}': conflicting exact types for '{}'; write {display}<...> explicitly, never guessed",
                            template.type_params[*k]
                        ))
                    }
                }
            }
        }
        let mut out = Vec::new();
        for (k, slot) in bound.into_iter().enumerate() {
            match slot {
                Some(spelling) => out.push(spelling),
                None => {
                    return Err(format!(
                        "cannot infer type argument '{}' for '{display}' from an exact-typed value; write {display}<...> explicitly, never guessed",
                        template.type_params[k]
                    ))
                }
            }
        }
        Ok(out)
    }
    /// Monomorphize a template in its defining module for a
    /// qualified use; returns the linked name (function:
    /// `ਮੋਡ::ਨਾਂ<args>`, struct/enum: `ਨਾਂ<args>` decl name).
    fn instantiate(
        &mut self,
        caller: usize,
        defining: usize,
        kind: u8,
        name: &str,
        spellings: &[String],
    ) -> Result<String, String> {
        let template = self.template(defining, kind, name).ok_or_else(|| {
            format!(
                "unknown generic '{}' in module '{}'",
                name, self.names[defining]
            )
        })?;
        self.check_access(caller, defining, name, template.public)?;
        if template.type_params.len() != spellings.len() {
            return Err(format!(
                "generic '{}' in module '{}' takes {} type argument(s), got {}",
                name,
                self.names[defining],
                template.type_params.len(),
                spellings.len()
            ));
        }
        let spellings: Vec<String> = spellings.iter().map(|s| normalize_spelling(s)).collect();
        let mangled = format!("{name}<{}>", spellings.join(","));
        let resolved = if kind == 0 {
            format!("{}::{mangled}", self.names[defining])
        } else {
            mangled.clone()
        };
        let key = format!("{defining}|{kind}|{mangled}");
        if let Some(done) = self.cache.get(&key) {
            return Ok(done.clone());
        }
        if self.in_progress.contains(&key) {
            if kind == 0 {
                // Recursive generic function, same arguments:
                // plain recursion, instantiation is in flight.
                return Ok(resolved);
            }
            return Err(format!(
                "recursive generic '{name}' across modules is not supported"
            ));
        }
        // Seed nominal declarations from other modules so they
        // can appear as type arguments; the defining module's
        // own declarations are recreated by the re-parse.
        let defining_names: HashSet<String> = self.modules[defining]
            .structs
            .iter()
            .map(|d| d.name.clone())
            .chain(self.modules[defining].enums.iter().map(|d| d.name.clone()))
            .chain(
                self.modules[defining]
                    .generic_templates
                    .iter()
                    .map(|g| g.name.clone()),
            )
            .collect();
        let mut seed_struct_names: Vec<String> = Vec::new();
        let mut seed_enum_names: Vec<String> = Vec::new();
        for (m, module) in self.modules.iter().enumerate() {
            if m == defining {
                continue;
            }
            for decl in &module.structs {
                // Placeholders naming the defining module
                // resolve to it; seeding them would recurse.
                let own_placeholder = decl
                    .name
                    .split_once("::")
                    .is_some_and(|(m, _)| normalize_name(m) == self.names[defining]);
                if !own_placeholder
                    && !defining_names.contains(&decl.name)
                    && !seed_struct_names.contains(&decl.name)
                {
                    seed_struct_names.push(decl.name.clone());
                }
            }
            for decl in &module.enums {
                let own_placeholder = decl
                    .name
                    .split_once("::")
                    .is_some_and(|(m, _)| normalize_name(m) == self.names[defining]);
                if !own_placeholder
                    && !defining_names.contains(&decl.name)
                    && !seed_enum_names.contains(&decl.name)
                {
                    seed_enum_names.push(decl.name.clone());
                }
            }
        }
        let defining_structs: Vec<String> = self.modules[defining]
            .structs
            .iter()
            .map(|d| d.name.clone())
            .collect();
        let defining_enums: Vec<String> = self.modules[defining]
            .enums
            .iter()
            .map(|d| d.name.clone())
            .collect();
        let seed_ty = |ty: Ty, origin: usize, state: &State| -> Ty {
            match ty {
                Ty::Struct(i) => {
                    let decl_name = &state.modules[origin].structs[i as usize].name;
                    if let Some(pos) = seed_struct_names.iter().position(|n| n == decl_name) {
                        Ty::Struct(pos as u8)
                    } else if let Some(pos) =
                        defining_structs.iter().position(|n| n == decl_name)
                    {
                        Ty::Struct((seed_struct_names.len() + pos) as u8)
                    } else {
                        Ty::Unit
                    }
                }
                Ty::Enum(i) => {
                    let decl_name = &state.modules[origin].enums[i as usize].name;
                    if let Some(pos) = seed_enum_names.iter().position(|n| n == decl_name) {
                        Ty::Enum(pos as u8)
                    } else if let Some(pos) = defining_enums.iter().position(|n| n == decl_name)
                    {
                        Ty::Enum((seed_enum_names.len() + pos) as u8)
                    } else {
                        Ty::Unit
                    }
                }
                other => other,
            }
        };
        let mut seed_structs = Vec::new();
        for decl_name in &seed_struct_names {
            for (m, module) in self.modules.iter().enumerate() {
                if m == defining {
                    continue;
                }
                if let Some(decl) = module.structs.iter().find(|d| &d.name == decl_name) {
                    seed_structs.push(StructDecl {
                        name: decl.name.clone(),
                        fields: decl
                            .fields
                            .iter()
                            .map(|(f, ty)| (f.clone(), seed_ty(*ty, m, self)))
                            .collect(),
                        c_layout: decl.c_layout,
                        has_drop: decl.has_drop,
                    });
                    break;
                }
            }
        }
        let mut seed_enums = Vec::new();
        for decl_name in &seed_enum_names {
            for (m, module) in self.modules.iter().enumerate() {
                if m == defining {
                    continue;
                }
                if let Some(decl) = module.enums.iter().find(|d| &d.name == decl_name) {
                    seed_enums.push(EnumDecl {
                        name: decl.name.clone(),
                        variants: decl
                            .variants
                            .iter()
                            .map(|(v, ty)| (v.clone(), ty.map(|ty| seed_ty(ty, m, self))))
                            .collect(),
                    });
                    break;
                }
            }
        }
        let source = self.modules[defining].source.clone();
        self.in_progress.push(key.clone());
        let reparsed = parse_module_seeded(
            &source,
            seed_structs,
            seed_enums,
            &[(kind, name.to_owned(), spellings)],
        );
        let result = reparsed.and_then(|module| {
            self.merge_instantiation(defining, module, &seed_struct_names, &seed_enum_names)
        });
        self.in_progress.retain(|k| k != &key);
        result?;
        // Verify the instantiation actually landed.
        let landed = if kind == 0 {
            self.linked.functions.iter().any(|f| f.name == resolved)
        } else if kind == 1 {
            self.linked.structs.iter().any(|d| d.name == resolved)
        } else {
            self.linked.enums.iter().any(|d| d.name == resolved)
        };
        if !landed {
            return Err(format!(
                "cross-module generic '{name}' instantiation produced no declaration"
            ));
        }
        self.cache.insert(key, resolved.clone());
        Ok(resolved)
    }
    /// Merge declarations and instantiation functions from a
    /// defining-module re-parse into the linked module.
    fn merge_instantiation(
        &mut self,
        defining: usize,
        module: Module,
        seed_struct_names: &[String],
        seed_enum_names: &[String],
    ) -> Result<(), String> {
        // Declaration index maps for the re-parse: placeholder
        // names resolve through the linker, known names map to
        // the linked declaration, new instantiation decls are
        // appended (fields filled after both maps exist).
        let mut struct_map: Vec<Ty> = Vec::new();
        let mut new_structs: Vec<usize> = Vec::new();
        for (i, decl) in module.structs.iter().enumerate() {
            if is_placeholder(&decl.name) {
                // Seed placeholders resolve as their origin
                // module (the use site), not the defining one.
                let caller = if seed_struct_names.contains(&decl.name) {
                    self.modules
                        .iter()
                        .position(|m| m.structs.iter().any(|d| d.name == decl.name))
                        .unwrap_or(defining)
                } else {
                    defining
                };
                // A seed placeholder whose instantiation is
                // already in flight maps to its linked decl;
                // it is not a recursive definition.
                let ty = match self.resolve_placeholder(caller, &decl.name) {
                    Ok((ty, _)) => ty,
                    Err(e) if e.contains("recursive generic") => {
                        let rest = decl.name.split_once("::").map(|(_, r)| r).unwrap_or("");
                        match self.linked.structs.iter().position(|d| d.name == rest) {
                            Some(pos) => Ty::Struct(pos as u8),
                            None => Ty::Unit,
                        }
                    }
                    Err(e) => return Err(e),
                };
                struct_map.push(ty);
            } else if let Some(pos) = self.linked.structs.iter().position(|d| d.name == decl.name)
            {
                struct_map.push(Ty::Struct(pos as u8));
            } else {
                if self.linked.structs.len() >= 256 {
                    return Err("type declaration limit (256, u8 type index) across modules".into());
                }
                struct_map.push(Ty::Struct(self.linked.structs.len() as u8));
                self.linked.structs.push(StructDecl {
                    name: decl.name.clone(),
                    fields: Vec::new(),
                    c_layout: decl.c_layout,
                    has_drop: decl.has_drop,
                });
                new_structs.push(i);
            }
        }
        let mut enum_map: Vec<Ty> = Vec::new();
        let mut new_enums: Vec<usize> = Vec::new();
        for (i, decl) in module.enums.iter().enumerate() {
            if is_placeholder(&decl.name) {
                let caller = if seed_enum_names.contains(&decl.name) {
                    self.modules
                        .iter()
                        .position(|m| m.enums.iter().any(|d| d.name == decl.name))
                        .unwrap_or(defining)
                } else {
                    defining
                };
                let ty = match self.resolve_placeholder(caller, &decl.name) {
                    Ok((ty, _)) => ty,
                    Err(e) if e.contains("recursive generic") => {
                        let rest = decl.name.split_once("::").map(|(_, r)| r).unwrap_or("");
                        match self.linked.enums.iter().position(|d| d.name == rest) {
                            Some(pos) => Ty::Enum(pos as u8),
                            None => Ty::Unit,
                        }
                    }
                    Err(e) => return Err(e),
                };
                enum_map.push(ty);
            } else if let Some(pos) = self.linked.enums.iter().position(|d| d.name == decl.name) {
                enum_map.push(Ty::Enum(pos as u8));
            } else {
                if self.linked.enums.len() >= 256 {
                    return Err("type declaration limit (256, u8 type index) across modules".into());
                }
                enum_map.push(Ty::Enum(self.linked.enums.len() as u8));
                self.linked.enums.push(EnumDecl {
                    name: decl.name.clone(),
                    variants: Vec::new(),
                });
                new_enums.push(i);
            }
        }
        for i in new_structs {
            let decl = &module.structs[i];
            let fields: Vec<(String, Ty)> = decl
                .fields
                .iter()
                .map(|(f, ty)| (f.clone(), remap_ty(*ty, &struct_map, &enum_map)))
                .collect();
            if let Ty::Struct(pos) = struct_map[i] {
                self.linked.structs[pos as usize].fields = fields;
            }
        }
        for i in new_enums {
            let decl = &module.enums[i];
            let variants: Vec<(String, Option<Ty>)> = decl
                .variants
                .iter()
                .map(|(v, ty)| (v.clone(), ty.map(|ty| remap_ty(ty, &struct_map, &enum_map))))
                .collect();
            if let Ty::Enum(pos) = enum_map[i] {
                self.linked.enums[pos as usize].variants = variants;
            }
        }
        // Instantiation functions: names the defining module
        // did not originally declare as ordinary functions.
        let original: HashSet<String> = self.modules[defining]
            .functions
            .iter()
            .map(|f| f.name.clone())
            .collect();
        let local: HashSet<String> = module
            .functions
            .iter()
            .filter(|f| !f.extern_decl)
            .map(|f| f.name.clone())
            .collect();
        for mut function in module.functions {
            if function.extern_decl || original.contains(&function.name) {
                continue;
            }
            let linked_name = format!("{}::{}", self.names[defining], function.name);
            if self.linked.functions.iter().any(|f| f.name == linked_name) {
                continue;
            }
            self.stmts(defining, &local, &mut function.body)?;
            remap_function_tys(&mut function, &struct_map, &enum_map);
            function.name = linked_name;
            function.public = true;
            self.linked.functions.push(function);
        }
        Ok(())
    }
    /// Resolve a placeholder `ਮੋਡ::ਨਾਂ` / `ਮੋਡ::ਨਾਂ<args>` to
    /// the linked type and declaration name.
    fn resolve_placeholder(
        &mut self,
        caller: usize,
        full: &str,
    ) -> Result<(Ty, String), String> {
        let (module_name, rest) = full
            .split_once("::")
            .ok_or_else(|| format!("unknown type '{full}'"))?;
        let defining = self.module_index(module_name).ok_or_else(|| {
            format!(
                "unknown module '{module_name}' in qualified type '{full}'"
            )
        })?;
        if let Some((name, args)) = split_generic(rest) {
            // Generic struct or enum template.
            for kind in [1u8, 2u8] {
                if self.template(defining, kind, name).is_some() {
                    let resolved = self.instantiate(caller, defining, kind, name, &args)?;
                    let ty = if kind == 1 {
                        let pos = self
                            .linked
                            .structs
                            .iter()
                            .position(|d| d.name == resolved)
                            .ok_or_else(|| format!("unknown type '{full}'"))?;
                        Ty::Struct(pos as u8)
                    } else {
                        let pos = self
                            .linked
                            .enums
                            .iter()
                            .position(|d| d.name == resolved)
                            .ok_or_else(|| format!("unknown type '{full}'"))?;
                        Ty::Enum(pos as u8)
                    };
                    return Ok((ty, resolved));
                }
            }
            return Err(format!(
                "unknown generic type '{name}' in module '{}'",
                self.names[defining]
            ));
        }
        // Ordinary nominal type, or bare generic (rejected).
        self.check_access(caller, defining, rest, true)?;
        if self.modules[defining]
            .structs
            .iter()
            .any(|d| d.name == rest)
        {
            let pos = self
                .linked
                .structs
                .iter()
                .position(|d| d.name == rest)
                .ok_or_else(|| format!("unknown type '{full}'"))?;
            return Ok((Ty::Struct(pos as u8), rest.to_owned()));
        }
        if self.modules[defining].enums.iter().any(|d| d.name == rest) {
            let pos = self
                .linked
                .enums
                .iter()
                .position(|d| d.name == rest)
                .ok_or_else(|| format!("unknown type '{full}'"))?;
            return Ok((Ty::Enum(pos as u8), rest.to_owned()));
        }
        for kind in [1u8, 2u8] {
            if self.template(defining, kind, rest).is_some() {
                return Err(format!(
                    "generic type '{full}' needs explicit type arguments {full}<...>; never guessed"
                ));
            }
        }
        Err(format!(
            "unknown type '{rest}' in module '{}'",
            self.names[defining]
        ))
    }
    fn qualified_fn(
        &mut self,
        caller: usize,
        module_name: &str,
        name: &str,
        args: &[Expr],
    ) -> Result<String, String> {
        // Separate compilation (v0.5-20): ਬਾਹਰੀ interface
        // declaration in the caller module satisfies the
        // qualified call without the defining module present.
        let extern_name = format!("{module_name}::{name}");
        if self.module_index(module_name).is_none()
            && self
                .functions
                .contains_key(&(normalize_name(module_name), name.to_owned()))
        {
            return Ok(extern_name);
        }
        let defining = self.module_index(module_name).ok_or_else(|| {
            format!("unknown function '{name}' in module '{module_name}'")
        })?;
        if let Some((template_name, spellings)) = split_generic(name) {
            if self.template(defining, 0, template_name).is_none() {
                return Err(format!(
                    "unknown generic function '{template_name}' in module '{}'",
                    self.names[defining]
                ));
            }
            return self.instantiate(caller, defining, 0, template_name, &spellings);
        }
        if let Some(public) = self
            .functions
            .get(&(self.names[defining].clone(), name.to_owned()))
            .copied()
        {
            self.check_access(caller, defining, name, public)?;
            return Ok(format!("{}::{name}", self.names[defining]));
        }
        if let Some(template) = self.template(defining, 0, name) {
            // Bare qualified generic call: E90 inference.
            if template.patterns.len() != args.len() {
                return Err(format!(
                    "generic function '{name}' takes {} argument(s), got {}",
                    template.patterns.len(),
                    args.len()
                ));
            }
            let module_names: HashSet<String> = self.names.iter().cloned().collect();
            let pairs: Vec<(Option<usize>, Option<String>)> = template
                .patterns
                .iter()
                .zip(args.iter())
                .map(|((_, pattern), arg)| (*pattern, exact_spelling(arg, &module_names)))
                .collect();
            let display = format!("{}::{name}", self.names[defining]);
            let spellings = self.infer(&template, &display, &pairs)?;
            return self.instantiate(caller, defining, 0, name, &spellings);
        }
        Err(format!(
            "unknown function '{name}' in module '{}'",
            self.names[defining]
        ))
    }
    fn expr(
        &mut self,
        caller: usize,
        local: &HashSet<String>,
        expr: &mut Expr,
    ) -> Result<(), String> {
        match expr {
            Expr::Call(name, args, _) => {
                if local.contains(name.as_str()) {
                    *name = format!("{}::{name}", self.names[caller]);
                }
                for arg in args {
                    self.expr(caller, local, arg)?;
                }
            }
            Expr::QualifiedCall(module, name, args, span) => {
                let mut args = std::mem::take(args);
                for arg in &mut args {
                    self.expr(caller, local, arg)?;
                }
                let target = self.qualified_fn(caller, module, name, &args)?;
                let span = *span;
                *expr = Expr::Call(target, args, span);
            }
            Expr::Variant(module, name, payload) => {
                if is_placeholder(module) {
                    // Qualified generic/ordinary enum use.
                    if let Some(payload) = payload {
                        self.expr(caller, local, payload)?;
                    }
                    let full = module.clone();
                    let resolved = if split_generic(&full).is_some()
                        || self
                            .module_index(full.split("::").next().unwrap_or(""))
                            .is_some_and(|defining| {
                                let rest = full.split_once("::").map(|(_, r)| r).unwrap_or("");
                                self.modules[defining]
                                    .enums
                                    .iter()
                                    .any(|d| d.name == rest)
                            }) {
                        self.resolve_placeholder(caller, &full)?.1
                    } else {
                        // Bare qualified generic enum: infer
                        // from the exact-typed payload (E90).
                        let (module_name, rest) = full.split_once("::").unwrap();
                        let defining = self.module_index(module_name).ok_or_else(|| {
                            format!("unknown module '{module_name}' in qualified type '{full}'")
                        })?;
                        let template = self.template(defining, 2, rest).ok_or_else(|| {
                            format!(
                                "unknown generic enum '{rest}' in module '{}'",
                                self.names[defining]
                            )
                        })?;
                        let pattern = template
                            .patterns
                            .iter()
                            .find(|(variant, _)| variant == name)
                            .map(|(_, pattern)| *pattern)
                            .ok_or_else(|| {
                                format!(
                                    "unknown variant '{name}' of generic enum '{full}'"
                                )
                            })?;
                        let module_names: HashSet<String> =
                            self.names.iter().cloned().collect();
                        let pairs = vec![(
                            pattern,
                            payload
                                .as_deref()
                                .and_then(|p| exact_spelling(p, &module_names)),
                        )];
                        let spellings = self.infer(&template, &full, &pairs)?;
                        self.instantiate(caller, defining, 2, rest, &spellings)?
                    };
                    *module = resolved;
                } else if self.module_index(module).is_some() {
                    // Single-argument qualified call parses as
                    // Variant; it is a module call only when
                    // the head names a known module.
                    let arg = payload.take().ok_or_else(|| {
                        format!("module call '{module}::{name}' requires arguments")
                    })?;
                    let mut arg = *arg;
                    self.expr(caller, local, &mut arg)?;
                    let target = self.qualified_fn(caller, module, name, &[arg.clone()])?;
                    *expr = Expr::Call(target, vec![arg], 0);
                } else if let Some(payload) = payload {
                    self.expr(caller, local, payload)?;
                }
            }
            Expr::StructLit(name, inits) => {
                for (_, value) in inits.iter_mut() {
                    self.expr(caller, local, value)?;
                }
                if is_placeholder(name) {
                    let full = name.clone();
                    let (module_name, rest) = full.split_once("::").unwrap();
                    let defining = self.module_index(module_name).ok_or_else(|| {
                        format!("unknown module '{module_name}' in qualified type '{full}'")
                    })?;
                    if split_generic(&full).is_some()
                        || self.modules[defining]
                            .structs
                            .iter()
                            .any(|d| d.name == rest)
                    {
                        *name = self.resolve_placeholder(caller, &full)?.1;
                    } else {
                        // Bare qualified generic struct
                        // construction: infer from exact-typed
                        // field values (E90).
                        let template = self.template(defining, 1, rest).ok_or_else(|| {
                            format!(
                                "unknown generic struct '{rest}' in module '{}'",
                                self.names[defining]
                            )
                        })?;
                        let module_names: HashSet<String> =
                            self.names.iter().cloned().collect();
                        let pairs: Vec<(Option<usize>, Option<String>)> = inits
                            .iter()
                            .map(|(field, value)| {
                                let pattern = template
                                    .patterns
                                    .iter()
                                    .find(|(f, _)| f == field)
                                    .and_then(|(_, pattern)| *pattern);
                                (pattern, exact_spelling(value, &module_names))
                            })
                            .collect();
                        let spellings = self.infer(&template, &full, &pairs)?;
                        *name = self.instantiate(caller, defining, 1, rest, &spellings)?;
                    }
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
            Expr::Index(_, index, _) => self.expr(caller, local, index)?,
            Expr::Unary(_, arg) => self.expr(caller, local, arg)?,
            Expr::Binary(_, lhs, rhs) => {
                self.expr(caller, local, lhs)?;
                self.expr(caller, local, rhs)?;
            }
            Expr::Field(base, _) => self.expr(caller, local, base)?,
            Expr::ClosurePair(worker, captures, _) => {
                // Closure worker (v0.12-39, two captures
                // v0.12-42) resolves in the caller's module
                // exactly like a direct call; an imported
                // worker stays bare and the checker rejects
                // it (no qualified form).
                if local.contains(worker.as_str()) {
                    *worker = format!("{}::{worker}", self.names[caller]);
                }
                for capture in captures {
                    self.expr(caller, local, capture)?;
                }
            }
        }
        Ok(())
    }
    fn stmts(
        &mut self,
        caller: usize,
        local: &HashSet<String>,
        stmts: &mut [Stmt],
    ) -> Result<(), String> {
        for stmt in stmts {
            match stmt {
                Stmt::Bind(_, _, _, e, _)
                | Stmt::Assign(_, e, _)
                | Stmt::DerefAssign(_, e)
                | Stmt::Eval(e) => self.expr(caller, local, e)?,
                Stmt::Store(_, index, value, _) => {
                    self.expr(caller, local, index)?;
                    self.expr(caller, local, value)?;
                }
                Stmt::Return(Some(e), _) => self.expr(caller, local, e)?,
                Stmt::Return(None, _) | Stmt::Break | Stmt::Continue => {}
                Stmt::If(cond, then, otherwise) => {
                    self.expr(caller, local, cond)?;
                    self.stmts(caller, local, then)?;
                    self.stmts(caller, local, otherwise)?;
                }
                Stmt::While(cond, body) => {
                    self.expr(caller, local, cond)?;
                    self.stmts(caller, local, body)?;
                }
                Stmt::Unsafe(body) => self.stmts(caller, local, body)?,
                Stmt::FieldAssign(_, _, e) => self.expr(caller, local, e)?,
                Stmt::Match(scrutinee, arms) => {
                    self.expr(caller, local, scrutinee)?;
                    for (_, _, body) in arms {
                        self.stmts(caller, local, body)?;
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
    let imports: Vec<Vec<String>> = modules
        .iter()
        .map(|m| m.imports.iter().map(|i| normalize_name(i)).collect())
        .collect();
    let mut state = State {
        names: names.clone(),
        imports,
        modules,
        functions: functions_map,
        linked: Module {
            name: None,
            imports: Vec::new(),
            storage: Vec::new(),
            structs: Vec::new(),
            enums: Vec::new(),
            functions: Vec::new(),
            generic_templates: Vec::new(),
            source: String::new(),
            qualified_uses: false,
        },
        cache: HashMap::new(),
        in_progress: Vec::new(),
    };
    // Merge ordinary declarations first (placeholder qualified
    // types resolve afterwards, once every defining declaration
    // is present). Same-named types in different modules are
    // rejected in this subset rather than guessed apart.
    let mut struct_maps: Vec<Vec<Option<Ty>>> = Vec::new();
    let mut enum_maps: Vec<Vec<Option<Ty>>> = Vec::new();
    let mut storage_names = HashSet::new();
    for i in 0..state.modules.len() {
        let mut struct_map = Vec::new();
        for decl in state.modules[i].structs.clone() {
            if is_placeholder(&decl.name) {
                struct_map.push(None);
                continue;
            }
            if state.linked.structs.iter().any(|d| d.name == decl.name)
                || state.linked.enums.iter().any(|d| d.name == decl.name)
            {
                return Err(format!(
                    "duplicate type '{}' across modules (subset limit)",
                    decl.name
                ));
            }
            struct_map.push(Some(Ty::Struct(state.linked.structs.len() as u8)));
            state.linked.structs.push(decl);
        }
        let mut enum_map = Vec::new();
        for decl in state.modules[i].enums.clone() {
            if is_placeholder(&decl.name) {
                enum_map.push(None);
                continue;
            }
            if state.linked.enums.iter().any(|d| d.name == decl.name)
                || state.linked.structs.iter().any(|d| d.name == decl.name)
            {
                return Err(format!(
                    "duplicate type '{}' across modules (subset limit)",
                    decl.name
                ));
            }
            enum_map.push(Some(Ty::Enum(state.linked.enums.len() as u8)));
            state.linked.enums.push(decl);
        }
        if state.linked.structs.len() > 256 || state.linked.enums.len() > 256 {
            return Err("type declaration limit (256, u8 type index) across modules".into());
        }
        struct_maps.push(struct_map);
        enum_maps.push(enum_map);
        for storage in state.modules[i].storage.clone() {
            if !storage_names.insert(storage.name.clone()) {
                return Err(format!(
                    "duplicate storage '{}' across modules",
                    storage.name
                ));
            }
            state.linked.storage.push(storage);
        }
    }
    // Declaration field types still carry per-module indices:
    // remap them through each module's map, resolving
    // qualified placeholders (E91).
    for i in 0..state.modules.len() {
        let struct_map = resolve_map(&mut state, i, &struct_maps[i], true)?;
        let enum_map = resolve_map(&mut state, i, &enum_maps[i], false)?;
        for (decl_index, decl) in state.modules[i].structs.iter().enumerate() {
            if is_placeholder(&decl.name) {
                continue;
            }
            if let Some(Ty::Struct(pos)) = struct_maps[i][decl_index] {
                let fields: Vec<(String, Ty)> = decl
                    .fields
                    .iter()
                    .map(|(f, ty)| (f.clone(), remap_ty(*ty, &struct_map, &enum_map)))
                    .collect();
                state.linked.structs[pos as usize].fields = fields;
            }
        }
        for (decl_index, decl) in state.modules[i].enums.iter().enumerate() {
            if is_placeholder(&decl.name) {
                continue;
            }
            if let Some(Ty::Enum(pos)) = enum_maps[i][decl_index] {
                let variants: Vec<(String, Option<Ty>)> = decl
                    .variants
                    .iter()
                    .map(|(v, ty)| (v.clone(), ty.map(|ty| remap_ty(ty, &struct_map, &enum_map))))
                    .collect();
                state.linked.enums[pos as usize].variants = variants;
            }
        }
        struct_maps[i] = struct_map.into_iter().map(Some).collect();
        enum_maps[i] = enum_map.into_iter().map(Some).collect();
    }
    // Rewrite and merge functions module by module.
    for i in 0..state.modules.len() {
        let struct_map: Vec<Ty> = struct_maps[i].iter().map(|t| t.unwrap_or(Ty::Unit)).collect();
        let enum_map: Vec<Ty> = enum_maps[i].iter().map(|t| t.unwrap_or(Ty::Unit)).collect();
        let local: HashSet<String> = state.modules[i]
            .functions
            .iter()
            .filter(|f| !f.extern_decl)
            .map(|f| f.name.clone())
            .collect();
        let functions = std::mem::take(&mut state.modules[i].functions);
        for mut f in functions {
            if f.extern_decl {
                // Keep the qualified interface name as-is; the
                // stable symbol derives from it (v0.5-20).
                remap_function_tys(&mut f, &struct_map, &enum_map);
                if !state
                    .linked
                    .functions
                    .iter()
                    .any(|g| g.extern_decl && g.name == f.name)
                {
                    state.linked.functions.push(f);
                }
                continue;
            }
            state.stmts(i, &local, &mut f.body)?;
            remap_function_tys(&mut f, &struct_map, &enum_map);
            f.name = format!("{}::{}", state.names[i], f.name);
            state.linked.functions.push(f);
        }
    }
    // Whole-program link: a ਬਾਹਰੀ declaration whose definition is
    // present is dropped after signature verification; a mismatch
    // is an error, never guessed (v0.5-20).
    let mut kept = Vec::new();
    for f in state.linked.functions.iter().filter(|f| f.extern_decl) {
        if let Some(def) = state
            .linked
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
    state
        .linked
        .functions
        .retain(|f| !f.extern_decl || kept.contains(&f.name));
    Ok(state.linked)
}

/// Resolve one module's placeholder map entries. A bare
/// generic placeholder (construction inference site, or a
/// bare generic type annotation) maps to a Unit sentinel:
/// construction sites rename to the inferred instantiation,
/// and a bare generic annotation then fails type checking —
/// rejected, never guessed.
fn resolve_map(
    state: &mut State,
    module: usize,
    map: &[Option<Ty>],
    structs: bool,
) -> Result<Vec<Ty>, String> {
    let mut out = Vec::new();
    for (decl_index, entry) in map.iter().enumerate() {
        match entry {
            Some(ty) => out.push(*ty),
            None => {
                let name = if structs {
                    state.modules[module].structs[decl_index].name.clone()
                } else {
                    state.modules[module].enums[decl_index].name.clone()
                };
                if split_generic(&name).is_some() {
                    out.push(state.resolve_placeholder(module, &name)?.0);
                } else {
                    // Ordinary qualified type resolves; bare
                    // generic stays a sentinel (see above).
                    match state.resolve_placeholder(module, &name) {
                        Ok((ty, _)) => out.push(ty),
                        Err(_) => out.push(Ty::Unit),
                    }
                }
            }
        }
    }
    Ok(out)
}

fn remap_function_tys(f: &mut Function, structs: &[Ty], enums: &[Ty]) {
    for (_, ty) in &mut f.params {
        *ty = remap_ty(*ty, structs, enums);
    }
    f.result = remap_ty(f.result, structs, enums);
    if let Some(index) = f.drop_for {
        if let Ty::Struct(pos) = remap_ty(Ty::Struct(index), structs, enums) {
            f.drop_for = Some(pos);
        }
    }
    // Layout queries carry a type (v0.12-24), so their struct/
    // enum index must follow the same remap as annotations;
    // a qualified placeholder ਆਕਾਰ(ਮੋਡ::ਨਾਂ) resolves through
    // the struct map exactly like a qualified type position.
    fn walk_expr(expr: &mut Expr, structs: &[Ty], enums: &[Ty]) {
        match expr {
            Expr::LayoutSize(ty) | Expr::LayoutOffset(ty, _) => {
                *ty = remap_ty(*ty, structs, enums)
            }
            Expr::Field(base, _) | Expr::Unary(_, base) => walk_expr(base, structs, enums),
            Expr::Binary(_, lhs, rhs) => {
                walk_expr(lhs, structs, enums);
                walk_expr(rhs, structs, enums);
            }
            Expr::Index(_, index, _) => walk_expr(index, structs, enums),
            Expr::Call(_, args, _) | Expr::QualifiedCall(_, _, args, _) => {
                for arg in args {
                    walk_expr(arg, structs, enums);
                }
            }
            Expr::StructLit(_, inits) => {
                for (_, value) in inits {
                    walk_expr(value, structs, enums);
                }
            }
            Expr::Variant(_, _, Some(payload)) => walk_expr(payload, structs, enums),
            Expr::ClosurePair(_, captures, _) => {
                for capture in captures {
                    walk_expr(capture, structs, enums);
                }
            }
            _ => {}
        }
    }
    fn walk(stmts: &mut [Stmt], structs: &[Ty], enums: &[Ty]) {
        for stmt in stmts {
            match stmt {
                Stmt::Bind(_, _, ty, expr, _) => {
                    if let Some(ty) = ty {
                        *ty = remap_ty(*ty, structs, enums);
                    }
                    walk_expr(expr, structs, enums);
                }
                Stmt::Assign(_, expr, _)
                | Stmt::DerefAssign(_, expr)
                | Stmt::Eval(expr)
                | Stmt::FieldAssign(_, _, expr) => walk_expr(expr, structs, enums),
                Stmt::Store(_, index, value, _) => {
                    walk_expr(index, structs, enums);
                    walk_expr(value, structs, enums);
                }
                Stmt::Return(Some(expr), _) => walk_expr(expr, structs, enums),
                Stmt::If(cond, a, b) => {
                    walk_expr(cond, structs, enums);
                    walk(a, structs, enums);
                    walk(b, structs, enums);
                }
                Stmt::While(cond, body) => {
                    walk_expr(cond, structs, enums);
                    walk(body, structs, enums);
                }
                Stmt::Unsafe(body) => walk(body, structs, enums),
                Stmt::Match(scrutinee, arms) => {
                    walk_expr(scrutinee, structs, enums);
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

    #[test]
    fn e91_cross_module_generics() {
        const LIB: &str = "ਮੋਡੀਊਲ ਗਣਿਤ;\n\
            ਜਨਤਕ ਕੰਮ ਪਛਾਣ<T>(ਮੁੱਲ: T) -> T { ਵਾਪਸ ਮੁੱਲ; }\n\
            ਕੰਮ ਲੁਕਿਆ<T>(ਮੁੱਲ: T) -> T { ਵਾਪਸ ਮੁੱਲ; }\n\
            ਬਣਤਰ ਜੋੜਾ<T, U> { ਪਹਿਲਾ: T, ਦੂਜਾ: U }\n\
            ਚੋਣ ਹਾਲਤ<T> { ਮਿਲਿਆ(T), ਖਾਲੀਰੂਪ }\n\
            ਬਣਤਰ ਬਿੰਦੂ { x: ਪੂਰਨ੩੨, y: ਪੂਰਨ੩੨ }";
        // Explicit + bare-inferred qualified generic fn/struct/
        // enum, qualified ordinary type: links and checks.
        let m = linked(&[
            LIB,
            "ਮੋਡੀਊਲ ਪਰਖ; ਵਰਤ ਗਣਿਤ;\n\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {\n\
                 ਰੱਖ a = ਗਣਿਤ::ਪਛਾਣ<ਪੂਰਨ੩੨>(20);\n\
                 ਰੱਖ b: ਗਣਿਤ::ਜੋੜਾ<ਪੂਰਨ੩੨, ਪੂਰਨ੩੨> = ਗਣਿਤ::ਜੋੜਾ<ਪੂਰਨ੩੨, ਪੂਰਨ੩੨> { ਪਹਿਲਾ: 10, ਦੂਜਾ: 12 };\n\
                 ਰੱਖ c = ਗਣਿਤ::ਹਾਲਤ<ਪੂਰਨ੩੨>::ਮਿਲਿਆ(0);\n\
                 ਰੱਖ d = ਗਣਿਤ::ਪਛਾਣ(ਸੱਚ);\n\
                 ਰੱਖ e = ਗਣਿਤ::ਜੋੜਾ { ਪਹਿਲਾ: ਸੱਚ, ਦੂਜਾ: ਝੂਠ };\n\
                 ਰੱਖ f = ਗਣਿਤ::ਹਾਲਤ::ਮਿਲਿਆ(ਸੱਚ);\n\
                 ਰੱਖ g: ਗਣਿਤ::ਬਿੰਦੂ = ਗਣਿਤ::ਬਿੰਦੂ { x: 0, y: 0 };\n\
                 ਜੇ d && e.ਪਹਿਲਾ { ਵਾਪਸ a + b.ਪਹਿਲਾ + b.ਦੂਜਾ + g.x; }\n\
                 ਵਾਪਸ 0;\n\
             }",
        ])
        .unwrap();
        crate::check::check_module(&m.functions, &m.storage, &m.structs, &m.enums).unwrap();
        // Same type arguments reuse one instantiation.
        assert_eq!(
            m.functions
                .iter()
                .filter(|f| f.name == "ਗਣਿਤ::ਪਛਾਣ<ਪੂਰਨ੩੨>")
                .count(),
            1
        );
        // Private generic, missing import, wrong count, bare
        // inference without proof, bare generic type, unknown
        // module: all explicit errors, never guessed.
        for bad in [
            "ਮੋਡੀਊਲ ਪਰਖ; ਵਰਤ ਗਣਿਤ; ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਗਣਿਤ::ਲੁਕਿਆ<ਪੂਰਨ੩੨>(42); }",
            "ਮੋਡੀਊਲ ਪਰਖ; ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਗਣਿਤ::ਪਛਾਣ<ਪੂਰਨ੩੨>(42); }",
            "ਮੋਡੀਊਲ ਪਰਖ; ਵਰਤ ਗਣਿਤ; ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਗਣਿਤ::ਪਛਾਣ<ਪੂਰਨ੩੨, ਤਰਕ>(42); }",
            "ਮੋਡੀਊਲ ਪਰਖ; ਵਰਤ ਗਣਿਤ; ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਗਣਿਤ::ਪਛਾਣ(42); }",
            "ਮੋਡੀਊਲ ਪਰਖ; ਵਰਤ ਗਣਿਤ; ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਹੋਰ::ਪਛਾਣ<ਪੂਰਨ੩੨>(42); }",
        ] {
            assert!(linked(&[LIB, bad]).is_err(), "{bad}");
        }
        // Bare generic type annotation rejects at check.
        let m = linked(&[
            LIB,
            "ਮੋਡੀਊਲ ਪਰਖ; ਵਰਤ ਗਣਿਤ; ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ x: ਗਣਿਤ::ਜੋੜਾ = ਗਣਿਤ::ਜੋੜਾ { ਪਹਿਲਾ: ਸੱਚ, ਦੂਜਾ: ਝੂਠ }; ਵਾਪਸ 42; }",
        ])
        .unwrap();
        assert!(
            crate::check::check_module(&m.functions, &m.storage, &m.structs, &m.enums).is_err()
        );
    }

    #[test]
    fn v01224_cross_module_sizeof() {
        // ਆਕਾਰ/ਸਥਿਤੀ of a qualified imported plain struct:
        // the placeholder index remaps through the linker to
        // the defining declaration (field order, natural
        // alignment: {ਕੁਦਰਤੀ੮, ਪੂਰਨ੬੪} is 16, b at 8).
        let m = linked(&[
            "ਮੋਡੀਊਲ ਗਣਿਤ;\n\
             ਬਣਤਰ ਬਿੰਦੂ { a: ਕੁਦਰਤੀ੮, b: ਪੂਰਨ੬੪ }",
            "ਮੋਡੀਊਲ ਪਰਖ; ਵਰਤ ਗਣਿਤ;\n\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {\
                 ਜੇ ਆਕਾਰ(ਗਣਿਤ::ਬਿੰਦੂ) == 16 && ਸਥਿਤੀ(ਗਣਿਤ::ਬਿੰਦੂ, b) == 8 {\
                     ਵਾਪਸ 42;\
                 }\
                 ਵਾਪਸ 1;\
             }",
        ])
        .unwrap();
        crate::check::check_module(&m.functions, &m.storage, &m.structs, &m.enums).unwrap();
    }

    #[test]
    fn v01239_closure_in_module() {
        // Literal inside a module: the lifted worker is
        // renamed with its module and the pair construction
        // resolves; an imported worker in pair form rejects.
        let m = linked(&[
            "ਮੋਡੀਊਲ ਗਣਿਤ;\n\
             ਜਨਤਕ ਕੰਮ ਜੋੜ(ਅ: ਪੂਰਨ੩੨, ਬ: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਅ + ਬ; }\n\
             ਜਨਤਕ ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ x = 20; \
             ਰੱਖ c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = \
             ਬੰਦਕੰਮ [x: ਪੂਰਨ੩੨] (y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਜੋੜ(x, y); }; \
             ਵਾਪਸ c(22); }",
        ])
        .unwrap();
        crate::check::check_module(&m.functions, &m.storage, &m.structs, &m.enums).unwrap();
        let bad = linked(&[
            "ਮੋਡੀਊਲ ਗਣਿਤ;\n\
             ਜਨਤਕ ਕੰਮ ਜੋੜ(ਅ: ਪੂਰਨ੩੨, ਬ: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਅ + ਬ; }",
            "ਮੋਡੀਊਲ ਪਰਖ; ਵਰਤ ਗਣਿਤ;\n\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { \
             ਰੱਖ c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ(ਜੋੜ, 20); \
             ਵਾਪਸ c(22); }",
        ])
        .unwrap();
        assert!(
            crate::check::check_module(&bad.functions, &bad.storage, &bad.structs, &bad.enums)
                .is_err()
        );
    }

    #[test]
    fn v01242_closure_two_captures_in_module() {
        // Two-capture literal inside a module: the lifted
        // worker is renamed with its module and both
        // captures resolve; an imported worker in pair
        // form rejects.
        let m = linked(&[
            "ਮੋਡੀਊਲ ਗਣਿਤ;\n\
             ਜਨਤਕ ਕੰਮ ਜੋੜ(ਅ: ਪੂਰਨ੩੨, ਬ: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਅ + ਬ; }\n\
             ਜਨਤਕ ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ x = 20; ਬਦਲ z = 1; \
             ਰੱਖ c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨, ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = \
             ਬੰਦਕੰਮ [x: ਪੂਰਨ੩੨, z: ਪੂਰਨ੩੨] (y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਜੋੜ(x + z, y); }; \
             ਵਾਪਸ c(21); }",
        ])
        .unwrap();
        crate::check::check_module(&m.functions, &m.storage, &m.structs, &m.enums).unwrap();
        let bad = linked(&[
            "ਮੋਡੀਊਲ ਗਣਿਤ;\n\
             ਜਨਤਕ ਕੰਮ ਜੋੜ(ਅ: ਪੂਰਨ੩੨, ਬ: ਪੂਰਨ੩੨, ਸ: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਅ + ਬ + ਸ; }",
            "ਮੋਡੀਊਲ ਪਰਖ; ਵਰਤ ਗਣਿਤ;\n\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { \
             ਰੱਖ c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨, ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ(ਜੋੜ, 20, 1); \
             ਵਾਪਸ c(21); }",
        ])
        .unwrap();
        assert!(
            crate::check::check_module(&bad.functions, &bad.storage, &bad.structs, &bad.enums)
                .is_err()
        );
    }
}
