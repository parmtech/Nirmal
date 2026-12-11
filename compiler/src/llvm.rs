// SPDX-License-Identifier: Apache-2.0
//! LLVM lowering for the checked Nirmal subset. Symbol names are derived
//! from source order, so source identifiers never become LLVM syntax.
use crate::check::{builtin, check_module, entry_index, Builtin};
use crate::parser::{Expr, Function, Stmt, Storage, Ty};
use std::collections::{HashMap, HashSet};
use std::fmt::{self, Write};

const PRELUDE: &str = r#"target triple = "x86_64-unknown-linux-gnu"

%text = type { ptr, i32 }

declare void @llvm.trap()
declare { i32, i1 } @llvm.sadd.with.overflow.i32(i32, i32)
declare { i32, i1 } @llvm.ssub.with.overflow.i32(i32, i32)
declare { i32, i1 } @llvm.smul.with.overflow.i32(i32, i32)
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

#[derive(Default)]
struct TextSupport<'a> {
    literals: HashMap<&'a str, usize>,
    compare: bool,
    write: bool,
    read: bool,
}

/// Emit a freestanding module with an optional exported i32 entry point.
pub fn emit(functions: &[Function], entry: Option<&str>) -> Result<String, String> {
    emit_with_export(functions, entry, None)
}

/// Optional restricted C ABI for one i32 -> i32 callback. Only a validated
/// ASCII suffix reaches LLVM syntax. Source identifiers never enter the IR.
pub fn emit_with_export(
    functions: &[Function],
    entry: Option<&str>,
    export: Option<(&str, &str)>,
) -> Result<String, String> {
    emit_module(functions, &[], entry, export.as_slice())
}

/// Storage is module-private and zeroed once. The embedding system must
/// serialize every call, including callbacks entered from native code.
pub fn emit_module(
    functions: &[Function],
    storage: &[Storage],
    entry: Option<&str>,
    exports: &[(&str, &str)],
) -> Result<String, String> {
    check_module(functions, storage)?;
    let signatures: Signatures = functions
        .iter()
        .enumerate()
        .map(|(i, f)| (f.name.as_str(), (i, f.result)))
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
        let &(index, _) = signatures
            .get(name)
            .ok_or_else(|| format!("unknown export function '{name}'"))?;
        let f = &functions[index];
        if f.result != Ty::I32 || !matches!(f.params.as_slice(), [(_, Ty::I32)]) {
            return Err(format!(
                "export '{name}' requires one ਪੂਰਨ੩੨ parameter and a ਪੂਰਨ੩੨ result"
            ));
        }
        callbacks.push((index, alias));
    }
    let entry = entry.map(|name| entry_index(functions, name)).transpose()?;
    let mut ir = PRELUDE.to_owned();
    let mut arrays = Arrays::new();
    for (id, item) in storage.iter().enumerate() {
        let len = item.len;
        arrays.insert(item.name.as_str(), (id, len));
        writeln!(
            ir,
            "@state_{id} = internal global [{len} x i32] zeroinitializer, align 4"
        )
        .unwrap();
    }
    let mut texts = TextSupport::default();
    for (id, f) in functions.iter().enumerate() {
        Lowering::new(&signatures, &arrays, &mut texts).function(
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
    if texts.compare {
        ir.push_str(TEXT_EQ);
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
            "  %result = call i32 @nirmal_fn_{id}()\n  ret i32 %result\n}}"
        )
        .unwrap();
    }
    for (id, alias) in callbacks {
        writeln!(
            ir,
            "\ndefine i32 @nirmal_export_{alias}(i32 %arg) noredzone nounwind {{"
        )
        .unwrap();
        writeln!(
            ir,
            "  %result = call i32 @nirmal_fn_{id}(i32 %arg)\n  ret i32 %result\n}}"
        )
        .unwrap();
    }
    Ok(ir)
}

fn ty(t: Ty) -> &'static str {
    match t {
        Ty::I32 => "i32",
        Ty::Bool => "i1",
        Ty::Unit => "void",
        Ty::Text => "%text",
    }
}

struct Value(Ty, String);

impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {}", ty(self.0), self.1)
    }
}

type Signatures<'a> = HashMap<&'a str, (usize, Ty)>;
type Arrays<'a> = HashMap<&'a str, (usize, usize)>; // symbol index, size in i32 cells
type LoopTargets = Option<(usize, usize)>; // condition, exit

