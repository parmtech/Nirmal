#!/usr/bin/env python3
# SPDX-License-Identifier: Apache-2.0
"""Nirmal source frontend for the AArch64 backend (NIR-CODE-04).

Compiles actual .nirmal source files (mobile/mobile.nirmal first)
into the typed integer IR that aarch64_codegen.py turns into AArch64
machine code. This closes the gap AARCH64.md listed: "mobile.nirmal
cannot yet be compiled into the .so, so the C shim is not retired."
The C NativeActivity shell now only does platform glue/rendering;
every lifecycle/queue/touch/sensor decision in the payload APK is
made by machine code compiled from mobile.nirmal by this frontend.

Supported subset (fail-closed: anything else is an error with
file:line, never a guess):
  * ਮੋਡੀਊਲ / ਵਰਤ declarations
  * ਅਸੁਰੱਖਿਅਤ ਬਦਲ globals: fixed i32 arrays [ਪੂਰਨ੩੨; N], zero-init
  * [ਜਨਤਕ] ਕੰਮ functions, ਪੂਰਨ੩੨ / ਤਰਕ params and result, <= 8 params
  * ਰੱਖ / ਬਦਲ locals, assignment, global-array index read/write
  * ਜੇ / ਨਹੀਂਤਾਂ, ਜਦਤੱਕ, ਵਾਪਸ (function must end in ਵਾਪਸ)
  * integer literals (ASCII or Gurmukhi digits), ਸੱਚ / ਝੂਠ
  * + - * / % (checked division traps in codegen), comparisons,
    short-circuit && / ||, unary ! and -, calls (same-module or
    module::name), parentheses
All values are i32: arithmetic results are sign-extended from the
low 32 bits (wrap). Host Nirmal traps on i32 overflow instead;
mobile.nirmal's guards make overflow unreachable (queue counts are
bounded, ਡੀਪੀ range-checks before multiplying, ਹੱਦਠੀਕ subtracts only
after the short-circuit bound check), and the boundary cases from
mobile_test.nirmal are executed against the generated code in
test_mobile_payload.py. Global index bounds are likewise the
source program's contract; no bounds trap is inserted in this slice.

Export naming: Punjabi public names are mapped to stable ASCII
symbols through an explicit map supplied by the caller. A public
function missing from the map is an error when require_mapped is
set (the payload build), so a new mobile.nirmal function can never
silently vanish from the .so.

This is a prototype frontend in compiler/cross/ (the established
precedent), to be ported into the pure-Nirmal driver/emitter path;
it is not a claim that the whole language compiles to AArch64.
"""
import re

KEYWORDS = {
    "ਮੋਡੀਊਲ", "ਵਰਤ", "ਅਸੁਰੱਖਿਅਤ", "ਬਦਲ", "ਰੱਖ", "ਜਨਤਕ", "ਕੰਮ",
    "ਜੇ", "ਨਹੀਂਤਾਂ", "ਜਦਤੱਕ", "ਵਾਪਸ", "ਸੱਚ", "ਝੂਠ",
}
TYPES = {"ਪੂਰਨ੩੨": "i32", "ਤਰਕ": "i32"}  # bool is 0/1 in an i32 slot
GURMUKHI_DIGITS = str.maketrans("੦੧੨੩੪੫੬੭੮੯", "0123456789")

_TOKEN_RE = re.compile(r"""
    (?P<ws>\s+)
  | (?P<comment>//[^\n]*)
  | (?P<op>->|::|==|!=|<=|>=|&&|\|\||[(){}[\];,:+\-*/%<>=!])
  | (?P<word>[^\s(){}[\];,:+\-*/%<>=!&|]+)
""", re.VERBOSE)


class FrontendError(ValueError):
    pass


def _tokenize(source, filename):
    tokens, pos, line = [], 0, 1
    while pos < len(source):
        m = _TOKEN_RE.match(source, pos)
        if not m:
            raise FrontendError(
                f"{filename}:{line}: unexpected character "
                f"{source[pos]!r}")
        text = m.group()
        if m.lastgroup == "op":
            tokens.append((text, line))
        elif m.lastgroup == "word":
            tokens.append((text, line))
        line += text.count("\n")
        pos = m.end()
    tokens.append(("<eof>", line))
    return tokens


