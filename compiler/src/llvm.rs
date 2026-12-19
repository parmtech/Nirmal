// SPDX-License-Identifier: Apache-2.0
//! LLVM lowering for the checked Nirmal subset. Symbol names are derived
//! from source order, so source identifiers never become LLVM syntax.
use crate::check::{
    asm_template, atomic_order, builtin, check_module, entry_index, hardware, is_alloc,
    is_checked_conversion,
    is_dma_complete, is_dma_transfer, is_free, is_join, is_lock_acquire, is_lock_op, is_lock_release, is_lock_try, is_pair_spawn, is_partition_spawn, is_prefetch, is_quota_alloc, is_spawn, is_spin_hint, is_text_spawn, is_value_spawn, partitioned_spawns, value_spawn_captures,
    minmax, register_name, Builtin,
    Hardware,
};
use crate::parser::{
    layout_info, struct_layout_info, EnumDecl, Expr, Function, Stmt, Storage, StructDecl, Ty,
};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fmt::{self, Write};
use std::cell::Cell;

/// Immutable options for a single LLVM lowering invocation. The defaults
/// preserve ordinary IEEE evaluation order; opt-in flags may change rounding.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CodegenOptions {
    pub fma_contract: bool,
    pub float_reassoc: bool,
}

// Compatibility for callers of the original setters. State is thread-local
// and snapshotted once at emit_module entry, never read during lowering.
// New embedding code should call emit_module_with_options directly.
std::thread_local! {
    static LEGACY_OPTIONS: Cell<CodegenOptions> = const {
        Cell::new(CodegenOptions { fma_contract: false, float_reassoc: false })
    };
}
pub fn set_fma_contract(on: bool) {
    LEGACY_OPTIONS.with(|cell| {
        let mut options = cell.get();
        options.fma_contract = on;
        cell.set(options);
    });
}
pub fn set_float_reassoc(on: bool) {
    LEGACY_OPTIONS.with(|cell| {
        let mut options = cell.get();
        options.float_reassoc = on;
        cell.set(options);
    });
}

const PRELUDE: &str = r#"target triple = "x86_64-unknown-linux-gnu"

%text = type { ptr, i32 }

declare void @llvm.trap()
"#;

// Compare bytes, not pointer identity. A zero-length view may have a
// null address. Never form an element pointer for an empty view.
const TEXT_EQ: &str = r#"
define internal i1 @text_equal(%text %a, %text %b) noredzone nounwind {
entry:
  %an = extractvalue %text %a, 1
  %bn = extractvalue %text %b, 1
  %same = icmp eq i32 %an, %bn
  br i1 %same, label %prepare, label %different
prepare:
  %ap = extractvalue %text %a, 0
  %bp = extractvalue %text %b, 0
  %len = zext i32 %an to i64
  br label %test
test:
  %i = phi i64 [ 0, %prepare ], [ %next, %compare ]
  %end = icmp eq i64 %i, %len
  br i1 %end, label %equal, label %compare
compare:
  %ax = getelementptr inbounds i8, ptr %ap, i64 %i
  %bx = getelementptr inbounds i8, ptr %bp, i64 %i
  %av = load i8, ptr %ax, align 1
  %bv = load i8, ptr %bx, align 1
  %match = icmp eq i8 %av, %bv
  %next = add nuw i64 %i, 1
  br i1 %match, label %test, label %different
equal:
  ret i1 true
different:
  ret i1 false
}
"#;

// C12 strings: zero-allocation view operations. Every helper is
// total and freestanding (no libc, no allocator): invalid ranges or
// UTF-8 boundaries yield "" / -1 / false, never a trap or a partial
// codepoint. Byte order on valid UTF-8 is codepoint order.
const TEXT_COMPARE: &str = r#"
define internal i32 @text_compare(%text %a, %text %b) noredzone nounwind {
entry:
  %ap = extractvalue %text %a, 0
  %an = extractvalue %text %a, 1
  %bp = extractvalue %text %b, 0
  %bn = extractvalue %text %b, 1
  %shorter = icmp ult i32 %an, %bn
  %min = select i1 %shorter, i32 %an, i32 %bn
  %min64 = zext i32 %min to i64
  br label %test
test:
  %i = phi i64 [ 0, %entry ], [ %next, %compare ]
  %end = icmp eq i64 %i, %min64
  br i1 %end, label %tail, label %compare
compare:
  %ax = getelementptr inbounds i8, ptr %ap, i64 %i
  %bx = getelementptr inbounds i8, ptr %bp, i64 %i
  %av = load i8, ptr %ax, align 1
  %bv = load i8, ptr %bx, align 1
  %next = add nuw i64 %i, 1
  %neq = icmp ne i8 %av, %bv
  br i1 %neq, label %sign, label %test
sign:
  %less = icmp ult i8 %av, %bv
  %signv = select i1 %less, i32 -1, i32 1
  ret i32 %signv
tail:
  %eq = icmp eq i32 %an, %bn
  %tailv = select i1 %eq, i32 0, i32 -1
  %result = select i1 %shorter, i32 %tailv, i32 1
  %final = select i1 %eq, i32 0, i32 %result
  ret i32 %final
}
"#;

const TEXT_SLICE: &str = r#"
define internal %text @text_slice(%text %a, i32 %start, i32 %len) noredzone nounwind {
entry:
  %ap = extractvalue %text %a, 0
  %an = extractvalue %text %a, 1
  %s64 = sext i32 %start to i64
  %l64 = sext i32 %len to i64
  %n64 = zext i32 %an to i64
  %e64 = add i64 %s64, %l64
  %sok = icmp sge i64 %s64, 0
  %lok = icmp sge i64 %l64, 0
  %eok = icmp ule i64 %e64, %n64
  %range = and i1 %sok, %lok
  %valid = and i1 %range, %eok
  br i1 %valid, label %bounds, label %empty
bounds:
  %zero = icmp eq i32 %len, 0
  br i1 %zero, label %empty, label %startbyte
startbyte:
  %sp = getelementptr inbounds i8, ptr %ap, i64 %s64
  %sb = load i8, ptr %sp, align 1
  %stag = and i8 %sb, -64
  %scont = icmp eq i8 %stag, -128
  br i1 %scont, label %empty, label %endcheck
endcheck:
  %elt = icmp ult i64 %e64, %n64
  br i1 %elt, label %endbyte, label %make
endbyte:
  %ep = getelementptr inbounds i8, ptr %ap, i64 %e64
  %eb = load i8, ptr %ep, align 1
  %etag = and i8 %eb, -64
  %econt = icmp eq i8 %etag, -128
  br i1 %econt, label %empty, label %make
make:
  %view = insertvalue %text zeroinitializer, ptr %sp, 0
  %result = insertvalue %text %view, i32 %len, 1
  ret %text %result
empty:
  ret %text zeroinitializer
}
"#;

const TEXT_FIND: &str = r#"
define internal i32 @text_find(%text %a, %text %b) noredzone nounwind {
entry:
  %ap = extractvalue %text %a, 0
  %an = extractvalue %text %a, 1
  %bp = extractvalue %text %b, 0
  %bn = extractvalue %text %b, 1
  %empty = icmp eq i32 %bn, 0
  br i1 %empty, label %zero, label %fit
zero:
  ret i32 0
fit:
  %toolong = icmp ugt i32 %bn, %an
  br i1 %toolong, label %miss, label %setup
setup:
  %last = sub i32 %an, %bn
  %last64 = zext i32 %last to i64
  %bn64 = zext i32 %bn to i64
  br label %outer
outer:
  %i = phi i64 [ 0, %setup ], [ %inext, %advance ]
  %done = icmp ugt i64 %i, %last64
  br i1 %done, label %miss, label %inner
inner:
  %j = phi i64 [ 0, %outer ], [ %jnext, %match ]
  %full = icmp eq i64 %j, %bn64
  br i1 %full, label %hit, label %compare
compare:
  %off = add nuw i64 %i, %j
  %ax = getelementptr inbounds i8, ptr %ap, i64 %off
  %bx = getelementptr inbounds i8, ptr %bp, i64 %j
  %av = load i8, ptr %ax, align 1
  %bv = load i8, ptr %bx, align 1
  %same = icmp eq i8 %av, %bv
  br i1 %same, label %match, label %advance
match:
  %jnext = add nuw i64 %j, 1
  br label %inner
advance:
  %inext = add nuw i64 %i, 1
  br label %outer
hit:
  %index = trunc i64 %i to i32
  ret i32 %index
miss:
  ret i32 -1
}
"#;

const TEXT_STARTS: &str = r#"
define internal i1 @text_starts(%text %a, %text %b) noredzone nounwind {
entry:
  %ap = extractvalue %text %a, 0
  %an = extractvalue %text %a, 1
  %bp = extractvalue %text %b, 0
  %bn = extractvalue %text %b, 1
  %toolong = icmp ugt i32 %bn, %an
  br i1 %toolong, label %no, label %setup
setup:
  %bn64 = zext i32 %bn to i64
  br label %test
test:
  %j = phi i64 [ 0, %setup ], [ %next, %compare ]
  %full = icmp eq i64 %j, %bn64
  br i1 %full, label %yes, label %compare
compare:
  %ax = getelementptr inbounds i8, ptr %ap, i64 %j
  %bx = getelementptr inbounds i8, ptr %bp, i64 %j
  %av = load i8, ptr %ax, align 1
  %bv = load i8, ptr %bx, align 1
  %same = icmp eq i8 %av, %bv
  %next = add nuw i64 %j, 1
  br i1 %same, label %test, label %no
yes:
  ret i1 true
no:
  ret i1 false
}
"#;

const TEXT_ENDS: &str = r#"
define internal i1 @text_ends(%text %a, %text %b) noredzone nounwind {
entry:
  %ap = extractvalue %text %a, 0
  %an = extractvalue %text %a, 1
  %bp = extractvalue %text %b, 0
  %bn = extractvalue %text %b, 1
  %toolong = icmp ugt i32 %bn, %an
  br i1 %toolong, label %no, label %setup
setup:
  %off32 = sub i32 %an, %bn
  %off = zext i32 %off32 to i64
  %bn64 = zext i32 %bn to i64
  br label %test
test:
  %j = phi i64 [ 0, %setup ], [ %next, %compare ]
  %full = icmp eq i64 %j, %bn64
  br i1 %full, label %yes, label %compare
compare:
  %pos = add nuw i64 %off, %j
  %ax = getelementptr inbounds i8, ptr %ap, i64 %pos
  %bx = getelementptr inbounds i8, ptr %bp, i64 %j
  %av = load i8, ptr %ax, align 1
  %bv = load i8, ptr %bx, align 1
  %same = icmp eq i8 %av, %bv
  %next = add nuw i64 %j, 1
  br i1 %same, label %test, label %no
yes:
  ret i1 true
no:
  ret i1 false
}
"#;

const TEXT_CHARS: &str = r#"
define internal i32 @text_chars(%text %a) noredzone nounwind {
entry:
  %ap = extractvalue %text %a, 0
  %an = extractvalue %text %a, 1
  %n64 = zext i32 %an to i64
  br label %test
test:
  %i = phi i64 [ 0, %entry ], [ %next, %count ]
  %c = phi i32 [ 0, %entry ], [ %cnext, %count ]
  %end = icmp eq i64 %i, %n64
  br i1 %end, label %done, label %count
count:
  %ax = getelementptr inbounds i8, ptr %ap, i64 %i
  %av = load i8, ptr %ax, align 1
  %tag = and i8 %av, -64
  %cont = icmp eq i8 %tag, -128
  %add = select i1 %cont, i32 0, i32 1
  %cnext = add nuw i32 %c, %add
  %next = add nuw i64 %i, 1
  br label %test
done:
  ret i32 %c
}
"#;

#[derive(Default)]
struct TextSupport<'a> {
    literals: HashMap<&'a str, usize>,
    compare: bool,
    ordering: bool,
    slice: bool,
    find: bool,
    starts: bool,
    ends: bool,
    chars: bool,
    write: bool,
    read: bool,
    fileread: bool,
    filewrite: bool,
    fileappend: bool,
    args: bool,
    hosted: bool,
    net: bool,
    alloc: bool,
    free: bool,
    thread: bool,
    /// Two-capture spawn trampolines to emit (v0.12-27):
    /// worker symbol -> worker returns ਪੂਰਨ੩੨. One
    /// trampoline per worker however many spawn sites.
    pair_spawns: BTreeMap<String, bool>,
    /// Three-to-six-capture spawn trampolines
    /// (v0.12-32 three/four, v0.12-46 five/six):
    /// worker symbol -> (capture count, returns ਪੂਰਨ੩੨).
    /// Captures ride a heap box; the trampoline loads
    /// them and frees the box exactly once. One
    /// trampoline per worker however many spawn sites
    /// (a worker's parameter count fixes the count).
    box_spawns: BTreeMap<String, (usize, bool)>,
    /// Owned-text spawn trampolines (v0.12-37): worker
    /// symbol -> worker returns ਪੂਰਨ੩੨. The box holds
    /// an i32 length and the copied bytes; the
    /// trampoline frees it after the worker returns.
    text_spawns: BTreeMap<String, bool>,
    memcpy: bool,
    prefetch: bool,
    spin_hint: bool,
    fma: bool,
    minmax: BTreeSet<String>,
}

/// Emit a freestanding module with an optional exported i32 entry point.
pub fn emit(functions: &[Function], entry: Option<&str>) -> Result<String, String> {
    emit_with_export(functions, entry, None)
}

/// Optional restricted C ABI callback: scalar parameters (integer
/// widths, floats, ਅੱਖਰ) and a scalar or unit result at native LLVM
/// width. Only a validated ASCII suffix reaches LLVM syntax. Source
/// identifiers never enter the IR.
pub fn emit_with_export(
    functions: &[Function],
    entry: Option<&str>,
    export: Option<(&str, &str)>,
) -> Result<String, String> {
    emit_module(functions, &[], &[], &[], entry, export.as_slice())
}

fn subst_param(expr: &mut Expr, param: &str, id: i128) {
    match expr {
        Expr::Name(name, _) if name == param => *expr = Expr::Int(id),
        Expr::Index(_, index, _) => subst_param(index, param, id),
        Expr::Call(_, args, _) => args.iter_mut().for_each(|a| subst_param(a, param, id)),
        Expr::Unary(_, arg) => subst_param(arg, param, id),
        Expr::Binary(_, lhs, rhs) => {
            subst_param(lhs, param, id);
            subst_param(rhs, param, id);
        }
        Expr::Variant(_, _, payload) => {
            if let Some(e) = payload {
                subst_param(e, param, id);
            }
        }
        Expr::StructLit(_, inits) => inits
            .iter_mut()
            .for_each(|(_, e)| subst_param(e, param, id)),
        Expr::Field(base, _) => subst_param(base, param, id),
        Expr::ClosurePair(_, captures, _) => {
            captures.iter_mut().for_each(|c| subst_param(c, param, id))
        }
        Expr::QualifiedCall(_, _, args, _) => {
            args.iter_mut().for_each(|a| subst_param(a, param, id))
        }
        _ => {}
    }
}

fn subst_stmt(stmt: &mut Stmt, param: &str, id: i128) {
    match stmt {
        Stmt::Bind(_, _, _, e, _) | Stmt::Eval(e) => subst_param(e, param, id),
        Stmt::Assign(_, e, _) => subst_param(e, param, id),
        Stmt::Store(_, index, value, _) => {
            subst_param(index, param, id);
            subst_param(value, param, id);
        }
        Stmt::DerefAssign(_, v) => subst_param(v, param, id),
        Stmt::FieldAssign(_, _, v) => subst_param(v, param, id),
        Stmt::Return(Some(e), _) => subst_param(e, param, id),
        Stmt::If(cond, then_block, else_block) => {
            subst_param(cond, param, id);
            then_block.iter_mut().for_each(|s| subst_stmt(s, param, id));
            else_block.iter_mut().for_each(|s| subst_stmt(s, param, id));
        }
        Stmt::While(cond, body) => {
            subst_param(cond, param, id);
            body.iter_mut().for_each(|s| subst_stmt(s, param, id));
        }
        Stmt::Match(scrutinee, arms) => {
            subst_param(scrutinee, param, id);
            for (_, _, body) in arms {
                body.iter_mut().for_each(|s| subst_stmt(s, param, id));
            }
        }
        Stmt::Unsafe(body) => body.iter_mut().for_each(|s| subst_stmt(s, param, id)),
        _ => {}
    }
}

fn specialize_partitions(functions: &[Function]) -> Vec<Function> {
    let Ok(partitioned) = partitioned_spawns(functions) else {
        return functions.to_vec();
    };
    if partitioned.is_empty() {
        return functions.to_vec();
    }
    let mut out: Vec<Function> = functions
        .iter()
        .filter(|f| !partitioned.contains_key(f.name.as_str()))
        .cloned()
        .collect();
    for f in functions {
        if let Some(ids) = partitioned.get(f.name.as_str()) {
            let param = f.params[0].0.clone();
            for id in ids {
                let mut clone = f.clone();
                clone.name = format!("{}#{id}", f.name);
                clone.params.clear();
                clone
                    .body
                    .iter_mut()
                    .for_each(|s| subst_stmt(s, &param, *id));
                out.push(clone);
            }
        }
    }
    // Point each ਵੰਡਚਲਾਓ at its clone.
    fn retarget(expr: &mut Expr) {
        match expr {
            Expr::Call(name, args, _) => {
                if is_partition_spawn(name) {
                    if let [Expr::Name(target, _), Expr::Int(id)] = args.as_slice() {
                        let clone = format!("{target}#{id}");
                        if let Expr::Name(t, _) = &mut args[0] {
                            *t = clone;
                        }
                    }
                }
                args.iter_mut().for_each(retarget);
            }
            Expr::Index(_, index, _) => retarget(index),
            Expr::Unary(_, arg) => retarget(arg),
            Expr::Binary(_, lhs, rhs) => {
                retarget(lhs);
                retarget(rhs);
            }
            Expr::Variant(_, _, payload) => {
                if let Some(e) = payload {
                    retarget(e);
                }
            }
            Expr::StructLit(_, inits) => inits.iter_mut().for_each(|(_, e)| retarget(e)),
            Expr::Field(base, _) => retarget(base),
            Expr::ClosurePair(_, captures, _) => {
                captures.iter_mut().for_each(retarget)
            }
            Expr::QualifiedCall(_, _, args, _) => args.iter_mut().for_each(retarget),
            _ => {}
        }
    }
    fn retarget_stmt(stmt: &mut Stmt) {
        match stmt {
            Stmt::Bind(_, _, _, e, _) | Stmt::Eval(e) => retarget(e),
            Stmt::Assign(_, e, _) => retarget(e),
            Stmt::Store(_, index, value, _) => {
                retarget(index);
                retarget(value);
            }
            Stmt::DerefAssign(_, v) => retarget(v),
            Stmt::FieldAssign(_, _, v) => retarget(v),
            Stmt::Return(Some(e), _) => retarget(e),
            Stmt::If(cond, then_block, else_block) => {
                retarget(cond);
                then_block.iter_mut().for_each(retarget_stmt);
                else_block.iter_mut().for_each(retarget_stmt);
            }
            Stmt::While(cond, body) => {
                retarget(cond);
                body.iter_mut().for_each(retarget_stmt);
            }
            Stmt::Match(scrutinee, arms) => {
                retarget(scrutinee);
                for (_, _, body) in arms {
                    body.iter_mut().for_each(retarget_stmt);
                }
            }
            Stmt::Unsafe(body) => body.iter_mut().for_each(retarget_stmt),
            _ => {}
        }
    }
    for f in &mut out {
        f.body.iter_mut().for_each(retarget_stmt);
    }
    out
}

/// Storage is module-private and zeroed once. The embedding system must
/// serialize every call, including callbacks entered from native code.
/// SysV AMD64 eightbyte classification for C-layout aggregate
/// exports (docs/C-ABI-DESIGN.md). INTEGER wins over SSE in a
/// merged eightbyte; size > 16 is MEMORY. Bool/text/other
/// fields are not classifiable in this subset (None).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum AbiClass {
    Integer,
    Sse,
    Memory,
}

pub(crate) fn classify_c_struct(
    decl: &crate::parser::StructDecl,
) -> Option<Vec<AbiClass>> {
    // An empty aggregate has no standard C form (GNU empty
    // structs are size 0 with different passing rules):
    // fail closed, never guessed.
    if !decl.c_layout || decl.has_drop || decl.fields.is_empty() {
        return None;
    }
    // Non-scalar fields (raw/text/nested) are never C-ABI
    // classifiable in this subset, at any size: fail closed
    // before the MEMORY shortcut below.
    if decl
        .fields
        .iter()
        .any(|(_, t)| !(t.is_int() || t.is_float() || *t == Ty::Char))
    {
        return None;
    }
    let (size, _, offsets) = decl.c_layout_info();
    if size > 16 {
        return Some(vec![AbiClass::Memory]);
    }
    let mut classes = vec![AbiClass::Sse; ((size + 7) / 8) as usize];
    for ((_, field), offset) in decl.fields.iter().zip(offsets) {
        let class = match field {
            Ty::F32 | Ty::F64 => AbiClass::Sse,
            Ty::Char => AbiClass::Integer,
            t if t.is_int() => AbiClass::Integer,
            _ => return None,
        };
        let slot = (offset / 8) as usize;
        if class == AbiClass::Integer {
            classes[slot] = AbiClass::Integer;
        }
    }
    Some(classes)
}

fn exportable(t: Ty, structs: &[crate::parser::StructDecl]) -> bool {
    t.is_int()
        || t.is_float()
        || t == Ty::Char
        || t == Ty::Bool
        || t == Ty::Text
        || matches!(t, Ty::Struct(i) if structs.get(i as usize).is_some_and(|d| classify_c_struct(d).is_some()))
}

fn export_ty(t: Ty) -> &'static str {
    // ਤਰਕ crosses as C _Bool (i8), never LLVM i1.
    if t == Ty::Bool {
        "i8"
    } else {
        ty(t)
    }
}

/// Reverse direction (Nirmal caller -> C callee through a ਬਾਹਰੀ
/// declaration, docs/C-ABI-DESIGN.md): the eightbyte classes of
/// a C-layout aggregate parameter/result, or None for every
/// other type (plain ਬਣਤਰ and scalars keep the ordinary
/// Nirmal-to-Nirmal extern ABI; only ਸੀਬਣਤਰ crosses to C).
fn c_aggregate(t: Ty, structs: &[StructDecl]) -> Option<Vec<AbiClass>> {
    match t {
        Ty::Struct(i) => structs.get(i as usize).and_then(classify_c_struct),
        _ => None,
    }
}

fn is_memory(classes: &[AbiClass]) -> bool {
    classes.contains(&AbiClass::Memory)
}

/// One SysV eightbyte as an LLVM scalar: INTEGER rides a GP
/// register as i64, SSE rides an XMM register as double. The
/// raw struct type must never cross a <=16B C boundary: LLVM
/// passes first-class struct elements one register each, which
/// disagrees with eightbyte packing for shapes like
/// {ਪੂਰਨ੩੨, ਪੂਰਨ੩੨} (one INTEGER eightbyte), {ਦਸ਼ਮਲਵ੩੨, ਦਸ਼ਮਲਵ੩੨}
/// (one SSE eightbyte) or {ਦਸ਼ਮਲਵ੩੨, ਪੂਰਨ੩੨} (INTEGER wins).
fn eightbyte_ty(class: AbiClass) -> &'static str {
    match class {
        AbiClass::Integer => "i64",
        AbiClass::Sse => "double",
        AbiClass::Memory => unreachable!("MEMORY aggregates cross byval/sret"),
    }
}

/// Coerced LLVM return type for a <=16B C aggregate result:
/// one eightbyte is a scalar, two are a two-scalar struct
/// (element registers then match the eightbyte classes).
fn coerced_result_ty(classes: &[AbiClass]) -> String {
    match classes {
        [one] => eightbyte_ty(*one).to_owned(),
        [first, second] => {
            format!("{{ {}, {} }}", eightbyte_ty(*first), eightbyte_ty(*second))
        }
        _ => unreachable!("classify_c_struct yields 1, 2 or MEMORY eightbytes"),
    }
}

fn c_align(t: Ty, structs: &[StructDecl]) -> u64 {
    match t {
        Ty::Struct(i) => structs[i as usize].c_layout_info().1,
        _ => 1,
    }
}

pub fn emit_module(
    functions: &[Function],
    storage: &[Storage],
    structs: &[StructDecl],
    enums: &[EnumDecl],
    entry: Option<&str>,
    exports: &[(&str, &str)],
) -> Result<String, String> {
    let options = LEGACY_OPTIONS.with(|cell| cell.get());
    emit_module_with_options(functions, storage, structs, enums, entry, exports, options)
}