struct Lowering<'a, 'pool> {
    signatures: &'a Signatures<'a>,
    arrays: &'a Arrays<'a>,
    texts: &'pool mut TextSupport<'a>,
    locals: HashMap<&'a str, (Ty, usize)>,
    allocas: String,
    body: String,
    next: usize,
    current: usize,
    needs_trap: bool,
}

impl<'a, 'pool> Lowering<'a, 'pool> {
    fn new(
        signatures: &'a Signatures<'a>,
        arrays: &'a Arrays<'a>,
        texts: &'pool mut TextSupport<'a>,
    ) -> Self {
        Self {
            signatures,
            arrays,
            texts,
            locals: HashMap::new(),
            allocas: String::new(),
            body: String::new(),
            next: 1,
            current: 0,
            needs_trap: false,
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

    fn function(mut self, id: usize, f: &'a Function, ir: &mut String, internal: bool) {
        let linkage = if internal { "internal " } else { "" };
        let mut args = Vec::new();
        for (i, (name, kind)) in f.params.iter().enumerate() {
            let arg = Value(*kind, format!("%arg{i}"));
            args.push(arg.to_string());
            self.bind(name, arg);
        }
        writeln!(
            ir,
            "\ndefine {linkage}{} @nirmal_fn_{id}({}) noredzone nounwind {{\nbb0:",
            ty(f.result),
            args.join(", ")
        )
        .unwrap();
        if self.block(&f.body, None) {
            debug_assert_eq!(f.result, Ty::Unit);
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

    fn bind(&mut self, name: &'a str, value: Value) {
        // Reserve every slot once on entry, even for declarations inside loops.
        // The initializer still runs at the source declaration on every pass.
        let id = self.id();
        self.locals.insert(name, (value.0, id));
        writeln!(self.allocas, "  %slot{id} = alloca {}", ty(value.0)).unwrap();
        self.line(format!("store {value}, ptr %slot{id}"));
    }

    /// True iff control can continue into the next statement.
    fn block(&mut self, stmts: &'a [Stmt], targets: LoopTargets) -> bool {
        let mut falls_through = true;
        let mut declared = Vec::new();
        for stmt in stmts {
            match stmt {
                Stmt::Bind(_, name, _, expr) => {
                    let value = self.expr(expr);
                    self.bind(name, value);
                    declared.push(name.as_str());
                }
                Stmt::Store(name, index, rhs) => {
                    // Index first and exactly once, even for effectful calls.
                    let address = self.address(name, index);
                    let value = self.expr(rhs);
                    self.line(format!("store {value}, ptr {address}, align 4"));
                }
                Stmt::Assign(name, expr) => {
                    let value = self.expr(expr);
                    let (_, id) = self.locals[name.as_str()];
                    self.line(format!("store {value}, ptr %slot{id}"));
                }
                Stmt::Eval(expr) => {
                    self.expr(expr);
                }
                Stmt::Return(value) => {
                    if let Some(expr) = value {
                        let value = self.expr(expr);
                        self.line(format!("ret {value}"));
                    } else {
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
                Stmt::While(cond, body) => {
                    let (head, run, exit) = (self.id(), self.id(), self.id());
                    self.line(format!("br label %bb{head}"));
                    self.label(head);
                    let value = self.expr(cond);
                    self.line(format!("br {value}, label %bb{run}, label %bb{exit}"));
                    self.label(run);
                    if self.block(body, Some((head, exit))) {
                        self.line(format!("br label %bb{head}"));
                    }
                    self.label(exit);
                }
                Stmt::Break | Stmt::Continue => {
                    let (head, exit) = targets.expect("checked loop control");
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
        for name in declared {
            self.locals.remove(name);
        }
        falls_through
    }

    fn address(&mut self, name: &str, index: &'a Expr) -> String {
        let (id, len) = self.arrays[name];
        let value = self.expr(index);
        // One unsigned test catches both negative and oversized i32 indices.
        // Only form the inbounds pointer in the validated successor block.
        let invalid = self.temp(format!("icmp uge {value}, {len}"));
        self.trap_if(invalid);
        self.temp(format!(
            "getelementptr inbounds [{len} x i32], ptr @state_{id}, i32 0, {value}"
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

    fn expr(&mut self, expr: &'a Expr) -> Value {
        match expr {
            Expr::Bool(b) => Value(Ty::Bool, b.to_string()),
            Expr::Int(n) => Value(Ty::I32, n.to_string()),
            Expr::Text(text) => self.literal(text),
            Expr::Index(name, index) => {
                let address = self.address(name, index);
                Value(
                    Ty::I32,
                    self.temp(format!("load i32, ptr {address}, align 4")),
                )
            }
            Expr::Name(name) => {
                let (kind, id) = self.locals[name.as_str()];
                Value(kind, self.temp(format!("load {}, ptr %slot{id}", ty(kind))))
            }
            Expr::Call(name, args) => {
                let values: Vec<_> = args.iter().map(|arg| self.expr(arg)).collect();
                let types: Vec<_> = values.iter().map(|v| v.0).collect();
                if let Some(op) = builtin(name, &types, self.signatures.contains_key(name.as_str()))
                {
                    return self.text_call(op, &values);
                }
                let (index, result) = self.signatures[name.as_str()];
                let params: Vec<_> = values.iter().map(ToString::to_string).collect();
                let call = format!(
                    "call {} @nirmal_fn_{index}({})",
                    ty(result),
                    params.join(", ")
                );
                if result == Ty::Unit {
                    self.line(call);
                    Value(Ty::Unit, String::new())
                } else {
                    Value(result, self.temp(call))
                }
            }
            Expr::Unary(op, inner) => {
                // The positive magnitude is outside i32 for the minimum literal.
                if op == "-" && matches!(inner.as_ref(), Expr::Int(2147483648)) {
                    return Value(Ty::I32, i32::MIN.to_string());
                }
                let value = self.expr(inner);
                match op.as_str() {
                    "!" => Value(Ty::Bool, self.temp(format!("xor {value}, true"))),
                    "-" => self.checked("ssub", Value(Ty::I32, "0".into()), value),
                    _ => unreachable!("checked unary operator"),
                }
            }
            Expr::Binary(op, left, right) => {
                let lhs = self.expr(left);
                if op == "&&" || op == "||" {
                    return self.logical(op == "&&", lhs, right);
                }
                let rhs = self.expr(right);
                if lhs.0 == Ty::Text {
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
                match op.as_str() {
                    "+" => self.checked("sadd", lhs, rhs),
                    "-" => self.checked("ssub", lhs, rhs),
                    "*" => self.checked("smul", lhs, rhs),
                    "/" | "%" => self.divide(op == "%", lhs, rhs),
                    op => {
                        let pred = match op {
                            "==" => "eq",
                            "!=" => "ne",
                            "<" => "slt",
                            "<=" => "sle",
                            ">" => "sgt",
                            ">=" => "sge",
                            _ => unreachable!("checked binary operator"),
                        };
                        Value(Ty::Bool, self.temp(format!("icmp {pred} {lhs}, {}", rhs.1)))
                    }
                }
            }
        }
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

    fn checked(&mut self, op: &str, lhs: Value, rhs: Value) -> Value {
        let pair = self.temp(format!(
            "call {{ i32, i1 }} @llvm.{op}.with.overflow.i32({lhs}, {rhs})"
        ));
        let overflow = self.temp(format!("extractvalue {{ i32, i1 }} {pair}, 1"));
        self.trap_if(overflow);
        Value(
            Ty::I32,
            self.temp(format!("extractvalue {{ i32, i1 }} {pair}, 0")),
        )
    }

    fn divide(&mut self, remainder: bool, lhs: Value, rhs: Value) -> Value {
        // Branch before sdiv/srem so neither operation can execute on invalid input.
        let zero = self.temp(format!("icmp eq {rhs}, 0"));
        let min = self.temp(format!("icmp eq {lhs}, -2147483648"));
        let neg_one = self.temp(format!("icmp eq {rhs}, -1"));
        let overflow = self.temp(format!("and i1 {min}, {neg_one}"));
        let invalid = self.temp(format!("or i1 {zero}, {overflow}"));
        self.trap_if(invalid);
        let op = if remainder { "srem" } else { "sdiv" };
        Value(Ty::I32, self.temp(format!("{op} {lhs}, {}", rhs.1)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parser::parse;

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
        assert!(hosted.contains("call i32 @nirmal_fn_1()"));
    }

    #[test]
    fn loop_storage_is_reserved_once() {
        let fs = parse("ਕੰਮ f(x: ਤਰਕ) { ਜਦਤੱਕ x { ਰੱਖ y = x; ਜੇ y { ਰੋਕ; } ਜਾਰੀ; } }").unwrap();
        let ir = emit(&fs, None).unwrap();
        let (entry, rest) = ir.split_once("br label").unwrap();
        assert_eq!(entry.matches("alloca").count(), 2);
        assert!(!rest.contains("alloca"));
        assert_eq!(rest.matches("ret void").count(), 1);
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
}