class _Parser:
    def __init__(self, source, filename):
        self.tokens = _tokenize(source, filename)
        self.i = 0
        self.filename = filename

    def peek(self):
        return self.tokens[self.i][0]

    def line(self):
        return self.tokens[self.i][1]

    def next(self):
        tok = self.tokens[self.i]
        self.i += 1
        return tok[0]

    def expect(self, want):
        got, line = self.tokens[self.i]
        if got != want:
            raise FrontendError(
                f"{self.filename}:{line}: expected {want!r}, got {got!r}")
        self.i += 1

    def ident(self, what="name"):
        got, line = self.tokens[self.i]
        if got in KEYWORDS or got in TYPES or got == "<eof>" or \
                re.fullmatch(r"[0-9੦-੯]+", got):
            raise FrontendError(
                f"{self.filename}:{line}: expected {what}, got {got!r}")
        self.i += 1
        return got

    # ---------------------------------------------------------- file
    def parse_file(self):
        module, uses, globals_, functions = None, [], [], []
        while self.peek() != "<eof>":
            tok = self.peek()
            if tok == "ਮੋਡੀਊਲ":
                self.next()
                if module is not None:
                    raise FrontendError(
                        f"{self.filename}:{self.line()}: second ਮੋਡੀਊਲ")
                module = self.ident("module name")
                self.expect(";")
            elif tok == "ਵਰਤ":
                self.next()
                uses.append(self.ident("module name"))
                self.expect(";")
            elif tok == "ਅਸੁਰੱਖਿਅਤ":
                globals_.append(self.parse_global())
            elif tok in ("ਜਨਤਕ", "ਕੰਮ"):
                functions.append(self.parse_function())
            else:
                raise FrontendError(
                    f"{self.filename}:{self.line()}: unsupported "
                    f"top-level {tok!r}")
        if module is None:
            raise FrontendError(f"{self.filename}: missing ਮੋਡੀਊਲ")
        return {"module": module, "uses": uses, "globals": globals_,
                "functions": functions, "filename": self.filename}

    def parse_global(self):
        self.expect("ਅਸੁਰੱਖਿਅਤ")
        self.expect("ਬਦਲ")
        name = self.ident("global name")
        self.expect(":")
        self.expect("[")
        typ = self.next()
        if typ not in TYPES:
            raise FrontendError(
                f"{self.filename}:{self.line()}: unsupported global "
                f"type {typ!r}")
        self.expect(";")
        count = self.integer()
        if count <= 0:
            raise FrontendError(
                f"{self.filename}:{self.line()}: global size {count}")
        self.expect("]")
        self.expect(";")
        return (name, count)

    def integer(self):
        got, line = self.tokens[self.i]
        text = got.translate(GURMUKHI_DIGITS)
        if not re.fullmatch(r"[0-9]+", text):
            raise FrontendError(
                f"{self.filename}:{line}: expected integer, got {got!r}")
        self.i += 1
        return int(text)

    def parse_function(self):
        public = False
        if self.peek() == "ਜਨਤਕ":
            self.next()
            public = True
        self.expect("ਕੰਮ")
        name = self.ident("function name")
        self.expect("(")
        params = []
        if self.peek() != ")":
            while True:
                pname = self.ident("parameter name")
                self.expect(":")
                ptype = self.next()
                if ptype not in TYPES:
                    raise FrontendError(
                        f"{self.filename}:{self.line()}: unsupported "
                        f"parameter type {ptype!r}")
                params.append(pname)
                if self.peek() == ",":
                    self.next()
                    continue
                break
        self.expect(")")
        if len(params) > 8:
            raise FrontendError(
                f"{self.filename}:{self.line()}: {name} has "
                f"{len(params)} params, AAPCS64 slice allows 8")
        if len(set(params)) != len(params):
            raise FrontendError(
                f"{self.filename}:{self.line()}: duplicate parameter "
                f"in {name}")
        self.expect("->")
        rtype = self.next()
        if rtype not in TYPES:
            raise FrontendError(
                f"{self.filename}:{self.line()}: unsupported result "
                f"type {rtype!r}")
        body = self.parse_block()
        if not body or body[-1][0] != "return":
            raise FrontendError(
                f"{self.filename}:{self.line()}: {name} must end "
                f"in ਵਾਪਸ")
        return {"name": name, "public": public, "params": params,
                "body": body}

    def parse_block(self):
        self.expect("{")
        stmts = []
        while self.peek() != "}":
            if self.peek() == "<eof>":
                raise FrontendError(
                    f"{self.filename}:{self.line()}: unterminated block")
            stmts.append(self.parse_stmt())
        self.expect("}")
        return stmts

    def parse_stmt(self):
        tok = self.peek()
        if tok == "ਜੇ":
            self.next()
            cond = self.parse_expr()
            then = self.parse_block()
            otherwise = []
            if self.peek() == "ਨਹੀਂਤਾਂ":
                self.next()
                otherwise = self.parse_block()
            return ("if", cond, then, otherwise)
        if tok == "ਜਦਤੱਕ":
            self.next()
            cond = self.parse_expr()
            return ("while", cond, self.parse_block())
        if tok == "ਵਾਪਸ":
            self.next()
            value = self.parse_expr()
            self.expect(";")
            return ("return", value)
        if tok in ("ਰੱਖ", "ਬਦਲ"):
            self.next()
            name = self.ident("local name")
            self.expect("=")
            value = self.parse_expr()
            self.expect(";")
            return ("decl", name, value)
        # assignment or expression statement
        save = self.i
        if tok not in KEYWORDS and tok not in TYPES:
            name = self.next()
            if self.peek() == "=":
                self.next()
                value = self.parse_expr()
                self.expect(";")
                return ("assign", name, value)
            if self.peek() == "[":
                self.next()
                index = self.parse_expr()
                self.expect("]")
                if self.peek() == "=":
                    self.next()
                    value = self.parse_expr()
                    self.expect(";")
                    return ("index_assign", name, index, value)
            self.i = save
        value = self.parse_expr()
        self.expect(";")
        return ("expr_stmt", value)

    # ---------------------------------------------------------- expr
    def parse_expr(self):
        return self.parse_or()

    def parse_or(self):
        node = self.parse_and()
        while self.peek() == "||":
            self.next()
            node = ("or", node, self.parse_and())
        return node

    def parse_and(self):
        node = self.parse_cmp()
        while self.peek() == "&&":
            self.next()
            node = ("and", node, self.parse_cmp())
        return node

    def parse_cmp(self):
        node = self.parse_add()
        while self.peek() in ("==", "!=", "<", "<=", ">", ">="):
            op = self.next()
            node = ("cmp", op, node, self.parse_add())
        return node

    def parse_add(self):
        node = self.parse_mul()
        while self.peek() in ("+", "-"):
            op = self.next()
            node = ("bin", op, node, self.parse_mul())
        return node

    def parse_mul(self):
        node = self.parse_unary()
        while self.peek() in ("*", "/", "%"):
            op = self.next()
            node = ("bin", op, node, self.parse_unary())
        return node

    def parse_unary(self):
        if self.peek() in ("!", "-"):
            op = self.next()
            return ("unary", op, self.parse_unary())
        return self.parse_primary()

    def parse_primary(self):
        tok, line = self.tokens[self.i]
        if tok == "(":
            self.next()
            node = self.parse_expr()
            self.expect(")")
            return node
        if tok in ("ਸੱਚ", "ਝੂਠ"):
            self.next()
            return ("const", 1 if tok == "ਸੱਚ" else 0)
        text = tok.translate(GURMUKHI_DIGITS)
        if re.fullmatch(r"[0-9]+", text):
            self.next()
            value = int(text)
            if value > 2147483648:
                raise FrontendError(
                    f"{self.filename}:{line}: literal {value} out of "
                    f"i32 range")
            return ("const", value)
        name = self.ident()
        if self.peek() == "::":
            self.next()
            member = self.ident("member name")
            if self.peek() != "(":
                raise FrontendError(
                    f"{self.filename}:{self.line()}: only calls may "
                    f"use :: in this slice")
            return ("call", name, member, self.parse_args())
        if self.peek() == "(":
            return ("call", None, name, self.parse_args())
        if self.peek() == "[":
            self.next()
            index = self.parse_expr()
            self.expect("]")
            return ("index", name, index)
        return ("var", name)

    def parse_args(self):
        self.expect("(")
        args = []
        if self.peek() != ")":
            while True:
                args.append(self.parse_expr())
                if self.peek() == ",":
                    self.next()
                    continue
                break
        self.expect(")")
        return args