/// Compile with an explicit immutable configuration, independent of any
/// other compilation or legacy setter on this thread.
pub fn emit_module_with_options(
    functions: &[Function],
    storage: &[Storage],
    structs: &[StructDecl],
    enums: &[EnumDecl],
    entry: Option<&str>,
    exports: &[(&str, &str)],
    options: CodegenOptions,
) -> Result<String, String> {
    check_module(functions, storage, structs, enums)?;
    // Partition specialization: clone each partitioned worker per
    // literal id with the id substituted, so the masked offset
    // becomes a constant base — bounds proof and vectorization
    // see through it, no runtime id, no trampoline.
    let specialized = specialize_partitions(functions);
    let functions: &[Function] = &specialized;
    let signatures: Signatures = functions
        .iter()
        .enumerate()
        .map(|(i, f)| {
            (
                f.name.as_str(),
                (
                    i,
                    f.params.iter().map(|(_, t)| *t).collect::<Vec<_>>(),
                    f.result,
                    symbol(&f.name),
                    f.extern_decl,
                ),
            )
        })
        .collect();
    let mut aliases = HashSet::new();
    let mut exposed = HashSet::new();
    let mut callbacks = Vec::new();
    for &(name, alias) in exports {
        if !aliases.insert(alias) || !exposed.insert(name) {
            return Err("duplicate export function or alias".into());
        }
        if alias.is_empty()
            || !alias
                .bytes()
                .enumerate()
                .all(|(i, b)| b == b'_' || b.is_ascii_alphabetic() || (i > 0 && b.is_ascii_digit()))
        {
            return Err("export alias must match [A-Za-z_][A-Za-z_0-9]*".into());
        }
        let &(index, _, _, _, _) = signatures
            .get(name)
            .ok_or_else(|| format!("unknown export function '{name}'"))?;
        let f = &functions[index];
        // Phase 2 exports beyond i32->i32: any number of scalar
        // parameters (integer widths, ਦਸ਼ਮਲਵ੩੨/੬੪, ਅੱਖਰ) and a scalar
        // or unit result, lowered at native LLVM width. ਤਰਕ stays
        // excluded (i1 is not the C _Bool ABI), as do text, struct,
        // enum, reference, raw-pointer, fn-pointer and DMA types —
        // their C ABI is not defined yet and must not be guessed.
        if !(f.result == Ty::Unit || exportable(f.result, structs))
            || !f.params.iter().all(|(_, t)| exportable(*t, structs))
        {
            return Err(format!(
                "export '{name}' requires scalar, ਤਰਕ, ਲਿਖਤ or C-layout aggregate parameters and result (docs/C-ABI-DESIGN.md); enum/reference/raw-pointer/fn-pointer/DMA/plain-ਬਣਤਰ stay rejected"
            ));
        }
        callbacks.push((index, alias));
    }
    let entry = entry.map(|name| entry_index(functions, name)).transpose()?;
    let mut ir = PRELUDE.to_owned();
    // Native LLVM struct types: fields in declaration order, natural
    // alignment, no allocation or boxing. Passed/returned by value.
    for (i, decl) in structs.iter().enumerate() {
        let fields: Vec<&str> = decl.fields.iter().map(|(_, t)| ty(*t)).collect();
        writeln!(ir, "%nirmal_struct_{i} = type {{ {} }}", fields.join(", ")).unwrap();
    }
    // Native LLVM tagged-union types: { i8 tag, iN payload } with
    // N the widest scalar payload. No allocation, no boxing; ਮਿਲਾਨ
    // dispatch is a plain switch on the tag.
    for (i, decl) in enums.iter().enumerate() {
        writeln!(
            ir,
            "%nirmal_enum_{i} = type {{ i8, i{} }}",
            decl.payload_bits()
        )
        .unwrap();
    }
    for width in [8, 16, 32, 64] {
        for op in ["sadd", "ssub", "smul", "uadd", "usub", "umul"] {
            writeln!(
                ir,
                "declare {{ i{width}, i1 }} @llvm.{op}.with.overflow.i{width}(i{width}, i{width})"
            )
            .unwrap();
        }
    }
    let mut arrays = Arrays::new();
    for (id, item) in storage.iter().enumerate() {
        let len = item.len;
        arrays.insert(item.name.as_str(), (id, len, item.elem));
        let align = match item.elem.int_info() {
            Some((_, w)) => w / 8,
            None => match item.elem {
                Ty::F32 | Ty::Char => 4,
                Ty::F64 | Ty::Text => 8,
                _ => 1,
            },
        };
        writeln!(
            ir,
            "@state_{id} = internal global [{len} x {}] zeroinitializer, align {align}",
            ty(item.elem)
        )
        .unwrap();
    }
    let drop_fns: HashMap<u8, String> = functions
        .iter()
        .enumerate()
        .filter_map(|(i, f)| f.drop_for.map(|index| (index, symbol(&f.name))))
        .collect();
    let mut texts = TextSupport::default();
    for (id, f) in functions.iter().enumerate() {
        Lowering::new(&signatures, &arrays, &mut texts, structs, enums, &drop_fns, options).function(
            id,
            f,
            &mut ir,
            !callbacks.is_empty() || entry.is_some(),
        );
    }
    // Freestanding images opt in to each I/O hook simply by using it.
    if texts.write {
        ir.push_str("declare i32 @nirmal_write(ptr, i32)\n");
    }
    if texts.read {
        ir.push_str("declare ptr @nirmal_read(ptr)\n");
    }
    if texts.fileread {
        ir.push_str("declare ptr @nirmal_read_file(ptr, i32, ptr)\n");
    }
    if texts.filewrite {
        ir.push_str("declare i32 @nirmal_write_file(ptr, i32, ptr, i32)\n");
    }
    if texts.fileappend {
        ir.push_str("declare i32 @nirmal_append_file(ptr, i32, ptr, i32)\n");
    }
    if texts.args {
        ir.push_str("declare i32 @nirmal_argc()\n");
        ir.push_str("declare ptr @nirmal_arg(i32, ptr)\n");
    }
    if texts.hosted {
        ir.push_str("declare ptr @nirmal_env(ptr, i32, ptr)\n");
        ir.push_str("declare i32 @nirmal_env_has(ptr, i32)\n");
        ir.push_str("declare i64 @nirmal_time_unix()\n");
        ir.push_str("declare i64 @nirmal_time_mono_ns()\n");
        ir.push_str("declare i32 @nirmal_sleep_ms(i32)\n");
        ir.push_str("declare i32 @nirmal_random_byte()\n");
        ir.push_str("declare i32 @nirmal_pid()\n");
        ir.push_str("declare i32 @nirmal_process_run(ptr, i32, ptr, i32)\n");
        ir.push_str(
            "declare i32 @nirmal_process_run4(ptr, i32, ptr, i32, ptr, i32, ptr, i32, ptr, i32)\n",
        );
    }
    if texts.net {
        ir.push_str("declare i32 @nirmal_net_listen(i32)\n");
        ir.push_str("declare i32 @nirmal_net_port(i32)\n");
        ir.push_str("declare i32 @nirmal_net_accept(i32, i32)\n");
        ir.push_str("declare i32 @nirmal_net_connect(i32, i32)\n");
        ir.push_str("declare i32 @nirmal_net_send(i32, ptr, i32, i32)\n");
        ir.push_str("declare i32 @nirmal_net_recv(i32, i32, i32)\n");
        ir.push_str("declare i32 @nirmal_net_byte(i32)\n");
        ir.push_str("declare i32 @nirmal_net_close(i32)\n");
    }
    if texts.fma {
        ir.push_str("declare double @llvm.fma.f64(double, double, double)\n");
        ir.push_str("declare float @llvm.fma.f32(float, float, float)\n");
    }
    for decl in &texts.minmax {
        ir.push_str(decl);
        ir.push('\n');
    }
    // Allocator dependency is opt-in (v0.4-18): declared only when
    // ਯਾਦਵੰਡ/ਯਾਦਛੱਡੋ is actually used.
    if texts.alloc {
        ir.push_str("declare ptr @malloc(i64)\n");
    }
    if texts.free {
        ir.push_str("declare void @free(ptr)\n");
    }
    // Thread dependency is opt-in too: pthread is declared only
    // when ਧਾਗਾਚਲਾਓ/ਧਾਗਾਉਡੀਕੋ is actually used (v0.4-19).
    if texts.thread {
        ir.push_str("declare i32 @pthread_create(ptr, ptr, ptr, ptr)\n");
        ir.push_str("declare i32 @pthread_join(i64, ptr)\n");
    }
    // Two-capture spawn trampolines (v0.12-27): the packed
    // pthread argument word is unpacked bit-exactly (low
    // 32 bits = first capture, high 32 = second) into the
    // worker's two ਪੂਰਨ੩੨ parameters. A ਪੂਰਨ੩੨ worker
    // result rides back sign-extended as the pthread
    // return pointer (join discards it, as for plain and
    // one-capture spawn); ਖਾਲੀ returns null.
    for (sym, returns_i32) in &texts.pair_spawns {
        writeln!(
            ir,
            "\ndefine internal ptr @{sym}_pairspawn(ptr %arg) noredzone nounwind {{"
        )
        .unwrap();
        writeln!(ir, "  %packed = ptrtoint ptr %arg to i64").unwrap();
        writeln!(ir, "  %a = trunc i64 %packed to i32").unwrap();
        writeln!(ir, "  %high = lshr i64 %packed, 32").unwrap();
        writeln!(ir, "  %b = trunc i64 %high to i32").unwrap();
        if *returns_i32 {
            writeln!(ir, "  %result = call i32 @{sym}(i32 %a, i32 %b)").unwrap();
            writeln!(ir, "  %wide = sext i32 %result to i64").unwrap();
            writeln!(ir, "  %ret = inttoptr i64 %wide to ptr").unwrap();
            writeln!(ir, "  ret ptr %ret").unwrap();
        } else {
            writeln!(ir, "  call void @{sym}(i32 %a, i32 %b)").unwrap();
            writeln!(ir, "  ret ptr null").unwrap();
        }
        writeln!(ir, "}}").unwrap();
    }
    // Three-to-six-capture spawn trampolines
    // (v0.12-32 three/four, v0.12-46 five/six):
    // the pthread argument is the heap box holding the
    // captures as consecutive i32 slots. The trampoline
    // loads every capture, frees the box exactly once
    // (before the worker runs, so join-or-not cannot
    // leak or double-free it), then calls the worker.
    // A ਪੂਰਨ੩੨ result rides back sign-extended as the
    // pthread return pointer (join discards it, as for
    // the narrower forms); ਖਾਲੀ returns null.
    for (sym, (captures, returns_i32)) in &texts.box_spawns {
        writeln!(
            ir,
            "\ndefine internal ptr @{sym}_boxspawn(ptr %arg) noredzone nounwind {{"
        )
        .unwrap();
        let names = ["%a", "%b", "%c", "%d", "%e", "%f"];
        for (i, name) in names.iter().take(*captures).enumerate() {
            if i == 0 {
                writeln!(ir, "  {name} = load i32, ptr %arg, align 4").unwrap();
            } else {
                writeln!(
                    ir,
                    "  %slot{i} = getelementptr i32, ptr %arg, i64 {i}"
                )
                .unwrap();
                writeln!(ir, "  {name} = load i32, ptr %slot{i}, align 4").unwrap();
            }
        }
        writeln!(ir, "  call void @free(ptr %arg)").unwrap();
        let params = names[..*captures]
            .iter()
            .map(|n| format!("i32 {n}"))
            .collect::<Vec<_>>()
            .join(", ");
        if *returns_i32 {
            writeln!(ir, "  %result = call i32 @{sym}({params})").unwrap();
            writeln!(ir, "  %wide = sext i32 %result to i64").unwrap();
            writeln!(ir, "  %ret = inttoptr i64 %wide to ptr").unwrap();
            writeln!(ir, "  ret ptr %ret").unwrap();
        } else {
            writeln!(ir, "  call void @{sym}({params})").unwrap();
            writeln!(ir, "  ret ptr null").unwrap();
        }
        writeln!(ir, "}}").unwrap();
    }
    if texts.memcpy {
        ir.push_str("declare void @llvm.memcpy.p0.p0.i64(ptr, ptr, i64, i1)\n");
    }
    // Owned-text spawn trampolines (v0.12-37): the
    // pthread argument is the heap box (i32 byte length
    // at offset 0, copied bytes at offset 8). The
    // trampoline builds a ਲਿਖਤ view over the box bytes,
    // calls the worker, and only then frees the box
    // exactly once — the view stays valid for the whole
    // worker call, joined or not, and the checker's
    // no-escape scan proves it cannot outlive the free.
    // A ਪੂਰਨ੩੨ result rides back sign-extended as the
    // pthread return pointer; ਖਾਲੀ returns null.
    for (sym, returns_i32) in &texts.text_spawns {
        writeln!(
            ir,
            "\ndefine internal ptr @{sym}_textspawn(ptr %arg) noredzone nounwind {{"
        )
        .unwrap();
        writeln!(ir, "  %len = load i32, ptr %arg, align 4").unwrap();
        writeln!(ir, "  %bytes = getelementptr i8, ptr %arg, i64 8").unwrap();
        writeln!(
            ir,
            "  %view0 = insertvalue %text zeroinitializer, ptr %bytes, 0"
        )
        .unwrap();
        writeln!(ir, "  %view = insertvalue %text %view0, i32 %len, 1").unwrap();
        if *returns_i32 {
            writeln!(ir, "  %result = call i32 @{sym}(%text %view)").unwrap();
            writeln!(ir, "  call void @free(ptr %arg)").unwrap();
            writeln!(ir, "  %wide = sext i32 %result to i64").unwrap();
            writeln!(ir, "  %ret = inttoptr i64 %wide to ptr").unwrap();
            writeln!(ir, "  ret ptr %ret").unwrap();
        } else {
            writeln!(ir, "  call void @{sym}(%text %view)").unwrap();
            writeln!(ir, "  call void @free(ptr %arg)").unwrap();
            writeln!(ir, "  ret ptr null").unwrap();
        }
        writeln!(ir, "}}").unwrap();
    }
    if texts.prefetch {
        ir.push_str("declare void @llvm.prefetch(ptr, i32, i32, i32)\n");
    }
    if texts.spin_hint {
        ir.push_str("declare void @llvm.x86.sse2.pause()\n");
    }
    if texts.compare {
        ir.push_str(TEXT_EQ);
    }
    if texts.ordering {
        ir.push_str(TEXT_COMPARE);
    }
    if texts.slice {
        ir.push_str(TEXT_SLICE);
    }
    if texts.find {
        ir.push_str(TEXT_FIND);
    }
    if texts.starts {
        ir.push_str(TEXT_STARTS);
    }
    if texts.ends {
        ir.push_str(TEXT_ENDS);
    }
    if texts.chars {
        ir.push_str(TEXT_CHARS);
    }
    // Keep first-use order deterministic, even for repeated text across
    // functions. Hex encoding keeps literal content out of LLVM syntax.
    let mut literals: Vec<_> = texts.literals.into_iter().collect();
    literals.sort_unstable_by_key(|(_, id)| *id);
    for (text, id) in literals {
        write!(
            ir,
            "@text_{id} = private unnamed_addr constant [{} x i8] c\"",
            text.len()
        )
        .unwrap();
        for byte in text.bytes() {
            write!(ir, "\\{byte:02X}").unwrap();
        }
        ir.push_str("\", align 1\n");
    }
    if let Some(id) = entry {
        writeln!(ir, "\ndefine i32 @nirmal_entry() noredzone nounwind {{").unwrap();
        writeln!(
            ir,
            "  %result = call i32 @{}()\n  ret i32 %result\n}}",
            symbol(&functions[id].name)
        )
        .unwrap();
    }
    for (id, alias) in callbacks {
        let f = &functions[id];
        // The legacy i32->i32 wrapper keeps its exact %arg spelling:
        // the native backend pattern-matches that wrapper, and other
        // signatures fail closed there until it learns them.
        let legacy = f.result == Ty::I32 && matches!(f.params.as_slice(), [(_, Ty::I32)]);
        let named = |i: usize, t: Ty| {
            if legacy {
                format!("{} %arg", export_ty(t))
            } else {
                format!("{} %arg{i}", export_ty(t))
            }
        };
        // C-layout aggregates (SysV, docs/C-ABI-DESIGN.md),
        // mirroring the reverse ਬਾਹਰੀ lowering exactly:
        // >16B MEMORY parameter crosses as ptr byval, result
        // as hidden sret pointer; <=16B crosses as coerced
        // eightbytes (INTEGER i64 / SSE double), never the
        // raw LLVM struct type — first-class struct passing
        // assigns one register per element, which disagrees
        // with eightbyte packing for packed shapes such as
        // {ਪੂਰਨ੩੨, ਪੂਰਨ੩੨}, {ਦਸ਼ਮਲਵ੩੨, ਦਸ਼ਮਲਵ੩੨} and
        // {ਦਸ਼ਮਲਵ੩੨, ਪੂਰਨ੩੨}.
        let memory = |t: Ty| {
            matches!(t, Ty::Struct(i) if structs.get(i as usize).is_some_and(|d| classify_c_struct(d).is_some_and(|c| c.contains(&AbiClass::Memory))))
        };
        // Eightbyte classes of a <=16B C aggregate, else None.
        let coerced = |t: Ty| match c_aggregate(t, structs) {
            Some(classes) if !is_memory(&classes) => Some(classes),
            _ => None,
        };
        let align_of = |t: Ty| match t {
            Ty::Struct(i) => structs[i as usize].c_layout_info().1,
            _ => 1,
        };
        let sret = memory(f.result);
        let result_classes = coerced(f.result);
        let result_ty = match &result_classes {
            Some(classes) => coerced_result_ty(classes),
            None if sret => "void".to_owned(),
            None => export_ty(f.result).to_owned(),
        };
        let mut params: Vec<String> = Vec::new();
        if sret {
            params.push(format!(
                "ptr sret({}) align {} %sret",
                ty(f.result),
                align_of(f.result)
            ));
        }
        for (i, (_, t)) in f.params.iter().enumerate() {
            if memory(*t) {
                params.push(format!(
                    "ptr byval({}) align {} %arg{i}",
                    ty(*t),
                    align_of(*t)
                ));
            } else if let Some(classes) = coerced(*t) {
                for (j, class) in classes.iter().enumerate() {
                    params.push(format!("{} %arg{i}_{j}", eightbyte_ty(*class)));
                }
            } else {
                params.push(named(i, *t));
            }
        }
        writeln!(
            ir,
            "\ndefine {result_ty} @nirmal_export_{alias}({}) noredzone nounwind {{",
            params.join(", ")
        )
        .unwrap();
        // Eightbyte pack/unpack buffers live in the entry
        // block (before any trap branch a text parameter may
        // add), zeroed at each use so padding is defined.
        for (i, (_, t)) in f.params.iter().enumerate() {
            if coerced(*t).is_some() {
                writeln!(ir, "  %pbuf{i} = alloca [16 x i8], align 8").unwrap();
            }
        }
        if result_classes.is_some() {
            writeln!(ir, "  %rbuf = alloca [16 x i8], align 8").unwrap();
        }
        // Boundary conversions (docs/C-ABI-DESIGN.md): ਤਰਕ is
        // C _Bool i8 outside, i1 inside (nonzero is true);
        // ਲਿਖਤ is {ptr, i32} borrowed-for-call, validated
        // (len >= 0; null only with len 0) or trap.
        let mut args: Vec<String> = Vec::new();
        let mut block = 0usize;
        for (i, (_, t)) in f.params.iter().enumerate() {
            match t {
                Ty::Bool => {
                    writeln!(ir, "  %bool{i} = icmp ne i8 %arg{i}, 0").unwrap();
                    args.push(format!("i1 %bool{i}"));
                }
                Ty::Text => {
                    writeln!(ir, "  %tlen{i} = extractvalue %text %arg{i}, 1").unwrap();
                    writeln!(ir, "  %tptr{i} = extractvalue %text %arg{i}, 0").unwrap();
                    writeln!(ir, "  %badlen{i} = icmp slt i32 %tlen{i}, 0").unwrap();
                    writeln!(ir, "  %isnull{i} = icmp eq ptr %tptr{i}, null").unwrap();
                    writeln!(ir, "  %haslen{i} = icmp sgt i32 %tlen{i}, 0").unwrap();
                    writeln!(ir, "  %badnull{i} = and i1 %isnull{i}, %haslen{i}").unwrap();
                    writeln!(ir, "  %bad{i} = or i1 %badlen{i}, %badnull{i}").unwrap();
                    writeln!(ir, "  br i1 %bad{i}, label %trap{block}, label %ok{block}")
                        .unwrap();
                    writeln!(ir, "trap{block}:").unwrap();
                    writeln!(ir, "  call void @llvm.trap()").unwrap();
                    writeln!(ir, "  unreachable").unwrap();
                    writeln!(ir, "ok{block}:").unwrap();
                    block += 1;
                    args.push(format!("%text %arg{i}"));
                }
                t if memory(*t) => {
                    writeln!(
                        ir,
                        "  %mem{i} = load {}, ptr %arg{i}, align {}",
                        ty(*t),
                        align_of(*t)
                    )
                    .unwrap();
                    args.push(format!("{} %mem{i}", ty(*t)));
                }
                t if coerced(*t).is_some() => {
                    // Unpack the coerced eightbytes through the
                    // zeroed buffer into the internal struct
                    // value (mirror of the reverse call pack).
                    // Bytes past the struct size in the final
                    // eightbyte are caller padding and are
                    // dropped by the struct load.
                    let classes = coerced(*t).unwrap();
                    writeln!(
                        ir,
                        "  store [16 x i8] zeroinitializer, ptr %pbuf{i}, align 8"
                    )
                    .unwrap();
                    for (j, class) in classes.iter().enumerate() {
                        let ptr = if j == 0 {
                            format!("%pbuf{i}")
                        } else {
                            writeln!(
                                ir,
                                "  %pptr{i}_{j} = getelementptr inbounds i8, ptr %pbuf{i}, i64 {}",
                                j * 8
                            )
                            .unwrap();
                            format!("%pptr{i}_{j}")
                        };
                        writeln!(
                            ir,
                            "  store {} %arg{i}_{j}, ptr {ptr}, align 8",
                            eightbyte_ty(*class)
                        )
                        .unwrap();
                    }
                    writeln!(
                        ir,
                        "  %mem{i} = load {}, ptr %pbuf{i}, align {}",
                        ty(*t),
                        align_of(*t)
                    )
                    .unwrap();
                    args.push(format!("{} %mem{i}", ty(*t)));
                }
                _ => args.push(named(i, *t)),
            }
        }
        if f.result == Ty::Unit {
            writeln!(ir, "  call void @{}({})", symbol(&f.name), args.join(", ")).unwrap();
            writeln!(ir, "  ret void\n}}").unwrap();
        } else {
            writeln!(
                ir,
                "  %result = call {} @{}({})",
                ty(f.result),
                symbol(&f.name),
                args.join(", ")
            )
            .unwrap();
            match f.result {
                Ty::Bool => {
                    writeln!(ir, "  %out = zext i1 %result to i8").unwrap();
                    writeln!(ir, "  ret i8 %out\n}}").unwrap();
                }
                Ty::Text => {
                    writeln!(ir, "  %rlen = extractvalue %text %result, 1").unwrap();
                    writeln!(ir, "  %rptr = extractvalue %text %result, 0").unwrap();
                    writeln!(ir, "  %rbadlen = icmp slt i32 %rlen, 0").unwrap();
                    writeln!(ir, "  %risnull = icmp eq ptr %rptr, null").unwrap();
                    writeln!(ir, "  %rhaslen = icmp sgt i32 %rlen, 0").unwrap();
                    writeln!(ir, "  %rbadnull = and i1 %risnull, %rhaslen").unwrap();
                    writeln!(ir, "  %rbad = or i1 %rbadlen, %rbadnull").unwrap();
                    writeln!(ir, "  br i1 %rbad, label %trap{block}, label %ok{block}")
                        .unwrap();
                    writeln!(ir, "trap{block}:").unwrap();
                    writeln!(ir, "  call void @llvm.trap()").unwrap();
                    writeln!(ir, "  unreachable").unwrap();
                    writeln!(ir, "ok{block}:").unwrap();
                    writeln!(ir, "  ret %text %result\n}}").unwrap();
                }
                t if memory(t) => {
                    writeln!(
                        ir,
                        "  store {} %result, ptr %sret, align {}",
                        ty(f.result),
                        align_of(f.result)
                    )
                    .unwrap();
                    writeln!(ir, "  ret void\n}}").unwrap();
                }
                t if coerced(t).is_some() => {
                    // Pack the internal struct value into the
                    // coerced eightbytes through the zeroed
                    // buffer (mirror of the reverse result
                    // unpack), so tail padding returned to C
                    // is defined zero, never uninitialized.
                    let classes = coerced(t).unwrap();
                    writeln!(ir, "  store [16 x i8] zeroinitializer, ptr %rbuf, align 8")
                        .unwrap();
                    writeln!(
                        ir,
                        "  store {} %result, ptr %rbuf, align {}",
                        ty(f.result),
                        align_of(f.result)
                    )
                    .unwrap();
                    let mut words: Vec<String> = Vec::new();
                    for (j, class) in classes.iter().enumerate() {
                        let ptr = if j == 0 {
                            "%rbuf".to_owned()
                        } else {
                            writeln!(
                                ir,
                                "  %rptr{j} = getelementptr inbounds i8, ptr %rbuf, i64 {}",
                                j * 8
                            )
                            .unwrap();
                            format!("%rptr{j}")
                        };
                        writeln!(
                            ir,
                            "  %rword{j} = load {}, ptr {ptr}, align 8",
                            eightbyte_ty(*class)
                        )
                        .unwrap();
                        words.push(format!("{} %rword{j}", eightbyte_ty(*class)));
                    }
                    match classes.as_slice() {
                        [_] => {
                            writeln!(ir, "  ret {}\n}}", words[0]).unwrap();
                        }
                        [_, _] => {
                            let coerced_ty = coerced_result_ty(&classes);
                            writeln!(
                                ir,
                                "  %rout0 = insertvalue {coerced_ty} undef, {}, 0",
                                words[0]
                            )
                            .unwrap();
                            writeln!(
                                ir,
                                "  %rout = insertvalue {coerced_ty} %rout0, {}, 1",
                                words[1]
                            )
                            .unwrap();
                            writeln!(ir, "  ret {coerced_ty} %rout\n}}").unwrap();
                        }
                        _ => unreachable!(
                            "classify_c_struct yields 1, 2 or MEMORY eightbytes"
                        ),
                    }
                }
                _ => {
                    writeln!(ir, "  ret {} %result\n}}", ty(f.result)).unwrap();
                }
            }
        }
    }
    Ok(ir)
}

const STRUCT_NAMES: [&str; 64] = [
    "%nirmal_struct_0",
    "%nirmal_struct_1",
    "%nirmal_struct_2",
    "%nirmal_struct_3",
    "%nirmal_struct_4",
    "%nirmal_struct_5",
    "%nirmal_struct_6",
    "%nirmal_struct_7",
    "%nirmal_struct_8",
    "%nirmal_struct_9",
    "%nirmal_struct_10",
    "%nirmal_struct_11",
    "%nirmal_struct_12",
    "%nirmal_struct_13",
    "%nirmal_struct_14",
    "%nirmal_struct_15",
    "%nirmal_struct_16",
    "%nirmal_struct_17",
    "%nirmal_struct_18",
    "%nirmal_struct_19",
    "%nirmal_struct_20",
    "%nirmal_struct_21",
    "%nirmal_struct_22",
    "%nirmal_struct_23",
    "%nirmal_struct_24",
    "%nirmal_struct_25",
    "%nirmal_struct_26",
    "%nirmal_struct_27",
    "%nirmal_struct_28",
    "%nirmal_struct_29",
    "%nirmal_struct_30",
    "%nirmal_struct_31",
    "%nirmal_struct_32",
    "%nirmal_struct_33",
    "%nirmal_struct_34",
    "%nirmal_struct_35",
    "%nirmal_struct_36",
    "%nirmal_struct_37",
    "%nirmal_struct_38",
    "%nirmal_struct_39",
    "%nirmal_struct_40",
    "%nirmal_struct_41",
    "%nirmal_struct_42",
    "%nirmal_struct_43",
    "%nirmal_struct_44",
    "%nirmal_struct_45",
    "%nirmal_struct_46",
    "%nirmal_struct_47",
    "%nirmal_struct_48",
    "%nirmal_struct_49",
    "%nirmal_struct_50",
    "%nirmal_struct_51",
    "%nirmal_struct_52",
    "%nirmal_struct_53",
    "%nirmal_struct_54",
    "%nirmal_struct_55",
    "%nirmal_struct_56",
    "%nirmal_struct_57",
    "%nirmal_struct_58",
    "%nirmal_struct_59",
    "%nirmal_struct_60",
    "%nirmal_struct_61",
    "%nirmal_struct_62",
    "%nirmal_struct_63",
];

const ENUM_NAMES: [&str; 64] = [
    "%nirmal_enum_0",
    "%nirmal_enum_1",
    "%nirmal_enum_2",
    "%nirmal_enum_3",
    "%nirmal_enum_4",
    "%nirmal_enum_5",
    "%nirmal_enum_6",
    "%nirmal_enum_7",
    "%nirmal_enum_8",
    "%nirmal_enum_9",
    "%nirmal_enum_10",
    "%nirmal_enum_11",
    "%nirmal_enum_12",
    "%nirmal_enum_13",
    "%nirmal_enum_14",
    "%nirmal_enum_15",
    "%nirmal_enum_16",
    "%nirmal_enum_17",
    "%nirmal_enum_18",
    "%nirmal_enum_19",
    "%nirmal_enum_20",
    "%nirmal_enum_21",
    "%nirmal_enum_22",
    "%nirmal_enum_23",
    "%nirmal_enum_24",
    "%nirmal_enum_25",
    "%nirmal_enum_26",
    "%nirmal_enum_27",
    "%nirmal_enum_28",
    "%nirmal_enum_29",
    "%nirmal_enum_30",
    "%nirmal_enum_31",
    "%nirmal_enum_32",
    "%nirmal_enum_33",
    "%nirmal_enum_34",
    "%nirmal_enum_35",
    "%nirmal_enum_36",
    "%nirmal_enum_37",
    "%nirmal_enum_38",
    "%nirmal_enum_39",
    "%nirmal_enum_40",
    "%nirmal_enum_41",
    "%nirmal_enum_42",
    "%nirmal_enum_43",
    "%nirmal_enum_44",
    "%nirmal_enum_45",
    "%nirmal_enum_46",
    "%nirmal_enum_47",
    "%nirmal_enum_48",
    "%nirmal_enum_49",
    "%nirmal_enum_50",
    "%nirmal_enum_51",
    "%nirmal_enum_52",
    "%nirmal_enum_53",
    "%nirmal_enum_54",
    "%nirmal_enum_55",
    "%nirmal_enum_56",
    "%nirmal_enum_57",
    "%nirmal_enum_58",
    "%nirmal_enum_59",
    "%nirmal_enum_60",
    "%nirmal_enum_61",
    "%nirmal_enum_62",
    "%nirmal_enum_63",
];

fn ty(t: Ty) -> &'static str {
    match t.int_info() {
        Some((_, 8)) => "i8",
        Some((_, 16)) => "i16",
        Some((_, 32)) => "i32",
        Some((_, _)) => "i64",
        // Floats lower at native width (float/double, no boxing);
        // ਅੱਖਰ is a 4-byte Unicode scalar in an i32.
        None => match t {
            // A checked reference is a plain native pointer.
            Ty::Shared(_)
            | Ty::Exclusive(_)
            | Ty::RawShared(_)
            | Ty::RawExclusive(_)
            | Ty::FnPtr(_)
            | Ty::Dma(_) => "ptr",
            Ty::Struct(i) => STRUCT_NAMES[i as usize],
            Ty::Enum(i) => ENUM_NAMES[i as usize],
            Ty::F32 => "float",
            Ty::F64 => "double",
            Ty::Char => "i32",
            Ty::Bool => "i1",
            Ty::Unit => "void",
            // Closure pair/triple {worker ptr, captures...}
            // (v0.12-39, two captures v0.12-42).
            Ty::Closure(_) => match t.closure_sig() {
                Some((captures, _, _)) => match captures.as_slice() {
                    [Ty::Text] => "{ ptr, %text }",
                    [Ty::I32, Ty::I32] => "{ ptr, i32, i32 }",
                    [Ty::I32, Ty::Text] => "{ ptr, i32, %text }",
                    [Ty::Text, Ty::I32] => "{ ptr, %text, i32 }",
                    [Ty::Text, Ty::Text] => "{ ptr, %text, %text }",
                    _ => "{ ptr, i32 }",
                },
                None => "{ ptr, i32 }",
            },
            _ => "%text",
        },
    }
}

/// LLVM integer constants are signed decimal; wrap unsigned values above
/// the signed maximum into their two's-complement spelling.
fn constant(t: Ty, value: i128) -> String {
    let (_, width) = t.int_info().expect("integer constant");
    let modulus = 1i128 << width;
    let wrapped = value.rem_euclid(modulus);
    if wrapped >= (1i128 << (width - 1)) {
        (wrapped - modulus).to_string()
    } else {
        wrapped.to_string()
    }
}

struct Value(Ty, String);

impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {}", ty(self.0), self.1)
    }
}

type Signatures<'a> = HashMap<&'a str, (usize, Vec<Ty>, Ty, String, bool)>;

/// Stable link symbol (v0.5-20, Phase 2): every function name —
/// qualified ਮੋਡੀਊਲ::ਕੰਮ or not — maps to hex of its UTF-8 bytes,
/// identical in every object that declares or defines it and
/// independent of declaration order, so separate compilation links
/// like whole-program. The provisional index symbol `nirmal_fn_N`
/// is gone; renaming a function is the only way its symbol changes.
fn symbol(name: &str) -> String {
    let hex: String = name.bytes().map(|b| format!("{b:02x}")).collect();
    format!("nirmal_x{hex}")
}
type Arrays<'a> = HashMap<&'a str, (usize, usize, Ty)>; // symbol index, cells, element type
type LoopTargets = Option<(usize, usize, usize)>; // condition, exit, scope depth
/// Owned binding in a lexical scope: (name, type, slot, live flag).
type Owned<'a> = (&'a str, Ty, usize, Option<usize>);

struct Lowering<'a, 'pool> {
    options: CodegenOptions,
    signatures: &'a Signatures<'a>,
    arrays: &'a Arrays<'a>,
    texts: &'pool mut TextSupport<'a>,
    locals: HashMap<&'a str, (Ty, usize, Option<usize>)>,
    /// Lexical scopes of owned bindings for ਸਫਾਈ destruction
    /// (v0.4-16): (name, type, slot, live-flag slot).
    scopes: Vec<Vec<Owned<'a>>>,
    drop_fns: &'a HashMap<u8, String>,
    allocas: String,
    body: String,
    next: usize,
    current: usize,
    needs_trap: bool,
    result: Ty,
    current_name: &'a str,
    /// Current function parameter types + tail position flag:
    /// a return-position call with identical signature lowers to
    /// musttail (guaranteed TCO, Erlang/BEAM-style deep recursion
    /// without stack growth), only when no ਸਫਾਈ owner is live.
    params: Vec<Ty>,
    in_tail: bool,
    structs: &'a [StructDecl],
    enums: &'a [EnumDecl],
    proven_increment: Option<(*const Stmt, i128)>,
    decrement_counters: Vec<(&'a str, i128)>,
    proven_index: Option<(&'a str, i128)>,
    proven_guarded: Vec<*const Stmt>,
    proven_accum: Vec<(*const Stmt, bool)>,
    nonneg_counters: Vec<&'a str>,
}

/// Loop-counter range proof. Returns the one statement `n = n + 1`
/// that provably cannot overflow, or None. Conditions, all required:
/// condition is `n < bound` or `n <= bound` with bound below the type
/// maximum; the increment is a direct statement of the loop body (so
/// it runs at most once per condition check); and nothing else in the
/// body can change n (no other assignment, binding, deref-assignment
/// or borrow of n anywhere in the body).
fn upper_bound<'e>(cond: &'e Expr) -> Option<(&'e str, i128, bool)> {
    // `n < bound`, `n <= bound`, or `0 <= n && n < bound` forms.
    // Returns (name, exclusive bound, lower bound proven non-negative).
    match cond {
        Expr::Binary(op, left, right) if op == "&&" => {
            let (name, bound, _) = upper_bound(right)?;
            let Expr::Binary(lop, lleft, lright) = left.as_ref() else {
                return None;
            };
            let lower_ok = match (lop.as_str(), lleft.as_ref(), lright.as_ref()) {
                ("<=", Expr::Int(0), Expr::Name(n, _)) => n.as_str() == name,
                (">=", Expr::Name(n, _), Expr::Int(0)) => n.as_str() == name,
                _ => false,
            };
            lower_ok.then_some((name, bound, true))
        }
        Expr::Binary(op, left, right) if op == "<" || op == "<=" => {
            let (Expr::Name(name, _), Expr::Int(bound)) = (left.as_ref(), right.as_ref()) else {
                return None;
            };
            Some((
                name.as_str(),
                if op == "<" { *bound } else { bound + 1 },
                false,
            ))
        }
        _ => None,
    }
}

fn proven_index_bound(cond: &Expr) -> Option<(&str, i128)> {
    let (name, bound, lower) = upper_bound(cond)?;
    lower.then_some((name, bound))
}

/// Counter proofs (C16), one walk for both directions so compile
/// time does not grow a pass. A name with exactly one binding in
/// the whole function, initialised to a non-negative literal,
/// never borrowed, deref/field-assigned or a parameter:
/// - if every assignment anywhere is `x = x + k` (k >= 1), it is
///   >= 0 at every point after its binding (the checked or proven
///   increment traps rather than wraps): the lower bound that
///   `0 <= j && j < N` states explicitly, so plain `j < N` loops
///   get the same bounds proof;
/// - if every assignment anywhere is `x = x - k` (k >= 1), it is
///   <= its initial value everywhere: with a `k >= 0` loop
///   condition the index range is 0..=init (reverse loops).
/// Any doubt excludes the name from that direction.
fn proven_counters(f: &Function) -> (Vec<&str>, Vec<(&str, i128)>) {
    // name -> (binds, init, inc_ok, dec_ok)
    type Info = (usize, Option<i128>, bool, bool);
    let mut vars: HashMap<&str, Info> = HashMap::new();
    fn borrows<'a>(expr: &'a Expr, vars: &mut HashMap<&'a str, Info>) {
        match expr {
            Expr::Borrow(owner, _, _) => {
                let e = vars.entry(owner.as_str()).or_insert((0, None, true, true));
                e.2 = false;
                e.3 = false;
            }
            Expr::Binary(_, l, r) => { borrows(l, vars); borrows(r, vars); }
            Expr::Unary(_, e) | Expr::Index(_, e, _) | Expr::Field(e, _) => borrows(e, vars),
            Expr::Call(_, args, _) | Expr::QualifiedCall(_, _, args, _) => {
                args.iter().for_each(|a| borrows(a, vars))
            }
            Expr::StructLit(_, fields) => fields.iter().for_each(|(_, e)| borrows(e, vars)),
            Expr::Variant(_, _, Some(e)) => borrows(e, vars),
            _ => {}
        }
    }
    fn walk<'a>(stmts: &'a [Stmt], vars: &mut HashMap<&'a str, Info>) {
        for stmt in stmts {
            match stmt {
                Stmt::Bind(_, name, annotation, expr, _) => {
                    borrows(expr, vars);
                    let e = vars.entry(name.as_str()).or_insert((0, None, true, true));
                    e.0 += 1;
                    e.1 = match expr {
                        Expr::Int(v)
                            if *v >= 0 && matches!(annotation, None | Some(Ty::I32)) =>
                        {
                            Some(*v)
                        }
                        _ => None,
                    };
                }
                Stmt::Assign(name, expr, _) => {
                    borrows(expr, vars);
                    let step = |want: &str| {
                        matches!(expr, Expr::Binary(op, l, r)
                            if op == want
                                && matches!(l.as_ref(), Expr::Name(n, _) if n == name)
                                && matches!(r.as_ref(), Expr::Int(k) if *k >= 1))
                    };
                    let e = vars.entry(name.as_str()).or_insert((0, None, true, true));
                    if !step("+") {
                        e.2 = false;
                    }
                    if !step("-") {
                        e.3 = false;
                    }
                }
                Stmt::DerefAssign(name, expr) | Stmt::FieldAssign(name, _, expr) => {
                    borrows(expr, vars);
                    let e = vars.entry(name.as_str()).or_insert((0, None, true, true));
                    e.2 = false;
                    e.3 = false;
                }
                Stmt::Store(_, index, value, _) => { borrows(index, vars); borrows(value, vars); }
                Stmt::Return(Some(expr), _) | Stmt::Eval(expr) => borrows(expr, vars),
                Stmt::If(cond, then, otherwise) => {
                    borrows(cond, vars); walk(then, vars); walk(otherwise, vars);
                }
                Stmt::While(cond, body) => { borrows(cond, vars); walk(body, vars); }
                Stmt::Unsafe(body) => walk(body, vars),
                Stmt::Match(expr, arms) => {
                    borrows(expr, vars);
                    for (_, binding, body) in arms {
                        if let Some(name) = binding {
                            let e =
                                vars.entry(name.as_str()).or_insert((0, None, true, true));
                            e.2 = false;
                            e.3 = false;
                        }
                        walk(body, vars);
                    }
                }
                _ => {}
            }
        }
    }
    walk(&f.body, &mut vars);
    let mut nonneg = Vec::new();
    let mut decrement = Vec::new();
    for (name, (binds, init, inc_ok, dec_ok)) in vars {
        if binds != 1 || f.params.iter().any(|(p, _)| p == name) {
            continue;
        }
        if let Some(init) = init {
            if inc_ok {
                nonneg.push(name);
            }
            if dec_ok {
                decrement.push((name, init));
            }
        }
    }
    (nonneg, decrement)
}