# -------------------------------------------------------------- lowering
_BIN_OPS = {"+": "add", "-": "sub", "*": "mul", "/": "sdiv", "%": "srem"}
_CMP_OPS = {"==": "eq", "!=": "ne", "<": "lt", "<=": "le",
            ">": "gt", ">=": "ge"}


class _Lower:
    def __init__(self, unit, signatures, final_names, globals_):
        self.module = unit["module"]
        self.filename = unit["filename"]
        self.signatures = signatures      # qualified -> param count
        self.final_names = final_names    # qualified -> IR name
        self.globals = globals_           # qualified -> count
        self.ops = []
        self.locals = set()
        self.temp = 0
        self.label = 0

    def fresh(self):
        self.temp += 1
        return f"\x00t{self.temp}"

    def fresh_label(self):
        self.label += 1
        return f"\x00L{self.label}"

    def error(self, msg):
        raise FrontendError(f"{self.filename} ({self.module}): {msg}")

    def const(self, value):
        dst = self.fresh()
        self.ops.append(("const", dst, value))
        self.ops.append(("sxtw", dst, dst))
        return dst

    def expr(self, node):
        tag = node[0]
        if tag == "const":
            return self.const(node[1])
        if tag == "var":
            if node[1] not in self.locals:
                self.error(f"unknown local {node[1]!r}")
            return node[1]
        if tag == "index":
            gname = f"{self.module}::{node[1]}"
            if gname not in self.globals:
                self.error(f"index of unknown global {node[1]!r}")
            index = self.expr(node[2])
            dst = self.fresh()
            self.ops.append(("gload", dst, gname, index))
            return dst
        if tag == "call":
            _, module, name, args = node
            qualified = f"{module or self.module}::{name}"
            if qualified not in self.signatures:
                self.error(f"call to unknown function {qualified!r}")
            if len(args) != self.signatures[qualified]:
                self.error(
                    f"{qualified} takes {self.signatures[qualified]} "
                    f"args, got {len(args)}")
            arg_locals = [self.expr(a) for a in args]
            dst = self.fresh()
            self.ops.append(("call", dst, self.final_names[qualified],
                             arg_locals))
            self.ops.append(("sxtw", dst, dst))
            return dst
        if tag == "unary":
            value = self.expr(node[2])
            dst = self.fresh()
            if node[1] == "!":
                self.ops.append(("cmp", dst, "eq", value, self.zero))
            else:
                self.ops.append(("bin", dst, "sub", self.zero, value))
                self.ops.append(("sxtw", dst, dst))
            return dst
        if tag == "bin":
            left = self.expr(node[2])
            right = self.expr(node[3])
            dst = self.fresh()
            self.ops.append(("bin", dst, _BIN_OPS[node[1]], left, right))
            self.ops.append(("sxtw", dst, dst))
            return dst
        if tag == "cmp":
            left = self.expr(node[2])
            right = self.expr(node[3])
            dst = self.fresh()
            self.ops.append(("cmp", dst, _CMP_OPS[node[1]], left, right))
            return dst
        if tag in ("and", "or"):
            # short-circuit: RHS code is skipped when LHS decides
            dst = self.fresh()
            self.ops.append(("const", dst, 1 if tag == "or" else 0))
            end = self.fresh_label()
            left = self.expr(node[1])
            decide = "ne" if tag == "or" else "eq"
            self.ops.append(("branch_if", decide, left, self.zero, end))
            right = self.expr(node[2])
            self.ops.append(("cmp", dst, "ne", right, self.zero))
            self.ops.append(("label", end))
            return dst
        self.error(f"unsupported expression {tag!r}")

    def block(self, stmts):
        for stmt in stmts:
            self.stmt(stmt)

    def stmt(self, stmt):
        tag = stmt[0]
        if tag == "decl":
            if stmt[1] in self.locals:
                self.error(f"duplicate local {stmt[1]!r}")
            value = self.expr(stmt[2])
            self.locals.add(stmt[1])
            self.ops.append(("copy", stmt[1], value))
        elif tag == "assign":
            if stmt[1] not in self.locals:
                self.error(f"assign to unknown local {stmt[1]!r}")
            value = self.expr(stmt[2])
            self.ops.append(("copy", stmt[1], value))
        elif tag == "index_assign":
            gname = f"{self.module}::{stmt[1]}"
            if gname not in self.globals:
                self.error(f"index-assign to unknown global {stmt[1]!r}")
            index = self.expr(stmt[2])
            value = self.expr(stmt[3])
            self.ops.append(("gstore", gname, index, value))
        elif tag == "return":
            self.ops.append(("ret", self.expr(stmt[1])))
        elif tag == "expr_stmt":
            self.expr(stmt[1])
        elif tag == "if":
            cond = self.expr(stmt[1])
            else_label = self.fresh_label()
            end_label = self.fresh_label()
            self.ops.append(("branch_if", "eq", cond, self.zero,
                             else_label))
            self.block(stmt[2])
            self.ops.append(("goto", end_label))
            self.ops.append(("label", else_label))
            self.block(stmt[3])
            self.ops.append(("label", end_label))
        elif tag == "while":
            top = self.fresh_label()
            end = self.fresh_label()
            self.ops.append(("label", top))
            cond = self.expr(stmt[1])
            self.ops.append(("branch_if", "eq", cond, self.zero, end))
            self.block(stmt[2])
            self.ops.append(("goto", top))
            self.ops.append(("label", end))
        else:
            self.error(f"unsupported statement {tag!r}")

    def function(self, fn):
        self.ops = []
        self.locals = set(fn["params"])
        for i, pname in enumerate(fn["params"]):
            self.ops.append(("param", pname, i))
        self.zero = self.fresh()
        self.ops.append(("const", self.zero, 0))
        self.block(fn["body"])
        return self.ops


def compile_sources(sources, export_map=None, require_mapped=False):
    """Compile [(filename, source_text), ...] to codegen IR.

    Returns (functions, globals) for aarch64_codegen.compile_program_ex.
    export_map keys are "module::name" or bare "name"; values are the
    ASCII symbol names. Public functions in the map are exported
    under the mapped name; with require_mapped, a public function
    missing from the map is an error."""
    export_map = export_map or {}
    units = [_Parser(text, name).parse_file() for name, text in sources]
    globals_ = {}
    signatures = {}
    final_names = {}
    exported = {}
    for unit in units:
        for gname, count in unit["globals"]:
            qualified = f"{unit['module']}::{gname}"
            if qualified in globals_:
                raise FrontendError(f"duplicate global {qualified!r}")
            globals_[qualified] = count
        for fn in unit["functions"]:
            qualified = f"{unit['module']}::{fn['name']}"
            if qualified in signatures:
                raise FrontendError(f"duplicate function {qualified!r}")
            signatures[qualified] = len(fn["params"])
            symbol = export_map.get(qualified) or \
                export_map.get(fn["name"])
            if fn["public"] and symbol:
                if symbol in exported:
                    raise FrontendError(
                        f"export symbol {symbol!r} used by both "
                        f"{exported[symbol]!r} and {qualified!r}")
                exported[symbol] = qualified
                final_names[qualified] = symbol
            elif fn["public"] and require_mapped:
                raise FrontendError(
                    f"public function {qualified!r} has no export "
                    f"symbol in the map")
            else:
                final_names[qualified] = qualified
    functions = []
    for unit in units:
        lower = _Lower(unit, signatures, final_names, globals_)
        for fn in unit["functions"]:
            qualified = f"{unit['module']}::{fn['name']}"
            functions.append({
                "name": final_names[qualified],
                "export": final_names[qualified] in exported,
                "params": ["i32"] * len(fn["params"]),
                "result": "i32",
                "body": lower.function(fn),
            })
    return functions, globals_