/// Lower bound of a loop condition: `n > b`, `n >= b`, `b < n` or
/// `b <= n` gives the minimum value of n inside the body.
fn lower_bound(cond: &Expr) -> Option<(&str, i128)> {
    let Expr::Binary(op, left, right) = cond else {
        return None;
    };
    match (op.as_str(), left.as_ref(), right.as_ref()) {
        (">", Expr::Name(n, _), Expr::Int(b)) => Some((n.as_str(), b + 1)),
        (">=", Expr::Name(n, _), Expr::Int(b)) => Some((n.as_str(), *b)),
        ("<", Expr::Int(b), Expr::Name(n, _)) => Some((n.as_str(), b + 1)),
        ("<=", Expr::Int(b), Expr::Name(n, _)) => Some((n.as_str(), *b)),
        _ => None,
    }
}

/// The one direct counter step in a loop body that provably
/// cannot overflow/underflow, as (statement, signed delta):
/// `n = n + k` under `n < bound` with bound - 1 + k <= i32::MAX,
/// or `n = n - k` under a lower-bound condition with
/// min_in_body - k >= i32::MIN (C16 step/decrement). Nothing else
/// in the body may change or borrow n (touches check below).
fn proven_loop_increment(cond: &Expr, body: &[Stmt]) -> Option<(*const Stmt, i128)> {
    // (name, operator, extreme value of n inside the body)
    let (name, want_op, extreme) = if let Some((name, bound, _)) = upper_bound(cond) {
        (name, "+", bound - 1)
    } else if let Some((name, min)) = lower_bound(cond) {
        (name, "-", min)
    } else {
        return None;
    };
    let mut increment = None;
    let mut delta = 0_i128;
    for stmt in body {
        if let Stmt::Assign(target, expr, _) = stmt {
            if target == name {
                let Expr::Binary(op, lhs, rhs) = expr else {
                    return None;
                };
                let Expr::Int(k) = rhs.as_ref() else {
                    return None;
                };
                if op != want_op
                    || !matches!(lhs.as_ref(), Expr::Name(n, _) if n == name)
                    || *k < 1
                    || increment.is_some()
                {
                    return None;
                }
                let fits = if want_op == "+" {
                    extreme.checked_add(*k).is_some_and(|v| v <= i32::MAX as i128)
                } else {
                    extreme.checked_sub(*k).is_some_and(|v| v >= i32::MIN as i128)
                };
                if !fits {
                    return None;
                }
                delta = if want_op == "+" { *k } else { -*k };
                increment = Some(stmt as *const Stmt);
            }
        }
    }
    let increment = increment?;
    fn touches(stmts: &[Stmt], name: &str, increment: *const Stmt) -> bool {
        fn expr_touches(expr: &Expr, name: &str) -> bool {
            match expr {
                Expr::Borrow(owner, ..) => owner == name,
                Expr::Binary(_, l, r) => expr_touches(l, name) || expr_touches(r, name),
                Expr::Unary(_, e) => expr_touches(e, name),
                Expr::Call(_, args, _) => args.iter().any(|a| expr_touches(a, name)),
                Expr::Index(_, e, _) => expr_touches(e, name),
                Expr::StructLit(_, fields) => fields.iter().any(|(_, e)| expr_touches(e, name)),
                Expr::Field(e, _) => expr_touches(e, name),
                Expr::ClosurePair(_, es, _) => es.iter().any(|e| expr_touches(e, name)),
                Expr::Variant(_, _, Some(e)) => expr_touches(e, name),
                Expr::QualifiedCall(_, _, args, _) => args.iter().any(|a| expr_touches(a, name)),
                _ => false,
            }
        }
        stmts.iter().any(|stmt| match stmt {
            Stmt::Bind(_, n, _, e, _) => n == name || expr_touches(e, name),
            Stmt::Assign(n, e, _) => {
                (n == name && stmt as *const Stmt != increment) || expr_touches(e, name)
            }
            Stmt::DerefAssign(n, e) => n == name || expr_touches(e, name),
            Stmt::Store(_, i, v, _) => expr_touches(i, name) || expr_touches(v, name),
            Stmt::Return(Some(e), _) => expr_touches(e, name),
            Stmt::Return(None, _) => false,
            Stmt::If(c, a, b) => {
                expr_touches(c, name) || touches(a, name, increment) || touches(b, name, increment)
            }
            Stmt::While(c, b) => expr_touches(c, name) || touches(b, name, increment),
            Stmt::Eval(e) => expr_touches(e, name),
            Stmt::Unsafe(b) => touches(b, name, increment),
            Stmt::FieldAssign(n, _, e) => n == name || expr_touches(e, name),
            Stmt::Match(e, arms) => {
                expr_touches(e, name) || arms.iter().any(|(_, _, b)| touches(b, name, increment))
            }
            _ => false,
        })
    }
    if touches(body, name, increment) {
        return None;
    }
    Some((increment, delta))
}

/// Guarded-counter proof. A variable whose only writes are a literal
/// initialisation at or below LIMIT, `x = x + 1`, and a reset
/// `if x > LIMIT { x = x % M }` (M positive, LIMIT below the type
/// maximum) can never overflow on increment: after every increment
/// the guard restores x <= LIMIT before the next increment, and the
/// initial value starts at or below LIMIT. Returns the increment
/// statements that provably cannot overflow.
fn guarded_counter_increments(f: &Function) -> Vec<*const Stmt> {
    // name -> (init, limit, increments, ok)
    let mut vars: HashMap<&str, (Option<i128>, Option<i128>, Vec<*const Stmt>, bool)> =
        HashMap::new();
    fn expr_borrows<'a>(expr: &Expr, vars: &mut HashMap<&'a str, (Option<i128>, Option<i128>, Vec<*const Stmt>, bool)>) {
        match expr {
            Expr::Borrow(owner, ..) => {
                if let Some(v) = vars.get_mut(owner.as_str()) {
                    v.3 = false;
                }
            }
            Expr::Binary(_, l, r) => {
                expr_borrows(l, vars);
                expr_borrows(r, vars);
            }
            Expr::Unary(_, e) => expr_borrows(e, vars),
            Expr::Call(_, args, _) => args.iter().for_each(|a| expr_borrows(a, vars)),
            Expr::Index(_, e, _) => expr_borrows(e, vars),
            Expr::StructLit(_, fields) => {
                fields.iter().for_each(|(_, e)| expr_borrows(e, vars))
            }
            Expr::Field(e, _) => expr_borrows(e, vars),
            Expr::ClosurePair(_, es, _) => es.iter().for_each(|e| expr_borrows(e, vars)),
            Expr::Variant(_, _, Some(e)) => expr_borrows(e, vars),
            Expr::QualifiedCall(_, _, args, _) => {
                args.iter().for_each(|a| expr_borrows(a, vars))
            }
            _ => {}
        }
    }
    fn walk<'a>(
        stmts: &'a [Stmt],
        guard: Option<(&'a str, i128)>,
        vars: &mut HashMap<&'a str, (Option<i128>, Option<i128>, Vec<*const Stmt>, bool)>,
    ) {
        for (index, stmt) in stmts.iter().enumerate() {
            match stmt {
                Stmt::Bind(_, name, _, expr, _) => {
                    expr_borrows(expr, vars);
                    let entry = vars.entry(name.as_str()).or_insert((None, None, Vec::new(), true));
                    match expr {
                        Expr::Int(v) if entry.0.is_none() => entry.0 = Some(*v),
                        _ => entry.3 = false,
                    }
                }
                Stmt::Assign(name, expr, _) => {
                    expr_borrows(expr, vars);
                    let entry = vars.entry(name.as_str()).or_insert((None, None, Vec::new(), true));
                    let is_increment = matches!(expr, Expr::Binary(op, l, r)
                        if op == "+"
                            && matches!(l.as_ref(), Expr::Name(n, _) if n == name)
                            && matches!(r.as_ref(), Expr::Int(1)));
                    let is_reset = match (guard, expr) {
                        (Some((gname, limit)), Expr::Binary(op, l, r))
                            if gname == name.as_str()
                                && op == "%"
                                && matches!(l.as_ref(), Expr::Name(n, _) if n == name)
                                && matches!(r.as_ref(), Expr::Int(m) if *m > 0 && *m <= limit + 1) =>
                        {
                            if entry.1.is_some_and(|old| old != limit) {
                                entry.3 = false;
                            }
                            entry.1 = Some(limit);
                            true
                        }
                        _ => false,
                    };
                    let guard_follows = matches!(stmts.get(index + 1), Some(Stmt::If(cond, then, _))
                        if matches!(cond, Expr::Binary(op, l, _)
                            if op == ">" && matches!(l.as_ref(), Expr::Name(n, _) if n == name))
                        && then.iter().any(|s| matches!(s, Stmt::Assign(n, _, _) if n == name)));
                    if is_increment && guard_follows {
                        entry.2.push(stmt as *const Stmt);
                    } else if !is_reset {
                        entry.3 = false;
                    }
                }
                Stmt::If(cond, then, otherwise) => {
                    expr_borrows(cond, vars);
                    let inner_guard = match cond {
                        Expr::Binary(op, l, r) if op == ">" => match (l.as_ref(), r.as_ref()) {
                            (Expr::Name(n, _), Expr::Int(limit)) => Some((n.as_str(), *limit)),
                            _ => None,
                        },
                        _ => None,
                    };
                    walk(then, inner_guard, vars);
                    walk(otherwise, None, vars);
                }
                Stmt::While(cond, body) => {
                    expr_borrows(cond, vars);
                    walk(body, None, vars);
                }
                Stmt::Unsafe(body) => walk(body, guard, vars),
                Stmt::Match(expr, arms) => {
                    expr_borrows(expr, vars);
                    for (_, _, body) in arms {
                        walk(body, None, vars);
                    }
                }
                Stmt::DerefAssign(name, expr) | Stmt::FieldAssign(name, _, expr) => {
                    expr_borrows(expr, vars);
                    if let Some(v) = vars.get_mut(name.as_str()) {
                        v.3 = false;
                    }
                }
                Stmt::Store(_, index, value, _) => {
                    expr_borrows(index, vars);
                    expr_borrows(value, vars);
                }
                Stmt::Return(Some(expr), _) => expr_borrows(expr, vars),
                Stmt::Eval(expr) => expr_borrows(expr, vars),
                _ => {}
            }
        }
    }
    walk(&f.body, None, &mut vars);
    let mut proven = Vec::new();
    for (name, (init, limit, increments, ok)) in vars {
        if !ok || increments.is_empty() || f.params.iter().any(|(p, _)| p == name) {
            continue;
        }
        let (Some(init), Some(limit)) = (init, limit) else {
            continue;
        };
        if init <= limit && limit < i32::MAX as i128 - 1 {
            proven.extend(increments);
        }
    }
    proven
}

/// Accumulator overflow proof (E30, safe+fast). `s = s + i` or
/// `s = s + k` as a direct statement of a top-level (not nested in
/// another loop) `i < bound` loop, where s and i each have exactly
/// one literal-initialised binding, s has no other write and is
/// never borrowed, i's only write is the direct `i = i + 1`
/// increment, and i starts non-negative. The total added over the
/// whole loop is then bounded in closed form; if init plus that
/// total (and every monotone intermediate) fits the accumulator
/// type, the checked-add trap is provably dead and elided with
/// `add nsw`. Any doubt keeps the check exactly as before.
fn proven_accumulators(f: &Function) -> Vec<(*const Stmt, bool)> {
    #[derive(Default)]
    struct Info {
        binds: Vec<(Option<Ty>, Option<i128>)>,
        assigns: Vec<*const Stmt>,
        bad: bool,
    }
    // (stmt, accumulator, counter, exclusive bound, operand, after_increment, subtract)
    type Candidate<'a> = (*const Stmt, &'a str, &'a str, i128, Option<i128>, bool, bool);
    let mut vars: HashMap<&str, Info> = HashMap::new();
    let mut candidates: Vec<Candidate> = Vec::new();
    fn borrows<'a>(expr: &'a Expr, vars: &mut HashMap<&'a str, Info>) {
        match expr {
            Expr::Borrow(owner, ..) => {
                vars.entry(owner.as_str()).or_default().bad = true;
            }
            Expr::Binary(_, l, r) => {
                borrows(l, vars);
                borrows(r, vars);
            }
            Expr::Unary(_, e) | Expr::Index(_, e, _) | Expr::Field(e, _) => borrows(e, vars),
            Expr::Call(_, args, _) | Expr::QualifiedCall(_, _, args, _) => {
                args.iter().for_each(|a| borrows(a, vars))
            }
            Expr::StructLit(_, fields) => fields.iter().for_each(|(_, e)| borrows(e, vars)),
            Expr::Variant(_, _, Some(e)) => borrows(e, vars),
            _ => {}
        }
    }
    fn walk<'a>(
        stmts: &'a [Stmt],
        in_while: bool,
        vars: &mut HashMap<&'a str, Info>,
        candidates: &mut Vec<Candidate<'a>>,
    ) {
        for stmt in stmts {
            match stmt {
                Stmt::Bind(_, name, annotation, expr, _) => {
                    borrows(expr, vars);
                    let init = match expr {
                        Expr::Int(v) => Some(*v),
                        _ => None,
                    };
                    vars.entry(name.as_str())
                        .or_default()
                        .binds
                        .push((*annotation, init));
                }
                Stmt::Assign(name, expr, _) => {
                    borrows(expr, vars);
                    vars.entry(name.as_str())
                        .or_default()
                        .assigns
                        .push(stmt as *const Stmt);
                }
                Stmt::DerefAssign(name, expr) | Stmt::FieldAssign(name, _, expr) => {
                    borrows(expr, vars);
                    vars.entry(name.as_str()).or_default().bad = true;
                }
                Stmt::Store(_, index, value, _) => {
                    borrows(index, vars);
                    borrows(value, vars);
                }
                Stmt::Return(Some(expr), _) | Stmt::Eval(expr) => borrows(expr, vars),
                Stmt::If(cond, then, otherwise) => {
                    borrows(cond, vars);
                    walk(then, in_while, vars, candidates);
                    walk(otherwise, in_while, vars, candidates);
                }
                Stmt::While(cond, body) => {
                    borrows(cond, vars);
                    if !in_while {
                        if let Some((counter, bound, _)) = upper_bound(cond) {
                            let increment = body.iter().position(|s| {
                                matches!(s, Stmt::Assign(n, e, _)
                                    if n == counter
                                        && matches!(e, Expr::Binary(op, l, r)
                                            if op == "+"
                                                && matches!(l.as_ref(), Expr::Name(x, _) if x == counter)
                                                && matches!(r.as_ref(), Expr::Int(1))))
                            });
                            if let Some(increment) = increment {
                                for (index, s) in body.iter().enumerate() {
                                    if let Stmt::Assign(name, expr, _) = s {
                                        if name == counter {
                                            continue;
                                        }
                                        if let Expr::Binary(op, l, r) = expr {
                                            if (op == "+" || op == "-")
                                                && matches!(l.as_ref(), Expr::Name(x, _) if x == name)
                                            {
                                                let operand = match r.as_ref() {
                                                    Expr::Int(k) => Some(Some(*k)),
                                                    Expr::Name(x, _) if x == counter => Some(None),
                                                    _ => None,
                                                };
                                                if let Some(operand) = operand {
                                                    candidates.push((
                                                        s as *const Stmt,
                                                        name.as_str(),
                                                        counter,
                                                        bound,
                                                        operand,
                                                        index > increment,
                                                        op == "-",
                                                    ));
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    walk(body, true, vars, candidates);
                }
                Stmt::Unsafe(body) => walk(body, in_while, vars, candidates),
                Stmt::Match(expr, arms) => {
                    borrows(expr, vars);
                    for (_, _, body) in arms {
                        walk(body, in_while, vars, candidates);
                    }
                }
                _ => {}
            }
        }
    }
    walk(&f.body, false, &mut vars, &mut candidates);
    let mut proven = Vec::new();
    for (stmt, acc, counter, bound, operand, after_increment, subtract) in candidates {
        if f.params.iter().any(|(p, _)| p == acc || p == counter) {
            continue;
        }
        let (Some(a), Some(c)) = (vars.get(acc), vars.get(counter)) else {
            continue;
        };
        if a.bad || c.bad || a.assigns != [stmt] || c.assigns.len() != 1 {
            continue;
        }
        let ([(a_ty, Some(init))], [(c_ty, Some(start))]) =
            (a.binds.as_slice(), c.binds.as_slice())
        else {
            continue;
        };
        if !matches!(c_ty, None | Some(Ty::I32)) || *start < 0 {
            continue;
        }
        let (min, max) = match a_ty {
            None | Some(Ty::I32) => (i32::MIN as i128, i32::MAX as i128),
            Some(Ty::I64) => (i64::MIN as i128, i64::MAX as i128),
            _ => continue,
        };
        if operand.is_none() && *a_ty == Some(Ty::I64) {
            continue; // counter operand is i32; no implicit widening
        }
        let n = (bound - start).max(0);
        let total = match operand {
            Some(k) => n.checked_mul(k),
            None => {
                // Counter values seen by the accumulator.
                let first = start + i128::from(after_increment);
                let last = first + n - 1;
                if n == 0 {
                    Some(0)
                } else {
                    n.checked_mul(first + last).map(|v| v / 2)
                }
            }
        };
        let Some(total) = total else { continue };
        // C16: subtraction accumulator `s = s - i` / `s = s - k`
        // is the mirror image: monotone decreasing, same closed
        // form total, final value must stay at or above the type
        // minimum. A negative fixed k flips the direction, which
        // the between-init-and-final check still covers.
        let Some(final_value) = (if subtract {
            init.checked_sub(total)
        } else {
            init.checked_add(total)
        }) else {
            continue;
        };
        // Terms are monotone (counter non-negative, or fixed k), so
        // every intermediate lies between init and the final value.
        if *init >= min && *init <= max && final_value >= min && final_value <= max {
            proven.push((stmt, subtract));
        }
    }
    proven
}

impl<'a, 'pool> Lowering<'a, 'pool> {
    fn new(
        signatures: &'a Signatures<'a>,
        arrays: &'a Arrays<'a>,
        texts: &'pool mut TextSupport<'a>,
        structs: &'a [StructDecl],
        enums: &'a [EnumDecl],
        drop_fns: &'a HashMap<u8, String>,
        options: CodegenOptions,
    ) -> Self {
        Self {
            options,
            signatures,
            arrays,
            texts,
            locals: HashMap::new(),
            scopes: Vec::new(),
            drop_fns,
            allocas: String::new(),
            body: String::new(),
            next: 1,
            current: 0,
            needs_trap: false,
            result: Ty::Unit,
            current_name: "",
            params: Vec::new(),
            in_tail: false,
            structs,
            enums,
            proven_increment: None,
            proven_index: None,
            proven_guarded: Vec::new(),
            proven_accum: Vec::new(),
            nonneg_counters: Vec::new(),
            decrement_counters: Vec::new(),
        }
    }

    fn id(&mut self) -> usize {
        let n = self.next;
        self.next += 1;
        n
    }

    fn label(&mut self, id: usize) {
        self.current = id;
        writeln!(self.body, "bb{id}:").unwrap();
    }

    fn line(&mut self, s: impl fmt::Display) {
        writeln!(self.body, "  {s}").unwrap();
    }

    fn temp(&mut self, instruction: String) -> String {
        let name = format!("%v{}", self.id());
        self.line(format!("{name} = {instruction}"));
        name
    }

    /// Entry-block slot for a C-aggregate call temporary
    /// (byval copy, sret result, eightbyte packing buffer).
    /// Reuse across calls is safe: arguments are fully
    /// evaluated before the store, and an sret/coerced result
    /// is loaded back before any other call can run.
    fn temp_slot(&mut self, llvm_ty: &str, align: u64) -> usize {
        let slot = self.id();
        writeln!(self.allocas, "  %slot{slot} = alloca {llvm_ty}, align {align}").unwrap();
        slot
    }

    fn function(mut self, id: usize, f: &'a Function, ir: &mut String, internal: bool) {
        self.current_name = f.name.as_str();
        self.result = f.result;
        self.params = f.params.iter().map(|(_, t)| *t).collect();
        self.proven_guarded = guarded_counter_increments(f);
        self.proven_accum = proven_accumulators(f);
        (self.nonneg_counters, self.decrement_counters) = proven_counters(f);
        // Interrupt handlers keep external linkage so a vector table
        // can reference them, and use the x86 interrupt calling
        // convention — never the ordinary call ABI (v0.6-15).
        if f.extern_decl {
            // Separate compilation (v0.5-20): interface only; the
            // definition is another object with the same symbol.
            // A ਸੀਬਣਤਰ aggregate crosses to a C callee with the
            // SysV form (docs/C-ABI-DESIGN.md): <=16B as coerced
            // eightbytes, >16B MEMORY as ptr byval / hidden sret.
            // Every other type keeps the Nirmal extern ABI.
            let mut params: Vec<String> = Vec::new();
            let result_classes = c_aggregate(f.result, self.structs);
            let result_ty = match &result_classes {
                Some(classes) if is_memory(classes) => {
                    params.push(format!(
                        "ptr sret({}) align {}",
                        ty(f.result),
                        c_align(f.result, self.structs)
                    ));
                    "void".to_owned()
                }
                Some(classes) => coerced_result_ty(classes),
                None => ty(f.result).to_owned(),
            };
            for (_, t) in &f.params {
                match c_aggregate(*t, self.structs) {
                    Some(classes) if is_memory(&classes) => params.push(format!(
                        "ptr byval({}) align {}",
                        ty(*t),
                        c_align(*t, self.structs)
                    )),
                    Some(classes) => {
                        params.extend(classes.iter().map(|c| eightbyte_ty(*c).to_owned()))
                    }
                    None => params.push(ty(*t).to_owned()),
                }
            }
            writeln!(
                ir,
                "\ndeclare {} @{}({}) noredzone nounwind",
                result_ty,
                symbol(&f.name),
                params.join(", ")
            )
            .unwrap();
            return;
        }
        let linkage = if internal && !f.interrupt && !f.name.contains("::") {
            "internal "
        } else {
            ""
        };
        let cc = if f.interrupt { "x86_intrcc " } else { "" };
        let mut args = Vec::new();
        self.scopes.push(Vec::new());
        for (i, (name, kind)) in f.params.iter().enumerate() {
            let arg = Value(*kind, format!("%arg{i}"));
            args.push(arg.to_string());
            // A ਸਫਾਈ destructor receives the owner for cleanup;
            // destroying it again here would recurse (v0.4-16).
            let live = f.drop_for.is_none();
            self.bind(name, arg, live);
        }
        writeln!(
            ir,
            "\ndefine {linkage}{cc}{} @{}({}) noredzone nounwind {{\nbb0:",
            ty(f.result),
            symbol(&f.name),
            args.join(", ")
        )
        .unwrap();
        if self.block(&f.body, None) {
            debug_assert_eq!(f.result, Ty::Unit);
            self.destroy_scopes(0);
            self.line("ret void");
        }
        if self.needs_trap {
            self.body
                .push_str("trap:\n  call void @llvm.trap()\n  unreachable\n");
        }
        ir.push_str(&self.allocas);
        ir.push_str(&self.body);
        ir.push_str("}\n");
    }

    fn bind(&mut self, name: &'a str, value: Value, live: bool) {
        // Reserve every slot once on entry, even for declarations inside loops.
        // The initializer still runs at the source declaration on every pass.
        let id = self.id();
        // A ਸਫਾਈ owner carries an i1 live flag: set on bind,
        // cleared on move-out, checked+cleared on destruction, so
        // destruction is exactly once on every path (v0.4-16).
        // Non-droppable bindings pay nothing.
        let flag = match value.0 {
            Ty::Struct(index) if live && self.drop_fns.contains_key(&index) => {
                let flag = self.id();
                writeln!(self.allocas, "  %slot{flag} = alloca i1").unwrap();
                self.line(format!("store i1 true, ptr %slot{flag}"));
                Some(flag)
            }
            _ => None,
        };
        self.locals.insert(name, (value.0, id, flag));
        if let Some(scope) = self.scopes.last_mut() {
            scope.push((name, value.0, id, flag));
        }
        writeln!(self.allocas, "  %slot{id} = alloca {}", ty(value.0)).unwrap();
        self.line(format!("store {value}, ptr %slot{id}"));
    }

    /// Clear a droppable owner's live flag after it moves out of
    /// `expr` (bind/assign/return/call argument): the receiver
    /// destroys it now, this binding must not (v0.4-16).
    fn clear_move(&mut self, expr: &Expr) {
        if let Expr::Name(name, _) = expr {
            if let Some((_, _, Some(flag))) = self.locals.get(name.as_str()).copied() {
                self.line(format!("store i1 false, ptr %slot{flag}"));
            }
        }
    }

    fn destroy_one(&mut self, kind: Ty, slot: usize, flag: Option<usize>) {
        let (Ty::Struct(index), Some(flag)) = (kind, flag) else {
            return;
        };
        let Some(drop_id) = self.drop_fns.get(&index) else {
            return;
        };
        let live = self.temp(format!("load i1, ptr %slot{flag}"));
        let (run, skip) = (self.id(), self.id());
        self.line(format!("br i1 {live}, label %bb{run}, label %bb{skip}"));
        self.label(run);
        self.line(format!("store i1 false, ptr %slot{flag}"));
        let value = self.temp(format!("load {}, ptr %slot{slot}", ty(kind)));
        self.line(format!("call void @{drop_id}({} {value})", ty(kind)));
        self.line(format!("br label %bb{skip}"));
        self.label(skip);
    }

    /// Destroy live owners in scopes[from..], reverse declaration
    /// order, innermost scope first (v0.4-16).
    fn destroy_scopes(&mut self, from: usize) {
        let entries: Vec<_> = self.scopes[from..]
            .iter()
            .rev()
            .flat_map(|scope| scope.iter().rev().copied().collect::<Vec<_>>())
            .collect();
        for (_, kind, slot, flag) in entries {
            self.destroy_one(kind, slot, flag);
        }
    }

    /// True iff control can continue into the next statement.
    fn block(&mut self, stmts: &'a [Stmt], targets: LoopTargets) -> bool {
        let mut falls_through = true;
        let mut declared = Vec::new();
        self.scopes.push(Vec::new());
        let depth = self.scopes.len() - 1;
        for stmt in stmts {
            match stmt {
                Stmt::Bind(_, name, annotation, expr, _) => {
                    let value = self.expr_ctx(expr, *annotation);
                    self.clear_move(expr);
                    self.bind(name, value, true);
                    declared.push(name.as_str());
                }
                Stmt::Store(name, index, rhs, _) => {
                    // Index first and exactly once, even for effectful calls.
                    let elem = self.arrays[name.as_str()].2;
                    let address = self.address(name, index);
                    let value = self.expr_ctx(rhs, Some(elem));
                    self.line(format!("store {value}, ptr {address}"));
                }
                Stmt::Assign(name, expr, _) => {
                    let (kind, id, _) = self.locals[name.as_str()];
                    // Loop-counter range proof (see proven_loop_increment):
                    // this exact n = n + 1 cannot overflow.
                    let proven_delta = match self.proven_increment {
                        Some((s, delta)) if std::ptr::eq(s, stmt) => Some(delta),
                        _ if self.proven_guarded.contains(&(stmt as *const Stmt)) => Some(1),
                        _ => None,
                    };
                    let value = if let Some(delta) = proven_delta {
                        let current = self.temp(format!("load {}, ptr %slot{id}", ty(kind)));
                        let step = if delta >= 0 {
                            format!("add {} {current}, {delta}", ty(kind))
                        } else {
                            format!("sub {} {current}, {}", ty(kind), -delta)
                        };
                        Value(kind, self.temp(step))
                    } else if let Some((_, subtract)) = self
                        .proven_accum
                        .iter()
                        .find(|(s, _)| std::ptr::eq(*s, stmt))
                        .copied()
                    {
                        // Accumulator proof: total added/subtracted
                        // over the loop fits, so this add/sub cannot
                        // overflow (E30, C16 subtraction mirror).
                        let Expr::Binary(_, _, rhs) = expr else {
                            unreachable!("proven accumulator shape")
                        };
                        let other = self.expr_ctx(rhs, Some(kind));
                        let current = self.temp(format!("load {}, ptr %slot{id}", ty(kind)));
                        let op = if subtract { "sub" } else { "add" };
                        Value(
                            kind,
                            self.temp(format!("{op} nsw {} {current}, {}", ty(kind), other.1)),
                        )
                    } else {
                        self.expr_ctx(expr, Some(kind))
                    };
                    // Overwriting a live ਸਫਾਈ owner destroys the
                    // old value first; self-assignment is a no-op
                    // move and destroys nothing (v0.4-16).
                    let self_assign = matches!(expr, Expr::Name(n, _) if n == name);
                    if !self_assign {
                        self.clear_move(expr);
                        let flag = self.locals[name.as_str()].2;
                        self.destroy_one(kind, id, flag);
                    }
                    self.line(format!("store {value}, ptr %slot{id}"));
                    if let Some(flag) = self.locals[name.as_str()].2 {
                        self.line(format!("store i1 true, ptr %slot{flag}"));
                    }
                }
                Stmt::DerefAssign(name, expr) => {
                    let (kind, id, _) = self.locals[name.as_str()];
                    let inner = kind.ptr_inner().expect("checked exclusive pointer");
                    let value = self.expr_ctx(expr, Some(inner));
                    let address = self.temp(format!("load ptr, ptr %slot{id}"));
                    self.line(format!("store {value}, ptr {address}"));
                }
                Stmt::FieldAssign(name, field, expr) => {
                    let (kind, id, _) = self.locals[name.as_str()];
                    let decl = &self.structs[match kind {
                        Ty::Struct(i) => i as usize,
                        _ => unreachable!("checked struct field assign"),
                    }];
                    let index = decl
                        .fields
                        .iter()
                        .position(|(f, _)| f == field)
                        .expect("checked field");
                    let field_ty = decl.fields[index].1;
                    let value = self.expr_ctx(expr, Some(field_ty));
                    let current = self.temp(format!("load {}, ptr %slot{id}", ty(kind)));
                    let updated = self.temp(format!(
                        "insertvalue {} {current}, {value}, {index}",
                        ty(kind)
                    ));
                    self.line(format!("store {} {updated}, ptr %slot{id}", ty(kind)));
                }
                Stmt::Eval(expr) => {
                    let value = self.expr(expr);
                    // A discarded ਸਫਾਈ temporary is destroyed
                    // immediately, exactly once (v0.4-16).
                    if let Ty::Struct(index) = value.0 {
                        if let Some(drop_id) = self.drop_fns.get(&index) {
                            self.line(format!("call void @{drop_id}({value})"));
                        }
                    }
                }
                Stmt::Unsafe(inner) => {
                    // Unsafe is a checker boundary only; lowering is
                    // identical, with no runtime bookkeeping.
                    falls_through = self.block(inner, targets);
                }
                Stmt::Return(value, _) => {
                    if let Some(expr) = value {
                        let no_live_drop = self.scopes.iter().flatten().all(|(_, kind, _, flag)| {
                            flag.is_none()
                                || !matches!(kind, Ty::Struct(i)
                                    if self.structs.get(*i as usize).is_some_and(|d| d.has_drop))
                        });
                        self.in_tail = no_live_drop
                            && matches!(expr, Expr::Call(name, _, _)
                                if self.signatures.get(name.as_str()).is_some_and(
                                    |(_, params, result, _, _)| *params == self.params && *result == self.result));
                        let value = self.expr_ctx(expr, Some(self.result));
                        self.in_tail = false;
                        // Returned owner moves out; every other live
                        // owner is destroyed once, reverse order,
                        // including on early return (v0.4-16).
                        self.clear_move(expr);
                        self.destroy_scopes(0);
                        self.line(format!("ret {value}"));
                    } else {
                        self.destroy_scopes(0);
                        self.line("ret void");
                    }
                    falls_through = false;
                }
                Stmt::If(cond, then_body, else_body) => {
                    let value = self.expr(cond);
                    let (yes, no, end) = (self.id(), self.id(), self.id());
                    self.line(format!("br {value}, label %bb{yes}, label %bb{no}"));
                    self.label(yes);
                    let then_open = self.block(then_body, targets);
                    if then_open {
                        self.line(format!("br label %bb{end}"));
                    }
                    self.label(no);
                    let else_open = self.block(else_body, targets);
                    if else_open {
                        self.line(format!("br label %bb{end}"));
                    }
                    falls_through = then_open || else_open;
                    if falls_through {
                        self.label(end);
                    }
                }
                Stmt::Match(scrutinee, arms) => {
                    // Tag dispatch is a plain LLVM switch; the
                    // default traps (a forged tag cannot fall
                    // through), payload extraction is extractvalue.
                    let value = self.expr(scrutinee);
                    let decl = &self.enums[match value.0 {
                        Ty::Enum(i) => i as usize,
                        _ => unreachable!("checked match scrutinee"),
                    }];
                    let bits = decl.payload_bits();
                    let tag = self.temp(format!("extractvalue {value}, 0"));
                    self.needs_trap = true;
                    let end = self.id();
                    let labels: Vec<usize> = arms.iter().map(|_| self.id()).collect();
                    let cases: Vec<String> = arms
                        .iter()
                        .zip(&labels)
                        .map(|((variant, _, _), label)| {
                            let index = decl
                                .variants
                                .iter()
                                .position(|(v, _)| v == variant)
                                .expect("checked arm");
                            format!("i8 {index}, label %bb{label}")
                        })
                        .collect();
                    self.line(format!(
                        "switch i8 {tag}, label %trap [ {} ]",
                        cases.join(" ")
                    ));
                    let mut any_open = false;
                    for ((variant, binding, body), label) in arms.iter().zip(&labels) {
                        self.label(*label);
                        if let Some(name) = binding {
                            let payload_ty = decl
                                .variants
                                .iter()
                                .find(|(v, _)| v == variant)
                                .and_then(|(_, t)| *t)
                                .expect("checked payload binding");
                            let raw = self.temp(format!("extractvalue {value}, 1"));
                            let bound = self.decode_payload(raw, bits, payload_ty);
                            self.bind(name, bound, true);
                        }
                        let arm_open = self.block(body, targets);
                        if let Some(name) = binding {
                            self.locals.remove(name.as_str());
                            if let Some(scope) = self.scopes.last_mut() {
                                scope.retain(|(n, _, _, _)| n != name);
                            }
                        }
                        if arm_open {
                            self.line(format!("br label %bb{end}"));
                            any_open = true;
                        }
                    }
                    falls_through = any_open;
                    if falls_through {
                        self.label(end);
                    }
                }
                Stmt::While(cond, body) => {
                    let (head, run, exit) = (self.id(), self.id(), self.id());
                    self.line(format!("br label %bb{head}"));
                    self.label(head);
                    let value = self.expr(cond);
                    self.line(format!("br {value}, label %bb{run}, label %bb{exit}"));
                    self.label(run);
                    let previous = self.proven_increment;
                    let previous_index = self.proven_index;
                    self.proven_increment = proven_loop_increment(cond, body);
                    self.proven_index = if self.proven_increment.is_some() {
                        proven_index_bound(cond)
                            .or_else(|| {
                                let (name, bound, _) = upper_bound(cond)?;
                                self.nonneg_counters
                                    .contains(&name)
                                    .then_some((name, bound))
                            })
                            .or_else(|| {
                                // Reverse loop: condition gives
                                // n >= min >= 0 in the body and the
                                // decrement proof gives n <= init.
                                let (name, min) = lower_bound(cond)?;
                                if min < 0 {
                                    return None;
                                }
                                self.decrement_counters
                                    .iter()
                                    .find(|(n, _)| *n == name)
                                    .map(|(_, init)| (name, init + 1))
                            })
                    } else {
                        None
                    };
                    let falls = self.block(body, Some((head, exit, self.scopes.len())));
                    self.proven_increment = previous;
                    self.proven_index = previous_index;
                    if falls {
                        self.line(format!("br label %bb{head}"));
                    }
                    self.label(exit);
                }
                Stmt::Break | Stmt::Continue => {
                    let (head, exit, loop_depth) = targets.expect("checked loop control");
                    self.destroy_scopes(loop_depth);
                    let dest = if matches!(stmt, Stmt::Break) {
                        exit
                    } else {
                        head
                    };
                    self.line(format!("br label %bb{dest}"));
                    falls_through = false;
                }
            }
            if !falls_through {
                break;
            }
        }
        if falls_through {
            self.destroy_scopes(depth);
        }
        self.scopes.pop();
        for name in declared {
            self.locals.remove(name);
        }
        falls_through
    }

    fn address(&mut self, name: &str, index: &'a Expr) -> String {
        let (id, len, elem) = self.arrays[name];
        // C16 offset proof: `j + C` / `C + j` for the proven loop
        // counter (0 <= j < bound) with C >= 0 and bound + C <= len
        // is inside the storage and the add itself cannot overflow
        // (sum < len), so evaluate it as `add nsw` with no checked
        // add and no bounds guard. Any doubt falls through to the
        // ordinary checked evaluation plus guard below.
        let proven_offset: Option<(&'a Expr, i128)> = match index {
            Expr::Binary(op, lhs, rhs) if op == "+" => {
                let pair = match (lhs.as_ref(), rhs.as_ref()) {
                    (Expr::Name(n, _), Expr::Int(c)) => Some((lhs.as_ref(), n.as_str(), *c)),
                    (Expr::Int(c), Expr::Name(n, _)) => Some((rhs.as_ref(), n.as_str(), *c)),
                    _ => None,
                };
                pair.and_then(|(name_expr, n, c)| {
                    let (_, bound) = self.proven_index?;
                    (self.proven_index.is_some_and(|(pn, _)| pn == n)
                        && c >= 0
                        && bound >= 0
                        && bound.checked_add(c).is_some_and(|top| top <= len as i128))
                    .then_some((name_expr, c))
                })
            }
            _ => None,
        };
        let value = if let Some((name_expr, c)) = proven_offset {
            let base = self.expr(name_expr);
            Value(
                Ty::I32,
                self.temp(format!("add nsw i32 {}, {c}", base.1)),
            )
        } else {
            self.expr(index)
        };
        // Bounds proof, any of: index is the loop counter of
        // `0 <= j && j < N` (or `j <= N`) with N within this storage
        // (increment proof guarantees nothing else changes j); a
        // constant inside the storage; `j % M` for that counter
        // (j >= 0 proven, so the remainder is in 0..M) with M within
        // the storage; or `x & MASK` with MASK within the storage
        // (bitwise-and with a non-negative mask never exceeds it,
        // whatever x is). Everything else keeps the runtime guard.
        let counter = |n: &str| {
            self.proven_index
                .is_some_and(|(name, bound)| name == n && bound >= 0)
        };
        let proven = proven_offset.is_some() || match index {
            Expr::Name(n, _) => self
                .proven_index
                .is_some_and(|(name, bound)| {
                    name == n.as_str() && bound >= 0 && bound <= len as i128
                }),
            Expr::Int(v) => *v >= 0 && *v < len as i128,
            Expr::Binary(op, lhs, rhs) if op == "%" => matches!(
                (lhs.as_ref(), rhs.as_ref()),
                (Expr::Name(n, _), Expr::Int(m))
                    if counter(n) && *m > 0 && *m <= len as i128
            ),
            Expr::Binary(op, _, rhs) if op == "&" => {
                matches!(rhs.as_ref(), Expr::Int(mask) if *mask >= 0 && *mask < len as i128)
            }
            // Sparse-dataflow tile index `((x & MASK) << SHIFT) + j`:
            // masked tile base plus proven counter j < bound fits
            // when (MASK << SHIFT) + bound <= len (E32 brain/sparse:
            // only the active tile is touched, guard provably dead).
            Expr::Binary(op, lhs, rhs) if op == "+" => match (lhs.as_ref(), rhs.as_ref()) {
                (Expr::Binary(shift_op, inner, shift), Expr::Name(n, _))
                    if shift_op == "<<"
                        && self.proven_index.is_some_and(|(name, bound)| {
                            name == n.as_str() && bound >= 0
                        }) =>
                {
                    match (inner.as_ref(), shift.as_ref()) {
                        (Expr::Binary(and_op, _, mask), Expr::Int(shift))
                            if and_op == "&" =>
                        {
                            match mask.as_ref() {
                                Expr::Int(mask)
                                    if *mask >= 0 && (0..31).contains(shift) =>
                                {
                                    let bound = self.proven_index.unwrap().1;
                                    mask.checked_shl(*shift as u32)
                                        .and_then(|base| base.checked_add(bound))
                                        .is_some_and(|top| top <= len as i128)
                                }
                                _ => false,
                            }
                        }
                        _ => false,
                    }
                }
                // Prefetch tile base `((x & MASK) << SHIFT) + C`:
                // same proof with a constant offset (E35).
                (Expr::Binary(shift_op, inner, shift), Expr::Int(c))
                    if shift_op == "<<" && *c >= 0 =>
                {
                    match (inner.as_ref(), shift.as_ref()) {
                        (Expr::Binary(and_op, _, mask), Expr::Int(shift))
                            if and_op == "&" =>
                        {
                            match mask.as_ref() {
                                Expr::Int(mask)
                                    if *mask >= 0 && (0..31).contains(shift) =>
                                {
                                    mask.checked_shl(*shift as u32)
                                        .and_then(|base| base.checked_add(*c))
                                        .is_some_and(|top| top < len as i128)
                                }
                                _ => false,
                            }
                        }
                        _ => false,
                    }
                }
                // Specialized partition `(ID << SHIFT) + (x & MASK)`:
                // constant base plus masked offset fits when
                // base + MASK < len (E35 partitioned ownership).
                (Expr::Binary(shift_op, inner, shift), Expr::Binary(and_op, _, mask))
                    if shift_op == "<<" && and_op == "&" =>
                {
                    match (inner.as_ref(), shift.as_ref(), mask.as_ref()) {
                        (Expr::Int(id), Expr::Int(shift), Expr::Int(mask))
                            if *id >= 0 && *mask >= 0 && (0..31).contains(shift) =>
                        {
                            id.checked_shl(*shift as u32)
                                .and_then(|base| base.checked_add(*mask))
                                .is_some_and(|top| top < len as i128)
                        }
                        _ => false,
                    }
                }
                // C16: `(x & MASK) + j` / `j + (x & MASK)` for the
                // proven counter: max is MASK + bound - 1, inside
                // the storage when MASK + bound <= len.
                (Expr::Binary(and_op, _, mask), Expr::Name(n, _))
                | (Expr::Name(n, _), Expr::Binary(and_op, _, mask))
                    if and_op == "&" =>
                {
                    match mask.as_ref() {
                        Expr::Int(mask) if *mask >= 0 => {
                            self.proven_index.is_some_and(|(name, bound)| {
                                name == n.as_str()
                                    && bound >= 0
                                    && bound
                                        .checked_add(*mask)
                                        .is_some_and(|top| top <= len as i128)
                            })
                        }
                        _ => false,
                    }
                }
                _ => false,
            },
            _ => false,
        };
        if !proven {
            // One unsigned test catches both negative and oversized
            // i32 indices. Only form the inbounds pointer in the
            // validated successor block.
            let invalid = self.temp(format!("icmp uge {value}, {len}"));
            self.trap_if(invalid);
        }
        self.temp(format!(
            "getelementptr inbounds [{len} x {}], ptr @state_{id}, i32 0, {value}",
            ty(elem)
        ))
    }

    fn literal(&mut self, text: &'a str) -> Value {
        if text.is_empty() {
            return Value(Ty::Text, "zeroinitializer".into());
        }
        let next = self.texts.literals.len();
        let id = *self.texts.literals.entry(text).or_insert(next);
        Value(
            Ty::Text,
            format!("{{ ptr @text_{id}, i32 {} }}", text.len()),
        )
    }

    fn text_byte(&mut self, text: &Value, index: &Value) -> Value {
        let count = self.temp(format!("extractvalue {text}, 1"));
        let len = self.temp(format!("zext i32 {count} to i64"));
        let offset = self.temp(format!("sext {index} to i64"));
        let valid = self.temp(format!("icmp ult i64 {offset}, {len}"));
        let (start, read, end) = (self.current, self.id(), self.id());
        self.line(format!("br i1 {valid}, label %bb{read}, label %bb{end}"));
        self.label(read);
        let base = self.temp(format!("extractvalue {text}, 0"));
        let address = self.temp(format!(
            "getelementptr inbounds i8, ptr {base}, i64 {offset}"
        ));
        let byte = self.temp(format!("load i8, ptr {address}, align 1"));
        let value = self.temp(format!("zext i8 {byte} to i32"));
        self.line(format!("br label %bb{end}"));
        self.label(end);
        Value(
            Ty::I32,
            self.temp(format!(
                "phi i32 [ -1, %bb{start} ], [ {value}, %bb{read} ]"
            )),
        )
    }

    fn text_call(&mut self, op: Builtin, args: &[Value]) -> Value {
        match op {
            Builtin::Byte => self.text_byte(&args[0], &args[1]),
            Builtin::Length => Value(Ty::I32, self.temp(format!("extractvalue {}, 1", args[0]))),
            Builtin::Write => {
                self.texts.write = true;
                let base = self.temp(format!("extractvalue {}, 0", args[0]));
                let size = self.temp(format!("extractvalue {}, 1", args[0]));
                Value(
                    Ty::I32,
                    self.temp(format!("call i32 @nirmal_write(ptr {base}, i32 {size})")),
                )
            }
            Builtin::Fma => {
                self.texts.fma = true;
                Value(
                    Ty::F64,
                    self.temp(format!(
                        "call double @llvm.fma.f64({}, {}, {})",
                        args[0], args[1], args[2]
                    )),
                )
            }
            Builtin::ArgCount => {
                self.texts.args = true;
                Value(Ty::I32, self.temp("call i32 @nirmal_argc()".into()))
            }
            Builtin::Arg => {
                self.texts.args = true;
                let slot = self.id();
                writeln!(self.allocas, "  %slot{slot} = alloca i32").unwrap();
                let base = self.temp(format!(
                    "call ptr @nirmal_arg(i32 {}, ptr %slot{slot})",
                    args[0].1
                ));
                let len = self.temp(format!("load i32, ptr %slot{slot}"));
                let view = self.temp(format!("insertvalue %text zeroinitializer, ptr {base}, 0"));
                Value(
                    Ty::Text,
                    self.temp(format!("insertvalue %text {view}, i32 {len}, 1")),
                )
            }
            Builtin::FileRead => {
                self.texts.fileread = true;
                let slot = self.id();
                writeln!(self.allocas, "  %slot{slot} = alloca i32").unwrap();
                let path = self.temp(format!("extractvalue {}, 0", args[0]));
                let size = self.temp(format!("extractvalue {}, 1", args[0]));
                let base = self.temp(format!(
                    "call ptr @nirmal_read_file(ptr {path}, i32 {size}, ptr %slot{slot})"
                ));
                let len = self.temp(format!("load i32, ptr %slot{slot}"));
                let view = self.temp(format!("insertvalue %text zeroinitializer, ptr {base}, 0"));
                Value(
                    Ty::Text,
                    self.temp(format!("insertvalue %text {view}, i32 {len}, 1")),
                )
            }
            Builtin::Slice => {
                self.texts.slice = true;
                Value(
                    Ty::Text,
                    self.temp(format!(
                        "call %text @text_slice({}, {}, {})",
                        args[0], args[1], args[2]
                    )),
                )
            }
            Builtin::Find => {
                self.texts.find = true;
                Value(
                    Ty::I32,
                    self.temp(format!("call i32 @text_find({}, {})", args[0], args[1])),
                )
            }
            Builtin::Starts => {
                self.texts.starts = true;
                Value(
                    Ty::Bool,
                    self.temp(format!("call i1 @text_starts({}, {})", args[0], args[1])),
                )
            }
            Builtin::Ends => {
                self.texts.ends = true;
                Value(
                    Ty::Bool,
                    self.temp(format!("call i1 @text_ends({}, {})", args[0], args[1])),
                )
            }
            Builtin::CharCount => {
                self.texts.chars = true;
                Value(
                    Ty::I32,
                    self.temp(format!("call i32 @text_chars({})", args[0])),
                )
            }
            Builtin::FileWrite | Builtin::FileAppend => {
                let hook = if matches!(op, Builtin::FileWrite) {
                    self.texts.filewrite = true;
                    "nirmal_write_file"
                } else {
                    self.texts.fileappend = true;
                    "nirmal_append_file"
                };
                let path = self.temp(format!("extractvalue {}, 0", args[0]));
                let path_size = self.temp(format!("extractvalue {}, 1", args[0]));
                let base = self.temp(format!("extractvalue {}, 0", args[1]));
                let size = self.temp(format!("extractvalue {}, 1", args[1]));
                Value(
                    Ty::I32,
                    self.temp(format!(
                        "call i32 @{hook}(ptr {path}, i32 {path_size}, ptr {base}, i32 {size})"
                    )),
                )
            }
            Builtin::EnvGet => {
                self.texts.hosted = true;
                let slot = self.id();
                writeln!(self.allocas, "  %slot{slot} = alloca i32").unwrap();
                let path = self.temp(format!("extractvalue {}, 0", args[0]));
                let size = self.temp(format!("extractvalue {}, 1", args[0]));
                let base = self.temp(format!(
                    "call ptr @nirmal_env(ptr {path}, i32 {size}, ptr %slot{slot})"
                ));
                let len = self.temp(format!("load i32, ptr %slot{slot}"));
                let view = self.temp(format!("insertvalue %text zeroinitializer, ptr {base}, 0"));
                Value(
                    Ty::Text,
                    self.temp(format!("insertvalue %text {view}, i32 {len}, 1")),
                )
            }
            Builtin::EnvHas => {
                self.texts.hosted = true;
                let path = self.temp(format!("extractvalue {}, 0", args[0]));
                let size = self.temp(format!("extractvalue {}, 1", args[0]));
                let hit = self.temp(format!(
                    "call i32 @nirmal_env_has(ptr {path}, i32 {size})"
                ));
                Value(
                    Ty::Bool,
                    self.temp(format!("icmp ne i32 {hit}, 0")),
                )
            }
            Builtin::TimeUnix => {
                self.texts.hosted = true;
                Value(Ty::I64, self.temp("call i64 @nirmal_time_unix()".into()))
            }
            Builtin::TimeMonoNs => {
                self.texts.hosted = true;
                Value(
                    Ty::I64,
                    self.temp("call i64 @nirmal_time_mono_ns()".into()),
                )
            }
            Builtin::SleepMs => {
                self.texts.hosted = true;
                Value(
                    Ty::I32,
                    self.temp(format!("call i32 @nirmal_sleep_ms(i32 {})", args[0].1)),
                )
            }
            Builtin::RandomByte => {
                self.texts.hosted = true;
                Value(Ty::I32, self.temp("call i32 @nirmal_random_byte()".into()))
            }
            Builtin::Pid => {
                self.texts.hosted = true;
                Value(Ty::I32, self.temp("call i32 @nirmal_pid()".into()))
            }
            Builtin::ProcessRun => {
                self.texts.hosted = true;
                let path = self.temp(format!("extractvalue {}, 0", args[0]));
                let path_size = self.temp(format!("extractvalue {}, 1", args[0]));
                let base = self.temp(format!("extractvalue {}, 0", args[1]));
                let size = self.temp(format!("extractvalue {}, 1", args[1]));
                Value(
                    Ty::I32,
                    self.temp(format!(
                        "call i32 @nirmal_process_run(ptr {path}, i32 {path_size}, ptr {base}, i32 {size})"
                    )),
                )
            }
            Builtin::ProcessRun4 => {
                self.texts.hosted = true;
                // Five text views (path + arg1..arg4), each
                // passed as its own ptr/len pair so argv
                // boundaries survive to execve unchanged.
                let mut parts = Vec::new();
                for arg in &args[..5] {
                    let base = self.temp(format!("extractvalue {}, 0", arg));
                    let size = self.temp(format!("extractvalue {}, 1", arg));
                    parts.push(format!("ptr {base}, i32 {size}"));
                }
                Value(
                    Ty::I32,
                    self.temp(format!(
                        "call i32 @nirmal_process_run4({})",
                        parts.join(", ")
                    )),
                )
            }
            Builtin::NetListen | Builtin::NetPort | Builtin::NetByte
            | Builtin::NetClose => {
                self.texts.net = true;
                let hook = match op {
                    Builtin::NetListen => "nirmal_net_listen",
                    Builtin::NetPort => "nirmal_net_port",
                    Builtin::NetByte => "nirmal_net_byte",
                    _ => "nirmal_net_close",
                };
                Value(
                    Ty::I32,
                    self.temp(format!("call i32 @{hook}(i32 {})", args[0].1)),
                )
            }
            Builtin::NetAccept | Builtin::NetConnect => {
                self.texts.net = true;
                let hook = if matches!(op, Builtin::NetAccept) {
                    "nirmal_net_accept"
                } else {
                    "nirmal_net_connect"
                };
                Value(
                    Ty::I32,
                    self.temp(format!(
                        "call i32 @{hook}(i32 {}, i32 {})",
                        args[0].1, args[1].1
                    )),
                )
            }
            Builtin::NetSend => {
                self.texts.net = true;
                let base = self.temp(format!("extractvalue {}, 0", args[1]));
                let size = self.temp(format!("extractvalue {}, 1", args[1]));
                Value(
                    Ty::I32,
                    self.temp(format!(
                        "call i32 @nirmal_net_send(i32 {}, ptr {base}, i32 {size}, i32 {})",
                        args[0].1, args[2].1
                    )),
                )
            }
            Builtin::NetRecv => {
                self.texts.net = true;
                Value(
                    Ty::I32,
                    self.temp(format!(
                        "call i32 @nirmal_net_recv(i32 {}, i32 {}, i32 {})",
                        args[0].1, args[1].1, args[2].1
                    )),
                )
            }
            Builtin::Read => {
                self.texts.read = true;
                // Reserve the out parameter once, including for calls in loops.
                // Each hook result points at immutable, program-lifetime bytes.
                let slot = self.id();
                writeln!(self.allocas, "  %slot{slot} = alloca i32").unwrap();
                let base = self.temp(format!("call ptr @nirmal_read(ptr %slot{slot})"));
                let len = self.temp(format!("load i32, ptr %slot{slot}"));
                let view = self.temp(format!("insertvalue %text zeroinitializer, ptr {base}, 0"));
                Value(
                    Ty::Text,
                    self.temp(format!("insertvalue %text {view}, i32 {len}, 1")),
                )
            }
        }
    }

    /// Exact native-width float constant via bitcast of the IEEE bits.
    fn float_value(&mut self, kind: Ty, value: f64) -> Value {
        if kind == Ty::F32 {
            let bits = (value as f32).to_bits() as i32;
            Value(Ty::F32, self.temp(format!("bitcast i32 {bits} to float")))
        } else {
            let bits = value.to_bits() as i64;
            Value(Ty::F64, self.temp(format!("bitcast i64 {bits} to double")))
        }
    }

    /// ਜਾਂਚਬਦਲੀ lowering. Every check is a branch to the trap block
    /// before the conversion instruction executes, so no undefined
    /// conversion ever runs: NaN/infinity/out-of-range float-to-int
    /// (v0.3-15), surrogate/out-of-range int-to-ਅੱਖਰ (v0.3-14) and
    /// out-of-range int-to-int narrowing (E70) trap.
    fn convert(&mut self, value: Value, target: Ty) -> Value {
        let from = value.0;
        // v0.12-38 pointer cast (checker: exclusive raw <->
        // exclusive raw, exclusive raw <-> ਕੁਦਰਤੀਆਕਾਰ,
        // unsafe-only). Raw pointers are plain native ptr, so
        // raw->raw is a no-op retag; the address forms are
        // ptrtoint/inttoptr at native width. No trap: the
        // cast proves nothing, the unsafe caller owns the
        // obligations.
        if from.is_raw() && target.is_raw() {
            return Value(target, value.1);
        }
        if from.is_raw() && target == Ty::Usize {
            return Value(
                target,
                self.temp(format!("ptrtoint {value} to i64")),
            );
        }
        if from == Ty::Usize && target.is_raw() {
            return Value(
                target,
                self.temp(format!("inttoptr i64 {} to ptr", value.1)),
            );
        }
        if from.is_float() && target.is_int() {
            let (signed, width) = target.int_info().unwrap();
            // Truncation toward zero: valid iff lo-1 < x < hi+1, with
            // exact power-of-two bounds. NaN fails both ordered tests.
            let bound = (1u128 << (width - 1)) as f64;
            let (lo, hi) = if signed {
                (-bound - 1.0, bound)
            } else {
                (-1.0, bound * 2.0)
            };
            let lo_v = self.float_value(from, lo);
            let hi_v = self.float_value(from, hi);
            let above = self.temp(format!("fcmp ogt {value}, {}", lo_v.1));
            let below = self.temp(format!("fcmp olt {value}, {}", hi_v.1));
            let valid = self.temp(format!("and i1 {above}, {below}"));
            let invalid = self.temp(format!("xor i1 {valid}, true"));
            self.trap_if(invalid);
            let op = if signed { "fptosi" } else { "fptoui" };
            return Value(target, self.temp(format!("{op} {value} to {}", ty(target))));
        }
        if from.is_int() && target.is_float() {
            let (signed, _) = from.int_info().unwrap();
            let op = if signed { "sitofp" } else { "uitofp" };
            return Value(target, self.temp(format!("{op} {value} to {}", ty(target))));
        }
        if from.is_float() && target.is_float() {
            if from == target {
                return value;
            }
            if target == Ty::F64 {
                return Value(target, self.temp(format!("fpext {value} to double")));
            }
            // Checked narrowing: a finite value must stay finite.
            let max = self.float_value(from, f64::from(f32::MAX));
            let neg_max = self.float_value(from, -f64::from(f32::MAX));
            let above = self.temp(format!("fcmp ogt {value}, {}", max.1));
            let below = self.temp(format!("fcmp olt {value}, {}", neg_max.1));
            let invalid = self.temp(format!("or i1 {above}, {below}"));
            self.trap_if(invalid);
            return Value(target, self.temp(format!("fptrunc {value} to float")));
        }
        if from.is_int() && target.is_int() {
            if from == target {
                return value;
            }
            // Exact range check by round trip through i128 (E70):
            // extend the source by its own signedness, narrow or
            // widen to the target, extend back by the target's
            // signedness, and trap unless the value is unchanged.
            // One form covers every width/signedness pair,
            // including same-width sign changes and 64-bit edges,
            // with no bound table and no wrapping.
            let (from_signed, from_width) = from.int_info().unwrap();
            let (to_signed, to_width) = target.int_info().unwrap();
            let extend = |this: &mut Self, v: &str, signed: bool, width: u32| {
                let op = if signed { "sext" } else { "zext" };
                this.temp(format!("{op} i{width} {v} to i128"))
            };
            let wide_from = extend(self, &value.1, from_signed, from_width);
            let narrowed = if to_width < from_width {
                self.temp(format!("trunc {value} to {}", ty(target)))
            } else if to_width > from_width {
                let op = if from_signed { "sext" } else { "zext" };
                self.temp(format!("{op} {value} to {}", ty(target)))
            } else {
                value.1.clone()
            };
            let wide_to = extend(self, &narrowed, to_signed, to_width);
            let invalid = self.temp(format!("icmp ne i128 {wide_from}, {wide_to}"));
            self.trap_if(invalid);
            return Value(target, narrowed);
        }
        // Integer <-> ਅੱਖਰ through an i64 range check.
        let wide = if from == Ty::Char {
            self.temp(format!("zext {value} to i64"))
        } else {
            let (signed, width) = from.int_info().unwrap();
            if width == 64 {
                value.1.clone()
            } else if signed {
                self.temp(format!("sext {value} to i64"))
            } else {
                self.temp(format!("zext {value} to i64"))
            }
        };
        if target == Ty::Char {
            let in_range = self.temp(format!("icmp ult i64 {wide}, 1114112"));
            let below_surrogates = self.temp(format!("icmp ult i64 {wide}, 55296"));
            let above_surrogates = self.temp(format!("icmp ugt i64 {wide}, 57343"));
            let not_surrogate = self.temp(format!("or i1 {below_surrogates}, {above_surrogates}"));
            let valid = self.temp(format!("and i1 {in_range}, {not_surrogate}"));
            let invalid = self.temp(format!("xor i1 {valid}, true"));
            self.trap_if(invalid);
            return Value(Ty::Char, self.temp(format!("trunc i64 {wide} to i32")));
        }
        // ਅੱਖਰ to integer: the scalar is non-negative and below 0x110000,
        // so only narrow targets need a range check.
        let (_, width) = target.int_info().unwrap();
        if width < 32 {
            let limit = 1i64 << width;
            let valid = self.temp(format!("icmp ult i64 {wide}, {limit}"));
            let invalid = self.temp(format!("xor i1 {valid}, true"));
            self.trap_if(invalid);
        }
        if width == 64 {
            Value(target, wide)
        } else {
            Value(
                target,
                self.temp(format!("trunc i64 {wide} to {}", ty(target))),
            )
        }
    }

    /// Encode a scalar payload into the enum payload slot (iN bits).
    /// Integers extend by their own signedness, floats bitcast, ਤਰਕ
    /// zero-extends; decoding truncates back, so the round trip is
    /// exact at native width with no allocation or boxing.
    fn encode_payload(&mut self, value: Value, bits: u32) -> String {
        let from = value.0;
        if from.is_raw() || from.is_fn_ptr() {
            // Native address in the i64 payload slot; no boxing.
            return self.temp(format!("ptrtoint {value} to i{bits}"));
        }
        if from.is_float() {
            let width = if from == Ty::F32 { 32 } else { 64 };
            let raw = self.temp(format!("bitcast {value} to i{width}"));
            if width == bits {
                raw
            } else {
                self.temp(format!("zext i{width} {raw} to i{bits}"))
            }
        } else if from == Ty::Bool {
            self.temp(format!("zext {value} to i{bits}"))
        } else {
            let width = from.int_info().map(|(_, w)| w).unwrap_or(32);
            if width == bits {
                value.1
            } else if matches!(from.int_info(), Some((true, _))) {
                self.temp(format!("sext {value} to i{bits}"))
            } else {
                self.temp(format!("zext {value} to i{bits}"))
            }
        }
    }

    fn decode_payload(&mut self, raw: String, bits: u32, target: Ty) -> Value {
        if target.is_raw() || target.is_fn_ptr() {
            return Value(target, self.temp(format!("inttoptr i{bits} {raw} to ptr")));
        }
        if target.is_float() {
            let width = if target == Ty::F32 { 32 } else { 64 };
            let narrowed = if width == bits {
                raw
            } else {
                self.temp(format!("trunc i{bits} {raw} to i{width}"))
            };
            Value(
                target,
                self.temp(format!("bitcast i{width} {narrowed} to {}", ty(target))),
            )
        } else if target == Ty::Bool {
            Value(target, self.temp(format!("trunc i{bits} {raw} to i1")))
        } else {
            let width = target.int_info().map(|(_, w)| w).unwrap_or(32);
            if width == bits {
                Value(target, raw)
            } else {
                Value(
                    target,
                    self.temp(format!("trunc i{bits} {raw} to i{width}")),
                )
            }
        }
    }

    fn expr(&mut self, expr: &'a Expr) -> Value {
        self.expr_ctx(expr, None)
    }

    // Mirrors the checker's literal adoption: integer literals take the
    // expected integer type, defaulting to ਪੂਰਨ੩੨. Arithmetic lowers at the
    // operand's native LLVM width (i8 stays i8) with no widening or boxing.
    fn expr_ctx(&mut self, expr: &'a Expr, expected: Option<Ty>) -> Value {
        match expr {
            // Checker rejects unlinked module calls before codegen.
            Expr::QualifiedCall(..) => unreachable!("unlinked module call"),
            Expr::Bool(b) => Value(Ty::Bool, b.to_string()),
            Expr::Int(n) => {
                if let Some(kind) = expected.filter(|t| t.is_float()) {
                    return self.float_value(kind, *n as f64);
                }
                let kind = expected.filter(|t| t.is_int()).unwrap_or(Ty::I32);
                Value(kind, constant(kind, *n))
            }
            Expr::Float(bits) => {
                let kind = expected.filter(|t| t.is_float()).unwrap_or(Ty::F64);
                self.float_value(kind, f64::from_bits(*bits))
            }
            Expr::Char(c) => Value(Ty::Char, (*c as u32).to_string()),
            Expr::Borrow(name, exclusive, reborrow) => {
                let (kind, id, _) = self.locals[name.as_str()];
                // A reborrow's value is the parent reference itself
                // (a native ptr load, no bookkeeping); a plain
                // borrow's value is the owner's slot address. In a
                // raw pointer context either is address-of; the
                // value is the same native pointer.
                let inner = if *reborrow {
                    kind.ref_inner().expect("checked reborrow")
                } else {
                    kind
                };
                let made = match expected.filter(|t| t.is_raw()) {
                    Some(raw) => raw,
                    None => if *exclusive {
                        Ty::exclusive(inner)
                    } else {
                        Ty::shared(inner)
                    }
                    .expect("checked borrow"),
                };
                if *reborrow {
                    Value(made, self.temp(format!("load ptr, ptr %slot{id}")))
                } else {
                    Value(made, format!("%slot{id}"))
                }
            }
            Expr::Variant(name, variant, payload) => {
                let generic = matches!(name.as_str(), "ਨਤੀਜਾ" | "ਚੋਣਵਾਂ")
                    && !self.enums.iter().any(|d| &d.name == name);
                let (index, decl) = if generic {
                    let want = match expected {
                        Some(Ty::Enum(i)) => i as usize,
                        _ => unreachable!("checked generic instantiation context"),
                    };
                    (want, &self.enums[want])
                } else {
                    self.enums
                        .iter()
                        .enumerate()
                        .find(|(_, d)| &d.name == name)
                        .expect("checked enum variant")
                };
                let kind = Ty::Enum(index as u8);
                let tag = decl
                    .variants
                    .iter()
                    .position(|(v, _)| v == variant)
                    .expect("checked variant");
                let bits = decl.payload_bits();
                let payload_value = match (decl.variants[tag].1, payload) {
                    (Some(payload_ty), Some(value)) => {
                        let value = self.expr_ctx(value, Some(payload_ty));
                        self.encode_payload(value, bits)
                    }
                    _ => "0".to_string(),
                };
                let tagged = self.temp(format!(
                    "insertvalue {} zeroinitializer, i8 {tag}, 0",
                    ty(kind)
                ));
                Value(
                    kind,
                    self.temp(format!(
                        "insertvalue {} {tagged}, i{bits} {payload_value}, 1",
                        ty(kind)
                    )),
                )
            }
            Expr::LayoutSize(ty) => {
                // Same defined layout the checker validated
                // (v0.12-24): field order, natural alignment.
                let (size, _) = layout_info(*ty, self.structs, self.enums)
                    .expect("checked layout query");
                Value(Ty::Usize, size.to_string())
            }
            Expr::LayoutOffset(ty, field) => {
                let Ty::Struct(index) = ty else {
                    unreachable!("checked layout offset")
                };
                let decl = &self.structs[*index as usize];
                let field_index = decl
                    .fields
                    .iter()
                    .position(|(f, _)| f == field)
                    .expect("checked field");
                let (_, _, offsets) =
                    struct_layout_info(*index as usize, self.structs, self.enums)
                        .expect("checked layout query");
                Value(Ty::Usize, offsets[field_index].to_string())
            }
            Expr::StructLit(name, inits) => {
                let (index, decl) = self
                    .structs
                    .iter()
                    .enumerate()
                    .find(|(_, d)| &d.name == name)
                    .expect("checked struct literal");
                let kind = Ty::Struct(index as u8);
                let mut current = "zeroinitializer".to_string();
                for (i, (field, field_ty)) in decl.fields.iter().enumerate() {
                    let init = &inits
                        .iter()
                        .find(|(f, _)| f == field)
                        .expect("checked field init")
                        .1;
                    let value = self.expr_ctx(init, Some(*field_ty));
                    current =
                        self.temp(format!("insertvalue {} {current}, {value}, {i}", ty(kind)));
                }
                Value(kind, current)
            }
            Expr::Field(base, field) => {
                let value = self.expr(base);
                let decl = &self.structs[match value.0 {
                    Ty::Struct(i) => i as usize,
                    _ => unreachable!("checked field access"),
                }];
                let index = decl
                    .fields
                    .iter()
                    .position(|(f, _)| f == field)
                    .expect("checked field");
                let field_ty = decl.fields[index].1;
                Value(
                    field_ty,
                    self.temp(format!("extractvalue {value}, {index}")),
                )
            }
            Expr::NullPtr => Value(
                expected.expect("checked null raw pointer context"),
                "null".into(),
            ),
            Expr::Text(text) => self.literal(text),
            Expr::Index(name, index, _) => {
                let elem = self.arrays[name.as_str()].2;
                let address = self.address(name, index);
                Value(
                    elem,
                    self.temp(format!("load {}, ptr {address}", ty(elem))),
                )
            }
            Expr::Name(name, _) => {
                // Function name as ਕੰਮਪਤਾ value: the plain native
                // code pointer, no trampoline or dispatch table.
                if let Some(want) = expected.filter(|t| t.is_fn_ptr()) {
                    if !self.locals.contains_key(name.as_str()) {
                        let (_, _, _, sym, _) = &self.signatures[name.as_str()];
                        return Value(want, format!("@{sym}"));
                    }
                }
                let (kind, id, _) = self.locals[name.as_str()];
                // Reference <-> raw pointer coercions are identity
                // at the native pointer level.
                let kind = match expected {
                    Some(want)
                        if want.ptr_inner().is_some()
                            && kind.ptr_inner().is_some()
                            && want.ptr_inner() == kind.ptr_inner() =>
                    {
                        want
                    }
                    _ => kind,
                };
                Value(kind, self.temp(format!("load {}, ptr %slot{id}", ty(kind))))
            }
            Expr::ClosurePair(worker, captures, _) => {
                // ਬੰਦਕੰਮ(worker, captures...) (v0.12-39,
                // two captures v0.12-42): the pair/triple
                // {worker code pointer, capture values in
                // order}; no allocation, no dispatch table.
                // The closure type is the checked context.
                // Captures evaluate left to right before
                // the value is assembled.
                let kind = expected.expect("checked closure context");
                let (capture_tys, _, _) =
                    kind.closure_sig().expect("checked closure type");
                let (_, _, _, sym, _) = &self.signatures[worker.as_str()];
                let sym = sym.clone();
                let mut values = Vec::new();
                for (capture, capture_ty) in captures.iter().zip(capture_tys.iter()) {
                    values.push(self.expr_ctx(capture, Some(*capture_ty)));
                    self.clear_move(capture);
                }
                let mut value = self.temp(format!(
                    "insertvalue {} zeroinitializer, ptr @{sym}, 0",
                    ty(kind)
                ));
                for (i, capture_value) in values.iter().enumerate() {
                    value = self.temp(format!(
                        "insertvalue {} {value}, {capture_value}, {}",
                        ty(kind),
                        i + 1
                    ));
                }
                Value(kind, value)
            }
            Expr::Call(name, args, _) => {
                // musttail applies only to this call itself,
                // never to calls nested in its arguments.
                let tail_self = self.in_tail;
                self.in_tail = false;
                // Indirect call through a ਕੰਮਪਤਾ local/parameter:
                // one native indirect call at the exact signature.
                if let Some((kind, slot, _)) = self.locals.get(name.as_str()).copied() {
                    // Indirect call through a ਬੰਦਕੰਮ closure
                    // local/parameter (v0.12-39, two
                    // captures v0.12-42): load the
                    // pair/triple, extract worker + captures,
                    // call with the captures first in order.
                    // Never musttail.
                    if let Some((capture_tys, params, result)) = kind.closure_sig() {
                        let pair = self.temp(format!("load {}, ptr %slot{slot}", ty(kind)));
                        let callee = self.temp(format!("extractvalue {} {pair}, 0", ty(kind)));
                        let mut values = Vec::new();
                        for (i, capture_ty) in capture_tys.iter().enumerate() {
                            let capture = self.temp(format!(
                                "extractvalue {} {pair}, {}",
                                ty(kind),
                                i + 1
                            ));
                            values.push(Value(*capture_ty, capture));
                        }
                        values.extend(
                            args.iter()
                                .enumerate()
                                .map(|(i, arg)| self.expr_ctx(arg, params.get(i).copied())),
                        );
                        for arg in args {
                            self.clear_move(arg);
                        }
                        let params: Vec<_> = values.iter().map(ToString::to_string).collect();
                        let call =
                            format!("call {} {}({})", ty(result), callee, params.join(", "));
                        return if result == Ty::Unit {
                            self.line(call);
                            Value(Ty::Unit, String::new())
                        } else {
                            Value(result, self.temp(call))
                        };
                    }
                    if let Some((params, result)) = kind.fn_sig() {
                        let callee = self.temp(format!("load ptr, ptr %slot{slot}"));
                        let values: Vec<_> = args
                            .iter()
                            .enumerate()
                            .map(|(i, arg)| self.expr_ctx(arg, params.get(i).copied()))
                            .collect();
                        for arg in args {
                            self.clear_move(arg);
                        }
                        let params: Vec<_> = values.iter().map(ToString::to_string).collect();
                        let call = format!("call {} {}({})", ty(result), callee, params.join(", "));
                        return if result == Ty::Unit {
                            self.line(call);
                            Value(Ty::Unit, String::new())
                        } else {
                            Value(result, self.temp(call))
                        };
                    }
                }
                if is_alloc(name) || is_quota_alloc(name) {
                    // v0.4-17: explicit failure, never a trap and
                    // never a silent null. Zero size and sizes above
                    // PTRDIFF_MAX (where a C object cannot exist and
                    // optimizers may assume malloc success) fail
                    // before calling malloc; a null malloc result
                    // fails too. Success is ਕੁਝ(ptr), failure is
                    // ਕੁਝਨਹੀਂ; the caller must match exhaustively.
                    self.texts.alloc = true;
                    let kind = expected.expect("checked allocation context");
                    let size = self.expr_ctx(&args[0], Some(Ty::Usize));
                    let nonzero = self.temp(format!("icmp ne {size}, 0"));
                    let fits = self.temp(format!("icmp ult i64 {}, 9223372036854775808", size.1));
                    let mut valid = self.temp(format!("and i1 {nonzero}, {fits}"));
                    if is_quota_alloc(name) {
                        // Deterministic tenant quota: over-limit is
                        // explicit ਕੁਝਨਹੀਂ before malloc is called.
                        let limit = self.expr_ctx(&args[1], Some(Ty::Usize));
                        let within =
                            self.temp(format!("icmp ule i64 {}, {}", size.1, limit.1));
                        valid = self.temp(format!("and i1 {valid}, {within}"));
                    }
                    let (alloc_id, fail_id, ok_id, end_id) =
                        (self.id(), self.id(), self.id(), self.id());
                    self.line(format!(
                        "br i1 {valid}, label %bb{alloc_id}, label %bb{fail_id}"
                    ));
                    self.label(alloc_id);
                    let ptr = self.temp(format!("call ptr @malloc({size})"));
                    let is_null = self.temp(format!("icmp eq ptr {ptr}, null"));
                    self.line(format!(
                        "br i1 {is_null}, label %bb{fail_id}, label %bb{ok_id}"
                    ));
                    self.label(ok_id);
                    let addr = self.temp(format!("ptrtoint ptr {ptr} to i64"));
                    let ok_tagged =
                        self.temp(format!("insertvalue {} zeroinitializer, i8 0, 0", ty(kind)));
                    let ok_value = self.temp(format!(
                        "insertvalue {} {ok_tagged}, i64 {addr}, 1",
                        ty(kind)
                    ));
                    let ok_end = self.current;
                    self.line(format!("br label %bb{end_id}"));
                    self.label(fail_id);
                    let fail_tagged =
                        self.temp(format!("insertvalue {} zeroinitializer, i8 1, 0", ty(kind)));
                    let fail_value =
                        self.temp(format!("insertvalue {} {fail_tagged}, i64 0, 1", ty(kind)));
                    let fail_end = self.current;
                    self.line(format!("br label %bb{end_id}"));
                    self.label(end_id);
                    return Value(
                        kind,
                        self.temp(format!(
                            "phi {} [ {ok_value}, %bb{ok_end} ], [ {fail_value}, %bb{fail_end} ]",
                            ty(kind)
                        )),
                    );
                }
                if is_free(name) {
                    self.texts.free = true;
                    let ptr = self.expr(&args[0]);
                    self.line(format!("call void @free({ptr})"));
                    return Value(Ty::Unit, String::new());
                }
                if is_spawn(name) {
                    // Native pthread_create on the plain function
                    // symbol: no trampoline, no allocation in
                    // Nirmal code. Creation failure traps, like
                    // safe overflow, never a silent dead handle.
                    self.texts.thread = true;
                    let target = match &args[0] {
                        Expr::Name(target, _) => target.as_str(),
                        _ => unreachable!("checked spawn target"),
                    };
                    let qualified = self
                        .current_name
                        .rsplit_once("::")
                        .map(|(module, _)| format!("{module}::{target}"));
                    let sym = self
                        .signatures
                        .get(target)
                        .or_else(|| {
                            qualified
                                .as_deref()
                                .and_then(|q| self.signatures.get(q))
                        })
                        .expect("checked spawn target")
                        .3
                        .clone();
                    let slot = self.id();
                    self.line(format!("%slot{slot} = alloca i64, align 8"));
                    let status = self.temp(format!(
                        "call i32 @pthread_create(ptr %slot{slot}, ptr null, ptr @{sym}, ptr null)"
                    ));
                    let failed = self.temp(format!("icmp ne i32 {status}, 0"));
                    self.trap_if(failed);
                    return Value(
                        Ty::U64,
                        self.temp(format!("load i64, ptr %slot{slot}, align 8")),
                    );
                }
                if is_value_spawn(name) && !self.signatures.contains_key(name.as_str()) {
                    // Owned-capture spawn (v0.12-22): the
                    // ਪੂਰਨ੩੨ capture is evaluated here, sign-
                    // extended and handed over in the pthread
                    // argument register; the worker's ਪੂਰਨ੩੨
                    // parameter reads it back. No allocation,
                    // no trampoline, nothing borrowed crosses.
                    // Two-capture form ਸੌਂਪਚਲਾਓ੨ (v0.12-27):
                    // both captures are evaluated here, left
                    // to right, zero-extended and packed into
                    // the one pthread argument word (first in
                    // the low 32 bits, second in the high 32,
                    // bit-exact for negative values); the
                    // worker's generated trampoline unpacks
                    // them. Still no allocation, nothing
                    // borrowed crosses.
                    // Three/four-capture forms ਸੌਂਪਚਲਾਓ੩ /
                    // ਸੌਂਪਚਲਾਓ੪ (v0.12-32): captures are
                    // evaluated here, left to right, then
                    // stored into one fresh malloc box
                    // (12/16 bytes, consecutive i32 slots)
                    // whose pointer is the pthread
                    // argument; the worker's trampoline
                    // loads them and frees the box exactly
                    // once. Allocation failure traps
                    // before any spawn; creation failure
                    // frees the box, then traps.
                    // Five/six-capture forms ਸੌਂਪਚਲਾਓ੫ /
                    // ਸੌਂਪਚਲਾਓ੬ (v0.12-46) take the same
                    // heap-box path below (captures >= 3):
                    // one malloc box of 20/24 bytes,
                    // consecutive i32 slots, trampoline
                    // loads and frees exactly once.
                    // Owned-text form ਸੌਂਪਚਲਾਓਲਿਖਤ
                    // (v0.12-37): the ਲਿਖਤ capture is
                    // evaluated here and its bytes copied
                    // into one fresh malloc box (i32
                    // length at offset 0, bytes at offset
                    // 8); the worker's trampoline views
                    // the box bytes and frees the box
                    // after the worker returns. A forged
                    // view (negative length, or null with
                    // nonzero length) traps before any
                    // allocation, like the C-ABI text
                    // boundary. Creation failure frees
                    // the box, then traps.
                    // Creation failure traps, like plain spawn.
                    self.texts.thread = true;
                    let target = match &args[0] {
                        Expr::Name(target, _) => target.as_str(),
                        _ => unreachable!("checked value-spawn target"),
                    };
                    let qualified = self
                        .current_name
                        .rsplit_once("::")
                        .map(|(module, _)| format!("{module}::{target}"));
                    let signature = self
                        .signatures
                        .get(target)
                        .or_else(|| {
                            qualified
                                .as_deref()
                                .and_then(|q| self.signatures.get(q))
                        })
                        .expect("checked value-spawn target");
                    let sym = signature.3.clone();
                    let returns_i32 = signature.2 == Ty::I32;
                    let captures = value_spawn_captures(name);
                    // (start symbol, pthread argument,
                    // heap box to free if creation fails)
                    let (start, argptr, boxptr) = if is_text_spawn(name) {
                        let text = self.expr_ctx(&args[1], Some(Ty::Text));
                        let src = self.temp(format!("extractvalue %text {}, 0", text.1));
                        let len = self.temp(format!("extractvalue %text {}, 1", text.1));
                        let neg = self.temp(format!("icmp slt i32 {len}, 0"));
                        let is_null = self.temp(format!("icmp eq ptr {src}, null"));
                        let has_len = self.temp(format!("icmp sgt i32 {len}, 0"));
                        let bad_null = self.temp(format!("and i1 {is_null}, {has_len}"));
                        let bad = self.temp(format!("or i1 {neg}, {bad_null}"));
                        self.trap_if(bad);
                        self.texts.alloc = true;
                        self.texts.free = true;
                        self.texts.memcpy = true;
                        let len64 = self.temp(format!("zext i32 {len} to i64"));
                        let size = self.temp(format!("add i64 {len64}, 8"));
                        let boxptr = self.temp(format!("call ptr @malloc(i64 {size})"));
                        let null = self.temp(format!("icmp eq ptr {boxptr}, null"));
                        self.trap_if(null);
                        self.line(format!("store i32 {len}, ptr {boxptr}, align 4"));
                        let dest = self.temp(format!(
                            "getelementptr i8, ptr {boxptr}, i64 8"
                        ));
                        self.line(format!(
                            "call void @llvm.memcpy.p0.p0.i64(ptr align 1 {dest}, ptr align 1 {src}, i64 {len64}, i1 false)"
                        ));
                        self.texts.text_spawns.insert(sym.clone(), returns_i32);
                        (format!("{sym}_textspawn"), boxptr.clone(), Some(boxptr))
                    } else if captures >= 3 {
                        let values: Vec<String> = args[1..]
                            .iter()
                            .map(|arg| self.expr_ctx(arg, Some(Ty::I32)).1)
                            .collect();
                        self.texts.alloc = true;
                        self.texts.free = true;
                        let boxptr = self.temp(format!(
                            "call ptr @malloc(i64 {})",
                            captures * 4
                        ));
                        let null = self.temp(format!("icmp eq ptr {boxptr}, null"));
                        self.trap_if(null);
                        for (i, value) in values.iter().enumerate() {
                            let cell = if i == 0 {
                                boxptr.clone()
                            } else {
                                self.temp(format!(
                                    "getelementptr i32, ptr {boxptr}, i64 {i}"
                                ))
                            };
                            self.line(format!(
                                "store i32 {value}, ptr {cell}, align 4"
                            ));
                        }
                        self.texts
                            .box_spawns
                            .insert(sym.clone(), (captures, returns_i32));
                        (format!("{sym}_boxspawn"), boxptr.clone(), Some(boxptr))
                    } else if is_pair_spawn(name) {
                        let first = self.expr_ctx(&args[1], Some(Ty::I32));
                        let second = self.expr_ctx(&args[2], Some(Ty::I32));
                        let low = self.temp(format!("zext i32 {} to i64", first.1));
                        let high = self.temp(format!("zext i32 {} to i64", second.1));
                        let shifted = self.temp(format!("shl i64 {high}, 32"));
                        let packed = self.temp(format!("or i64 {low}, {shifted}"));
                        self.texts
                            .pair_spawns
                            .insert(sym.clone(), returns_i32);
                        let argptr =
                            self.temp(format!("inttoptr i64 {packed} to ptr"));
                        (format!("{sym}_pairspawn"), argptr, None)
                    } else {
                        let capture = self.expr_ctx(&args[1], Some(Ty::I32));
                        let wide = self.temp(format!("sext i32 {} to i64", capture.1));
                        let argptr = self.temp(format!("inttoptr i64 {wide} to ptr"));
                        (sym, argptr, None)
                    };
                    let slot = self.id();
                    self.line(format!("%slot{slot} = alloca i64, align 8"));
                    let status = self.temp(format!(
                        "call i32 @pthread_create(ptr %slot{slot}, ptr null, ptr @{start}, ptr {argptr})"
                    ));
                    let failed = self.temp(format!("icmp ne i32 {status}, 0"));
                    if let Some(boxptr) = boxptr {
                        // Creation failed: no trampoline
                        // will run, so free the box here —
                        // exactly once on this path too —
                        // then trap like plain spawn.
                        self.needs_trap = true;
                        let (free_id, safe_id) = (self.id(), self.id());
                        self.line(format!(
                            "br i1 {failed}, label %bb{free_id}, label %bb{safe_id}"
                        ));
                        self.label(free_id);
                        self.line(format!("call void @free(ptr {boxptr})"));
                        self.line("br label %trap".to_string());
                        self.label(safe_id);
                    } else {
                        self.trap_if(failed);
                    }
                    return Value(
                        Ty::U64,
                        self.temp(format!("load i64, ptr %slot{slot}, align 8")),
                    );
                }
                if is_partition_spawn(name) {
                    // Partition id rides in the pthread argument
                    // register: inttoptr id, the worker's ਪੂਰਨ੩੨
                    // parameter reads it back. No allocation, no
                    // trampoline, disjoint partitions by checker
                    // proof (masked offset form).
                    self.texts.thread = true;
                    let target = match &args[0] {
                        Expr::Name(target, _) => target.as_str(),
                        _ => unreachable!("checked partition spawn target"),
                    };
                    let id = match &args[1] {
                        Expr::Int(id) => *id,
                        _ => unreachable!("checked partition id"),
                    };
                    let sym = self.signatures[target].3.clone();
                    let slot = self.id();
                    self.line(format!("%slot{slot} = alloca i64, align 8"));
                    let status = self.temp(format!(
                        "call i32 @pthread_create(ptr %slot{slot}, ptr null, ptr @{sym}, ptr inttoptr (i64 {id} to ptr))"
                    ));
                    let failed = self.temp(format!("icmp ne i32 {status}, 0"));
                    self.trap_if(failed);
                    return Value(
                        Ty::U64,
                        self.temp(format!("load i64, ptr %slot{slot}, align 8")),
                    );
                }
                if is_lock_op(name) && !self.signatures.contains_key(name.as_str()) {
                    // v0.7-12 spinlock on one i32 storage cell:
                    // try = one acq_rel CAS 0->1, result is the
                    // success bit; release = release store 0;
                    // acquire = CAS loop with PAUSE between tries.
                    // No allocation, no runtime helper.
                    let (storage, index) = match &args[0] {
                        Expr::Index(storage, index, _) => (storage.as_str(), index.as_ref()),
                        _ => unreachable!("checked lock cell"),
                    };
                    let ptr = self.address(storage, index);
                    if is_lock_release(name) {
                        self.line(format!(
                            "store atomic i32 0, ptr {ptr} release, align 4"
                        ));
                        return Value(Ty::Unit, String::new());
                    }
                    if is_lock_try(name) {
                        let pair = self.temp(format!(
                            "cmpxchg ptr {ptr}, i32 0, i32 1 acq_rel acquire, align 4"
                        ));
                        return Value(
                            Ty::Bool,
                            self.temp(format!("extractvalue {{ i32, i1 }} {pair}, 1")),
                        );
                    }
                    debug_assert!(is_lock_acquire(name));
                    self.texts.spin_hint = true;
                    let (loop_id, spin_id, end_id) = (self.id(), self.id(), self.id());
                    self.line(format!("br label %bb{loop_id}"));
                    self.label(loop_id);
                    let pair = self.temp(format!(
                        "cmpxchg ptr {ptr}, i32 0, i32 1 acq_rel acquire, align 4"
                    ));
                    let won = self.temp(format!("extractvalue {{ i32, i1 }} {pair}, 1"));
                    self.line(format!(
                        "br i1 {won}, label %bb{end_id}, label %bb{spin_id}"
                    ));
                    self.label(spin_id);
                    self.line("call void @llvm.x86.sse2.pause()".to_string());
                    self.line(format!("br label %bb{loop_id}"));
                    self.label(end_id);
                    return Value(Ty::Unit, String::new());
                }
                if is_spin_hint(name) {
                    // E132 spin hint: x86 PAUSE, no value/effect.
                    self.texts.spin_hint = true;
                    self.line("call void @llvm.x86.sse2.pause()".to_string());
                    return Value(Ty::Unit, String::new());
                }
                if is_prefetch(name) {
                    // Predictive prefetch: llvm.prefetch read,
                    // locality 3 (keep in all cache levels). A
                    // hint only — no value, no race, bounds guard
                    // from address() still applies.
                    let (storage, index) = match &args[0] {
                        Expr::Index(storage, index, _) => (storage.as_str(), index.as_ref()),
                        _ => unreachable!("checked prefetch cell"),
                    };
                    self.texts.prefetch = true;
                    let ptr = self.address(storage, index);
                    self.line(format!(
                        "call void @llvm.prefetch(ptr {ptr}, i32 0, i32 3, i32 1)"
                    ));
                    return Value(Ty::Unit, String::new());
                }
                if is_join(name) {
                    self.texts.thread = true;
                    let handle = self.expr_ctx(&args[0], Some(Ty::U64));
                    return Value(
                        Ty::I32,
                        self.temp(format!(
                            "call i32 @pthread_join(i64 {}, ptr null)",
                            handle.1
                        )),
                    );
                }
                if is_dma_transfer(name) || is_dma_complete(name) {
                    // v0.6-19: ownership token is the same native
                    // pointer, zero bookkeeping. Transfer publishes
                    // CPU writes with a release fence; completion
                    // synchronizes device writes with an acquire
                    // fence before the buffer is reused.
                    let value = self.expr(&args[0]);
                    self.clear_move(&args[0]);
                    let inner = value
                        .0
                        .ref_inner()
                        .or_else(|| value.0.dma_inner())
                        .expect("checked DMA inner");
                    if is_dma_transfer(name) {
                        self.line("fence release");
                        return Value(Ty::dma(inner).expect("scalar"), value.1);
                    }
                    self.line("fence acquire");
                    return Value(Ty::exclusive(inner).expect("scalar"), value.1);
                }
                if let Some(hw) = hardware(name) {
                    return self.hardware_call(hw, args);
                }
                if let Some(is_min) = minmax(name).filter(|_| !self.signatures.contains_key(name.as_str())) {
                    // Branchless native-width min/max (E29): one
                    // LLVM intrinsic, no branch, no allocation.
                    // Integer form respects signedness; float form
                    // is IEEE minimum/maximum (NaN propagates).
                    let a = self.expr_ctx(&args[0], expected);
                    let b = self.expr_ctx(&args[1], Some(a.0));
                    let kind = a.0;
                    let (op, suffix) = match kind.int_info() {
                        Some((signed, width)) => (
                            match (is_min, signed) {
                                (true, true) => "smin",
                                (true, false) => "umin",
                                (false, true) => "smax",
                                (false, false) => "umax",
                            },
                            format!("i{width}"),
                        ),
                        None => (
                            if is_min { "minimum" } else { "maximum" },
                            if kind == Ty::F32 { "f32" } else { "f64" }.to_string(),
                        ),
                    };
                    let llvm_ty = ty(kind);
                    self.texts.minmax.insert(format!(
                        "declare {llvm_ty} @llvm.{op}.{suffix}({llvm_ty}, {llvm_ty})"
                    ));
                    return Value(
                        kind,
                        self.temp(format!("call {llvm_ty} @llvm.{op}.{suffix}({a}, {b})")),
                    );
                }
                if is_checked_conversion(name) {
                    let target = expected.expect("checked conversion target");
                    let value = self.expr(&args[0]);
                    return self.convert(value, target);
                }
                // Decide the signature first so argument literals adopt the
                // parameter type, exactly as in the checker.
                let declared = self.signatures.get(name.as_str()).cloned();
                let byte_intrinsic = name == "ਬਾਈਟ"
                    && args.first().is_some_and(|a| {
                        matches!(a, Expr::Text(_))
                            || matches!(a, Expr::Name(n, _)
                                if self.locals.get(n.as_str()).is_some_and(|(t, _, _)| *t == Ty::Text))
                            || matches!(a, Expr::Call(f, _, _)
                                if f == "ਪੜ੍ਹੋ" && !self.signatures.contains_key(f.as_str())
                                    || self.signatures.get(f.as_str()).is_some_and(|(_, _, r, _, _)| *r == Ty::Text))
                    });
                let params: Option<Vec<Ty>> = if byte_intrinsic {
                    Some(vec![Ty::Text, Ty::I32])
                } else if let Some((_, params, _, _, _)) = &declared {
                    Some(params.clone())
                } else {
                    builtin(name, &[], false)
                        .map(|b| b.signature().0.iter().map(|(_, t)| *t).collect())
                };
                let values: Vec<_> = args
                    .iter()
                    .enumerate()
                    .map(|(i, arg)| {
                        self.expr_ctx(arg, params.as_ref().and_then(|p| p.get(i).copied()))
                    })
                    .collect();
                let types: Vec<_> = values.iter().map(|v| v.0).collect();
                if let Some(op) = builtin(name, &types, declared.is_some()) {
                    return self.text_call(op, &values);
                }
                let (_, param_tys, result, sym, extern_decl) = declared.expect("checked call");
                for arg in args {
                    self.clear_move(arg);
                }
                // Reverse C aggregate call (ਬਾਹਰੀ callee with a
                // ਸੀਬਣਤਰ parameter/result): mirror the declare
                // above — <=16B packed into coerced eightbytes
                // through a zeroed 16B buffer (padding defined,
                // never uninitialized), >16B MEMORY byval copy /
                // sret slot. Never musttail: the IR signature
                // differs from the caller's and a temp slot is
                // live across the call.
                let structs = self.structs;
                let param_classes: Vec<Option<Vec<AbiClass>>> = param_tys
                    .iter()
                    .map(|t| {
                        if extern_decl {
                            c_aggregate(*t, structs)
                        } else {
                            None
                        }
                    })
                    .collect();
                let result_classes = if extern_decl {
                    c_aggregate(result, structs)
                } else {
                    None
                };
                if result_classes.is_none() && param_classes.iter().all(|c| c.is_none()) {
                    let params: Vec<_> = values.iter().map(ToString::to_string).collect();
                    let tail = if tail_self { "musttail " } else { "" };
                    let call = format!("{tail}call {} @{sym}({})", ty(result), params.join(", "));
                    return if result == Ty::Unit {
                        self.line(call);
                        Value(Ty::Unit, String::new())
                    } else {
                        Value(result, self.temp(call))
                    };
                }
                let mut call_args: Vec<String> = Vec::new();
                let mut sret_slot = None;
                if let Some(classes) = &result_classes {
                    if is_memory(classes) {
                        let align = c_align(result, structs);
                        let slot = self.temp_slot(ty(result), align);
                        call_args.push(format!(
                            "ptr sret({}) align {align} %slot{slot}",
                            ty(result)
                        ));
                        sret_slot = Some(slot);
                    }
                }
                for (value, (t, classes)) in
                    values.iter().zip(param_tys.iter().zip(&param_classes))
                {
                    match classes {
                        None => call_args.push(value.to_string()),
                        Some(classes) if is_memory(classes) => {
                            let align = c_align(*t, structs);
                            let slot = self.temp_slot(ty(*t), align);
                            self.line(format!(
                                "store {value}, ptr %slot{slot}, align {align}"
                            ));
                            call_args.push(format!(
                                "ptr byval({}) align {align} %slot{slot}",
                                ty(*t)
                            ));
                        }
                        Some(classes) => {
                            let slot = self.temp_slot("[16 x i8]", 8);
                            self.line(format!(
                                "store [16 x i8] zeroinitializer, ptr %slot{slot}, align 8"
                            ));
                            self.line(format!(
                                "store {value}, ptr %slot{slot}, align {}",
                                c_align(*t, structs)
                            ));
                            for (j, class) in classes.iter().enumerate() {
                                let ptr = if j == 0 {
                                    format!("%slot{slot}")
                                } else {
                                    self.temp(format!(
                                        "getelementptr inbounds i8, ptr %slot{slot}, i64 {}",
                                        j * 8
                                    ))
                                };
                                let word = self.temp(format!(
                                    "load {}, ptr {ptr}, align 8",
                                    eightbyte_ty(*class)
                                ));
                                call_args
                                    .push(format!("{} {word}", eightbyte_ty(*class)));
                            }
                        }
                    }
                }
                let result_ty = match &result_classes {
                    Some(classes) if is_memory(classes) => "void".to_owned(),
                    Some(classes) => coerced_result_ty(classes),
                    None => ty(result).to_owned(),
                };
                let call = format!("call {result_ty} @{sym}({})", call_args.join(", "));
                if let Some(slot) = sret_slot {
                    self.line(call);
                    Value(
                        result,
                        self.temp(format!(
                            "load {}, ptr %slot{slot}, align {}",
                            ty(result),
                            c_align(result, structs)
                        )),
                    )
                } else if result == Ty::Unit {
                    self.line(call);
                    Value(Ty::Unit, String::new())
                } else if let Some(classes) = &result_classes {
                    let raw = self.temp(call);
                    let slot = self.temp_slot("[16 x i8]", 8);
                    self.line(format!(
                        "store [16 x i8] zeroinitializer, ptr %slot{slot}, align 8"
                    ));
                    match classes.as_slice() {
                        [one] => {
                            self.line(format!(
                                "store {} {raw}, ptr %slot{slot}, align 8",
                                eightbyte_ty(*one)
                            ));
                        }
                        [first, second] => {
                            let coerced = coerced_result_ty(classes);
                            let a = self
                                .temp(format!("extractvalue {coerced} {raw}, 0"));
                            self.line(format!(
                                "store {} {a}, ptr %slot{slot}, align 8",
                                eightbyte_ty(*first)
                            ));
                            let ptr = self.temp(format!(
                                "getelementptr inbounds i8, ptr %slot{slot}, i64 8"
                            ));
                            let b = self
                                .temp(format!("extractvalue {coerced} {raw}, 1"));
                            self.line(format!(
                                "store {} {b}, ptr {ptr}, align 8",
                                eightbyte_ty(*second)
                            ));
                        }
                        _ => unreachable!(
                            "classify_c_struct yields 1, 2 or MEMORY eightbytes"
                        ),
                    }
                    Value(
                        result,
                        self.temp(format!(
                            "load {}, ptr %slot{slot}, align {}",
                            ty(result),
                            c_align(result, structs)
                        )),
                    )
                } else {
                    Value(result, self.temp(call))
                }
            }
            Expr::Unary(op, inner) => {
                if op == "-" {
                    if let Expr::Int(magnitude) = inner.as_ref() {
                        if let Some(kind) = expected.filter(|t| t.is_float()) {
                            return self.float_value(kind, -(*magnitude as f64));
                        }
                        let kind = expected.filter(|t| t.is_int()).unwrap_or(Ty::I32);
                        return Value(kind, constant(kind, -magnitude));
                    }
                    if let Expr::Float(bits) = inner.as_ref() {
                        let kind = expected.filter(|t| t.is_float()).unwrap_or(Ty::F64);
                        return self.float_value(kind, -f64::from_bits(*bits));
                    }
                }
                let value = self.expr_ctx(inner, expected);
                match op.as_str() {
                    "!" => Value(Ty::Bool, self.temp(format!("xor {value}, true"))),
                    "~" => {
                        let kind = value.0;
                        Value(kind, self.temp(format!("xor {value}, -1")))
                    }
                    "*" => {
                        let inner = value.0.ptr_inner().expect("checked dereference");
                        Value(
                            inner,
                            self.temp(format!("load {}, ptr {}", ty(inner), value.1)),
                        )
                    }
                    "-" if value.0.is_float() => {
                        let kind = value.0;
                        Value(kind, self.temp(format!("fneg {value}")))
                    }
                    "-" => {
                        let kind = value.0;
                        self.checked("sub", Value(kind, "0".into()), value)
                    }
                    _ => unreachable!("checked unary operator"),
                }
            }
            Expr::Binary(op, left, right) => {
                if op == "&&" || op == "||" {
                    let lhs = self.expr(left);
                    return self.logical(op == "&&", lhs, right);
                }
                // Fused a*x+b range check: one trap branch instead of
                // two overflow intrinsics (Collatz 3*n+1 shape).
                if (op == "+" || op == "-") && self.options.fma_contract {
                    if let Some(value) = self.contract_fma(op, left, right, expected) {
                        return value;
                    }
                }
                if op == "+" {
                    if let Some(value) = self.fused_ax_b(left, right, expected) {
                        return value;
                    }
                }
                let arithmetic = matches!(
                    op.as_str(),
                    "+" | "-" | "*" | "/" | "%" | "&" | "|" | "^" | "<<" | ">>"
                );
                let literal_side = |e: &Expr| {
                    matches!(e, Expr::Int(_) | Expr::Float(_))
                        || matches!(e, Expr::Unary(o, a) if o == "-" && matches!(**a, Expr::Int(_) | Expr::Float(_)))
                };
                // A literal is a bare constant, so evaluating the other
                // operand first to learn its type has no observable effect.
                let (lhs, rhs) = if literal_side(left) && !literal_side(right) {
                    let rhs = self.expr(right);
                    let lhs = self.expr_ctx(left, Some(rhs.0));
                    (lhs, rhs)
                } else {
                    let operand = if arithmetic {
                        expected.filter(|t| t.is_numeric())
                    } else {
                        None
                    };
                    let lhs = self.expr_ctx(left, operand);
                    let rhs = self.expr_ctx(right, Some(lhs.0));
                    (lhs, rhs)
                };
                if lhs.0.is_raw() {
                    // Address equality is a plain pointer compare;
                    // arithmetic is one native getelementptr at the
                    // inner type's stride. No bounds bookkeeping:
                    // inside ਅਸੁਰੱਖਿਅਤ the caller owns the obligations.
                    if op == "==" || op == "!=" {
                        let pred = if op == "==" { "eq" } else { "ne" };
                        return Value(Ty::Bool, self.temp(format!("icmp {pred} {lhs}, {}", rhs.1)));
                    }
                    let inner = lhs.0.raw_inner().expect("raw inner");
                    let (signed, width) = rhs.0.int_info().expect("checked offset");
                    let offset = if width == 64 {
                        rhs.1.clone()
                    } else if signed {
                        self.temp(format!("sext {rhs} to i64"))
                    } else {
                        self.temp(format!("zext {rhs} to i64"))
                    };
                    let offset = if op == "-" {
                        self.temp(format!("sub i64 0, {offset}"))
                    } else {
                        offset
                    };
                    let kind = lhs.0;
                    return Value(
                        kind,
                        self.temp(format!(
                            "getelementptr {}, ptr {}, i64 {offset}",
                            ty(inner),
                            lhs.1
                        )),
                    );
                }
                if lhs.0 == Ty::Text {
                    if matches!(op.as_str(), "==" | "!=") {
                        self.texts.compare = true;
                        let equal = self.temp(format!("call i1 @text_equal({lhs}, {rhs})"));
                        return Value(
                            Ty::Bool,
                            if op == "==" {
                                equal
                            } else {
                                self.temp(format!("xor i1 {equal}, true"))
                            },
                        );
                    }
                    // C12 ordering: lexicographic byte order, which
                    // is codepoint order for valid UTF-8.
                    self.texts.ordering = true;
                    let cmp = self.temp(format!("call i32 @text_compare({lhs}, {rhs})"));
                    let pred = match op.as_str() {
                        "<" => "slt",
                        "<=" => "sle",
                        ">" => "sgt",
                        _ => "sge",
                    };
                    return Value(
                        Ty::Bool,
                        self.temp(format!("icmp {pred} i32 {cmp}, 0")),
                    );
                }
                if lhs.0.is_float() {
                    // Plain IEEE operations: no fast-math flags, so no
                    // reassociation or contraction. Equality is ordered
                    // (NaN == NaN is false, v0.3-16); != is unordered.
                    let reassoc = if self.options.float_reassoc
                        && matches!(op.as_str(), "+" | "*")
                    {
                        " reassoc"
                    } else {
                        ""
                    };
                    let instruction = match op.as_str() {
                        "+" => format!("fadd{reassoc} {lhs}, {}", rhs.1),
                        "-" => format!("fsub {lhs}, {}", rhs.1),
                        "*" => format!("fmul{reassoc} {lhs}, {}", rhs.1),
                        "/" => format!("fdiv {lhs}, {}", rhs.1),
                        "%" => format!("frem {lhs}, {}", rhs.1),
                        "==" => format!("fcmp oeq {lhs}, {}", rhs.1),
                        "!=" => format!("fcmp une {lhs}, {}", rhs.1),
                        "<" => format!("fcmp olt {lhs}, {}", rhs.1),
                        "<=" => format!("fcmp ole {lhs}, {}", rhs.1),
                        ">" => format!("fcmp ogt {lhs}, {}", rhs.1),
                        ">=" => format!("fcmp oge {lhs}, {}", rhs.1),
                        _ => unreachable!("checked binary operator"),
                    };
                    let kind = if arithmetic { lhs.0 } else { Ty::Bool };
                    return Value(kind, self.temp(instruction));
                }
                match op.as_str() {
                    "+" => self.checked("add", lhs, rhs),
                    "-" => self.checked("sub", lhs, rhs),
                    "*" => self.checked("mul", lhs, rhs),
                    "/" | "%" => self.divide(op == "%", lhs, rhs),
                    "&" => Value(lhs.0, self.temp(format!("and {lhs}, {}", rhs.1))),
                    "|" => Value(lhs.0, self.temp(format!("or {lhs}, {}", rhs.1))),
                    "^" => Value(lhs.0, self.temp(format!("xor {lhs}, {}", rhs.1))),
                    "<<" | ">>" => {
                        // Shift counts must be within width (v0.3):
                        // one unsigned test rejects negative and
                        // oversized counts; trap, never wrap the count.
                        let (signed, width) = lhs.0.int_info().expect("checked shift");
                        let invalid = self.temp(format!("icmp uge {rhs}, {width}"));
                        self.trap_if(invalid);
                        let instruction = match (op.as_str(), signed) {
                            ("<<", _) => "shl",
                            (">>", true) => "ashr",
                            _ => "lshr",
                        };
                        Value(
                            lhs.0,
                            self.temp(format!("{instruction} {lhs}, {}", rhs.1)),
                        )
                    }
                    op => {
                        let signed = lhs.0.int_info().is_some_and(|(s, _)| s);
                        let pred = match (op, signed) {
                            ("==", _) => "eq",
                            ("!=", _) => "ne",
                            ("<", true) => "slt",
                            ("<=", true) => "sle",
                            (">", true) => "sgt",
                            (">=", true) => "sge",
                            ("<", false) => "ult",
                            ("<=", false) => "ule",
                            (">", false) => "ugt",
                            (">=", false) => "uge",
                            _ => unreachable!("checked binary operator"),
                        };
                        Value(Ty::Bool, self.temp(format!("icmp {pred} {lhs}, {}", rhs.1)))
                    }
                }
            }
        }
    }

    /// Opt-in contraction: float `a*b+c` / `a*b-c` -> llvm.fma
    /// (rounding ik vaari). Sirf --fma-contract naal; NaN/Inf
    /// semantics IEEE fma wale hi rehnde ne.
    fn contract_fma(
        &mut self,
        op: &str,
        left: &'a Expr,
        right: &'a Expr,
        expected: Option<Ty>,
    ) -> Option<Value> {
        let Expr::Binary(mul, a_expr, b_expr) = left else {
            return None;
        };
        if mul != "*" {
            return None;
        }
        // Type pehlan bina side-effect guess kite: literal jaan
        // expected float hove taan hi agge; nahi taan plain path
        // type decide karega (contract sirf float te).
        let hint = expected.filter(|t| t.is_float()).or_else(|| {
            [a_expr.as_ref(), b_expr.as_ref(), right]
                .iter()
                .any(|e| matches!(e, Expr::Float(_)))
                .then_some(Ty::F64)
        })?;
        // Side-effect wala operand dobara evaluate na hove:
        // sirf Name/literal pehla operand contract hunda hai.
        if !matches!(a_expr.as_ref(), Expr::Name(..) | Expr::Float(_)) {
            return None;
        }
        let a = self.expr_ctx(a_expr, Some(hint));
        if !a.0.is_float() {
            return None;
        }
        let b = self.expr_ctx(b_expr, Some(a.0));
        let c = self.expr_ctx(right, Some(a.0));
        self.texts.fma = true;
        let c = if op == "-" {
            Value(a.0, self.temp(format!("fneg {c}")))
        } else {
            c
        };
        let (llvm_ty, suffix) = if a.0 == Ty::F32 {
            ("float", "f32")
        } else {
            ("double", "f64")
        };
        Some(Value(
            a.0,
            self.temp(format!(
                "call {llvm_ty} @llvm.fma.{suffix}({a}, {b}, {c})"
            )),
        ))
    }

    /// `x * a + b` with literal a > 1 and literal b, x a plain local:
    /// result fits iff lo <= x <= hi for exact integer bounds, so one
    /// range check replaces the mul and add overflow checks. Trap
    /// behaviour is identical: overflow of either step traps, and
    /// the fused bound traps exactly when the result would not fit.
    fn fused_ax_b(
        &mut self,
        left: &'a Expr,
        right: &'a Expr,
        expected: Option<Ty>,
    ) -> Option<Value> {
        let Expr::Binary(mul, x, a_expr) = left else {
            return None;
        };
        if mul != "*" {
            return None;
        }
        let (Expr::Name(name, _), Expr::Int(a), Expr::Int(b)) =
            (x.as_ref(), a_expr.as_ref(), right)
        else {
            return None;
        };
        if *a <= 1 || *a > 1_000_000 {
            return None;
        }
        let (kind, _, _) = self.locals.get(name.as_str()).copied()?;
        if !kind.is_int() || expected.is_some_and(|t| t != kind) {
            return None;
        }
        let (signed, width) = kind.int_info()?;
        let (min, max) = kind.int_range()?;
        // lo = ceil((min-b)/a), hi = floor((max-b)/a); a > 0.
        let div_ceil = |n: i128, d: i128| {
            let q = n.div_euclid(d);
            if n.rem_euclid(d) == 0 {
                q
            } else {
                q + 1
            }
        };
        // Trap exactly when either step would overflow: intersect
        // the mul-fit range with the result-fit range.
        let lo = div_ceil(min, *a).max(div_ceil(min - b, *a));
        let hi = max.div_euclid(*a).min((max - b).div_euclid(*a));
        if lo <= min && hi >= max {
            return None; // cannot overflow; identity path handles it
        }
        let value = self.expr(x);
        let pred_lo = if signed { "slt" } else { "ult" };
        let pred_hi = if signed { "sgt" } else { "ugt" };
        let too_low = self.temp(format!("icmp {pred_lo} {value}, {}", constant(kind, lo)));
        let too_high = self.temp(format!("icmp {pred_hi} {value}, {}", constant(kind, hi)));
        let invalid = self.temp(format!("or i1 {too_low}, {too_high}"));
        self.trap_if(invalid);
        let product = self.temp(format!("mul {value}, {}", constant(kind, *a)));
        let _ = width;
        Some(Value(
            kind,
            self.temp(format!(
                "add {} {product}, {}",
                ty(kind),
                constant(kind, *b)
            )),
        ))
    }

    fn logical(&mut self, and: bool, left: Value, right: &'a Expr) -> Value {
        let (lhs_block, rhs_start, end) = (self.current, self.id(), self.id());
        let (yes, no) = if and {
            (rhs_start, end)
        } else {
            (end, rhs_start)
        };
        self.line(format!("br {left}, label %bb{yes}, label %bb{no}"));
        self.label(rhs_start);
        let rhs = self.expr(right);
        // Nested branches and checked operations can change the predecessor.
        let rhs_end = self.current;
        self.line(format!("br label %bb{end}"));
        self.label(end);
        Value(
            Ty::Bool,
            self.temp(format!(
                "phi i1 [ {}, %bb{lhs_block} ], [ {}, %bb{rhs_end} ]",
                !and, rhs.1
            )),
        )
    }

    fn trap_if(&mut self, condition: String) {
        self.needs_trap = true;
        let safe = self.id();
        self.line(format!("br i1 {condition}, label %trap, label %bb{safe}"));
        self.label(safe);
    }

    /// v0.6 hardware intrinsics lower to the plain native
    /// instruction at the operand's own width: volatile accesses
    /// are never eliminated or merged by LLVM (v0.6-07/08),
    /// atomics carry the named ordering, and the fence is a
    /// hardware fence at its named ordering (E133; no argument
    /// stays seq_cst). No runtime helper, no allocation.
    fn hardware_call(&mut self, hw: Hardware, args: &'a [Expr]) -> Value {
        if hw == Hardware::Fence {
            let order = match args.first() {
                Some(Expr::Name(n, _)) => atomic_order(n).expect("checked fence order"),
                _ => "seq_cst",
            };
            self.line(format!("fence {order}"));
            return Value(Ty::Unit, String::new());
        }
        if hw == Hardware::RegisterRead {
            // One native mov from the named register; sideeffect
            // so the read is never eliminated or hoisted across
            // the unsafe boundary. No runtime helper.
            let reg = match &args[0] {
                Expr::Text(t) => register_name(t).expect("checked register"),
                _ => unreachable!("checked register operand"),
            };
            return Value(
                Ty::U64,
                self.temp(format!(
                    "call i64 asm sideeffect \"mov %{reg}, $0\", \"=r\"()"
                )),
            );
        }
        if hw == Hardware::InlineAsm {
            // Constrained typed inline assembly: the template
            // was allowlisted by the checker; sideeffect so it
            // is never eliminated or moved across the boundary.
            let template = match &args[0] {
                Expr::Text(t) => t.as_str(),
                _ => unreachable!("checked asm template"),
            };
            debug_assert!(asm_template(template).is_some());
            if template == "rdtsc" {
                return Value(
                    Ty::U64,
                    self.temp(
                        "call i64 asm sideeffect \"rdtsc; shl $$32, %rdx; or %rdx, %rax; mov %rax, $0\", \"=r,~{rax},~{rdx}\"()"
                            .to_string(),
                    ),
                );
            }
            let clobber = if template == "pause" { "" } else { "~{memory}" };
            self.line(format!(
                "call void asm sideeffect \"{template}\", \"{clobber}\"()"
            ));
            return Value(Ty::Unit, String::new());
        }
        // Storage-cell operand: the synchronized shared cell's
        // native address, bounds-checked like plain indexing.
        let (inner, address) = match &args[0] {
            Expr::Index(storage, index, _) if self.arrays.contains_key(storage.as_str()) => {
                (self.arrays[storage.as_str()].2, self.address(storage, index))
            }
            _ => {
                let ptr = self.expr(&args[0]);
                (ptr.0.raw_inner().expect("checked hardware pointer"), ptr.1)
            }
        };
        let (_, width) = inner.int_info().expect("checked hardware width");
        let align = width / 8;
        match hw {
            Hardware::VolatileRead => Value(
                inner,
                self.temp(format!(
                    "load volatile {}, ptr {}, align {align}",
                    ty(inner),
                    address
                )),
            ),
            Hardware::VolatileWrite => {
                let value = self.expr_ctx(&args[1], Some(inner));
                self.line(format!(
                    "store volatile {}, ptr {}, align {align}",
                    value, address
                ));
                Value(Ty::Unit, String::new())
            }
            Hardware::AtomicLoad => {
                let order = match &args[1] {
                    Expr::Name(n, _) => atomic_order(n).expect("checked atomic order"),
                    _ => unreachable!("checked atomic order"),
                };
                Value(
                    inner,
                    self.temp(format!(
                        "load atomic {}, ptr {} {order}, align {align}",
                        ty(inner),
                        address
                    )),
                )
            }
            Hardware::AtomicStore => {
                let value = self.expr_ctx(&args[1], Some(inner));
                let order = match &args[2] {
                    Expr::Name(n, _) => atomic_order(n).expect("checked atomic order"),
                    _ => unreachable!("checked atomic order"),
                };
                self.line(format!(
                    "store atomic {}, ptr {} {order}, align {align}",
                    value, address
                ));
                Value(Ty::Unit, String::new())
            }
            Hardware::AtomicAdd | Hardware::AtomicExchange | Hardware::AtomicSub
            | Hardware::AtomicAnd | Hardware::AtomicOr | Hardware::AtomicXor
            | Hardware::AtomicNand | Hardware::AtomicMin | Hardware::AtomicMax => {
                // One native atomicrmw at the operand width; the
                // previous value is the result (fetch-add / E121
                // exchange ਪਰਮਾਣੂਬਦਲੋ).
                let value = self.expr_ctx(&args[1], Some(inner));
                let order = match &args[2] {
                    Expr::Name(n, _) => atomic_order(n).expect("checked atomic order"),
                    _ => unreachable!("checked atomic order"),
                };
                let signed = inner.int_info().map(|(s, _)| s).unwrap_or(true);
                let op = match hw {
                    Hardware::AtomicAdd => "add",
                    Hardware::AtomicExchange => "xchg",
                    Hardware::AtomicSub => "sub",
                    Hardware::AtomicAnd => "and",
                    Hardware::AtomicOr => "or",
                    Hardware::AtomicXor => "xor",
                    Hardware::AtomicNand => "nand",
                    Hardware::AtomicMin => {
                        if signed {
                            "min"
                        } else {
                            "umin"
                        }
                    }
                    _ => {
                        if signed {
                            "max"
                        } else {
                            "umax"
                        }
                    }
                };
                Value(
                    inner,
                    self.temp(format!(
                        "atomicrmw {op} ptr {address}, {value} {order}, align {align}"
                    )),
                )
            }
            Hardware::AtomicCompareExchange | Hardware::AtomicWeakCompareExchange => {
                // E124 strong cmpxchg; previous value is the
                // result (success iff previous == expected).
                // Failure order drops the release half, which
                // LLVM forbids on the failure path.
                let expected = self.expr_ctx(&args[1], Some(inner));
                let desired = self.expr_ctx(&args[2], Some(inner));
                let order = match &args[3] {
                    Expr::Name(n, _) => atomic_order(n).expect("checked atomic order"),
                    _ => unreachable!("checked atomic order"),
                };
                let failure = match order {
                    "acq_rel" => "acquire",
                    "release" => "monotonic",
                    other => other,
                };
                let weak = if hw == Hardware::AtomicWeakCompareExchange {
                    "weak "
                } else {
                    ""
                };
                let pair = self.temp(format!(
                    "cmpxchg {weak}ptr {address}, {expected}, {desired} {order} {failure}, align {align}"
                ));
                if hw == Hardware::AtomicWeakCompareExchange {
                    Value(
                        Ty::Bool,
                        self.temp(format!("extractvalue {{ {}, i1 }} {pair}, 1", ty(inner))),
                    )
                } else {
                    Value(
                        inner,
                        self.temp(format!("extractvalue {{ {}, i1 }} {pair}, 0", ty(inner))),
                    )
                }
            }
            Hardware::Fence | Hardware::RegisterRead | Hardware::InlineAsm => {
                unreachable!("handled above")
            }
        }
    }

    // Overflow traps at the operand's native width via the matching
    // signed/unsigned LLVM intrinsic; no widening, no runtime helper.
    fn checked(&mut self, op: &str, lhs: Value, rhs: Value) -> Value {
        let kind = lhs.0;
        // Range proof, identity cases: x+0, x-0, 0+x, x*1, 1*x and
        // x*0 / 0*x can never overflow, so no trap check is emitted.
        // Operand evaluation already happened; only the pure
        // arithmetic is elided. x*-1 still checks (MIN overflows).
        let lit = |v: &Value| v.1.parse::<i128>().ok();
        match (op, lit(&lhs), lit(&rhs)) {
            ("add", _, Some(0)) | ("sub", _, Some(0)) | ("mul", _, Some(1)) => {
                return lhs;
            }
            ("add", Some(0), _) | ("mul", Some(1), _) => return rhs,
            ("mul", _, Some(0)) | ("mul", Some(0), _) => {
                return Value(kind, "0".into());
            }
            _ => {}
        }
        let (signed, width) = kind.int_info().expect("checked integer arithmetic");
        let sign = if signed { "s" } else { "u" };
        let pair = self.temp(format!(
            "call {{ i{width}, i1 }} @llvm.{sign}{op}.with.overflow.i{width}({lhs}, {rhs})"
        ));
        let overflow = self.temp(format!("extractvalue {{ i{width}, i1 }} {pair}, 1"));
        self.trap_if(overflow);
        Value(
            kind,
            self.temp(format!("extractvalue {{ i{width}, i1 }} {pair}, 0")),
        )
    }

    fn divide(&mut self, remainder: bool, lhs: Value, rhs: Value) -> Value {
        // Branch before dividing so no division executes on invalid input:
        // zero divisor always traps; signed MIN / -1 traps too.
        let kind = lhs.0;
        let (signed, _) = kind.int_info().expect("checked integer division");
        // E4: a known nonzero, non -1 constant divisor can never trap;
        // emitting the check only adds a branch LLVM must then remove.
        let known_safe = rhs.1.parse::<i128>().is_ok_and(|d| d != 0 && d != -1);
        if known_safe {
            let op = match (signed, remainder) {
                (true, false) => "sdiv",
                (true, true) => "srem",
                (false, false) => "udiv",
                (false, true) => "urem",
            };
            return Value(kind, self.temp(format!("{op} {lhs}, {}", rhs.1)));
        }
        let zero = self.temp(format!("icmp eq {rhs}, 0"));
        let invalid = if signed {
            let (min, _) = kind.int_range().expect("integer type");
            let is_min = self.temp(format!("icmp eq {lhs}, {}", constant(kind, min)));
            let neg_one = self.temp(format!("icmp eq {rhs}, -1"));
            let overflow = self.temp(format!("and i1 {is_min}, {neg_one}"));
            self.temp(format!("or i1 {zero}, {overflow}"))
        } else {
            zero
        };
        self.trap_if(invalid);
        let op = match (signed, remainder) {
            (true, false) => "sdiv",
            (true, true) => "srem",
            (false, false) => "udiv",
            (false, true) => "urem",
        };
        Value(kind, self.temp(format!("{op} {lhs}, {}", rhs.1)))
    }
}
#[cfg(test)]
mod tests {
    #[test]
    fn cabi_classification_table() {
        // SysV eightbyte table (docs/C-ABI-DESIGN.md).
        let cases: &[(&str, Option<Vec<AbiClass>>)] = &[
            ("ਸੀਬਣਤਰ A { x: ਪੂਰਨ੬੪ }", Some(vec![AbiClass::Integer])),
            ("ਸੀਬਣਤਰ A { x: ਦਸ਼ਮਲਵ੬੪ }", Some(vec![AbiClass::Sse])),
            (
                "ਸੀਬਣਤਰ A { x: ਪੂਰਨ੩੨, y: ਦਸ਼ਮਲਵ੬੪ }",
                Some(vec![AbiClass::Integer, AbiClass::Sse]),
            ),
            (
                "ਸੀਬਣਤਰ A { x: ਦਸ਼ਮਲਵ੩੨, y: ਪੂਰਨ੩੨ }",
                Some(vec![AbiClass::Integer]),
            ),
            (
                "ਸੀਬਣਤਰ A { x: ਪੂਰਨ੬੪, y: ਪੂਰਨ੬੪, z: ਪੂਰਨ੬੪ }",
                Some(vec![AbiClass::Memory]),
            ),
            ("ਬਣਤਰ A { x: ਪੂਰਨ੬੪ }", None),
            ("ਸੀਬਣਤਰ A { x: ਤਰਕ }", None),
            ("ਸੀਬਣਤਰ A { x: ਲਿਖਤ }", None),
            // One packed eightbyte each: the shapes raw LLVM
            // struct passing would get wrong (reverse calls
            // coerce these to a single i64/double).
            (
                "ਸੀਬਣਤਰ A { x: ਪੂਰਨ੩੨, y: ਪੂਰਨ੩੨ }",
                Some(vec![AbiClass::Integer]),
            ),
            (
                "ਸੀਬਣਤਰ A { x: ਦਸ਼ਮਲਵ੩੨, y: ਦਸ਼ਮਲਵ੩੨ }",
                Some(vec![AbiClass::Sse]),
            ),
            (
                "ਸੀਬਣਤਰ A { x: ਅੱਖਰ, y: ਪੂਰਨ੬੪ }",
                Some(vec![AbiClass::Integer, AbiClass::Integer]),
            ),
        ];
        for (source, want) in cases {
            let module = parse_module(&format!(
                "{source}\nਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {{ ਵਾਪਸ 42; }}"
            ))
            .unwrap();
            assert_eq!(
                classify_c_struct(&module.structs[0]),
                *want,
                "{source}"
            );
        }
    }

    #[test]
    fn cabi_reverse_extern_aggregate_ir() {
        // Nirmal caller -> C callee (ਬਾਹਰੀ): <=16B aggregates
        // cross as coerced eightbytes, never the raw struct
        // type; >16B MEMORY crosses byval/sret. The C-fixture
        // differential is native.rs cabi_reverse_c_differential.
        let module = parse_module(
            "ਸੀਬਣਤਰ ਜੋੜੀ { x: ਪੂਰਨ੩੨, y: ਦਸ਼ਮਲਵ੬੪ }\n\
             ਸੀਬਣਤਰ ਦੋ { x: ਪੂਰਨ੩੨, y: ਪੂਰਨ੩੨ }\n\
             ਸੀਬਣਤਰ ਵੱਡਾ { a: ਪੂਰਨ੬੪, b: ਪੂਰਨ੬੪, c: ਪੂਰਨ੬੪ }\n\
             ਬਾਹਰੀ ਕੰਮ cpair(p: ਜੋੜੀ) -> ਪੂਰਨ੩੨;\n\
             ਬਾਹਰੀ ਕੰਮ cmake(x: ਪੂਰਨ੩੨) -> ਦੋ;\n\
             ਬਾਹਰੀ ਕੰਮ cbig(p: ਵੱਡਾ) -> ਪੂਰਨ੬੪;\n\
             ਬਾਹਰੀ ਕੰਮ cmakebig(x: ਪੂਰਨ੬੪) -> ਵੱਡਾ;\n\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {\n\
                 ਰੱਖ p = ਜੋੜੀ { x: 40, y: 2.5 };\n\
                 ਰੱਖ d = cmake(20);\n\
                 ਰੱਖ b = cmakebig(40);\n\
                 ਜੇ cpair(p) != 42 { ਵਾਪਸ 1; }\n\
                 ਜੇ d.x + d.y != 42 { ਵਾਪਸ 2; }\n\
                 ਜੇ cbig(b) != 42 { ਵਾਪਸ 3; }\n\
                 ਵਾਪਸ 42;\n\
             }",
        )
        .unwrap();
        let ir = emit_module(
            &module.functions,
            &module.storage,
            &module.structs,
            &module.enums,
            None,
            &[],
        )
        .unwrap();
        assert!(
            ir.contains(&format!(
                "declare i32 @{}(i64, double) noredzone nounwind",
                symbol("cpair")
            )),
            "{ir}"
        );
        assert!(
            ir.contains(&format!(
                "declare i64 @{}(i32) noredzone nounwind",
                symbol("cmake")
            )),
            "{ir}"
        );
        assert!(
            ir.contains(&format!(
                "declare i64 @{}(ptr byval(%nirmal_struct_2) align 8) noredzone nounwind",
                symbol("cbig")
            )),
            "{ir}"
        );
        assert!(
            ir.contains(&format!(
                "declare void @{}(ptr sret(%nirmal_struct_2) align 8, i64) noredzone nounwind",
                symbol("cmakebig")
            )),
            "{ir}"
        );
        assert!(ir.contains("byval(%nirmal_struct_2) align 8 %slot"), "{ir}");
        assert!(ir.contains("sret(%nirmal_struct_2) align 8 %slot"), "{ir}");
        assert!(ir.contains("store [16 x i8] zeroinitializer"), "{ir}");
        // No raw <=16B struct type in any declare/call signature.
        assert!(!ir.contains("%nirmal_struct_0)"), "{ir}");
        assert!(!ir.contains("%nirmal_struct_1)"), "{ir}");
    }

    #[test]
    fn cabi_packed_export_aggregate_ir() {
        // C caller -> Nirmal callee (export wrapper, v0.12-20):
        // <=16B aggregates cross as coerced eightbytes, never
        // the raw struct type — packed {i32,i32} and
        // {float,i32} as one i64, {float,float} as one
        // double, {i32,double} as {i64,double}, 12B
        // {i32,i32,i32} as two i64 — while >16B MEMORY stays
        // byval/sret. The C-fixture differential is native.rs
        // cabi_packed_export_c_differential.
        let module = parse_module(
            "ਸੀਬਣਤਰ pair { x: ਪੂਰਨ੩੨, y: ਦਸ਼ਮਲਵ੬੪ }\n\
             ਸੀਬਣਤਰ two { x: ਪੂਰਨ੩੨, y: ਪੂਰਨ੩੨ }\n\
             ਸੀਬਣਤਰ floats { x: ਦਸ਼ਮਲਵ੩੨, y: ਦਸ਼ਮਲਵ੩੨ }\n\
             ਸੀਬਣਤਰ mixed { x: ਦਸ਼ਮਲਵ੩੨, y: ਪੂਰਨ੩੨ }\n\
             ਸੀਬਣਤਰ triple { x: ਪੂਰਨ੩੨, y: ਪੂਰਨ੩੨, z: ਪੂਰਨ੩੨ }\n\
             ਸੀਬਣਤਰ big { a: ਪੂਰਨ੬੪, b: ਪੂਰਨ੬੪, c: ਪੂਰਨ੬੪ }\n\
             ਕੰਮ pairsum(p: pair) -> ਪੂਰਨ੩੨ { ਵਾਪਸ p.x; }\n\
             ਕੰਮ makepair(x: ਪੂਰਨ੩੨) -> pair { ਵਾਪਸ pair { x: x, y: 2.5 }; }\n\
             ਕੰਮ twosum(p: two) -> ਪੂਰਨ੩੨ { ਵਾਪਸ p.x + p.y; }\n\
             ਕੰਮ maketwo(x: ਪੂਰਨ੩੨) -> two { ਵਾਪਸ two { x: x, y: 22 }; }\n\
             ਕੰਮ floatsum(p: floats) -> ਪੂਰਨ੩੨ { ਜੇ p.x > p.y { ਵਾਪਸ 1; } ਵਾਪਸ 42; }\n\
             ਕੰਮ makefloats(x: ਦਸ਼ਮਲਵ੩੨) -> floats { ਵਾਪਸ floats { x: x, y: x }; }\n\
             ਕੰਮ mixedsum(p: mixed) -> ਪੂਰਨ੩੨ { ਜੇ p.x > 1.5 { ਵਾਪਸ p.y + 2; } ਵਾਪਸ p.y; }\n\
             ਕੰਮ makemixed(x: ਪੂਰਨ੩੨) -> mixed { ਰੱਖ fx: ਦਸ਼ਮਲਵ੩੨ = 2.5; ਵਾਪਸ mixed { x: fx, y: x }; }\n\
             ਕੰਮ triplesum(p: triple) -> ਪੂਰਨ੩੨ { ਵਾਪਸ p.x + p.y + p.z; }\n\
             ਕੰਮ maketriple(x: ਪੂਰਨ੩੨) -> triple { ਵਾਪਸ triple { x: x, y: 1, z: 1 }; }\n\
             ਕੰਮ bigsum(p: big) -> ਪੂਰਨ੬੪ { ਵਾਪਸ p.a + p.b + p.c; }\n\
             ਕੰਮ makebig(x: ਪੂਰਨ੬੪) -> big { ਵਾਪਸ big { a: x, b: 1, c: 1 }; }\n\
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 42; }",
        )
        .unwrap();
        let ir = emit_module(
            &module.functions,
            &module.storage,
            &module.structs,
            &module.enums,
            None,
            &[
                ("pairsum", "pairsum"),
                ("makepair", "makepair"),
                ("twosum", "twosum"),
                ("maketwo", "maketwo"),
                ("floatsum", "floatsum"),
                ("makefloats", "makefloats"),
                ("mixedsum", "mixedsum"),
                ("makemixed", "makemixed"),
                ("triplesum", "triplesum"),
                ("maketriple", "maketriple"),
                ("bigsum", "bigsum"),
                ("makebig", "makebig"),
            ],
        )
        .unwrap();
        for want in [
            "define i32 @nirmal_export_pairsum(i64 %arg0_0, double %arg0_1)",
            "define { i64, double } @nirmal_export_makepair(i32 %arg0)",
            "define i32 @nirmal_export_twosum(i64 %arg0_0)",
            "define i64 @nirmal_export_maketwo(i32 %arg0)",
            "define i32 @nirmal_export_floatsum(double %arg0_0)",
            "define double @nirmal_export_makefloats(float %arg0)",
            "define i32 @nirmal_export_mixedsum(i64 %arg0_0)",
            "define i64 @nirmal_export_makemixed(i32 %arg0)",
            "define i32 @nirmal_export_triplesum(i64 %arg0_0, i64 %arg0_1)",
            "define { i64, i64 } @nirmal_export_maketriple(i32 %arg0)",
            "define i64 @nirmal_export_bigsum(ptr byval(%nirmal_struct_5) align 8 %arg0)",
            "define void @nirmal_export_makebig(ptr sret(%nirmal_struct_5) align 8 %sret, i64 %arg0)",
        ] {
            assert!(ir.contains(want), "missing {want}\n{ir}");
        }
        // Pack/unpack goes through the zeroed buffer, and no
        // raw <=16B struct type appears in a wrapper signature.
        assert!(ir.contains("store [16 x i8] zeroinitializer, ptr %pbuf0"), "{ir}");
        assert!(ir.contains("store [16 x i8] zeroinitializer, ptr %rbuf"), "{ir}");
        for line in ir.lines().filter(|l| l.contains("@nirmal_export_")) {
            for raw in ["%nirmal_struct_0", "%nirmal_struct_1", "%nirmal_struct_2", "%nirmal_struct_3", "%nirmal_struct_4"] {
                assert!(!line.contains(raw), "raw struct in export wrapper: {line}");
            }
        }
    }

    use super::*;
    use crate::parser::{parse, parse_module};

    #[test]
    fn v01227_pair_spawn_packing_and_trampoline() {
        // Two captures pack into the pthread argument word
        // (first low, second high, zero-extended so negative
        // values stay bit-exact); one trampoline per worker
        // unpacks them, however many spawn sites, and a
        // ਪੂਰਨ੩੨ worker result returns sign-extended.
        let fs = parse(
            "ਕੰਮ w(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ a + b; } \
             ਕੰਮ u(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨) {} \
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ x = 0 - 8; \
             ਰੱਖ h = ਸੌਂਪਚਲਾਓ੨(w, 50, x); \
             ਰੱਖ h2 = ਮੁੱਲਚਲਾਓ੨(w, x, 50); \
             ਰੱਖ h3 = ਸੌਂਪਚਲਾਓ੨(u, 1, 2); \
             ਜੇ ਧਾਗਾਉਡੀਕੋ(h) != 0 { ਵਾਪਸ 1; } \
             ਜੇ ਧਾਗਾਉਡੀਕੋ(h2) != 0 { ਵਾਪਸ 2; } \
             ਵਾਪਸ ਧਾਗਾਉਡੀਕੋ(h3); }",
        )
        .unwrap();
        let ir = emit(&fs, None).unwrap();
        for needle in [
            "zext i32",
            "shl i64",
            ", 32",
            "or i64",
            "_pairspawn(ptr %arg)",
            "%packed = ptrtoint ptr %arg to i64",
            "%a = trunc i64 %packed to i32",
            "%high = lshr i64 %packed, 32",
            "%b = trunc i64 %high to i32",
            "(i32 %a, i32 %b)",
            "%wide = sext i32 %result to i64",
            "ret ptr null",
            "declare i32 @pthread_create(ptr, ptr, ptr, ptr)",
        ] {
            assert!(ir.contains(needle), "missing {needle}:\n{ir}");
        }
        // Exactly one trampoline define per worker (w is
        // spawned twice), and every pair spawn starts the
        // trampoline, never the two-parameter worker.
        assert_eq!(ir.matches("_pairspawn(ptr %arg)").count(), 2, "{ir}");
        assert_eq!(ir.matches("_pairspawn, ptr").count(), 3, "{ir}");
        // The one-capture form emits no trampoline.
        let single = parse(
            "ਕੰਮ w(v: ਪੂਰਨ੩੨) {} \
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ h = ਸੌਂਪਚਲਾਓ(w, 1); \
             ਵਾਪਸ ਧਾਗਾਉਡੀਕੋ(h); }",
        )
        .unwrap();
        let ir = emit(&single, None).unwrap();
        assert!(!ir.contains("_pairspawn"), "{ir}");
    }

    #[test]
    fn v01232_box_spawn_boxing_and_trampoline() {
        // Three/four captures ride one malloc box
        // (12/16 bytes, consecutive i32 slots); the
        // per-worker trampoline loads them, frees the
        // box exactly once, then calls the worker.
        // Allocation failure traps before spawn;
        // creation failure frees the box then traps.
        let fs = parse(
            "ਕੰਮ w(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨, c: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ a + b + c; } \
             ਕੰਮ u(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨, c: ਪੂਰਨ੩੨, d: ਪੂਰਨ੩੨) {} \
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ x = 0 - 8; \
             ਰੱਖ h = ਸੌਂਪਚਲਾਓ੩(w, 50, x, 1); \
             ਰੱਖ h2 = ਮੁੱਲਚਲਾਓ੩(w, x, 50, 2); \
             ਰੱਖ h3 = ਸੌਂਪਚਲਾਓ੪(u, 1, 2, 3, 4); \
             ਜੇ ਧਾਗਾਉਡੀਕੋ(h) != 0 { ਵਾਪਸ 1; } \
             ਜੇ ਧਾਗਾਉਡੀਕੋ(h2) != 0 { ਵਾਪਸ 2; } \
             ਵਾਪਸ ਧਾਗਾਉਡੀਕੋ(h3); }",
        )
        .unwrap();
        let ir = emit(&fs, None).unwrap();
        for needle in [
            "declare ptr @malloc(i64)",
            "declare void @free(ptr)",
            "call ptr @malloc(i64 12)",
            "call ptr @malloc(i64 16)",
            "icmp eq ptr",
            ", null",
            "store i32",
            "getelementptr i32, ptr",
            "_boxspawn(ptr %arg)",
            "%a = load i32, ptr %arg, align 4",
            "call void @free(ptr %arg)",
            "(i32 %a, i32 %b, i32 %c)",
            "(i32 %a, i32 %b, i32 %c, i32 %d)",
            "%wide = sext i32 %result to i64",
            "ret ptr null",
            "declare i32 @pthread_create(ptr, ptr, ptr, ptr)",
        ] {
            assert!(ir.contains(needle), "missing {needle}:\n{ir}");
        }
        // One trampoline per worker (w spawned twice);
        // every box spawn starts the trampoline. Free
        // sites: two trampolines + three creation-
        // failure paths = five, never more.
        assert_eq!(ir.matches("_boxspawn(ptr %arg)").count(), 2, "{ir}");
        assert_eq!(ir.matches("_boxspawn, ptr").count(), 3, "{ir}");
        assert_eq!(ir.matches("call void @free(ptr").count(), 5, "{ir}");
        // Narrower forms emit no box.
        let pair = parse(
            "ਕੰਮ w(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨) {} \
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ h = ਸੌਂਪਚਲਾਓ੨(w, 1, 2); \
             ਵਾਪਸ ਧਾਗਾਉਡੀਕੋ(h); }",
        )
        .unwrap();
        let ir = emit(&pair, None).unwrap();
        assert!(!ir.contains("_boxspawn"), "{ir}");
        assert!(!ir.contains("@malloc"), "{ir}");
    }

    #[test]
    fn v01246_box5_spawn_boxing_and_trampoline() {
        // Five/six captures ride one malloc box
        // (20/24 bytes, consecutive i32 slots), same
        // heap-box path as v0.12-32; the per-worker
        // trampoline loads them, frees the box exactly
        // once, then calls the worker. Allocation
        // failure traps before spawn; creation failure
        // frees the box then traps.
        let fs = parse(
            "ਕੰਮ w(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨, c: ਪੂਰਨ੩੨, d: ਪੂਰਨ੩੨, e: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ a + b + c + d + e; } \
             ਕੰਮ u(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨, c: ਪੂਰਨ੩੨, d: ਪੂਰਨ੩੨, e: ਪੂਰਨ੩੨, f: ਪੂਰਨ੩੨) {} \
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ x = 0 - 8; \
             ਰੱਖ h = ਸੌਂਪਚਲਾਓ੫(w, 50, x, 1, 2, 3); \
             ਰੱਖ h2 = ਮੁੱਲਚਲਾਓ੫(w, x, 50, 2, 3, 4); \
             ਰੱਖ h3 = ਸੌਂਪਚਲਾਓ੬(u, 1, 2, 3, 4, 5, 6); \
             ਜੇ ਧਾਗਾਉਡੀਕੋ(h) != 0 { ਵਾਪਸ 1; } \
             ਜੇ ਧਾਗਾਉਡੀਕੋ(h2) != 0 { ਵਾਪਸ 2; } \
             ਵਾਪਸ ਧਾਗਾਉਡੀਕੋ(h3); }",
        )
        .unwrap();
        let ir = emit(&fs, None).unwrap();
        for needle in [
            "declare ptr @malloc(i64)",
            "declare void @free(ptr)",
            "call ptr @malloc(i64 20)",
            "call ptr @malloc(i64 24)",
            "icmp eq ptr",
            ", null",
            "store i32",
            "getelementptr i32, ptr",
            "_boxspawn(ptr %arg)",
            "%a = load i32, ptr %arg, align 4",
            "%e = load i32, ptr %slot4, align 4",
            "%f = load i32, ptr %slot5, align 4",
            "call void @free(ptr %arg)",
            "(i32 %a, i32 %b, i32 %c, i32 %d, i32 %e)",
            "(i32 %a, i32 %b, i32 %c, i32 %d, i32 %e, i32 %f)",
            "%wide = sext i32 %result to i64",
            "ret ptr null",
            "declare i32 @pthread_create(ptr, ptr, ptr, ptr)",
        ] {
            assert!(ir.contains(needle), "missing {needle}:\n{ir}");
        }
        // One trampoline per worker (w spawned twice);
        // every box5 spawn starts the trampoline. Free
        // sites: two trampolines + three creation-
        // failure paths = five, never more.
        assert_eq!(ir.matches("_boxspawn(ptr %arg)").count(), 2, "{ir}");
        assert_eq!(ir.matches("_boxspawn, ptr").count(), 3, "{ir}");
        assert_eq!(ir.matches("call void @free(ptr").count(), 5, "{ir}");
        // The four-capture form keeps its 16-byte box
        // and four-parameter trampoline call.
        let four = parse(
            "ਕੰਮ w(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨, c: ਪੂਰਨ੩੨, d: ਪੂਰਨ੩੨) {} \
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ h = ਸੌਂਪਚਲਾਓ੪(w, 1, 2, 3, 4); \
             ਵਾਪਸ ਧਾਗਾਉਡੀਕੋ(h); }",
        )
        .unwrap();
        let ir = emit(&four, None).unwrap();
        assert!(ir.contains("call ptr @malloc(i64 16)"), "{ir}");
        assert!(!ir.contains("call ptr @malloc(i64 20)"), "{ir}");
        assert!(
            ir.contains("(i32 %a, i32 %b, i32 %c, i32 %d)"),
            "{ir}"
        );
    }

    #[test]
    fn v01237_text_spawn_boxing_and_trampoline() {
        // The text bytes are copied into one malloc box
        // (i32 length at offset 0, bytes at offset 8);
        // the per-worker trampoline views the box bytes,
        // calls the worker, and frees the box exactly
        // once after the worker returns.
        let fs = parse(
            "ਕੰਮ w(s: ਲਿਖਤ) -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਲੰਬਾਈ(s); } \
             ਕੰਮ u(s: ਲਿਖਤ) {} \
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ t: ਲਿਖਤ = \"ਨਿਰਮਲ\"; \
             ਰੱਖ h = ਸੌਂਪਚਲਾਓਲਿਖਤ(w, t); \
             ਰੱਖ h2 = ਮੁੱਲਚਲਾਓਲਿਖਤ(w, \"\"); \
             ਰੱਖ h3 = ਸੌਂਪਚਲਾਓਲਿਖਤ(u, \"x\"); \
             ਜੇ ਧਾਗਾਉਡੀਕੋ(h) != 0 { ਵਾਪਸ 1; } \
             ਜੇ ਧਾਗਾਉਡੀਕੋ(h2) != 0 { ਵਾਪਸ 2; } \
             ਵਾਪਸ ਧਾਗਾਉਡੀਕੋ(h3); }",
        )
        .unwrap();
        let ir = emit(&fs, None).unwrap();
        for needle in [
            "declare ptr @malloc(i64)",
            "declare void @free(ptr)",
            "declare void @llvm.memcpy.p0.p0.i64(ptr, ptr, i64, i1)",
            "extractvalue %text",
            "icmp slt i32",
            "zext i32",
            "add i64",
            ", 8",
            "call ptr @malloc(i64 %",
            "icmp eq ptr",
            "store i32",
            "getelementptr i8, ptr",
            "call void @llvm.memcpy.p0.p0.i64(ptr align 1",
            "_textspawn(ptr %arg)",
            "%len = load i32, ptr %arg, align 4",
            "%bytes = getelementptr i8, ptr %arg, i64 8",
            "insertvalue %text zeroinitializer, ptr %bytes, 0",
            "insertvalue %text %view0, i32 %len, 1",
            "(%text %view)",
            "call void @free(ptr %arg)",
            "%wide = sext i32 %result to i64",
            "ret ptr null",
            "declare i32 @pthread_create(ptr, ptr, ptr, ptr)",
        ] {
            assert!(ir.contains(needle), "missing {needle}:\n{ir}");
        }
        // One trampoline per worker (w spawned twice);
        // every text spawn starts the trampoline. Free
        // sites: two trampolines + three creation-
        // failure paths = five, never more. In each
        // trampoline the free comes after the worker
        // call, never before it.
        assert_eq!(ir.matches("_textspawn(ptr %arg)").count(), 2, "{ir}");
        assert_eq!(ir.matches("_textspawn, ptr").count(), 3, "{ir}");
        assert_eq!(ir.matches("call void @free(ptr").count(), 5, "{ir}");
        for trampoline in ir.split("_textspawn(ptr %arg)").skip(1) {
            let body = trampoline.split("\n}").next().unwrap();
            let call = body.find("(%text %view)").unwrap();
            let free = body.find("call void @free(ptr %arg)").unwrap();
            assert!(call < free, "free before worker return:\n{body}");
        }
        // Narrower forms emit no text box.
        let single = parse(
            "ਕੰਮ w(v: ਪੂਰਨ੩੨) {} \
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ h = ਸੌਂਪਚਲਾਓ(w, 1); \
             ਵਾਪਸ ਧਾਗਾਉਡੀਕੋ(h); }",
        )
        .unwrap();
        let ir = emit(&single, None).unwrap();
        assert!(!ir.contains("_textspawn"), "{ir}");
        assert!(!ir.contains("@llvm.memcpy"), "{ir}");
    }

    #[test]
    fn fma_contract_is_opt_in_only() {
        // Default exact IEEE mul+add; --fma-contract naal hi
        // llvm.fma (rounding ik vaari), NaN semantics barkarar.
        let fs = parse(
            "ਕੰਮ f(x: ਦਸ਼ਮਲਵ੬੪) -> ਦਸ਼ਮਲਵ੬੪ { ਵਾਪਸ x * 1.5 + 0.5; }",
        )
        .unwrap();
        set_fma_contract(false);
        let ir = emit(&fs, None).unwrap();
        assert!(ir.contains("fmul double") && !ir.contains("llvm.fma"), "{ir}");
        set_fma_contract(true);
        let ir = emit(&fs, None).unwrap();
        set_fma_contract(false);
        assert!(ir.contains("call double @llvm.fma.f64"), "{ir}");
    }

    #[test]
    fn codegen_options_are_invocation_local() {
        let source = "ਕੰਮ f(x: ਦਸ਼ਮਲਵ੬੪) -> ਦਸ਼ਮਲਵ੬੪ { ਵਾਪਸ x * 1.5 + 0.5; } ਕੰਮ g(x: ਦਸ਼ਮਲਵ੬੪, y: ਦਸ਼ਮਲਵ੬੪) -> ਦਸ਼ਮਲਵ੬੪ { ਵਾਪਸ x + y; }";
        let fs = parse(source).unwrap();
        let explicit = |options| emit_module_with_options(&fs, &[], &[], &[], None, &[], options).unwrap();
        let plain = CodegenOptions::default();
        let opted = CodegenOptions { fma_contract: true, float_reassoc: true };
        let baseline = explicit(plain);
        let optimized = explicit(opted);
        assert!(!baseline.contains("llvm.fma") && !baseline.contains("reassoc"));
        assert!(optimized.contains("call double @llvm.fma.f64"));
        assert!(optimized.contains("fadd reassoc double"));
        assert_eq!(explicit(plain), baseline);

        // Arrange the old setters in an order that deterministically
        // exposed process-global leakage: A sets true, B sets false,
        // then both compile. Each must keep its own settings.
        let ready = std::sync::Barrier::new(2);
        let go = std::sync::Barrier::new(2);
        std::thread::scope(|scope| {
            let a = scope.spawn(|| {
                set_fma_contract(true);
                set_float_reassoc(true);
                ready.wait();
                go.wait();
                let own = parse(source).unwrap();
                let actual = emit(&own, None).unwrap();
                // Explicit default must override even opted-in legacy state.
                let safe = emit_module_with_options(&own, &[], &[], &[], None, &[], plain).unwrap();
                (actual, safe)
            });
            let b = scope.spawn(|| {
                ready.wait();
                set_fma_contract(false);
                set_float_reassoc(false);
                go.wait();
                let own = parse(source).unwrap();
                emit(&own, None).unwrap()
            });
            let (actual, safe) = a.join().unwrap();
            assert_eq!(actual, optimized);
            assert_eq!(safe, baseline);
            assert_eq!(b.join().unwrap(), baseline);
        });
    }

    #[test]
    fn minmax_branchless_native_width() {
        // E29: signedness te width native LLVM intrinsic vich;
        // float IEEE minimum (NaN propagate), koi branch nahi.
        let fs = parse(
            "ਕੰਮ f(a: ਪੂਰਨ੮, b: ਕੁਦਰਤੀ੬੪, c: ਦਸ਼ਮਲਵ੩੨) -> ਪੂਰਨ੮ { ਰੱਖ m = ਘੱਟੋਘੱਟ(a, 3); ਰੱਖ n = ਵੱਡਾ(b, 9); ਰੱਖ o = ਛੋਟਾ(c, 1.5); ਵਾਪਸ m; }",
        )
        .unwrap();
        let ir = emit(&fs, None).unwrap();
        assert!(ir.contains("call i8 @llvm.smin.i8"), "{ir}");
        assert!(ir.contains("call i64 @llvm.umax.i64"), "{ir}");
        assert!(ir.contains("call float @llvm.minimum.f32"), "{ir}");
        assert!(ir.contains("declare i8 @llvm.smin.i8(i8, i8)"), "{ir}");
    }

    #[test]
    fn float_reassoc_is_opt_in_only() {
        let fs = parse(
            "ਕੰਮ f(x: ਦਸ਼ਮਲਵ੬੪, y: ਦਸ਼ਮਲਵ੬੪) -> ਦਸ਼ਮਲਵ੬੪ { ਵਾਪਸ x + y; }",
        )
        .unwrap();
        set_float_reassoc(false);
        let ir = emit(&fs, None).unwrap();
        assert!(ir.contains("fadd double") && !ir.contains("reassoc"), "{ir}");
        set_float_reassoc(true);
        let ir = emit(&fs, None).unwrap();
        set_float_reassoc(false);
        assert!(ir.contains("fadd reassoc double"), "{ir}");
        assert!(!ir.contains("nnan") && !ir.contains("ninf"), "{ir}");
    }

    #[test]
    fn byte_literals_are_private_deduplicated_and_guarded() {
        let fs = parse(
            r#"ਕੰਮ f(i: ਪੂਰਨ32) { ਬਾਈਟ("ਨ\"\\", i); ਬਾਈਟ("", i); }
                           ਕੰਮ g() { ਬਾਈਟ("ਨ\"\\", 0); ਬਾਈਟ("B", -1); }"#,
        )
        .unwrap();
        let ir = emit(&fs, None).unwrap();
        assert_eq!(ir, emit(&fs, None).unwrap());
        assert!(ir.is_ascii());
        assert_eq!(ir.matches("private unnamed_addr constant").count(), 2);
        assert!(ir.contains(r#"[5 x i8] c"\E0\A8\A8\22\5C""#));
        assert!(!ir.contains("[0 x i8]"));
        assert!(ir.find("icmp ult i64").unwrap() < ir.find("getelementptr inbounds").unwrap());
    }

    #[test]
    fn integer_widths_lower_at_native_width_without_widening() {
        let fs = parse(
            "ਕੰਮ f(a: ਪੂਰਨ੮, b: ਕੁਦਰਤੀ੬੪, c: ਪੂਰਨਆਕਾਰ) -> ਕੁਦਰਤੀ੮ {
                ਰੱਖ x: ਕੁਦਰਤੀ੮ = 200;
                ਰੱਖ y = b / 3;
                ਰੱਖ z = c + 1;
                ਵਾਪਸ x + 55;
            }",
        )
        .unwrap();
        let ir = emit(&fs, None).unwrap();
        // i8 arithmetic is i8, u64 division is udiv i64, isize is i64.
        assert!(
            ir.contains("define i8 @nirmal_x66(i8 %arg0, i64 %arg1, i64 %arg2)"),
            "{ir}"
        );
        assert!(ir.contains("@llvm.uadd.with.overflow.i8(i8"), "{ir}");
        assert!(ir.contains("udiv i64"), "{ir}");
        assert!(ir.contains("@llvm.sadd.with.overflow.i64(i64"), "{ir}");
        assert!(!ir.contains("sext i8"), "{ir}");
        assert!(!ir.contains("zext i8"), "{ir}");
    }

    #[test]
    fn int_narrowing_traps_by_i128_round_trip() {
        // E70: i64 -> i8 and i32 -> u32 (same-width sign change)
        // both range-check through i128 and branch to the trap
        // block; identity conversion emits no check.
        let fs = parse(
            "ਕੰਮ f(a: ਪੂਰਨ੬੪, b: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ {
                ਰੱਖ x: ਪੂਰਨ੮ = ਜਾਂਚਬਦਲੀ(a);
                ਰੱਖ y: ਕੁਦਰਤੀ੩੨ = ਪਰਖਬਦਲੀ(b);
                ਰੱਖ z: ਪੂਰਨ੩੨ = ਜਾਂਚਬਦਲੀ(b);
                ਵਾਪਸ z + ਜਾਂਚਬਦਲੀ(x) + ਜਾਂਚਬਦਲੀ(y);
            }",
        )
        .unwrap();
        let ir = emit(&fs, None).unwrap();
        assert!(ir.contains("trunc i64"), "{ir}");
        assert_eq!(ir.matches("icmp ne i128").count(), 4, "{ir}");
        assert!(ir.contains("call void @llvm.trap()"), "{ir}");
    }

    #[test]
    fn floats_and_char_lower_at_native_width() {
        let fs = parse(
            "ਕੰਮ f(a: ਦਸ਼ਮਲਵ੩੨, b: ਦਸ਼ਮਲਵ੬੪, c: ਅੱਖਰ) -> ਪੂਰਨ੩੨ {
                ਰੱਖ x: ਦਸ਼ਮਲਵ੩੨ = a * 2.0;
                ਰੱਖ y = b / 0.0;
                ਜੇ y == y { ਵਾਪਸ 1; }
                ਰੱਖ n: ਪੂਰਨ੩੨ = ਜਾਂਚਬਦਲੀ(x);
                ਵਾਪਸ n + ਜਾਂਚਬਦਲੀ(c);
            }",
        )
        .unwrap();
        let ir = emit(&fs, None).unwrap();
        assert!(
            ir.contains("define i32 @nirmal_x66(float %arg0, double %arg1, i32 %arg2)"),
            "{ir}"
        );
        assert!(ir.contains("fmul float"), "{ir}");
        assert!(ir.contains("fdiv double"), "{ir}");
        // v0.3-16: ordered equality, NaN == NaN is false. No fast-math.
        assert!(ir.contains("fcmp oeq double"), "{ir}");
        assert!(!ir.contains("fast"), "{ir}");
        // v0.3-15: range/NaN check branches to trap before fptosi.
        assert!(
            ir.find("fcmp ogt float").unwrap() < ir.find("fptosi float").unwrap(),
            "{ir}"
        );
        assert!(ir.contains("call void @llvm.trap()"), "{ir}");
    }

    #[test]
    fn references_lower_to_plain_pointers() {
        let fs = parse(
            "ਕੰਮ bump(r: &ਬਦਲ ਪੂਰਨ੩੨) { *r = *r + 1; }
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {
                ਬਦਲ x = 41;
                bump(&ਬਦਲ x);
                ਰੱਖ a = &x;
                ਵਾਪਸ *a + 1;
             }",
        )
        .unwrap();
        let ir = emit(&fs, Some("ਮੁੱਖ")).unwrap();
        assert!(
            ir.contains("define internal void @nirmal_x62756d70(ptr %arg0)"),
            "{ir}"
        );
        assert!(ir.contains("load ptr, ptr %slot"), "{ir}");
        assert!(ir.contains("store i32"), "{ir}");
        // No allocation or runtime borrow bookkeeping.
        assert!(!ir.contains("malloc"), "{ir}");
    }

    #[test]
    fn v01236_raw_aggregate_text_pointer_ir() {
        // Whole-value load/store at the aggregate/text LLVM
        // type and getelementptr at the inner stride; the
        // pointer itself stays a plain native ptr.
        let module = parse_module(
            "ਬਣਤਰ ਬਿੰਦੂ { x: ਪੂਰਨ੩੨, y: ਪੂਰਨ੩੨ } \
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { \
                 ਬਦਲ b = ਬਿੰਦੂ { x: 40, y: 1 }; \
                 ਬਦਲ t = \"ਅ\"; \
                 ਅਸੁਰੱਖਿਅਤ { \
                     ਰੱਖ p: *ਬਦਲ ਬਿੰਦੂ = &ਬਦਲ b; \
                     *p = ਬਿੰਦੂ { x: 40, y: 2 }; \
                     ਰੱਖ r = p + 1; \
                     ਰੱਖ s = r - 1; \
                     ਰੱਖ v = *s; \
                     ਰੱਖ tp: *ਬਦਲ ਲਿਖਤ = &ਬਦਲ t; \
                     *tp = \"ਪੰ\"; \
                     ਰੱਖ u = *tp; \
                     ਵਾਪਸ v.x + v.y + ਲੰਬਾਈ(u) - 6; \
                 } \
             }",
        )
        .unwrap();
        let ir = emit_module(
            &module.functions,
            &module.storage,
            &module.structs,
            &module.enums,
            Some("ਮੁੱਖ"),
            &[],
        )
        .unwrap();
        assert!(ir.contains("store %nirmal_struct_0"), "{ir}");
        assert!(ir.contains("load %nirmal_struct_0, ptr"), "{ir}");
        assert!(
            ir.contains("getelementptr %nirmal_struct_0, ptr"),
            "{ir}"
        );
        assert!(ir.contains("store %text"), "{ir}");
        assert!(ir.contains("load %text, ptr"), "{ir}");
        assert!(!ir.contains("malloc"), "{ir}");
    }

    #[test]
    fn v06_volatile_and_atomic_ir() {
        // v0.6-07/08: repeated volatile accesses stay in the IR,
        // one load/store each, never eliminated or merged.
        let fs = parse(
            "ਕੰਮ f(p: *ਬਦਲ ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ {
                ਅਸੁਰੱਖਿਅਤ {
                    ਅਸਥਿਰਲਿਖੋ(p, 1);
                    ਅਸਥਿਰਲਿਖੋ(p, 1);
                    ਰੱਖ a = ਅਸਥਿਰਪੜ੍ਹੋ(p);
                    ਰੱਖ b = ਅਸਥਿਰਪੜ੍ਹੋ(p);
                    ਪਰਮਾਣੂਲਿਖੋ(p, a + b, ਰਿਹਾਈ);
                    ਅੜਿੱਕਾ();
                    ਵਾਪਸ ਪਰਮਾਣੂਪੜ੍ਹੋ(p, ਗ੍ਰਹਿਣ);
                }
            }",
        )
        .unwrap();
        let ir = emit(&fs, None).unwrap();
        assert_eq!(ir.matches("store volatile i32").count(), 2, "{ir}");
        assert_eq!(ir.matches("load volatile i32").count(), 2, "{ir}");
        assert!(ir.contains("store atomic i32"), "{ir}");
        assert!(ir.contains("release, align 4"), "{ir}");
        assert!(ir.contains("load atomic i32"), "{ir}");
        assert!(ir.contains("acquire, align 4"), "{ir}");
        assert!(ir.contains("fence seq_cst"), "{ir}");
    }

    #[test]
    fn identity_arithmetic_emits_no_trap_check() {
        let fs = parse(
            "ਕੰਮ f(x: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ (x + 0) * 1; } ਕੰਮ g(x: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x * 0; }",
        )
        .unwrap();
        let ir = emit(&fs, None).unwrap();
        assert!(!ir.contains("call { i32, i1 }"), "{ir}");
        let fs = parse("ਕੰਮ f(x: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x * -1; }").unwrap();
        let ir = emit(&fs, None).unwrap();
        assert!(
            ir.contains("call { i32, i1 } @llvm.smul.with.overflow"),
            "{ir}"
        );
    }

    #[test]
    #[test]
    fn loop_counter_increment_proof_elides_only_proven_check() {
        let fs =
            parse("ਕੰਮ f() -> ਪੂਰਨ੩੨ { ਬਦਲ i = 1; ਜਦਤੱਕ i <= 50000 { i = i + 1; } ਵਾਪਸ i; }").unwrap();
        let ir = emit(&fs, None).unwrap();
        assert!(!ir.contains("call { i32, i1 }"), "{ir}");
        let fs = parse(
            "ਕੰਮ f() -> ਪੂਰਨ੩੨ { ਬਦਲ i = 1; ਜਦਤੱਕ i <= 50000 { i = i + 2; i = i + 1; } ਵਾਪਸ i; }",
        )
        .unwrap();
        let ir = emit(&fs, None).unwrap();
        assert!(ir.contains("call { i32, i1 }"), "{ir}");
        let fs =
            parse("ਕੰਮ f() -> ਪੂਰਨ੩੨ { ਬਦਲ i = 1; ਜਦਤੱਕ i <= 2147483647 { i = i + 1; } ਵਾਪਸ i; }")
                .unwrap();
        let ir = emit(&fs, None).unwrap();
        assert!(ir.contains("call { i32, i1 }"), "{ir}");
    }

    #[test]
    fn guarded_counter_increment_no_trap_check() {
        let fs = parse(
            "ਕੰਮ f() -> ਪੂਰਨ੩੨ { ਬਦਲ t: ਪੂਰਨ੩੨ = 0; ਬਦਲ i: ਪੂਰਨ੩੨ = 0; \
             ਜਦਤੱਕ i < 10 { t = t + 1; ਜੇ t > 100 { t = t % 7; } i = i + 1; } ਵਾਪਸ t; }",
        )
        .unwrap();
        let ir = emit(&fs, None).unwrap();
        assert!(!ir.contains("call { i32, i1 }"), "{ir}");
        // Without the guard (and with no accumulator proof: init
        // near max, total does not fit) the trap check stays.
        let fs = parse(
            "ਕੰਮ f() -> ਪੂਰਨ੩੨ { ਬਦਲ t: ਪੂਰਨ੩੨ = 2147483640; ਬਦਲ i: ਪੂਰਨ੩੨ = 0; \
             ਜਦਤੱਕ i < 10 { t = t + 1; i = i + 1; } ਵਾਪਸ t; }",
        )
        .unwrap();
        let ir = emit(&fs, None).unwrap();
        assert!(ir.contains("call { i32, i1 }"), "{ir}");
    }

    #[test]
    fn accumulator_proof_elides_only_proven_checked_add() {
        // s = s + i, 0 <= i < 10000, init 0: max 49995000 fits.
        let fs = parse(
            "ਕੰਮ f() -> ਪੂਰਨ੩੨ { ਬਦਲ s = 0; ਬਦਲ i = 0; \
             ਜਦਤੱਕ 0 <= i && i < 10000 { s = s + i; i = i + 1; } ਵਾਪਸ s; }",
        )
        .unwrap();
        let ir = emit(&fs, None).unwrap();
        assert!(!ir.contains("call { i32, i1 }"), "{ir}");
        assert!(ir.contains("add nsw i32"), "{ir}");
        // Init near max: no proof, trap check stays.
        let fs = parse(
            "ਕੰਮ f() -> ਪੂਰਨ੩੨ { ਬਦਲ s = 2147483640; ਬਦਲ i = 0; \
             ਜਦਤੱਕ 0 <= i && i < 10000 { s = s + i; i = i + 1; } ਵਾਪਸ s; }",
        )
        .unwrap();
        let ir = emit(&fs, None).unwrap();
        assert!(ir.contains("call { i32, i1 } @llvm.sadd.with.overflow"), "{ir}");
        // s = s + k on i64 with a fitting total: elided at i64.
        let fs = parse(
            "ਕੰਮ f() -> ਪੂਰਨ੬੪ { ਬਦਲ s: ਪੂਰਨ੬੪ = 0; ਬਦਲ i = 0; \
             ਜਦਤੱਕ i < 100000000 { s = s + 3; i = i + 1; } ਵਾਪਸ s; }",
        )
        .unwrap();
        let ir = emit(&fs, None).unwrap();
        assert!(!ir.contains("call { i64, i1 }"), "{ir}");
        assert!(ir.contains("add nsw i64"), "{ir}");
        // A second write to s anywhere kills the proof.
        let fs = parse(
            "ਕੰਮ f() -> ਪੂਰਨ੩੨ { ਬਦਲ s = 0; ਬਦਲ i = 0; \
             ਜਦਤੱਕ 0 <= i && i < 10000 { s = s + i; i = i + 1; } s = s + 1; ਵਾਪਸ s; }",
        )
        .unwrap();
        let ir = emit(&fs, None).unwrap();
        assert!(ir.contains("call { i32, i1 } @llvm.sadd.with.overflow"), "{ir}");
    }

    #[test]
    fn fused_ax_b_one_range_check() {
        let fs = parse("ਕੰਮ f(x: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x * 3 + 1; }").unwrap();
        let ir = emit(&fs, None).unwrap();
        assert!(!ir.contains("call { i32, i1 }"), "{ir}");
        assert!(ir.contains("icmp sgt"), "{ir}");
        assert!(ir.contains("label %trap"), "{ir}");
    }

    fn checked_before_lowering() {
        let invalid = parse("ਕੰਮ f() { ਰੱਖ x = 42; x = 0; }").unwrap();
        assert!(emit(&invalid, None).is_err());
        let unit = parse("ਕੰਮ f() {}").unwrap();
        assert!(emit(&unit, Some("f")).is_err());
        assert!(emit(&unit, Some("other")).is_err());
    }

    #[test]
    fn deterministic_symbols_and_optional_entry() {
        let fs = parse(
            "ਕੰਮ ਜੋੜ(x: ਪੂਰਨ32) -> ਪੂਰਨ32 { ਵਾਪਸ x + 1; }
                        ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ32 { ਵਾਪਸ ਜੋੜ(41); }",
        )
        .unwrap();
        let ir = emit(&fs, None).unwrap();
        assert_eq!(ir, emit(&fs, None).unwrap());
        assert!(ir.is_ascii());
        assert!(!ir.contains("@nirmal_entry"));
        assert!(!ir.contains("@main"));
        let hosted = emit(&fs, Some("ਮੁੱਖ")).unwrap();
        assert!(hosted.contains("define i32 @nirmal_entry() noredzone nounwind"));
        assert!(hosted.contains("call i32 @nirmal_xe0a8aee0a981e0a9b1e0a896()"));
        // Phase 2 stable symbols: declaration order must not change
        // any function's link symbol (no index in the name).
        let reversed = parse(
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ32 { ਵਾਪਸ ਜੋੜ(41); }\n                        ਕੰਮ ਜੋੜ(x: ਪੂਰਨ32) -> ਪੂਰਨ32 { ਵਾਪਸ x + 1; }",
        )
        .unwrap();
        let ir2 = emit(&reversed, Some("ਮੁੱਖ")).unwrap();
        assert!(ir2.contains("call i32 @nirmal_xe0a8aee0a981e0a9b1e0a896()"), "{ir2}");
        assert!(ir2.contains("@nirmal_xe0a89ce0a98be0a99c(i32"), "{ir2}");
        assert!(!ir2.contains("nirmal_fn_"), "{ir2}");
    }

    #[test]
    #[test]
    fn bounds_proof_elides_only_proven_storage_check() {
        let module = parse_module(
            "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਖਾਨੇ: [ਪੂਰਨ੩੨; 1024];
             ਕੰਮ f() -> ਪੂਰਨ੩੨ { ਬਦਲ j = 0; ਬਦਲ ਕੁੱਲ = 0;
               ਜਦਤੱਕ 0 <= j && j < 1024 { ਕੁੱਲ = ਕੁੱਲ + ਖਾਨੇ[j]; j = j + 1; }
               ਵਾਪਸ ਕੁੱਲ; }",
        )
        .unwrap();
        let ir = emit_module(
            &module.functions,
            &module.storage,
            &module.structs,
            &module.enums,
            None,
            &[],
        )
        .unwrap();
        assert!(!ir.contains("icmp uge"), "{ir}");
        let module = parse_module(
            "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਖਾਨੇ: [ਪੂਰਨ੩੨; 1024];
             ਕੰਮ f() -> ਪੂਰਨ੩੨ { ਬਦਲ j = 0; ਬਦਲ ਕੁੱਲ = 0;
               ਜਦਤੱਕ j < 1024 { ਕੁੱਲ = ਕੁੱਲ + ਖਾਨੇ[j]; j = j + 1; }
               ਵਾਪਸ ਕੁੱਲ; }",
        )
        .unwrap();
        let ir = emit_module(
            &module.functions,
            &module.storage,
            &module.structs,
            &module.enums,
            None,
            &[],
        )
        .unwrap();
        // C16: j starts at 0 and only ever increments, so the
        // lower bound is proven without stating 0 <= j.
        assert!(!ir.contains("icmp uge"), "{ir}");
        // Constant, counter-modulo and mask indices are proven;
        // oversized variants keep the guard.
        for (source, proven) in [
            ("ਕੰਮ f() -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਖਾਨੇ[7]; }", true),
            ("ਕੰਮ f() -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਖਾਨੇ[1024]; }", false),
            ("ਕੰਮ f(x: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਖਾਨੇ[x & 1023]; }", true),
            ("ਕੰਮ f(x: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਖਾਨੇ[x & 1024]; }", false),
            (
                "ਕੰਮ f() -> ਪੂਰਨ੩੨ { ਬਦਲ j = 0; ਬਦਲ ਕੁੱਲ = 0;\n\
                 ਜਦਤੱਕ 0 <= j && j < 4096 { ਕੁੱਲ = ਕੁੱਲ + ਖਾਨੇ[j % 1024]; j = j + 1; }\n\
                 ਵਾਪਸ ਕੁੱਲ; }",
                true,
            ),
            (
                "ਕੰਮ f() -> ਪੂਰਨ੩੨ { ਬਦਲ j = 0; ਬਦਲ ਕੁੱਲ = 0;\n\
                 ਜਦਤੱਕ 0 <= j && j < 4096 { ਕੁੱਲ = ਕੁੱਲ + ਖਾਨੇ[j % 2048]; j = j + 1; }\n\
                 ਵਾਪਸ ਕੁੱਲ; }",
                false,
            ),
            // Modulo without the non-negative counter proof: a
            // negative remainder is possible, guard stays.
            ("ਕੰਮ f(x: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਖਾਨੇ[x % 1024]; }", false),
        ] {
            let module = parse_module(&format!(
                "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਖਾਨੇ: [ਪੂਰਨ੩੨; 1024];\n{source}"
            ))
            .unwrap();
            let ir = emit_module(
                &module.functions,
                &module.storage,
                &module.structs,
                &module.enums,
                None,
                &[],
            )
            .unwrap();
            assert_eq!(!ir.contains("icmp uge"), proven, "{source}\n{ir}");
        }
    }

    #[test]
    fn c16_nonneg_offset_and_subtract_proofs() {
        let emit_src = |body: &str| {
            let module = parse_module(&format!(
                "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਖਾਨੇ: [ਪੂਰਨ੩੨; 1024];\n{body}"
            ))
            .unwrap();
            emit_module(
                &module.functions,
                &module.storage,
                &module.structs,
                &module.enums,
                None,
                &[],
            )
            .unwrap()
        };
        // Offset index j + 24 (bound 1000, 1000 + 24 <= 1024):
        // no bounds guard and no checked add for the offset.
        let ir = emit_src(
            "ਕੰਮ f() -> ਪੂਰਨ੩੨ { ਬਦਲ j = 0; ਬਦਲ ਕੁੱਲ = 0; \
             ਜਦਤੱਕ j < 1000 { ਕੁੱਲ = ਕੁੱਲ + ਖਾਨੇ[j + 24]; j = j + 1; } ਵਾਪਸ ਕੁੱਲ; }",
        );
        assert!(!ir.contains("icmp uge"), "{ir}");
        assert!(ir.contains("add nsw i32"), "{ir}");
        // Oversized offset keeps the guard.
        let ir = emit_src(
            "ਕੰਮ f() -> ਪੂਰਨ੩੨ { ਬਦਲ j = 0; ਬਦਲ ਕੁੱਲ = 0; \
             ਜਦਤੱਕ j < 1000 { ਕੁੱਲ = ਕੁੱਲ + ਖਾਨੇ[j + 25]; j = j + 1; } ਵਾਪਸ ਕੁੱਲ; }",
        );
        assert!(ir.contains("icmp uge"), "{ir}");
        // Mask + counter fits (511 + 512 <= 1024); oversized not.
        let ir = emit_src(
            "ਕੰਮ f(x: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਬਦਲ j = 0; ਬਦਲ ਕੁੱਲ = 0; \
             ਜਦਤੱਕ j < 512 { ਕੁੱਲ = ਕੁੱਲ + ਖਾਨੇ[(x & 511) + j]; j = j + 1; } ਵਾਪਸ ਕੁੱਲ; }",
        );
        assert!(!ir.contains("icmp uge"), "{ir}");
        let ir = emit_src(
            "ਕੰਮ f(x: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਬਦਲ j = 0; ਬਦਲ ਕੁੱਲ = 0; \
             ਜਦਤੱਕ j < 513 { ਕੁੱਲ = ਕੁੱਲ + ਖਾਨੇ[(x & 512) + j]; j = j + 1; } ਵਾਪਸ ਕੁੱਲ; }",
        );
        assert!(ir.contains("icmp uge"), "{ir}");
        // A second, non-increment write kills the non-negative
        // proof, so the guard returns.
        let ir = emit_src(
            "ਕੰਮ f() -> ਪੂਰਨ੩੨ { ਬਦਲ j = 0; ਬਦਲ ਕੁੱਲ = 0; \
             ਜਦਤੱਕ j < 1024 { ਕੁੱਲ = ਕੁੱਲ + ਖਾਨੇ[j]; j = j + 1; } j = 0 - 1; ਵਾਪਸ ਕੁੱਲ; }",
        );
        assert!(ir.contains("icmp uge"), "{ir}");
        // Subtraction accumulator: total subtracted 499500 fits.
        let fs = parse(
            "ਕੰਮ f() -> ਪੂਰਨ੩੨ { ਬਦਲ s = 100000000; ਬਦਲ i = 0; \
             ਜਦਤੱਕ i < 1000 { s = s - i; i = i + 1; } ਵਾਪਸ s; }",
        )
        .unwrap();
        let ir = emit(&fs, None).unwrap();
        assert!(!ir.contains("call { i32, i1 }"), "{ir}");
        assert!(ir.contains("sub nsw i32"), "{ir}");
        // Total subtracted (~5e9) leaves the i32 range: check stays.
        let fs = parse(
            "ਕੰਮ f() -> ਪੂਰਨ੩੨ { ਬਦਲ s = 10; ਬਦਲ i = 0; \
             ਜਦਤੱਕ i < 100000 { s = s - i; i = i + 1; } ਵਾਪਸ s; }",
        )
        .unwrap();
        let ir = emit(&fs, None).unwrap();
        assert!(ir.contains("call { i32, i1 } @llvm.ssub.with.overflow"), "{ir}");
        // Fixed-step subtraction on i64.
        let fs = parse(
            "ਕੰਮ f() -> ਪੂਰਨ੬੪ { ਬਦਲ s: ਪੂਰਨ੬੪ = 1000000000; ਬਦਲ i = 0; \
             ਜਦਤੱਕ i < 100000000 { s = s - 3; i = i + 1; } ਵਾਪਸ s; }",
        )
        .unwrap();
        let ir = emit(&fs, None).unwrap();
        assert!(!ir.contains("call { i64, i1 }"), "{ir}");
        assert!(ir.contains("sub nsw i64"), "{ir}");
    }

    #[test]
    fn c16_step_and_decrement_counter_proofs() {
        let emit_src = |body: &str| {
            let module = parse_module(&format!(
                "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਖਾਨੇ: [ਪੂਰਨ੩੨; 1024];\n{body}"
            ))
            .unwrap();
            emit_module(
                &module.functions,
                &module.storage,
                &module.structs,
                &module.enums,
                None,
                &[],
            )
            .unwrap()
        };
        // Step 4 forward + decrement reverse: no bounds guard,
        // no checked step; only the accumulator adds stay checked.
        let ir = emit_src(
            "ਕੰਮ f() -> ਪੂਰਨ੩੨ { ਬਦਲ j = 0; ਬਦਲ ਕੁੱਲ = 0; \
             ਜਦਤੱਕ j < 1024 { ਕੁੱਲ = ਕੁੱਲ + ਖਾਨੇ[j]; j = j + 4; } \
             ਬਦਲ k = 1023; \
             ਜਦਤੱਕ k >= 0 { ਕੁੱਲ = ਕੁੱਲ + ਖਾਨੇ[k]; k = k - 1; } ਵਾਪਸ ਕੁੱਲ; }",
        );
        assert!(!ir.contains("icmp uge"), "{ir}");
        assert!(ir.contains("add i32"), "{ir}");
        assert!(ir.contains("sub i32"), "{ir}");
        assert_eq!(ir.matches("call { i32, i1 }").count(), 2, "{ir}");
        // Decrement init beyond the storage: guard stays.
        let ir = emit_src(
            "ਕੰਮ f() -> ਪੂਰਨ੩੨ { ਬਦਲ k = 2000; ਬਦਲ ਕੁੱਲ = 0; \
             ਜਦਤੱਕ k >= 0 { ਕੁੱਲ = ਕੁੱਲ + ਖਾਨੇ[k]; k = k - 1; } ਵਾਪਸ ਕੁੱਲ; }",
        );
        assert!(ir.contains("icmp uge"), "{ir}");
        // A non-decrement write kills the reverse proof.
        let ir = emit_src(
            "ਕੰਮ f() -> ਪੂਰਨ੩੨ { ਬਦਲ k = 1023; ਬਦਲ ਕੁੱਲ = 0; \
             ਜਦਤੱਕ k >= 0 { ਕੁੱਲ = ਕੁੱਲ + ਖਾਨੇ[k]; k = k - 1; } k = 5; ਵਾਪਸ ਕੁੱਲ; }",
        );
        assert!(ir.contains("icmp uge"), "{ir}");
        // Step that can overflow at the bound: checked add stays.
        let fs = parse(
            "ਕੰਮ f() -> ਪੂਰਨ੩੨ { ਬਦਲ i = 0; \
             ਜਦਤੱਕ i < 2147483647 { i = i + 4; } ਵਾਪਸ i; }",
        )
        .unwrap();
        let ir = emit(&fs, None).unwrap();
        assert!(ir.contains("call { i32, i1 }"), "{ir}");
        // Step that fits exactly: no checked add.
        let fs = parse(
            "ਕੰਮ f() -> ਪੂਰਨ੩੨ { ਬਦਲ i = 0; \
             ਜਦਤੱਕ i < 2147483644 { i = i + 4; } ਵਾਪਸ i; }",
        )
        .unwrap();
        let ir = emit(&fs, None).unwrap();
        assert!(!ir.contains("call { i32, i1 }"), "{ir}");
    }

    fn loop_storage_is_reserved_once() {
        let fs = parse("ਕੰਮ f(x: ਤਰਕ) { ਜਦਤੱਕ x { ਰੱਖ y = x; ਜੇ y { ਰੋਕ; } ਜਾਰੀ; } }").unwrap();
        let ir = emit(&fs, None).unwrap();
        let (entry, rest) = ir.split_once("br label").unwrap();
        assert_eq!(entry.matches("alloca").count(), 2);
        assert!(!rest.contains("alloca"));
        assert_eq!(rest.matches("ret void").count(), 1);
    }

    #[test]
    fn allocation_failure_is_explicit_option_tag() {
        // v0.4-17: one malloc, null/zero -> ਕੁਝਨਹੀਂ tag via
        // branchless select; free is one native call. A program
        // without ਯਾਦਵੰਡ declares no allocator (v0.4-18).
        let m = crate::parser::parse_module(
            "ਕੰਮ f(n: ਕੁਦਰਤੀਆਕਾਰ) -> ਪੂਰਨ੩੨ {
                 ਰੱਖ r: ਚੋਣਵਾਂ<*ਬਦਲ ਕੁਦਰਤੀ੮> = ਯਾਦਵੰਡ(n);
                 ਮਿਲਾਨ r {
                     ਕੁਝ(p) => { ਅਸੁਰੱਖਿਅਤ { *p = 42; ਯਾਦਛੱਡੋ(p); } ਵਾਪਸ 42; }
                     ਕੁਝਨਹੀਂ => { ਵਾਪਸ 0; }
                 }
             }",
        )
        .unwrap();
        let ir = emit_module(&m.functions, &m.storage, &m.structs, &m.enums, None, &[]).unwrap();
        assert!(ir.contains("declare ptr @malloc(i64)"), "{ir}");
        assert!(ir.contains("declare void @free(ptr)"), "{ir}");
        assert!(ir.contains("phi %nirmal_enum_"), "{ir}");
        assert!(ir.contains("ptrtoint ptr"), "{ir}");
        assert!(ir.contains("inttoptr i64"), "{ir}");
        let plain = emit(&parse("ਕੰਮ f() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 42; }").unwrap(), None).unwrap();
        assert!(!plain.contains("malloc"), "{plain}");
    }

    #[test]
    fn v01238_pointer_cast_lowering() {
        // v0.12-38: *ਬਦਲ ਕੁਦਰਤੀ੮ -> *ਬਦਲ ਬਿੰਦੂ is a no-op
        // retag (plain ptr), address bits round-trip through
        // ptrtoint/inttoptr, cast back feeds ਯਾਦਛੱਡੋ.
        let m = crate::parser::parse_module(
            "ਬਣਤਰ ਬਿੰਦੂ { x: ਪੂਰਨ੩੨, y: ਪੂਰਨ੩੨ }
             ਕੰਮ f(n: ਕੁਦਰਤੀਆਕਾਰ) -> ਪੂਰਨ੩੨ {
                 ਰੱਖ r: ਚੋਣਵਾਂ<*ਬਦਲ ਕੁਦਰਤੀ੮> = ਯਾਦਵੰਡ(n);
                 ਮਿਲਾਨ r {
                     ਕੁਝ(p) => {
                         ਅਸੁਰੱਖਿਅਤ {
                             ਰੱਖ q: *ਬਦਲ ਬਿੰਦੂ = ਜਾਂਚਬਦਲੀ(p);
                             *q = ਬਿੰਦੂ { x: 40, y: 2 };
                             ਰੱਖ bits: ਕੁਦਰਤੀਆਕਾਰ = ਜਾਂਚਬਦਲੀ(q);
                             ਰੱਖ back: *ਬਦਲ ਬਿੰਦੂ = ਜਾਂਚਬਦਲੀ(bits);
                             ਰੱਖ v = *back;
                             ਰੱਖ raw: *ਬਦਲ ਕੁਦਰਤੀ੮ = ਜਾਂਚਬਦਲੀ(back);
                             ਯਾਦਛੱਡੋ(raw);
                             ਵਾਪਸ v.x + v.y;
                         }
                     }
                     ਕੁਝਨਹੀਂ => { ਵਾਪਸ 0; }
                 }
             }",
        )
        .unwrap();
        let ir = emit_module(&m.functions, &m.storage, &m.structs, &m.enums, None, &[]).unwrap();
        assert!(ir.contains("ptrtoint ptr"), "{ir}");
        assert!(ir.contains("inttoptr i64"), "{ir}");
        assert!(ir.contains("call void @free(ptr"), "{ir}");
        // Whole-value struct store through the cast pointer.
        assert!(ir.contains("%nirmal_struct_0 = type { i32, i32 }"), "{ir}");
    }

    #[test]
    fn nested_short_circuit_keeps_checked_rhs_in_its_own_block() {
        let fs = parse(
            "ਕੰਮ f(x: ਪੂਰਨ32) -> ਤਰਕ {
            ਵਾਪਸ x == 0 || (x != 1 && -2147483648 % x < x * 2);
        }",
        )
        .unwrap();
        let ir = emit(&fs, None).unwrap();
        assert_eq!(ir.matches("phi i1").count(), 2);
        assert!(ir.find("label %trap").unwrap() < ir.find("srem i32").unwrap());
        assert!(ir.contains("call { i32, i1 } @llvm.smul.with.overflow.i32"));
        assert!(ir.contains("call void @llvm.trap()"));
    }

    #[test]
    fn v01239_closure_pair_ir() {
        // Pair construction + indirect call capture-first,
        // i32 and ਲਿਖਤ captures; no allocation.
        let module = parse_module(
            "ਕੰਮ ਜੋੜੋ(x: ਪੂਰਨ੩੨, y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x + y; } \
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ x = 20; \
             ਰੱਖ c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ [x: ਪੂਰਨ੩੨] (y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x + y; }; \
             ਰੱਖ d: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ(ਜੋੜੋ, 20); \
             ਰੱਖ s = \"ਪੰਜਾਬੀ\"; \
             ਰੱਖ e: ਬੰਦਕੰਮ<ਲਿਖਤ>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ [s: ਲਿਖਤ] (y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਲੰਬਾਈ(s) + y; }; \
             ਜੇ c(2) != 22 { ਵਾਪਸ 1; } ਜੇ e(24) != 42 { ਵਾਪਸ 2; } \
             ਵਾਪਸ d(22); }",
        )
        .unwrap();
        let ir = emit_module(
            &module.functions,
            &module.storage,
            &module.structs,
            &module.enums,
            Some("ਮੁੱਖ"),
            &[],
        )
        .unwrap();
        assert!(ir.contains("insertvalue { ptr, i32 } zeroinitializer, ptr @"), "{ir}");
        assert!(ir.contains("insertvalue { ptr, %text } zeroinitializer, ptr @"), "{ir}");
        assert!(ir.contains("load { ptr, i32 }, ptr"), "{ir}");
        assert!(ir.contains("extractvalue { ptr, i32 }"), "{ir}");
        assert!(ir.contains("extractvalue { ptr, %text }"), "{ir}");
        assert!(!ir.contains("malloc"), "{ir}");
    }

    #[test]
    fn v01242_closure_triple_ir() {
        // Triple construction + indirect call captures
        // first in order, all four ਪੂਰਨ੩੨/ਲਿਖਤ
        // combinations; no allocation.
        let module = parse_module(
            "ਕੰਮ ਜੋੜੋ(x: ਪੂਰਨ੩੨, z: ਪੂਰਨ੩੨, y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x + z + y; } \
             ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ x = 20; ਬਦਲ z = 1; \
             ਰੱਖ a: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨, ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ [x: ਪੂਰਨ੩੨, z: ਪੂਰਨ੩੨] (y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x + z + y; }; \
             ਰੱਖ b: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨, ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ(ਜੋੜੋ, 20, 1); \
             ਰੱਖ s = \"ਪੰਜਾਬੀ\"; ਰੱਖ t = \"ਅ\"; \
             ਰੱਖ c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨, ਲਿਖਤ>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ [x: ਪੂਰਨ੩੨, s: ਲਿਖਤ] (y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਲੰਬਾਈ(s) + y; }; \
             ਰੱਖ d: ਬੰਦਕੰਮ<ਲਿਖਤ, ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ [s: ਲਿਖਤ, z: ਪੂਰਨ੩੨] (y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਲੰਬਾਈ(s) + z + y; }; \
             ਰੱਖ e: ਬੰਦਕੰਮ<ਲਿਖਤ, ਲਿਖਤ>() -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ [s: ਲਿਖਤ, t: ਲਿਖਤ] () -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਲੰਬਾਈ(s) + ਲੰਬਾਈ(t); }; \
             ਜੇ a(21) != 42 { ਵਾਪਸ 1; } ਜੇ c(24) != 42 { ਵਾਪਸ 2; } \
             ਜੇ d(23) != 42 { ਵਾਪਸ 3; } ਜੇ e() != 21 { ਵਾਪਸ 4; } \
             ਵਾਪਸ b(21); }",
        )
        .unwrap();
        let ir = emit_module(
            &module.functions,
            &module.storage,
            &module.structs,
            &module.enums,
            Some("ਮੁੱਖ"),
            &[],
        )
        .unwrap();
        for triple in [
            "{ ptr, i32, i32 }",
            "{ ptr, i32, %text }",
            "{ ptr, %text, i32 }",
            "{ ptr, %text, %text }",
        ] {
            assert!(
                ir.contains(&format!("insertvalue {triple} zeroinitializer, ptr @")),
                "{triple} missing in {ir}"
            );
            assert!(ir.contains(&format!("load {triple}, ptr")), "{ir}");
            assert!(ir.contains(&format!("extractvalue {triple}")), "{ir}");
        }
        // Second capture is inserted/extracted at index 2.
        assert!(ir.contains(", 2"), "{ir}");
        assert!(!ir.contains("malloc"), "{ir}");
    }
}