# Stable ASCII symbols for the mobile public functions compiled
# into the Android payload: mobile.nirmal (queue/lifecycle/sensor),
# hello.nirmal (tap logic ported from hello_core.h) and
# shell.nirmal (NativeActivity decisions ported from the C shells).
# The Nirmal payload shell (mobile/android/arm64_activity.nirmal)
# imports these from libnirmal_mobile.so.
MOBILE_EXPORTS = {
    "ਮੋਬਾਈਲ::ਕਤਾਰਸਮਰੱਥਾ": "nirmal_mobile_queue_capacity",
    "ਮੋਬਾਈਲ::ਘਟਨਾਗਿਣਤੀ": "nirmal_mobile_event_count",
    "ਮੋਬਾਈਲ::ਛੱਡੀਗਿਣਤੀ": "nirmal_mobile_dropped_count",
    "ਮੋਬਾਈਲ::ਹਾਲਤਲਓ": "nirmal_mobile_lifecycle_state",
    "ਮੋਬਾਈਲ::ਸਾਫ਼ਕਰੋ": "nirmal_mobile_reset",
    "ਮੋਬਾਈਲ::ਘਟਨਾਪਾਓ": "nirmal_mobile_push_event",
    "ਮੋਬਾਈਲ::ਝਾਤ": "nirmal_mobile_peek",
    "ਮੋਬਾਈਲ::ਸਿਰਛੱਡੋ": "nirmal_mobile_pop_head",
    "ਮੋਬਾਈਲ::ਹਾਲਤਬਦਲੋ": "nirmal_mobile_lifecycle_to",
    "ਮੋਬਾਈਲ::ਛੂਹ": "nirmal_mobile_touch",
    "ਮੋਬਾਈਲ::ਸੈਂਸਰਠੀਕ": "nirmal_mobile_sensor_valid",
    "ਮੋਬਾਈਲ::ਸੈਂਸਰਪਾਓ": "nirmal_mobile_push_sensor",
    "ਮੋਬਾਈਲ::ਸਕਰੀਨਠੀਕ": "nirmal_mobile_screen_valid",
    "ਮੋਬਾਈਲ::ਡੀਪੀ": "nirmal_mobile_dp",
    "ਮੋਬਾਈਲ::ਹੱਦਠੀਕ": "nirmal_mobile_bounds_valid",
    "ਮੋਬਾਈਲ::ਆਖਰੀਸੈਂਸਰਸਮਾਂ": "nirmal_mobile_last_sensor_ms",
    "ਮੋਬਾਈਲ::ਸੈਂਸਰਪਾਓਸਮਾਂ": "nirmal_mobile_push_sensor_timed",
    "ਮੋਬਾਈਲ::ਕੁੰਜੀਪਾਓ": "nirmal_mobile_push_key",
    "ਮੋਬਾਈਲਸਤਿ::ਸਾਫ਼ਕਰੋ": "nirmal_hello_reset",
    "ਮੋਬਾਈਲਸਤਿ::ਹਾਲਤਲਓ": "nirmal_hello_lifecycle_state",
    "ਮੋਬਾਈਲਸਤਿ::ਛੂਹਗਿਣਤੀ": "nirmal_hello_taps",
    "ਮੋਬਾਈਲਸਤਿ::ਰੱਦਛੂਹ": "nirmal_hello_rejected_taps",
    "ਮੋਬਾਈਲਸਤਿ::ਹਾਲਤਬਦਲੋ": "nirmal_hello_lifecycle_to",
    "ਮੋਬਾਈਲਸਤਿ::ਛੂਹੋ": "nirmal_hello_tap",
    "ਮੋਬਾਈਲਸਤਿ::ਰੰਗ": "nirmal_hello_color_rgba",
    "ਮੋਬਾਈਲਸਤਿ::ਪੱਟੀਆਂ": "nirmal_hello_bars",
    "ਮੋਬਾਈਲਸ਼ੈੱਲ::ਸਾਫ਼ਕਰੋ": "nirmal_shell_reset",
    "ਮੋਬਾਈਲਸ਼ੈੱਲ::ਵਿੰਡੋਹੈ": "nirmal_shell_has_window",
    "ਮੋਬਾਈਲਸ਼ੈੱਲ::ਇਨਪੁੱਟਹੈ": "nirmal_shell_has_input",
    "ਮੋਬਾਈਲਸ਼ੈੱਲ::ਮੁੜਬਣਾਉਣਾ": "nirmal_shell_redraw_pending",
    "ਮੋਬਾਈਲਸ਼ੈੱਲ::ਖ਼ਤਮਮੰਗਿਆ": "nirmal_shell_finish_requested",
    "ਮੋਬਾਈਲਸ਼ੈੱਲ::ਸਫ਼ਾਈਗਿਣਤੀ": "nirmal_shell_cleanup_count",
    "ਮੋਬਾਈਲਸ਼ੈੱਲ::ਬਣਾਇਆ": "nirmal_shell_on_create",
    "ਮੋਬਾਈਲਸ਼ੈੱਲ::ਹਾਲਤਬਦਲੋ": "nirmal_shell_lifecycle_to",
    "ਮੋਬਾਈਲਸ਼ੈੱਲ::ਵਿੰਡੋਬਣੀ": "nirmal_shell_window_created",
    "ਮੋਬਾਈਲਸ਼ੈੱਲ::ਮੁੜਬਣਾਓਮੰਗ": "nirmal_shell_redraw_needed",
    "ਮੋਬਾਈਲਸ਼ੈੱਲ::ਵਿੰਡੋਗਈ": "nirmal_shell_window_destroyed",
    "ਮੋਬਾਈਲਸ਼ੈੱਲ::ਇਨਪੁੱਟਬਣਿਆ": "nirmal_shell_input_created",
    "ਮੋਬਾਈਲਸ਼ੈੱਲ::ਇਨਪੁੱਟਗਿਆ": "nirmal_shell_input_destroyed",
    "ਮੋਬਾਈਲਸ਼ੈੱਲ::ਫਰੇਮਠੀਕ": "nirmal_shell_frame_valid",
    "ਮੋਬਾਈਲਸ਼ੈੱਲ::ਫਰੇਮਭੇਜਿਆ": "nirmal_shell_frame_posted",
    "ਮੋਬਾਈਲਸ਼ੈੱਲ::ਛੂਹਘਟਨਾ": "nirmal_shell_motion",
    "ਮੋਬਾਈਲਸ਼ੈੱਲ::ਕੁੰਜੀਘਟਨਾ": "nirmal_shell_key",
    "ਮੋਬਾਈਲਸ਼ੈੱਲ::ਕਾਲਸ਼ੁਰੂ": "nirmal_shell_cb_start",
    "ਮੋਬਾਈਲਸ਼ੈੱਲ::ਕਾਲਜਾਰੀ": "nirmal_shell_cb_resume",
    "ਮੋਬਾਈਲਸ਼ੈੱਲ::ਕਾਲਰੋਕ": "nirmal_shell_cb_pause",
    "ਮੋਬਾਈਲਸ਼ੈੱਲ::ਕਾਲਬੰਦ": "nirmal_shell_cb_stop",
    "ਮੋਬਾਈਲਸ਼ੈੱਲ::ਕਾਲਮਿਟਾ": "nirmal_shell_cb_destroy",
    "ਮੋਬਾਈਲਸ਼ੈੱਲ::ਕਾਲਵਿੰਡੋਬਣੀ": "nirmal_shell_cb_window_created",
    "ਮੋਬਾਈਲਸ਼ੈੱਲ::ਕਾਲਮੁੜਬਣਾਓ": "nirmal_shell_cb_redraw",
    "ਮੋਬਾਈਲਸ਼ੈੱਲ::ਕਾਲਵਿੰਡੋਗਈ": "nirmal_shell_cb_window_destroyed",
    "ਮੋਬਾਈਲਸ਼ੈੱਲ::ਕਾਲਇਨਪੁੱਟਬਣਿਆ": "nirmal_shell_cb_input_created",
    "ਮੋਬਾਈਲਸ਼ੈੱਲ::ਕਾਲਇਨਪੁੱਟਗਿਆ": "nirmal_shell_cb_input_destroyed",
}

# NativeActivity callback-table slot order (public NDK
# ANativeActivityCallbacks layout). None = null slot the glue
# leaves unset (save-state, focus, content-rect, config, low-mem).
CALLBACK_TABLE = [
    "nirmal_shell_cb_start", "nirmal_shell_cb_resume", None,
    "nirmal_shell_cb_pause", "nirmal_shell_cb_stop",
    "nirmal_shell_cb_destroy", None,
    "nirmal_shell_cb_window_created", "nirmal_shell_cb_redraw",
    "nirmal_shell_cb_redraw", "nirmal_shell_cb_window_destroyed",
    "nirmal_shell_cb_input_created",
    "nirmal_shell_cb_input_destroyed", None, None, None,
]
