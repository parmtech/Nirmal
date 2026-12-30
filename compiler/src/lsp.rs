// SPDX-License-Identifier: Apache-2.0
//! LSP slices 1+2+3+4+5+6 (docs/TOOLING.md): stdio JSON-RPC,
//! hand-written, zero dependencies (`compiler/Cargo.toml` stays
//! empty). Slice 1: `initialize`/`initialized`,
//! `shutdown`/`exit`, and full-sync
//! `textDocument/didOpen`/`didChange`/`didClose` answered with
//! `textDocument/publishDiagnostics`. Slice 2 adds
//! `textDocument/hover`, `textDocument/definition` and
//! `textDocument/completion` for the single open document, and
//! only those three are advertised beyond slice 1. Slice 3
//! extends hover/definition (not completion) across files: an
//! identifier with no declaration in the open document resolves
//! to a top-level declaration in a sibling `.nirmal` file in
//! the same directory as the open document's `file://` URI,
//! read from disk at request time (see `sibling_files` for the
//! caps and fail-closed rules). Slice 4 extends
//! hover/definition (still not completion) to member and
//! qualified names: a struct field after `.` when the
//! receiver's struct type is lexically determinable (type
//! annotation, struct-literal or call-return inference, a copy
//! or field chain), an enum variant `ਚੋਣ::ਰੂਪ` (including
//! generic `ਚੋਣ<ਕਿਸਮ>::ਰੂਪ`), and a qualified
//! `ਮੋਡੀਊਲ::ਨਾਂ` / `ਮੋਡੀਊਲ::ਚੋਣ::ਰੂਪ` name in the open
//! document's own module or an imported (`ਵਰਤ`) sibling
//! module, with private functions and missing imports failing
//! closed. Slice 5 extends completion (not hover/definition)
//! to the same member and qualified names: after `.` the
//! fields of the receiver's lexically determinable struct
//! type, and after `::` the variants of an enum
//! (`ਚੋਣ::ਰੂਪ`, `ਚੋਣ<ਕਿਸਮ>::ਰੂਪ`, `ਮੋਡੀਊਲ::ਚੋਣ::ਰੂਪ`) or
//! the items of the own or an imported sibling module
//! (public items only across a module boundary, plus
//! `ਬਾਹਰੀ` interface names when the defining file is not a
//! sibling), prefix-filtered like slice 2 completion and
//! failing closed to an empty list on an unknown, ambiguous
//! or private target. Ordinary (non-member) completion stays
//! single-document. Slice 6 adds `textDocument/documentSymbol`
//! (flat SymbolInformation outline: top-level declarations plus
//! struct fields / enum variants with `containerName`; locals
//! and parameters are not outline symbols) and
//! `textDocument/references` (same open document only, for a
//! declaration in that document; member, qualified and
//! cross-file targets answer `null`, never a partial list
//! presented as complete). Declaration lookup is lexical (the AST
//! carries no declaration spans): it finds top-level
//! functions/structs/enums/storage plus `ਰੱਖ`/`ਬਦਲ` bindings
//! and parameters of the enclosing function, declared before
//! the cursor, and the fields/variants inside struct/enum
//! declaration bodies. It does not resolve subdirectories,
//! `ਮਿਲਾਨ` arm bindings/variants, built-in `ਨਤੀਜਾ`/`ਚੋਣਵਾਂ`
//! variants (no source declaration), or a field whose receiver
//! type cannot be determined lexically; ambiguous or unknown
//! member/qualified names answer `null`, never a guess. A
//! document that does not lex yields no declarations
//! (hover/definition `null`, ordinary completion keywords
//! only, member completion empty).
//!
//! The check itself is the existing one, exactly as the CLI
//! `check` path runs it for one document: `parser::parse_module`,
//! `modules::link` when the file declares/imports a module, the
//! shared-storage `--single-core` gate (there is no LSP flag for
//! it, so it is reported just as `nirmal check` reports it), then
//! `check::check_module`. One document only: other files of a
//! multi-file program are not loaded, so a module program can
//! show a missing-import diagnostic here that a whole-program
//! `check` would not. The Punjabi message and stable code come
//! from `crate::diagnostic`, the same table the CLI prints.
//! Positions are UTF-16 code units (the LSP default), converted
//! from the byte span in the diagnostic; an error with no byte
//! span anchors at 0:0 rather than inventing a location.
//!
//! Fail closed: malformed framing (missing/duplicate/invalid
//! `Content-Length`, oversized or truncated body) makes `serve`
//! return `Err` instead of guessing a resync point. A
//! well-framed body that is not valid JSON gets a JSON-RPC
//! parse error (`-32700`, id null) and the server keeps serving.
//! An unknown request method gets `-32601`; unknown
//! notifications (e.g. `$/cancelRequest`) are ignored, per LSP.
use crate::diagnostic::{is_combining, Diagnostic};
use crate::{check, lex, lint, modules, normalize_name, parser, Kind, Token};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::io::{BufRead, Read, Write};
use std::path::{Path, PathBuf};

/// Largest accepted message body. A source document bigger than
/// this is refused, never truncated into a guessed parse.
const MAX_MESSAGE: usize = 64 * 1024 * 1024;
/// Deepest accepted JSON nesting; deeper input is malformed for
/// our purposes, not a stack-overflow invitation.
const MAX_DEPTH: usize = 128;
/// Slice 3+4+5 caps: at most this many sibling `.nirmal` files are
/// scanned for one hover/definition/member-completion request (in sorted filename
/// order), and a sibling larger than this is skipped unread.
/// Both caps fail closed: a declaration beyond them answers
/// `null`, never a partial guess.
const MAX_SIBLING_FILES: usize = 128;
const MAX_SIBLING_BYTES: usize = 1024 * 1024;

// ------------------------------------------------------------------
// Minimal JSON value: enough for JSON-RPC, nothing more. Numbers
// keep their raw text so a request id echoes back byte-exact.
// ------------------------------------------------------------------
#[derive(Debug, Clone, PartialEq)]
enum Json {
    Null,
    Bool(bool),
    Num(String),
    Str(String),
    Arr(Vec<Json>),
    Obj(Vec<(String, Json)>),
}

impl Json {
    fn get(&self, key: &str) -> Option<&Json> {
        match self {
            Json::Obj(pairs) => pairs
                .iter()
                .rev()
                .find(|(name, _)| name == key)
                .map(|(_, value)| value),
            _ => None,
        }
    }

    fn as_str(&self) -> Option<&str> {
        match self {
            Json::Str(text) => Some(text),
            _ => None,
        }
    }

    fn as_arr(&self) -> Option<&[Json]> {
        match self {
            Json::Arr(items) => Some(items),
            _ => None,
        }
    }

    fn render(&self) -> String {
        let mut out = String::new();
        self.write(&mut out);
        out
    }

    fn write(&self, out: &mut String) {
        match self {
            Json::Null => out.push_str("null"),
            Json::Bool(true) => out.push_str("true"),
            Json::Bool(false) => out.push_str("false"),
            Json::Num(raw) => out.push_str(raw),
            Json::Str(text) => escape(text, out),
            Json::Arr(items) => {
                out.push('[');
                for (i, item) in items.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    item.write(out);
                }
                out.push(']');
            }
            Json::Obj(pairs) => {
                out.push('{');
                for (i, (name, value)) in pairs.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    escape(name, out);
                    out.push(':');
                    value.write(out);
                }
                out.push('}');
            }
        }
    }
}

/// JSON string escaping. Gurmukhi (and every other non-control
/// character) passes through as UTF-8, which is valid JSON and
/// keeps Punjabi messages readable in a protocol log.
fn escape(text: &str, out: &mut String) {
    out.push('"');
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{08}' => out.push_str("\\b"),
            '\u{0c}' => out.push_str("\\f"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
}

fn obj(pairs: Vec<(&str, Json)>) -> Json {
    Json::Obj(
        pairs
            .into_iter()
            .map(|(name, value)| (name.to_owned(), value))
            .collect(),
    )
}

fn text(value: &str) -> Json {
    Json::Str(value.to_owned())
}

fn count(value: usize) -> Json {
    Json::Num(value.to_string())
}

// ------------------------------------------------------------------
// JSON parser: strict grammar, no trailing content, no unescaped
// control characters, \u escapes with surrogate pairs (a lone
// surrogate is an error, never a replacement character).
// ------------------------------------------------------------------
struct Parser {
    chars: Vec<char>,
    pos: usize,
}

fn parse_json(body: &str) -> Result<Json, ()> {
    let mut parser = Parser {
        chars: body.chars().collect(),
        pos: 0,
    };
    let value = parser.value(0)?;
    parser.ws();
    if parser.pos == parser.chars.len() {
        Ok(value)
    } else {
        Err(())
    }
}

impl Parser {
    fn peek(&self) -> Option<char> {
        self.chars.get(self.pos).copied()
    }

    fn bump(&mut self) -> Option<char> {
        let c = self.peek()?;
        self.pos += 1;
        Some(c)
    }

    fn ws(&mut self) {
        while matches!(self.peek(), Some(' ' | '\t' | '\n' | '\r')) {
            self.pos += 1;
        }
    }

    fn value(&mut self, depth: usize) -> Result<Json, ()> {
        if depth > MAX_DEPTH {
            return Err(());
        }
        self.ws();
        match self.bump() {
            Some('{') => {
                let mut pairs = Vec::new();
                self.ws();
                if self.peek() == Some('}') {
                    self.pos += 1;
                    return Ok(Json::Obj(pairs));
                }
                loop {
                    self.ws();
                    if self.bump() != Some('"') {
                        return Err(());
                    }
                    let name = self.string()?;
                    self.ws();
                    if self.bump() != Some(':') {
                        return Err(());
                    }
                    let value = self.value(depth + 1)?;
                    pairs.push((name, value));
                    self.ws();
                    match self.bump() {
                        Some(',') => continue,
                        Some('}') => return Ok(Json::Obj(pairs)),
                        _ => return Err(()),
                    }
                }
            }
            Some('[') => {
                let mut items = Vec::new();
                self.ws();
                if self.peek() == Some(']') {
                    self.pos += 1;
                    return Ok(Json::Arr(items));
                }
                loop {
                    items.push(self.value(depth + 1)?);
                    self.ws();
                    match self.bump() {
                        Some(',') => continue,
                        Some(']') => return Ok(Json::Arr(items)),
                        _ => return Err(()),
                    }
                }
            }
            Some('"') => Ok(Json::Str(self.string()?)),
            Some('t') => self.literal("rue", Json::Bool(true)),
            Some('f') => self.literal("alse", Json::Bool(false)),
            Some('n') => self.literal("ull", Json::Null),
            Some(c) if c == '-' || c.is_ascii_digit() => self.number(c),
            _ => Err(()),
        }
    }

    fn literal(&mut self, rest: &str, value: Json) -> Result<Json, ()> {
        for expected in rest.chars() {
            if self.bump() != Some(expected) {
                return Err(());
            }
        }
        Ok(value)
    }

    fn number(&mut self, first: char) -> Result<Json, ()> {
        let mut raw = String::new();
        raw.push(first);
        while let Some(c) = self.peek() {
            if c.is_ascii_digit() || matches!(c, '.' | 'e' | 'E' | '+' | '-') {
                raw.push(c);
                self.pos += 1;
            } else {
                break;
            }
        }
        if valid_number(&raw) {
            Ok(Json::Num(raw))
        } else {
            Err(())
        }
    }

    /// String body after the opening quote has been consumed.
    fn string(&mut self) -> Result<String, ()> {
        let mut out = String::new();
        loop {
            match self.bump() {
                None => return Err(()),
                Some('"') => return Ok(out),
                Some('\\') => match self.bump() {
                    Some('"') => out.push('"'),
                    Some('\\') => out.push('\\'),
                    Some('/') => out.push('/'),
                    Some('b') => out.push('\u{08}'),
                    Some('f') => out.push('\u{0c}'),
                    Some('n') => out.push('\n'),
                    Some('r') => out.push('\r'),
                    Some('t') => out.push('\t'),
                    Some('u') => {
                        let hi = self.hex4()?;
                        if (0xD800..0xDC00).contains(&hi) {
                            // High surrogate: only a following
                            // \uDC00-\uDFFF completes the scalar.
                            if self.bump() != Some('\\') || self.bump() != Some('u') {
                                return Err(());
                            }
                            let lo = self.hex4()?;
                            if !(0xDC00..0xE000).contains(&lo) {
                                return Err(());
                            }
                            let scalar = 0x10000 + ((hi - 0xD800) << 10) + (lo - 0xDC00);
                            out.push(char::from_u32(scalar).ok_or(())?);
                        } else if (0xDC00..0xE000).contains(&hi) {
                            return Err(());
                        } else {
                            out.push(char::from_u32(hi).ok_or(())?);
                        }
                    }
                    _ => return Err(()),
                },
                Some(c) if (c as u32) < 0x20 => return Err(()),
                Some(c) => out.push(c),
            }
        }
    }

    fn hex4(&mut self) -> Result<u32, ()> {
        let mut value = 0_u32;
        for _ in 0..4 {
            let digit = self.bump().and_then(|c| c.to_digit(16)).ok_or(())?;
            value = value * 16 + digit;
        }
        Ok(value)
    }
}

/// JSON number grammar: `-?(0|[1-9][0-9]*)(\.[0-9]+)?([eE][+-]?[0-9]+)?`
fn valid_number(raw: &str) -> bool {
    let bytes = raw.as_bytes();
    let mut i = 0;
    if i < bytes.len() && bytes[i] == b'-' {
        i += 1;
    }
    if i >= bytes.len() {
        return false;
    }
    if bytes[i] == b'0' {
        i += 1;
    } else if bytes[i].is_ascii_digit() {
        while i < bytes.len() && bytes[i].is_ascii_digit() {
            i += 1;
        }
    } else {
        return false;
    }
    if i < bytes.len() && bytes[i] == b'.' {
        i += 1;
        if i >= bytes.len() || !bytes[i].is_ascii_digit() {
            return false;
        }
        while i < bytes.len() && bytes[i].is_ascii_digit() {
            i += 1;
        }
    }
    if i < bytes.len() && (bytes[i] == b'e' || bytes[i] == b'E') {
        i += 1;
        if i < bytes.len() && (bytes[i] == b'+' || bytes[i] == b'-') {
            i += 1;
        }
        if i >= bytes.len() || !bytes[i].is_ascii_digit() {
            return false;
        }
        while i < bytes.len() && bytes[i].is_ascii_digit() {
            i += 1;
        }
    }
    i == bytes.len()
}

// ------------------------------------------------------------------
// Diagnostics: the CLI check pipeline for one document, rendered
// as LSP diagnostics (severity 1 = Error).
// ------------------------------------------------------------------
fn check_source(source: &str) -> Result<(), String> {
    let parsed = parser::parse_module(source)?;
    // Several files, or one file with imports, link as modules
    // (main.rs); here the one open document is all there is.
    let module = if !parsed.imports.is_empty() || parsed.name.is_some() || parsed.qualified_uses {
        modules::link(vec![parsed])?
    } else {
        parsed
    };
    if !module.storage.is_empty() && !check::module_is_threaded(&module.functions) {
        return Err("shared storage requires --single-core and serialized calls".into());
    }
    check::check_module(
        &module.functions,
        &module.storage,
        &module.structs,
        &module.enums,
    )
}

/// (line, start character, end character), 0-based, characters in
/// UTF-16 code units as LSP requires. The range underlines the
/// whole name/number token at the byte offset, like the CLI
/// caret; any other character gets a one-character range.
fn span(source: &str, byte: usize) -> (usize, usize, usize) {
    let byte = byte.min(source.len());
    let byte = (0..=byte)
        .rev()
        .find(|b| source.is_char_boundary(*b))
        .unwrap_or(0);
    let before = &source[..byte];
    let line = before.matches('\n').count();
    let line_start = before.rfind('\n').map_or(0, |i| i + 1);
    let character: usize = source[line_start..byte]
        .chars()
        .map(|c| c.len_utf16())
        .sum();
    let token: usize = source[byte..]
        .chars()
        .take_while(|c| c.is_alphanumeric() || *c == '_' || is_combining(*c))
        .map(|c| c.len_utf16())
        .sum();
    let width = if token > 0 {
        token
    } else {
        match source[byte..].chars().next() {
            Some('\n' | '\r') | None => 0,
            Some(c) => c.len_utf16(),
        }
    };
    (line, character, character + width)
}

fn diagnostic_json(source: &str, error: &str) -> Json {
    let diagnostic = Diagnostic::from_error(error);
    let (line, start, end) = match diagnostic.byte {
        Some(byte) => span(source, byte),
        None => (0, 0, 0),
    };
    let mut message = match diagnostic.code {
        Some(code) => format!("ਗ਼ਲਤੀ[{code}]: {}", diagnostic.message),
        None => format!("ਗ਼ਲਤੀ: {}", diagnostic.message),
    };
    if let Some(hint) = diagnostic.hint {
        message.push_str(&format!("\nਸੁਝਾਅ: {hint}"));
    }
    let mut pairs = vec![
        (
            "range",
            obj(vec![
                (
                    "start",
                    obj(vec![("line", count(line)), ("character", count(start))]),
                ),
                (
                    "end",
                    obj(vec![("line", count(line)), ("character", count(end))]),
                ),
            ]),
        ),
        ("severity", count(1)),
    ];
    if let Some(code) = diagnostic.code {
        pairs.push(("code", text(code)));
    }
    pairs.push(("source", text("nirmal")));
    pairs.push(("message", text(&message)));
    obj(pairs)
}

fn warning_json(source: &str, warning: &lint::Lint) -> Json {
    let (line, start, end) = span(source, warning.byte);
    obj(vec![
        (
            "range",
            obj(vec![
                (
                    "start",
                    obj(vec![("line", count(line)), ("character", count(start))]),
                ),
                (
                    "end",
                    obj(vec![("line", count(line)), ("character", count(end))]),
                ),
            ]),
        ),
        // Severity 2 = Warning: lint findings never block a build.
        ("severity", count(2)),
        ("code", text(warning.code)),
        ("source", text("nirmal-lint")),
        (
            "message",
            text(&format!(
                "ਚੇਤਾਵਨੀ[{}]: {}\nਸੁਝਾਅ: {}",
                warning.code, warning.message, warning.hint
            )),
        ),
    ])
}

fn publish(uri: &str, source: &str) -> String {
    // A document that checks clean still gets lint warnings
    // (W001-W003; W004 needs the whole program, which one open
    // document cannot prove). A broken document gets the error
    // only, never warnings about broken code.
    let diagnostics = match check_source(source) {
        Ok(()) => match parser::parse_module(source) {
            Ok(module) => lint::lint_module(&module, source, false, None)
                .iter()
                .map(|warning| warning_json(source, warning))
                .collect(),
            Err(_) => Vec::new(),
        },
        Err(error) => vec![diagnostic_json(source, &error)],
    };
    obj(vec![
        ("jsonrpc", text("2.0")),
        ("method", text("textDocument/publishDiagnostics")),
        (
            "params",
            obj(vec![
                ("uri", text(uri)),
                ("diagnostics", Json::Arr(diagnostics)),
            ]),
        ),
    ])
    .render()
}

fn publish_cleared(uri: &str) -> String {
    obj(vec![
        ("jsonrpc", text("2.0")),
        ("method", text("textDocument/publishDiagnostics")),
        (
            "params",
            obj(vec![
                ("uri", text(uri)),
                ("diagnostics", Json::Arr(Vec::new())),
            ]),
        ),
    ])
    .render()
}

// ------------------------------------------------------------------
// Slices 2+3+4+5: hover, definition, completion. Ordinary
// completion stays single-document; member completion after
// `.`/`::` (slice 5) and hover/definition fall back to
// sibling files and resolve field/variant/qualified names
// (resolver below).
// Positions arrive as (line, UTF-16 character); everything below
// converts to byte offsets first and fails closed (`None`) on a
// position outside the document or inside a surrogate pair.
// ------------------------------------------------------------------

/// Canonical keywords and type names offered by completion, with
/// the detail shown beside them. Dialect aliases are not offered;
/// the canonical spelling is the one completion should teach.
const KEYWORDS: &[(&str, &str)] = &[
    ("ਕੰਮ", "keyword"),
    ("ਰੱਖ", "keyword"),
    ("ਬਦਲ", "keyword"),
    ("ਜੇ", "keyword"),
    ("ਨਹੀਂਤਾਂ", "keyword"),
    ("ਜਦਤੱਕ", "keyword"),
    ("ਵਾਪਸ", "keyword"),
    ("ਰੋਕ", "keyword"),
    ("ਜਾਰੀ", "keyword"),
    ("ਸੱਚ", "keyword"),
    ("ਝੂਠ", "keyword"),
    ("ਬਣਤਰ", "keyword"),
    ("ਸੀਬਣਤਰ", "keyword"),
    ("ਚੋਣ", "keyword"),
    ("ਮਿਲਾਨ", "keyword"),
    ("ਮੋਡੀਊਲ", "keyword"),
    ("ਵਰਤ", "keyword"),
    ("ਜਨਤਕ", "keyword"),
    ("ਰੁਕਾਵਟ", "keyword"),
    ("ਸਫਾਈ", "keyword"),
    ("ਬਾਹਰੀ", "keyword"),
    ("ਅਸੁਰੱਖਿਅਤ", "keyword"),
    ("ਖਾਲੀਪਤਾ", "keyword"),
    ("ਪੂਰਨ੮", "type"),
    ("ਪੂਰਨ੧੬", "type"),
    ("ਪੂਰਨ੩੨", "type"),
    ("ਪੂਰਨ੬੪", "type"),
    ("ਕੁਦਰਤੀ੮", "type"),
    ("ਕੁਦਰਤੀ੧੬", "type"),
    ("ਕੁਦਰਤੀ੩੨", "type"),
    ("ਕੁਦਰਤੀ੬੪", "type"),
    ("ਪੂਰਨਆਕਾਰ", "type"),
    ("ਕੁਦਰਤੀਆਕਾਰ", "type"),
    ("ਦਸ਼ਮਲਵ੩੨", "type"),
    ("ਦਸ਼ਮਲਵ੬੪", "type"),
    ("ਅੱਖਰ", "type"),
    ("ਤਰਕ", "type"),
    ("ਲਿਖਤ", "type"),
    ("ਖਾਲੀ", "type"),
    ("ਕੰਮਪਤਾ", "type"),
];

fn is_keyword(word: &str) -> bool {
    KEYWORDS.iter().any(|(keyword, _)| *keyword == word)
        || matches!(
            word,
            "ਢਾਂਚਾ"
                | "ਸੀਢਾਂਚਾ"
                | "ਚੁਣਾਅ"
                | "ਚੁਣੋ"
                | "ਇਕਾਈ"
                | "ਲਿਆਓ"
                | "ਸਾਂਝਾ"
                | "ਵਿਘਨ"
                | "ਛੱਡੋ"
                | "ਬਾਹਰਲਾ"
        )
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DeclKind {
    Function,
    Struct,
    Enum,
    Storage,
    Local,
    Parameter,
}

impl DeclKind {
    /// LSP CompletionItemKind numbers.
    /// LSP SymbolKind numbers (slice 6 documentSymbol).
    fn symbol_kind(self) -> usize {
        match self {
            DeclKind::Function => 12,
            DeclKind::Struct => 23,
            DeclKind::Enum => 10,
            DeclKind::Storage | DeclKind::Local | DeclKind::Parameter => 13,
        }
    }
    fn completion_kind(self) -> usize {
        match self {
            DeclKind::Function => 3,
            DeclKind::Local | DeclKind::Parameter | DeclKind::Storage => 6,
            DeclKind::Enum => 13,
            DeclKind::Struct => 22,
        }
    }
}

/// A nominal type named in the source, for slice 4 field
/// resolution: `ਬਿੰਦੂ`, `ਡੱਬਾ<ਪੂਰਨ੩੨>` (type arguments are
/// not retained; the declaration's members are what hover and
/// definition need), or qualified `ਗਣਿਤ::ਬਿੰਦੂ`. Names are
/// normalized. References, raw pointers, arrays, function
/// pointers and scalar types are deliberately not `TypeRef`s:
/// field access on them is not a struct field access, so it
/// fails closed to `null` instead of guessing.
#[derive(Debug, Clone, PartialEq, Eq)]
struct TypeRef {
    module: Option<String>,
    name: String,
}

/// How a parameter/local binding's nominal type is known
/// lexically (slice 4). Anything else (a scalar expression, a
/// borrow, an index, an unknown call) records no source, so a
/// field access on the binding answers `null`.
#[derive(Debug, Clone, PartialEq, Eq)]
enum TypeSource {
    /// Type annotation, or a struct-literal / variant
    /// construction initializer.
    Direct(TypeRef),
    /// Initializer is a call (or variant construction) whose
    /// head is this possibly-qualified name; the callee's
    /// declared result type is the binding's type.
    Call(TypeRef),
    /// Initializer is exactly another binding's name.
    Copy(String),
    /// Initializer is a field chain on another source, e.g.
    /// `ਰੱਖ q = p.inner;`.
    Field(Box<TypeSource>, Vec<String>),
}

/// One declaration found by scanning the document's tokens.
#[derive(Debug, Clone)]
struct Decl {
    /// Normalized name (lexer spelling), for comparison.
    name: String,
    /// Name as written in the source, for completion labels.
    label: String,
    kind: DeclKind,
    name_start: usize,
    name_end: usize,
    /// Declaration line/signature, whitespace collapsed.
    signature: String,
    /// Byte range of the enclosing function (signature through
    /// body) for parameters and locals; `None` at top level.
    scope: Option<(usize, usize)>,
    /// Slice 4: exported from its module. Functions need
    /// `ਜਨਤਕ`/`ਸਾਂਝਾ`; struct/enum declarations have no
    /// visibility syntax and are exportable (the module linker
    /// treats nominal types as public, import still required).
    public: bool,
    /// Slice 4: for a `ਬਾਹਰੀ ਕੰਮ ਮੋਡੀਊਲ::ਨਾਂ(...);` interface
    /// declaration, the normalized module qualifier.
    qualifier: Option<String>,
    /// Slice 4: number of `<...>` type parameters declared.
    type_params: usize,
    /// Slice 4: a parameter/local binding's nominal type, when
    /// lexically determinable.
    type_source: Option<TypeSource>,
    /// Slice 4: a function's declared nominal result type, when
    /// it has one (`-> ਬਿੰਦੂ`, `-> ਗਣਿਤ::ਬਿੰਦੂ`, ...).
    result_type: Option<TypeRef>,
}

fn word_of(token: &Token) -> Option<&str> {
    match &token.kind {
        Kind::Word(word) => Some(word),
        _ => None,
    }
}

fn is_symbol(token: &Token, symbol: &str) -> bool {
    matches!(&token.kind, Kind::Symbol(text) if text == symbol)
}

/// Index of the token closing the bracket opened at `open`.
fn match_bracket(tokens: &[Token], open: usize, left: &str, right: &str) -> Option<usize> {
    let mut depth = 0_usize;
    for (i, token) in tokens.iter().enumerate().skip(open) {
        if is_symbol(token, left) {
            depth += 1;
        } else if is_symbol(token, right) {
            depth = depth.checked_sub(1)?;
            if depth == 0 {
                return Some(i);
            }
        }
    }
    None
}

/// Index of the token opening the bracket closed at `close`.
fn match_bracket_backward(
    tokens: &[Token],
    close: usize,
    left: &str,
    right: &str,
) -> Option<usize> {
    let mut depth = 0_usize;
    for i in (0..=close).rev() {
        if is_symbol(&tokens[i], right) {
            depth += 1;
        } else if is_symbol(&tokens[i], left) {
            depth = depth.checked_sub(1)?;
            if depth == 0 {
                return Some(i);
            }
        }
    }
    None
}

/// Angle-bracket depth change of a symbol token. `>>` closes
/// two generic argument lists at once; `->`/`=>` contain a `>`
/// that closes nothing.
fn angle_delta(symbol: &str) -> i64 {
    match symbol {
        "<" => 1,
        ">" => -1,
        ">>" => -2,
        _ => 0,
    }
}

/// Index of the token closing the `<` at `open`. A `>>` token
/// may close this list and an enclosing one together, so the
/// depth may overshoot below zero on the closing token.
fn angle_close(tokens: &[Token], open: usize) -> Option<usize> {
    if !is_symbol(tokens.get(open)?, "<") {
        return None;
    }
    let mut depth = 0_i64;
    for (i, token) in tokens.iter().enumerate().skip(open) {
        if let Kind::Symbol(symbol) = &token.kind {
            depth += angle_delta(symbol);
            if depth <= 0 {
                return Some(i);
            }
        }
    }
    None
}

/// Index of the `<` opening the generic list closed by the
/// `>`/`>>` token at `close`.
fn angle_open(tokens: &[Token], close: usize) -> Option<usize> {
    match &tokens.get(close)?.kind {
        Kind::Symbol(symbol) if matches!(symbol.as_str(), ">" | ">>") => {}
        _ => return None,
    }
    let mut depth = 0_i64;
    for i in (0..=close).rev() {
        if let Kind::Symbol(symbol) = &tokens[i].kind {
            depth -= angle_delta(symbol);
            if depth <= 0 {
                return Some(i);
            }
        }
    }
    None
}

/// Token ranges of the top-level comma segments in
/// `tokens[start..end]`: commas inside `()`, `[]`, `{}` or a
/// generic `<...>` do not split. Empty segments are kept so
/// callers can reject them rather than guess.
fn split_commas(tokens: &[Token], start: usize, end: usize) -> Vec<(usize, usize)> {
    let mut segments = Vec::new();
    let mut segment_start = start;
    let mut depth = 0_i64;
    for i in start..end.min(tokens.len()) {
        if let Kind::Symbol(symbol) = &tokens[i].kind {
            match symbol.as_str() {
                "(" | "[" | "{" => depth += 1,
                ")" | "]" | "}" => depth -= 1,
                _ => depth += angle_delta(symbol),
            }
            if symbol == "," && depth == 0 {
                segments.push((segment_start, i));
                segment_start = i + 1;
            }
        }
    }
    segments.push((segment_start, end));
    segments
}

/// Number of type arguments in the `<...>` list opened at
/// `open` and closed at `close`, or `None` for an empty or
/// malformed list.
fn type_arg_count(tokens: &[Token], open: usize, close: usize) -> Option<usize> {
    if close <= open + 1 {
        return None;
    }
    let segments = split_commas(tokens, open + 1, close);
    if segments.iter().any(|(start, end)| start >= end) {
        return None;
    }
    Some(segments.len())
}

/// (type-parameter count, first token after the parameter
/// list) for a declaration name at `name_idx`: `ਨਾਂ<T, U>` is
/// (2, after `>`), a plain name is (0, name_idx + 1). A
/// malformed list reports 0 parameters; a use written with
/// explicit type arguments then mismatches and fails closed.
fn generic_params_after(tokens: &[Token], name_idx: usize) -> (usize, usize) {
    let open = name_idx + 1;
    if tokens.get(open).is_some_and(|t| is_symbol(t, "<")) {
        if let Some(close) = angle_close(tokens, open) {
            if let Some(count) = type_arg_count(tokens, open, close) {
                return (count, close + 1);
            }
        }
    }
    (0, open)
}

/// A nominal type written in exactly `tokens[start..end]`:
/// `ਨਾਂ`, `ਨਾਂ<...>`, `ਮੋਡੀਊਲ::ਨਾਂ` or `ਮੋਡੀਊਲ::ਨਾਂ<...>`.
/// Anything else (scalar keyword, reference, array, function
/// pointer, longer expression) is `None`.
fn parse_type_ref(tokens: &[Token], start: usize, end: usize) -> Option<TypeRef> {
    if start >= end || end > tokens.len() {
        return None;
    }
    let first = word_of(&tokens[start])?;
    if is_keyword(first) {
        return None;
    }
    let first = normalize_name(first);
    if start + 1 == end {
        return Some(TypeRef {
            module: None,
            name: first,
        });
    }
    if is_symbol(&tokens[start + 1], "::") {
        let second = tokens.get(start + 2).and_then(word_of)?;
        if is_keyword(second) {
            return None;
        }
        let rest = start + 3;
        if rest == end
            || (is_symbol(&tokens[rest], "<") && angle_close(tokens, rest) == Some(end - 1))
        {
            return Some(TypeRef {
                module: Some(first),
                name: normalize_name(second),
            });
        }
        return None;
    }
    if is_symbol(&tokens[start + 1], "<") && angle_close(tokens, start + 1) == Some(end - 1) {
        return Some(TypeRef {
            module: None,
            name: first,
        });
    }
    None
}

/// A possibly-qualified, possibly-generic head starting at
/// `start` (`ਨਾਂ`, `ਨਾਂ<...>`, `ਮੋਡੀਊਲ::ਨਾਂ`,
/// `ਮੋਡੀਊਲ::ਨਾਂ<...>`), with the first token after it. The
/// caller decides from that token whether the head is a
/// struct construction (`{`), a call/variant (`(`), a variant
/// qualifier (`::`) or a type.
fn parse_head(tokens: &[Token], start: usize) -> Option<(TypeRef, usize)> {
    let first = word_of(tokens.get(start)?)?;
    if is_keyword(first) {
        return None;
    }
    let first = normalize_name(first);
    let (head, mut next) =
        if tokens.get(start + 1).is_some_and(|t| is_symbol(t, "::"))
            && tokens.get(start + 2).and_then(word_of).is_some()
        {
            let second = word_of(&tokens[start + 2])?;
            if is_keyword(second) {
                return None;
            }
            (
                TypeRef {
                    module: Some(first),
                    name: normalize_name(second),
                },
                start + 3,
            )
        } else {
            (
                TypeRef {
                    module: None,
                    name: first,
                },
                start + 1,
            )
        };
    if tokens.get(next).is_some_and(|t| is_symbol(t, "<")) {
        next = angle_close(tokens, next)? + 1;
    }
    Some((head, next))
}

/// The head ending at token `end` (inclusive), with its first
/// token index: the mirror of `parse_head` for receiver and
/// qualifier patterns read backwards from a `.` or `::`.
fn parse_head_backward(tokens: &[Token], end: usize) -> Option<(TypeRef, usize)> {
    let token = tokens.get(end)?;
    let name_idx = match &token.kind {
        Kind::Word(_) => end,
        Kind::Symbol(symbol) if matches!(symbol.as_str(), ">" | ">>") => {
            angle_open(tokens, end)?.checked_sub(1)?
        }
        _ => return None,
    };
    let name = word_of(tokens.get(name_idx)?)?;
    if is_keyword(name) {
        return None;
    }
    if name_idx >= 2
        && is_symbol(&tokens[name_idx - 1], "::")
        && tokens.get(name_idx - 2).and_then(word_of).is_some()
    {
        let module = word_of(&tokens[name_idx - 2])?;
        if is_keyword(module) {
            return None;
        }
        return Some((
            TypeRef {
                module: Some(normalize_name(module)),
                name: normalize_name(name),
            },
            name_idx - 2,
        ));
    }
    Some((
        TypeRef {
            module: None,
            name: normalize_name(name),
        },
        name_idx,
    ))
}

/// The nominal type source of an initializer written in
/// exactly `tokens[start..end]`, when it is lexically
/// determinable: a struct-literal or variant construction, a
/// call, a copy of another binding, or a field chain on one
/// of those. Anything else is `None` (fail closed).
fn init_type_source(tokens: &[Token], start: usize, end: usize) -> Option<TypeSource> {
    if start >= end || end > tokens.len() {
        return None;
    }
    // A parenthesized initializer keeps the inner meaning.
    if is_symbol(&tokens[start], "(") {
        if match_bracket(tokens, start, "(", ")") == Some(end - 1) {
            return init_type_source(tokens, start + 1, end - 1);
        }
        return None;
    }
    let (head, next) = parse_head(tokens, start)?;
    let (primary, mut pos) = if next < end && is_symbol(&tokens[next], "{") {
        // Struct-literal construction: the head names the type.
        let close = match_bracket(tokens, next, "{", "}")?;
        (TypeSource::Direct(head), close + 1)
    } else if next < end && is_symbol(&tokens[next], "(") {
        let close = match_bracket(tokens, next, "(", ")")?;
        (TypeSource::Call(head), close + 1)
    } else if next == end {
        match head.module {
            // `ਚੋਣ::ਰੂਪ` with no payload constructs the enum.
            Some(module) => (
                TypeSource::Direct(TypeRef {
                    module: None,
                    name: module,
                }),
                next,
            ),
            // Exactly another binding's name: a copy.
            None => (TypeSource::Copy(head.name), next),
        }
    } else {
        return None;
    };
    let mut fields = Vec::new();
    while pos < end && is_symbol(&tokens[pos], ".") {
        let field = tokens.get(pos + 1).and_then(word_of)?;
        if is_keyword(field) {
            return None;
        }
        fields.push(normalize_name(field));
        pos += 2;
    }
    if pos != end {
        return None;
    }
    if fields.is_empty() {
        Some(primary)
    } else {
        Some(TypeSource::Field(Box::new(primary), fields))
    }
}

/// Source slice as one line, capped so a whole struct/enum
/// declaration cannot flood a hover popup.
fn signature_of(source: &str, start: usize, end: usize) -> String {
    let slice = source.get(start..end).unwrap_or("");
    let collapsed = slice.split_whitespace().collect::<Vec<_>>().join(" ");
    if collapsed.chars().count() > 400 {
        let capped: String = collapsed.chars().take(400).collect();
        format!("{capped} …")
    } else {
        collapsed
    }
}

fn make_decl(
    source: &str,
    tokens: &[Token],
    name_idx: usize,
    kind: DeclKind,
    signature: String,
    scope: Option<(usize, usize)>,
) -> Option<Decl> {
    let token = tokens.get(name_idx)?;
    let name = word_of(token)?.to_owned();
    if is_keyword(&name) {
        return None;
    }
    Some(Decl {
        label: source.get(token.start..token.end)?.to_owned(),
        name,
        kind,
        name_start: token.start,
        name_end: token.end,
        signature,
        scope,
        public: false,
        qualifier: None,
        type_params: 0,
        type_source: None,
        result_type: None,
    })
}

/// Parameters of the function whose `(` is at `open_paren`:
/// top-level comma segments whose first word is followed by `:`.
fn parameters(
    source: &str,
    tokens: &[Token],
    open_paren: usize,
    scope: (usize, usize),
    decls: &mut Vec<Decl>,
) {
    let Some(close) = match_bracket(tokens, open_paren, "(", ")") else {
        return;
    };
    for (start, end) in split_commas(tokens, open_paren + 1, close) {
        if start >= end {
            continue;
        }
        let Some(name) = word_of(&tokens[start]) else {
            continue;
        };
        if is_keyword(name) || start + 1 >= end || !is_symbol(&tokens[start + 1], ":") {
            continue;
        }
        let signature = signature_of(source, tokens[start].start, tokens[end - 1].end);
        if let Some(mut decl) = make_decl(
            source,
            tokens,
            start,
            DeclKind::Parameter,
            signature,
            Some(scope),
        ) {
            // Slice 4: the annotated nominal type, if any, is
            // what a field access on this parameter resolves
            // through. A reference/array/scalar annotation
            // records nothing and fails closed.
            decl.type_source = parse_type_ref(tokens, start + 2, end).map(TypeSource::Direct);
            decls.push(decl);
        }
    }
}

/// Every declaration the token scan can see, in source order.
/// A document that does not lex has no declarations: callers
/// answer `null`/keywords-only rather than guessing.
fn declarations(source: &str) -> (Vec<Token>, Vec<Decl>) {
    let Ok(tokens) = lex(source) else {
        return (Vec::new(), Vec::new());
    };
    let mut decls: Vec<Decl> = Vec::new();
    // Byte ranges of functions seen so far; functions do not
    // nest, so the innermost range containing a token is its
    // enclosing function.
    let mut functions: Vec<(usize, usize)> = Vec::new();
    let enclosing = |functions: &[(usize, usize)], byte: usize| {
        functions
            .iter()
            .rev()
            .find(|(start, end)| *start <= byte && byte < *end)
            .copied()
    };
    for i in 0..tokens.len() {
        let Some(word) = word_of(&tokens[i]) else {
            continue;
        };
        let next_word = tokens.get(i + 1).and_then(word_of);
        match word {
            // ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਨਾਂ: [ਕਿਸਮ; ਲੰਬਾਈ]; — shared storage,
            // top level only (an unsafe block has `{` next).
            "ਅਸੁਰੱਖਿਅਤ"
                if next_word == Some("ਬਦਲ")
                    && enclosing(&functions, tokens[i].start).is_none() =>
            {
                // The `;` inside `[ਕਿਸਮ; ਲੰਬਾਈ]` is not the
                // end; the declaration ends at `];`.
                let semi = (i + 3..tokens.len()).find(|j| {
                    is_symbol(&tokens[*j], ";")
                        && *j > 0
                        && is_symbol(&tokens[j - 1], "]")
                });
                if let Some(semi) = semi {
                    let signature = signature_of(source, tokens[i].start, tokens[semi].start);
                    if let Some(decl) =
                        make_decl(source, &tokens, i + 2, DeclKind::Storage, signature, None)
                    {
                        decls.push(decl);
                    }
                }
            }
            "ਬਣਤਰ" | "ਢਾਂਚਾ" | "ਸੀਬਣਤਰ" | "ਸੀਢਾਂਚਾ" | "ਚੋਣ" | "ਚੁਣਾਅ" => {
                let kind = if matches!(word, "ਚੋਣ" | "ਚੁਣਾਅ") {
                    DeclKind::Enum
                } else {
                    DeclKind::Struct
                };
                // Signature runs to the closing brace of the
                // body (generic `<...>` before `{` included);
                // without a body, just the declaration line.
                let open = (i + 2..tokens.len())
                    .find(|j| is_symbol(&tokens[*j], "{") || is_symbol(&tokens[*j], ";"));
                let end = match open {
                    Some(open) if is_symbol(&tokens[open], "{") => {
                        match match_bracket(&tokens, open, "{", "}") {
                            Some(close) => tokens[close].end,
                            None => tokens[open].start,
                        }
                    }
                    Some(semi) => tokens[semi].start,
                    None => tokens.get(i + 1).map_or(tokens[i].end, |t| t.end),
                };
                let signature = signature_of(source, tokens[i].start, end);
                if let Some(mut decl) = make_decl(source, &tokens, i + 1, kind, signature, None)
                {
                    // Nominal types are exportable from their
                    // module (no visibility syntax); a qualified
                    // use still needs the import (slice 4).
                    decl.public = true;
                    decl.type_params = generic_params_after(&tokens, i + 1).0;
                    decls.push(decl);
                }
            }
            "ਕੰਮ" => {
                // ਬਾਹਰੀ ਕੰਮ ਮੋਡੀਊਲ::ਨਾਂ(...) names the function
                // after `::`; otherwise the word after ਕੰਮ.
                let mut name_idx = i + 1;
                if tokens.get(i + 2).is_some_and(|t| is_symbol(t, "::"))
                    && tokens.get(i + 3).and_then(word_of).is_some()
                {
                    name_idx = i + 3;
                }
                if tokens.get(name_idx).and_then(word_of).is_none() {
                    continue;
                }
                // Signature start extends over modifiers
                // (ਜਨਤਕ/ਰੁਕਾਵਟ/ਬਾਹਰੀ/ਸਫਾਈ and aliases).
                let mut start_idx = i;
                while start_idx > 0 {
                    match tokens.get(start_idx - 1).and_then(word_of) {
                        Some(
                            "ਜਨਤਕ" | "ਸਾਂਝਾ" | "ਰੁਕਾਵਟ" | "ਵਿਘਨ" | "ਬਾਹਰੀ" | "ਬਾਹਰਲਾ"
                            | "ਸਫਾਈ" | "ਛੱਡੋ",
                        ) => start_idx -= 1,
                        _ => break,
                    }
                }
                let open_paren = (name_idx + 1..tokens.len()).find(|j| {
                    is_symbol(&tokens[*j], "(")
                        || is_symbol(&tokens[*j], "{")
                        || is_symbol(&tokens[*j], ";")
                });
                let open_paren = open_paren.filter(|j| is_symbol(&tokens[*j], "("));
                let after_params = match open_paren {
                    Some(open) => match_bracket(&tokens, open, "(", ")").map_or(open + 1, |c| c + 1),
                    None => name_idx + 1,
                };
                // Body `{` or declaration `;` after the
                // parameters (the return type holds neither).
                let boundary = (after_params..tokens.len())
                    .find(|j| is_symbol(&tokens[*j], "{") || is_symbol(&tokens[*j], ";"));
                let (signature_end, span_end, body) = match boundary {
                    Some(j) if is_symbol(&tokens[j], "{") => {
                        let close = match_bracket(&tokens, j, "{", "}");
                        (
                            tokens[j].start,
                            close.map_or(source.len(), |c| tokens[c].end),
                            true,
                        )
                    }
                    Some(j) => (tokens[j].start, tokens[j].end, false),
                    None => (source.len(), source.len(), false),
                };
                let span = (tokens[start_idx].start, span_end);
                let signature = signature_of(source, span.0, signature_end);
                if let Some(mut decl) =
                    make_decl(source, &tokens, name_idx, DeclKind::Function, signature, None)
                {
                    // Slice 4 qualified resolution: `ਜਨਤਕ`/
                    // `ਸਾਂਝਾ` among the modifiers exports the
                    // function; a qualified name here is a
                    // `ਬਾਹਰੀ` interface declaration for that
                    // module; the declared result type is what
                    // a field access on a call resolves through.
                    decl.public = (start_idx..i).any(|j| {
                        matches!(word_of(&tokens[j]), Some("ਜਨਤਕ" | "ਸਾਂਝਾ"))
                    });
                    if name_idx == i + 3 {
                        decl.qualifier =
                            word_of(&tokens[i + 1]).map(normalize_name);
                    }
                    decl.type_params = generic_params_after(&tokens, name_idx).0;
                    if tokens
                        .get(after_params)
                        .is_some_and(|t| is_symbol(t, "->"))
                    {
                        if let Some(boundary) = boundary {
                            decl.result_type =
                                parse_type_ref(&tokens, after_params + 1, boundary);
                        }
                    }
                    decls.push(decl);
                }
                if let Some(open) = open_paren {
                    parameters(source, &tokens, open, span, &mut decls);
                }
                if body {
                    functions.push(span);
                }
            }
            // ਰੱਖ/ਬਦਲ ਨਾਂ [: ਕਿਸਮ] = ... — a local binding.
            // `&ਬਦਲ`/`*ਬਦਲ` are types, and the storage form
            // above owns `ਅਸੁਰੱਖਿਅਤ ਬਦਲ`; neither is a binding.
            "ਰੱਖ" | "ਬਦਲ" => {
                let previous = if i == 0 { None } else { Some(&tokens[i - 1]) };
                let type_position = previous.is_some_and(|t| {
                    is_symbol(t, "&") || is_symbol(t, "*") || word_of(t) == Some("ਅਸੁਰੱਖਿਅਤ")
                });
                let after_name = tokens.get(i + 2);
                let binding = after_name
                    .is_some_and(|t| is_symbol(t, ":") || is_symbol(t, "="));
                let Some(scope) = enclosing(&functions, tokens[i].start) else {
                    continue;
                };
                if type_position || !binding {
                    continue;
                }
                let equals = (i + 2..tokens.len())
                    .find(|j| is_symbol(&tokens[*j], "=") || is_symbol(&tokens[*j], ";"));
                let end = equals.map_or(tokens[i].end, |j| tokens[j].start);
                let signature = signature_of(source, tokens[i].start, end);
                if let Some(mut decl) = make_decl(
                    source,
                    &tokens,
                    i + 1,
                    DeclKind::Local,
                    signature,
                    Some(scope),
                ) {
                    // Slice 4: an explicit nominal annotation
                    // is the binding's type (a reference/array/
                    // scalar annotation records nothing and
                    // fails closed, never the initializer's
                    // guess); without one, the initializer's
                    // lexical type source is used.
                    let assign = (i + 2..tokens.len())
                        .find(|j| is_symbol(&tokens[*j], "="));
                    if after_name.is_some_and(|t| is_symbol(t, ":")) {
                        if let Some(assign) = assign {
                            decl.type_source = parse_type_ref(&tokens, i + 3, assign)
                                .map(TypeSource::Direct);
                        }
                    } else if let Some(assign) = assign {
                        // Initializer ends at the `;` at bracket
                        // depth zero (a struct literal or call
                        // argument list may contain commas and
                        // nested brackets, never a bare `;`).
                        let mut depth = 0_i64;
                        let mut init_end = tokens.len();
                        for j in assign + 1..tokens.len() {
                            if let Kind::Symbol(symbol) = &tokens[j].kind {
                                match symbol.as_str() {
                                    "(" | "[" | "{" => depth += 1,
                                    ")" | "]" | "}" => {
                                        if depth == 0 {
                                            init_end = j;
                                            break;
                                        }
                                        depth -= 1;
                                    }
                                    ";" if depth == 0 => {
                                        init_end = j;
                                        break;
                                    }
                                    _ => {}
                                }
                            }
                        }
                        decl.type_source =
                            init_type_source(&tokens, assign + 1, init_end);
                    }
                    decls.push(decl);
                }
            }
            _ => {}
        }
    }
    (tokens, decls)
}

/// One struct field or enum variant inside a declaration body
/// (slice 4). Members are kept apart from `Decl`s so a field
/// or variant name never pollutes ordinary lookup or
/// completion: `x` alone is not the field `ਬਿੰਦੂ.x`.
#[derive(Debug, Clone)]
struct MemberDecl {
    /// Normalized member name, for comparison.
    name: String,
    /// Member name as written in the source, for completion
    /// labels (slice 5).
    label: String,
    name_start: usize,
    /// Hover signature: `ਬਿੰਦੂ.x: ਪੂਰਨ੩੨` for a field,
    /// `ਰੰਗ::ਲਾਲ` / `ਨਤੀਜਾ::ਸਫਲ(ਪੂਰਨ੩੨)` for a variant.
    signature: String,
    /// A field's nominal type, for chained field access
    /// (`b.inner.x`); `None` for variants and for fields whose
    /// type is not nominal.
    type_ref: Option<TypeRef>,
}

/// One struct/enum declaration with its members (slice 4).
#[derive(Debug, Clone)]
struct TypeDecl {
    /// Normalized type name, for comparison.
    name: String,
    kind: DeclKind,
    type_params: usize,
    members: Vec<MemberDecl>,
}

/// Every struct/enum declaration body the token scan can see,
/// in source order, with fields/variants split at top-level
/// commas (a generic field type's commas do not split). A
/// declaration without a braced body contributes nothing
/// here; its name still resolves through `declarations`.
fn type_declarations(source: &str, tokens: &[Token]) -> Vec<TypeDecl> {
    let mut types = Vec::new();
    for i in 0..tokens.len() {
        let Some(word) = word_of(&tokens[i]) else {
            continue;
        };
        let kind = match word {
            "ਬਣਤਰ" | "ਢਾਂਚਾ" | "ਸੀਬਣਤਰ" | "ਸੀਢਾਂਚਾ" => DeclKind::Struct,
            "ਚੋਣ" | "ਚੁਣਾਅ" => DeclKind::Enum,
            _ => continue,
        };
        let Some(name_token) = tokens.get(i + 1) else {
            continue;
        };
        let Some(name) = word_of(name_token) else {
            continue;
        };
        if is_keyword(name) {
            continue;
        }
        let label = source
            .get(name_token.start..name_token.end)
            .unwrap_or(name)
            .to_owned();
        let (type_params, body) = generic_params_after(tokens, i + 1);
        if !tokens.get(body).is_some_and(|t| is_symbol(t, "{")) {
            continue;
        }
        let Some(close) = match_bracket(tokens, body, "{", "}") else {
            continue;
        };
        let mut members = Vec::new();
        for (start, end) in split_commas(tokens, body + 1, close) {
            if start >= end {
                continue;
            }
            let Some(member_name) = word_of(&tokens[start]) else {
                continue;
            };
            if is_keyword(member_name) {
                continue;
            }
            let segment = signature_of(source, tokens[start].start, tokens[end - 1].end);
            let (signature, type_ref) = match kind {
                DeclKind::Struct => {
                    // `ਨਾਂ: ਕਿਸਮ` — anything else in a struct
                    // body is not a field declaration.
                    if start + 1 >= end || !is_symbol(&tokens[start + 1], ":") {
                        continue;
                    }
                    (
                        format!("{label}.{segment}"),
                        parse_type_ref(tokens, start + 2, end),
                    )
                }
                _ => {
                    // `ਰੂਪ` or `ਰੂਪ(ਕਿਸਮ)` — anything else in
                    // an enum body is not a variant declaration.
                    let payload_ok = start + 1 == end
                        || (is_symbol(&tokens[start + 1], "(")
                            && match_bracket(tokens, start + 1, "(", ")") == Some(end - 1));
                    if !payload_ok {
                        continue;
                    }
                    (format!("{label}::{segment}"), None)
                }
            };
            members.push(MemberDecl {
                name: normalize_name(member_name),
                label: source
                    .get(tokens[start].start..tokens[start].end)
                    .unwrap_or(member_name)
                    .to_owned(),
                name_start: tokens[start].start,
                signature,
                type_ref,
            });
        }
        types.push(TypeDecl {
            name: normalize_name(name),
            kind,
            type_params,
            members,
        });
    }
    types
}

/// A document's module header (slice 4): `ਮੋਡੀਊਲ ਨਾਂ;` (alias
/// `ਇਕਾਈ`) followed by `ਵਰਤ ਨਾਂ;` imports (alias `ਲਿਆਓ`),
/// exactly where the parser accepts them. Names are
/// normalized. A malformed header records nothing beyond the
/// well-formed prefix, so qualified resolution fails closed.
#[derive(Debug, Clone, Default)]
struct ModuleInfo {
    /// (normalized name, name byte offset, hover signature).
    name: Option<(String, usize, String)>,
    imports: Vec<String>,
}

fn module_info(source: &str, tokens: &[Token]) -> ModuleInfo {
    let mut info = ModuleInfo::default();
    let mut i = 0;
    let header = |tokens: &[Token], i: usize, keywords: &[&str]| -> Option<String> {
        let word = word_of(tokens.get(i)?)?;
        if !keywords.contains(&word) {
            return None;
        }
        let name = word_of(tokens.get(i + 1)?)?;
        if is_keyword(name) || !tokens.get(i + 2).is_some_and(|t| is_symbol(t, ";")) {
            return None;
        }
        Some(normalize_name(name))
    };
    if let Some(name) = header(tokens, i, &["ਮੋਡੀਊਲ", "ਇਕਾਈ"]) {
        let signature = signature_of(source, tokens[i].start, tokens[i + 2].start);
        info.name = Some((name, tokens[i + 1].start, signature));
        i += 3;
    }
    while let Some(import) = header(tokens, i, &["ਵਰਤ", "ਲਿਆਓ"]) {
        info.imports.push(import);
        i += 3;
    }
    info
}

/// Byte offset of an LSP position, or `None` when the line or
/// UTF-16 character is outside the document (including a
/// character landing inside a surrogate pair).
fn byte_offset(source: &str, line: usize, character: usize) -> Option<usize> {
    let mut starts = vec![0_usize];
    for (i, c) in source.char_indices() {
        if c == '\n' {
            starts.push(i + 1);
        }
    }
    let line_start = *starts.get(line)?;
    let mut line_end = starts
        .get(line + 1)
        .map_or(source.len(), |next| next - 1);
    if line_end > line_start && source.as_bytes().get(line_end - 1) == Some(&b'\r') {
        line_end -= 1;
    }
    let mut units = 0_usize;
    for (i, c) in source[line_start..line_end].char_indices() {
        if units == character {
            return Some(line_start + i);
        }
        if units < character && character < units + c.len_utf16() {
            return None;
        }
        units += c.len_utf16();
    }
    if units == character {
        Some(line_end)
    } else {
        None
    }
}

fn ident_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_' || is_combining(c)
}

/// Identifier at a byte offset (start, end), expanding over
/// Gurmukhi combining marks on both sides so a cursor on a
/// matra still names the whole word. `None` off an identifier.
fn ident_at(source: &str, byte: usize) -> Option<(usize, usize)> {
    if byte > source.len() || !source.is_char_boundary(byte) {
        return None;
    }
    let mut start = byte;
    while let Some(c) = source[..start].chars().next_back() {
        if !ident_char(c) {
            break;
        }
        start -= c.len_utf8();
    }
    let mut end = byte;
    while let Some(c) = source[end..].chars().next() {
        if !ident_char(c) {
            break;
        }
        end += c.len_utf8();
    }
    if start == end {
        None
    } else {
        Some((start, end))
    }
}

/// Whether a byte sits inside a string/char literal, where an
/// identifier-looking run is data, not a name.
fn inside_literal(tokens: &[Token], byte: usize) -> bool {
    tokens.iter().any(|token| {
        matches!(token.kind, Kind::Text(_) | Kind::Char(_))
            && token.start <= byte
            && byte < token.end
    })
}

/// The declaration an identifier at `cursor` refers to: the
/// declaration itself under the cursor, else the nearest
/// parameter/local of the enclosing function declared before
/// the cursor, else a top-level declaration. Anything else is
/// unknown and answers `None`, never a guess.
fn lookup<'a>(decls: &'a [Decl], name: &str, cursor: usize) -> Option<&'a Decl> {
    let name = normalize_name(name);
    let named = |decl: &&Decl| decl.name == name;
    if let Some(decl) = decls
        .iter()
        .filter(named)
        .find(|decl| decl.name_start <= cursor && cursor <= decl.name_end)
    {
        return Some(decl);
    }
    let local = decls
        .iter()
        .filter(named)
        .filter(|decl| match decl.scope {
            Some((start, end)) => start <= cursor && cursor < end && decl.name_start < cursor,
            None => false,
        })
        .max_by_key(|decl| decl.name_start);
    if local.is_some() {
        return local;
    }
    decls.iter().filter(named).find(|decl| decl.scope.is_none())
}

fn range_json(source: &str, byte: usize) -> Json {
    let (line, start, end) = span(source, byte);
    obj(vec![
        (
            "start",
            obj(vec![("line", count(line)), ("character", count(start))]),
        ),
        (
            "end",
            obj(vec![("line", count(line)), ("character", count(end))]),
        ),
    ])
}

/// A name right after `.`/`:` in raw text. Slice 4 resolves
/// member positions from the token stream; this textual check
/// only guards identifiers with no token (inside a comment),
/// where answering with a same-named declaration would be a
/// wrong guess.
fn member_position(source: &str, start: usize) -> bool {
    let before = &source[..start];
    before.ends_with('.') || before.ends_with(':')
}

// ------------------------------------------------------------------
// Slices 3+4: cross-file hover/definition. For an ordinary
// identifier siblings are only consulted when the open
// document itself has no declaration for it, so
// single-document behaviour (including a local or top-level
// declaration shadowing a sibling of the same name) is exactly
// slice 2. Slice 4 member/qualified resolution consults the
// same sibling scan for the owning struct/enum or the
// qualified module. Siblings are the `.nirmal` files in the
// same directory as the open document's `file://` URI, read
// from disk at request time; only their top-level
// declarations (functions/structs/enums/storage, plus struct
// fields and enum variants inside those declarations and the
// module header) resolve, never another function's locals or
// parameters. Everything fails closed to `null`: a
// non-`file://` URI, a missing/unreadable directory, an
// unreadable/oversized/non-UTF-8/unlexable sibling, or the
// same name declared in two different sibling files where the
// resolution would have to guess between them. No path
// traversal beyond the document directory: the directory is
// canonicalized, entries come from listing it
// (single-component names only), and each candidate is
// canonicalized and required to sit directly in that
// directory, so a symlink escaping the directory is skipped.
// Percent-encoded separators (`%2F`/`%5C`) and `.`/`..`
// segments in the document URI are rejected outright. The
// scan is capped (see MAX_SIBLING_FILES/MAX_SIBLING_BYTES) in
// sorted filename order, so results are deterministic.
// ------------------------------------------------------------------

/// One sibling `.nirmal` file, scanned once per request that
/// needs cross-file resolution.
struct SiblingFile {
    /// `file://` URI of the sibling file.
    uri: String,
    /// Sibling filename, shown in cross-file hover.
    file_name: String,
    /// Sibling source, for computing the definition range.
    source: String,
    decls: Vec<Decl>,
    types: Vec<TypeDecl>,
    module: ModuleInfo,
}

/// Percent-decode a URI path. A decoded `/` or `\` (i.e. an
/// encoded separator smuggling in extra path structure), a NUL,
/// invalid hex, or non-UTF-8 bytes are all rejected.
fn percent_decode_path(raw: &str) -> Option<String> {
    let bytes = raw.as_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' {
            let hi = bytes.get(i + 1).and_then(|b| (*b as char).to_digit(16))?;
            let lo = bytes.get(i + 2).and_then(|b| (*b as char).to_digit(16))?;
            let byte = (hi * 16 + lo) as u8;
            if byte == b'/' || byte == b'\\' || byte == 0 {
                return None;
            }
            out.push(byte);
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8(out).ok()
}

/// Filesystem path of a `file://` document URI, or `None` for
/// any other scheme, a non-local authority, a query/fragment, a
/// relative path, or `.`/`..` segments. The document itself
/// need not exist on disk (unsaved buffer); its directory must.
fn file_uri_to_path(uri: &str) -> Option<PathBuf> {
    if uri.contains('?') || uri.contains('#') {
        return None;
    }
    let rest = uri.strip_prefix("file:")?;
    let raw_path = if let Some(after) = rest.strip_prefix("//") {
        if after.starts_with('/') {
            after
        } else if after.starts_with("localhost/") {
            // file://localhost/path is the only authority form
            // naming this machine; anything else is not ours.
            &after["localhost".len()..]
        } else {
            return None;
        }
    } else if rest.starts_with('/') {
        rest
    } else {
        return None;
    };
    let path = percent_decode_path(raw_path)?;
    if !path.starts_with('/') || path.contains('\\') || path.contains('\0') {
        return None;
    }
    if path
        .split('/')
        .any(|segment| segment == "." || segment == "..")
    {
        return None;
    }
    Some(PathBuf::from(path))
}

/// `file://` URI for a sibling path, percent-encoding every
/// byte outside the unreserved set and `/` (so spaces, `#`,
/// Gurmukhi filenames, etc. round-trip through a client).
fn path_to_file_uri(path: &Path) -> Option<String> {
    let raw = path.to_str()?;
    let mut uri = String::from("file://");
    for byte in raw.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~' | b'/') {
            uri.push(byte as char);
        } else {
            uri.push_str(&format!("%{byte:02X}"));
        }
    }
    Some(uri)
}

/// Read a sibling file as UTF-8 text, capped: a file over
/// MAX_SIBLING_BYTES (by metadata, or by growing between the
/// metadata check and the read) is skipped, as is any
/// unreadable or non-UTF-8 file.
fn read_sibling(path: &Path) -> Option<String> {
    let metadata = fs::metadata(path).ok()?;
    if !metadata.is_file() || metadata.len() > MAX_SIBLING_BYTES as u64 {
        return None;
    }
    let mut bytes = Vec::new();
    fs::File::open(path)
        .ok()?
        .take(MAX_SIBLING_BYTES as u64 + 1)
        .read_to_end(&mut bytes)
        .ok()?;
    if bytes.len() > MAX_SIBLING_BYTES {
        return None;
    }
    String::from_utf8(bytes).ok()
}

/// Every sibling `.nirmal` file in the open document's
/// directory that can be read, in sorted filename order,
/// capped and traversal-checked as described above. The open
/// document's own file is excluded: its in-memory text already
/// had first say, and an unsaved buffer must not be shadowed
/// by its stale disk copy. An unreadable directory (or a
/// non-`file://` URI) yields no siblings, so cross-file
/// resolution fails closed to `null`.
fn sibling_files(uri: &str) -> Vec<SiblingFile> {
    let mut files = Vec::new();
    let Some(doc_path) = file_uri_to_path(uri) else {
        return files;
    };
    let Some(doc_name) = doc_path.file_name().and_then(|n| n.to_str()) else {
        return files;
    };
    let doc_name = doc_name.to_owned();
    let Some(parent) = doc_path.parent() else {
        return files;
    };
    let Ok(canonical_dir) = fs::canonicalize(parent) else {
        return files;
    };
    if !canonical_dir.is_dir() {
        return files;
    }
    let doc_canonical = fs::canonicalize(&doc_path).ok();
    let mut names: Vec<String> = Vec::new();
    let Ok(entries) = fs::read_dir(&canonical_dir) else {
        return files;
    };
    for entry in entries {
        let Ok(entry) = entry else {
            continue;
        };
        // A non-UTF-8 filename cannot be named in a URI we
        // hand back reliably; skip it rather than guess.
        let Ok(file_name) = entry.file_name().into_string() else {
            continue;
        };
        if file_name.ends_with(".nirmal") && file_name != doc_name {
            names.push(file_name);
        }
    }
    names.sort();
    names.truncate(MAX_SIBLING_FILES);
    for file_name in names {
        let candidate = canonical_dir.join(&file_name);
        // Canonicalizing resolves symlinks; requiring the
        // result to sit directly in the document directory
        // keeps the scan inside it (no traversal out, and no
        // subdirectory files).
        let Ok(canonical) = fs::canonicalize(&candidate) else {
            continue;
        };
        if canonical.parent() != Some(canonical_dir.as_path()) {
            continue;
        }
        if doc_canonical.as_ref() == Some(&canonical) {
            continue;
        }
        let Some(source) = read_sibling(&canonical) else {
            continue;
        };
        let Some(uri) = path_to_file_uri(&canonical) else {
            continue;
        };
        let (tokens, decls) = declarations(&source);
        let types = type_declarations(&source, &tokens);
        let module = module_info(&source, &tokens);
        files.push(SiblingFile {
            uri,
            file_name,
            source,
            decls,
            types,
            module,
        });
    }
    files
}

// ------------------------------------------------------------------
// Slice 4: field / variant / qualified resolution, unified
// with slices 2+3 ordinary lookup behind one `resolve` so
// hover and definition always agree. The token context of the
// identifier decides the meaning, never the name alone:
//
// - after `.`: a struct field. The receiver's struct type
//   must be lexically determinable (annotation, struct-literal
//   or call-return inference, copy/field chain, chained
//   fields through nominal field types); otherwise `null`.
// - after `::`: an enum variant (`ਚੋਣ::ਰੂਪ`,
//   `ਚੋਣ<ਕਿਸਮ>::ਰੂਪ`, `ਮੋਡੀਊਲ::ਚੋਣ::ਰੂਪ`) or a qualified
//   module item (`ਮੋਡੀਊਲ::ਨਾਂ`, generic arguments checked
//   against the declaration's type-parameter count). A
//   qualified module must be the open document's own module
//   or imported with `ਵਰਤ`; a private function, a missing
//   import/module/item, or a qualifier that could be both a
//   module and an enum/local declaration is `null`.
// - before `::`: the qualifier itself (an enum declaration,
//   or the `ਮੋਡੀਊਲ ਨਾਂ;` declaration in the sibling module
//   file).
// - a field name in a struct-literal construction, and a
//   field/variant name at its declaration site, resolve to
//   that member.
// - anything else: slice 2+3 ordinary lookup (enclosing
//   locals/parameters, top-level declarations, then a unique
//   sibling top-level declaration).
//
// Ambiguity always fails closed: duplicate type/member/item
// declarations, the same type or module declared in two
// sibling files, or a name that could mean two things answer
// `null` rather than guessing. Slice 5 member completion
// reuses exactly this resolution to list the members after
// `.`/`::` instead of resolving one written name, and fails
// closed to an empty list on the same conditions.
// ------------------------------------------------------------------

/// A resolved declaration: where it is and how hover shows it.
struct Resolved {
    uri: String,
    /// Source of the declaring file, for the definition range.
    source: String,
    name_start: usize,
    signature: String,
    /// Sibling filename for cross-file hover; `None` when the
    /// declaration is in the open document.
    file_name: Option<String>,
}

/// Which file a nominal type name is written in, so a bare
/// name inside a sibling struct's field type or a sibling
/// function's result type resolves in that file's context
/// first instead of whichever sibling happens to match.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TypeContext {
    Open,
    Sibling(usize),
}

enum TypeLoc {
    Same(TypeDecl),
    Sibling(usize, TypeDecl),
}

impl TypeLoc {
    fn decl(&self) -> &TypeDecl {
        match self {
            TypeLoc::Same(decl) | TypeLoc::Sibling(_, decl) => decl,
        }
    }

    fn context(&self) -> TypeContext {
        match self {
            TypeLoc::Same(_) => TypeContext::Open,
            TypeLoc::Sibling(index, _) => TypeContext::Sibling(*index),
        }
    }
}

struct Resolver {
    uri: String,
    source: String,
    tokens: Vec<Token>,
    decls: Vec<Decl>,
    types: Vec<TypeDecl>,
    module: ModuleInfo,
    /// Sibling scan, loaded only when a resolution actually
    /// needs it (a same-document answer never touches disk).
    siblings: Option<Vec<SiblingFile>>,
}

impl Resolver {
    fn new(uri: &str, source: &str) -> Self {
        let (tokens, decls) = declarations(source);
        let types = type_declarations(source, &tokens);
        let module = module_info(source, &tokens);
        Resolver {
            uri: uri.to_owned(),
            source: source.to_owned(),
            tokens,
            decls,
            types,
            module,
            siblings: None,
        }
    }

    fn ensure_siblings(&mut self) {
        if self.siblings.is_none() {
            self.siblings = Some(sibling_files(&self.uri));
        }
    }

    fn same(&self, name_start: usize, signature: String) -> Resolved {
        Resolved {
            uri: self.uri.clone(),
            source: self.source.clone(),
            name_start,
            signature,
            file_name: None,
        }
    }

    fn sibling_resolved(
        &mut self,
        index: usize,
        name_start: usize,
        signature: String,
    ) -> Resolved {
        self.ensure_siblings();
        let file = &self.siblings.as_ref().unwrap()[index];
        Resolved {
            uri: file.uri.clone(),
            source: file.source.clone(),
            name_start,
            signature,
            file_name: Some(file.file_name.clone()),
        }
    }

    fn own_module(&self) -> Option<&str> {
        self.module.name.as_ref().map(|(name, _, _)| name.as_str())
    }

    fn is_own_or_imported(&self, module: &str) -> bool {
        self.own_module() == Some(module)
            || self.module.imports.iter().any(|import| import == module)
    }

    /// Indices of sibling files declaring `ਮੋਡੀਊਲ module;`.
    fn sibling_module_indices(&mut self, module: &str) -> Vec<usize> {
        self.ensure_siblings();
        self.siblings
            .as_ref()
            .unwrap()
            .iter()
            .enumerate()
            .filter(|(_, file)| {
                file.module
                    .name
                    .as_ref()
                    .is_some_and(|(name, _, _)| name == module)
            })
            .map(|(index, _)| index)
            .collect()
    }

    /// Whether any enum declaration (open document or sibling)
    /// is named `name`, unique or not: a qualifier that could
    /// be an enum is never silently treated as only a module.
    fn enum_named_exists(&mut self, name: &str) -> bool {
        if self
            .types
            .iter()
            .any(|decl| decl.kind == DeclKind::Enum && decl.name == name)
        {
            return true;
        }
        self.ensure_siblings();
        self.siblings.as_ref().unwrap().iter().any(|file| {
            file.types
                .iter()
                .any(|decl| decl.kind == DeclKind::Enum && decl.name == name)
        })
    }

    /// Slice 2+3 ordinary lookup: enclosing local/parameter or
    /// top-level declaration in the open document, else a
    /// top-level declaration in exactly one sibling file.
    fn ordinary(&mut self, name: &str, byte: usize) -> Option<Resolved> {
        if let Some(decl) = lookup(&self.decls, name, byte) {
            let (name_start, signature) = (decl.name_start, decl.signature.clone());
            return Some(self.same(name_start, signature));
        }
        self.ensure_siblings();
        let mut matches: Vec<(usize, usize, String)> = Vec::new();
        for (index, file) in self.siblings.as_ref().unwrap().iter().enumerate() {
            if let Some(decl) = file
                .decls
                .iter()
                .find(|decl| decl.scope.is_none() && decl.name == name)
            {
                matches.push((index, decl.name_start, decl.signature.clone()));
            }
        }
        if matches.len() != 1 {
            // None, or the same name top-level in two sibling
            // files: ambiguous, so null instead of guessing
            // which file the program means.
            return None;
        }
        let (index, name_start, signature) = matches.pop().unwrap();
        Some(self.sibling_resolved(index, name_start, signature))
    }

    /// The unique struct/enum declaration a nominal type name
    /// refers to, in the context it was written in. Duplicate
    /// declarations of the name (including a struct and an
    /// enum sharing it) are ambiguous and answer `None`, as
    /// does a qualified name whose module is neither the
    /// context file's own module nor imported by it.
    fn type_decl(
        &mut self,
        type_ref: &TypeRef,
        kind: Option<DeclKind>,
        context: TypeContext,
    ) -> Option<TypeLoc> {
        let mut candidates: Vec<TypeLoc> = Vec::new();
        match &type_ref.module {
            Some(module) => {
                let module = module.clone();
                match context {
                    TypeContext::Open if self.own_module() == Some(module.as_str()) => {
                        candidates.extend(
                            self.types
                                .iter()
                                .filter(|decl| decl.name == type_ref.name)
                                .cloned()
                                .map(TypeLoc::Same),
                        );
                    }
                    TypeContext::Open
                        if self.module.imports.iter().any(|i| i == &module) =>
                    {
                        let indices = self.sibling_module_indices(&module);
                        if indices.len() != 1 {
                            return None;
                        }
                        let index = indices[0];
                        candidates.extend(
                            self.siblings.as_ref().unwrap()[index]
                                .types
                                .iter()
                                .filter(|decl| decl.name == type_ref.name)
                                .cloned()
                                .map(|decl| TypeLoc::Sibling(index, decl)),
                        );
                    }
                    TypeContext::Sibling(index) => {
                        self.ensure_siblings();
                        let (own, imported) = {
                            let file = &self.siblings.as_ref().unwrap()[index];
                            (
                                file.module
                                    .name
                                    .as_ref()
                                    .is_some_and(|(name, _, _)| name == &module),
                                file.module.imports.iter().any(|i| i == &module),
                            )
                        };
                        if own {
                            candidates.extend(
                                self.siblings.as_ref().unwrap()[index]
                                    .types
                                    .iter()
                                    .filter(|decl| decl.name == type_ref.name)
                                    .cloned()
                                    .map(|decl| TypeLoc::Sibling(index, decl)),
                            );
                        } else if imported {
                            let indices = self.sibling_module_indices(&module);
                            if indices.len() != 1 {
                                return None;
                            }
                            let defining = indices[0];
                            candidates.extend(
                                self.siblings.as_ref().unwrap()[defining]
                                    .types
                                    .iter()
                                    .filter(|decl| decl.name == type_ref.name)
                                    .cloned()
                                    .map(|decl| TypeLoc::Sibling(defining, decl)),
                            );
                        } else {
                            return None;
                        }
                    }
                    _ => return None,
                }
            }
            None => match context {
                TypeContext::Open => {
                    candidates.extend(
                        self.types
                            .iter()
                            .filter(|decl| decl.name == type_ref.name)
                            .cloned()
                            .map(TypeLoc::Same),
                    );
                    if candidates.is_empty() {
                        self.ensure_siblings();
                        for (index, file) in
                            self.siblings.as_ref().unwrap().iter().enumerate()
                        {
                            candidates.extend(
                                file.types
                                    .iter()
                                    .filter(|decl| decl.name == type_ref.name)
                                    .cloned()
                                    .map(|decl| TypeLoc::Sibling(index, decl)),
                            );
                        }
                    }
                }
                TypeContext::Sibling(index) => {
                    self.ensure_siblings();
                    candidates.extend(
                        self.siblings.as_ref().unwrap()[index]
                            .types
                            .iter()
                            .filter(|decl| decl.name == type_ref.name)
                            .cloned()
                            .map(|decl| TypeLoc::Sibling(index, decl)),
                    );
                    if candidates.is_empty() {
                        for (other, file) in
                            self.siblings.as_ref().unwrap().iter().enumerate()
                        {
                            candidates.extend(
                                file.types
                                    .iter()
                                    .filter(|decl| decl.name == type_ref.name)
                                    .cloned()
                                    .map(|decl| TypeLoc::Sibling(other, decl)),
                            );
                        }
                    }
                }
            },
        }
        if candidates.len() != 1 {
            return None;
        }
        let loc = candidates.pop().unwrap();
        if kind.is_some_and(|kind| loc.decl().kind != kind) {
            return None;
        }
        Some(loc)
    }

    /// A field/variant of a nominal type, with the member's
    /// own nominal type (for chained field access) and the
    /// context that type was written in.
    fn member(
        &mut self,
        type_ref: &TypeRef,
        name: &str,
        kind: DeclKind,
        context: TypeContext,
    ) -> Option<(Resolved, Option<(TypeRef, TypeContext)>)> {
        let loc = self.type_decl(type_ref, Some(kind), context)?;
        let members: Vec<MemberDecl> = loc
            .decl()
            .members
            .iter()
            .filter(|member| member.name == name)
            .cloned()
            .collect();
        if members.len() != 1 {
            return None;
        }
        let member = members.into_iter().next().unwrap();
        let resolved = match &loc {
            TypeLoc::Same(_) => self.same(member.name_start, member.signature.clone()),
            TypeLoc::Sibling(index, _) => {
                self.sibling_resolved(*index, member.name_start, member.signature.clone())
            }
        };
        let next = member.type_ref.map(|type_ref| (type_ref, loc.context()));
        Some((resolved, next))
    }

    /// The nearest parameter/local binding named `name`
    /// declared before `byte` in a scope containing it.
    fn binding_before(&self, name: &str, byte: usize) -> Option<Decl> {
        self.decls
            .iter()
            .filter(|decl| {
                decl.name == name
                    && decl.name_start < byte
                    && matches!(decl.scope, Some((start, end)) if start <= byte && byte < end)
            })
            .max_by_key(|decl| decl.name_start)
            .cloned()
    }

    fn apply_fields(
        &mut self,
        mut ty: (TypeRef, TypeContext),
        fields: &[String],
    ) -> Option<(TypeRef, TypeContext)> {
        for field in fields {
            let (_, next) = self.member(&ty.0, field, DeclKind::Struct, ty.1)?;
            ty = next?;
        }
        Some(ty)
    }

    fn source_type(
        &mut self,
        source: &TypeSource,
        decl: &Decl,
        depth: usize,
    ) -> Option<(TypeRef, TypeContext)> {
        if depth > 16 {
            return None;
        }
        match source {
            TypeSource::Direct(type_ref) => Some((type_ref.clone(), TypeContext::Open)),
            TypeSource::Copy(name) => {
                let copied = self.binding_before(name, decl.name_start)?;
                if copied.name_start >= decl.name_start {
                    return None;
                }
                self.binding_type(&copied, depth + 1)
            }
            TypeSource::Call(head) => self.call_result_type(head),
            TypeSource::Field(base, fields) => {
                let ty = self.source_type(base, decl, depth + 1)?;
                self.apply_fields(ty, fields)
            }
        }
    }

    fn binding_type(
        &mut self,
        decl: &Decl,
        depth: usize,
    ) -> Option<(TypeRef, TypeContext)> {
        let source = decl.type_source.clone()?;
        self.source_type(&source, decl, depth)
    }

    /// The nominal type a call/variant-construction head
    /// produces: a function's declared result type, or the
    /// enum type for `ਚੋਣ::ਰੂਪ(...)`. A qualified head whose
    /// qualifier could be both an imported module and an enum
    /// is ambiguous; a private or missing module function, an
    /// unknown variant, and a scalar/reference result all
    /// answer `None`.
    fn call_result_type(
        &mut self,
        head: &TypeRef,
    ) -> Option<(TypeRef, TypeContext)> {
        let result_of = |decl: &Decl, context: TypeContext| {
            decl.result_type.clone().map(|type_ref| (type_ref, context))
        };
        match &head.module {
            Some(module) => {
                let module = module.clone();
                let externs: Vec<Decl> = self
                    .decls
                    .iter()
                    .filter(|decl| {
                        decl.kind == DeclKind::Function
                            && decl.qualifier.as_deref() == Some(module.as_str())
                            && decl.name == head.name
                    })
                    .cloned()
                    .collect();
                if externs.len() > 1 {
                    return None;
                }
                if self.is_own_or_imported(&module) {
                    if self.enum_named_exists(&module) {
                        return None;
                    }
                    if self.own_module() == Some(module.as_str()) {
                        let candidates: Vec<Decl> = self
                            .decls
                            .iter()
                            .filter(|decl| {
                                decl.kind == DeclKind::Function
                                    && decl.scope.is_none()
                                    && decl.qualifier.is_none()
                                    && decl.name == head.name
                            })
                            .cloned()
                            .collect();
                        if candidates.len() == 1 {
                            return result_of(&candidates[0], TypeContext::Open);
                        }
                        if candidates.len() > 1 {
                            return None;
                        }
                    } else {
                        let indices = self.sibling_module_indices(&module);
                        if indices.len() > 1 {
                            return None;
                        }
                        if indices.len() == 1 {
                            let index = indices[0];
                            let candidates: Vec<Decl> = self.siblings.as_ref().unwrap()
                                [index]
                                .decls
                                .iter()
                                .filter(|decl| {
                                    decl.kind == DeclKind::Function
                                        && decl.scope.is_none()
                                        && decl.qualifier.is_none()
                                        && decl.public
                                        && decl.name == head.name
                                })
                                .cloned()
                                .collect();
                            if candidates.len() == 1 {
                                return result_of(
                                    &candidates[0],
                                    TypeContext::Sibling(index),
                                );
                            }
                            if candidates.len() > 1 {
                                return None;
                            }
                        }
                    }
                    // No defining declaration found: a `ਬਾਹਰੀ`
                    // interface declaration in the open document
                    // still names the result type.
                    if externs.len() == 1 {
                        return result_of(&externs[0], TypeContext::Open);
                    }
                    None
                } else if self.enum_named_exists(&module) {
                    // Variant construction: the enum type itself.
                    let enum_ref = TypeRef {
                        module: None,
                        name: module.clone(),
                    };
                    let loc = self.type_decl(&enum_ref, Some(DeclKind::Enum), TypeContext::Open)?;
                    let variants = loc
                        .decl()
                        .members
                        .iter()
                        .filter(|member| member.name == head.name)
                        .count();
                    if variants != 1 {
                        return None;
                    }
                    Some((enum_ref, loc.context()))
                } else if externs.len() == 1 {
                    result_of(&externs[0], TypeContext::Open)
                } else {
                    None
                }
            }
            None => {
                let candidates: Vec<Decl> = self
                    .decls
                    .iter()
                    .filter(|decl| {
                        decl.kind == DeclKind::Function
                            && decl.scope.is_none()
                            && decl.qualifier.is_none()
                            && decl.name == head.name
                    })
                    .cloned()
                    .collect();
                if candidates.len() == 1 {
                    return result_of(&candidates[0], TypeContext::Open);
                }
                if candidates.len() > 1 {
                    return None;
                }
                self.ensure_siblings();
                let mut matches: Vec<(usize, Decl)> = Vec::new();
                for (index, file) in self.siblings.as_ref().unwrap().iter().enumerate() {
                    matches.extend(
                        file.decls
                            .iter()
                            .filter(|decl| {
                                decl.kind == DeclKind::Function
                                    && decl.scope.is_none()
                                    && decl.qualifier.is_none()
                                    && decl.name == head.name
                            })
                            .cloned()
                            .map(|decl| (index, decl)),
                    );
                }
                if matches.len() != 1 {
                    return None;
                }
                let (index, decl) = matches.into_iter().next().unwrap();
                result_of(&decl, TypeContext::Sibling(index))
            }
        }
    }

    /// The nominal type of the receiver expression ending at
    /// token `end` (the token before the `.` of a field
    /// access): a binding, a struct-literal construction, a
    /// call, a parenthesized receiver, or a field chain on
    /// one of those. An index receiver (`a[0].x`), a literal,
    /// or anything whose type is not lexically determinable
    /// answers `None`.
    fn receiver_type(
        &mut self,
        mut end: usize,
        cursor: usize,
    ) -> Option<(TypeRef, TypeContext)> {
        let mut fields: Vec<String> = Vec::new();
        while end >= 2
            && is_symbol(&self.tokens[end - 1], ".")
            && word_of(&self.tokens[end]).is_some()
        {
            fields.push(normalize_name(word_of(&self.tokens[end]).unwrap()));
            end -= 2;
        }
        fields.reverse();
        let base = if let Some(word) = word_of(&self.tokens[end]) {
            if is_keyword(word) {
                return None;
            }
            let decl = self.binding_before(&normalize_name(word), cursor)?;
            self.binding_type(&decl, 0)?
        } else if is_symbol(&self.tokens[end], "}") {
            // Struct-literal construction `ਬਿੰਦੂ { ... }.x`.
            let open = match_bracket_backward(&self.tokens, end, "{", "}")?;
            if open == 0 {
                return None;
            }
            let (head, head_start) = parse_head_backward(&self.tokens, open - 1)?;
            // A declaration or match body is not a literal:
            // `ਬਣਤਰ ਬਿੰਦੂ { ... }`, `ਮਿਲਾਨ r { ... }`.
            if head_start > 0
                && matches!(
                    self.tokens.get(head_start - 1).and_then(word_of),
                    Some(
                        "ਬਣਤਰ"
                            | "ਢਾਂਚਾ"
                            | "ਸੀਬਣਤਰ"
                            | "ਸੀਢਾਂਚਾ"
                            | "ਚੋਣ"
                            | "ਚੁਣਾਅ"
                            | "ਮਿਲਾਨ"
                    )
                )
            {
                return None;
            }
            (head, TypeContext::Open)
        } else if is_symbol(&self.tokens[end], ")") {
            let open = match_bracket_backward(&self.tokens, end, "(", ")")?;
            let head = if open > 0 {
                parse_head_backward(&self.tokens, open - 1).map(|(head, _)| head)
            } else {
                None
            };
            match head {
                // A call `ਬਣਾਓ().x` / `ਗਣਿਤ::ਬਣਾਓ().x`.
                Some(head) => self.call_result_type(&head)?,
                // A parenthesized receiver `(p.inner).x`.
                None if open + 1 < end => self.receiver_type(end - 1, cursor)?,
                None => return None,
            }
        } else {
            return None;
        };
        self.apply_fields(base, &fields)
    }

    /// A qualified module item `ਮੋਡੀਊਲ::ਨਾਂ`: a public
    /// function, struct or enum in the open document's own
    /// module or in the unique sibling file declaring the
    /// imported module. Explicit type arguments must match
    /// the declaration's type-parameter count. A `ਬਾਹਰੀ`
    /// interface declaration in the open document is the
    /// fallback when the defining file is not a sibling.
    fn qualified_target(
        &mut self,
        module: &str,
        name: &str,
        generic_args: Option<usize>,
    ) -> Option<Resolved> {
        let generic_ok = |decl: &Decl| {
            generic_args.map_or(true, |count| count == decl.type_params)
        };
        let item = |decl: &Decl| {
            decl.scope.is_none()
                && decl.qualifier.is_none()
                && decl.name == name
                && matches!(
                    decl.kind,
                    DeclKind::Function | DeclKind::Struct | DeclKind::Enum
                )
        };
        if self.own_module() == Some(module) {
            let candidates: Vec<Decl> =
                self.decls.iter().filter(|decl| item(*decl)).cloned().collect();
            if candidates.len() != 1 || !generic_ok(&candidates[0]) {
                return None;
            }
            let decl = &candidates[0];
            return Some(self.same(decl.name_start, decl.signature.clone()));
        }
        if !self.module.imports.iter().any(|import| import == module) {
            return None;
        }
        let externs: Vec<Decl> = self
            .decls
            .iter()
            .filter(|decl| {
                decl.kind == DeclKind::Function
                    && decl.qualifier.as_deref() == Some(module)
                    && decl.name == name
            })
            .cloned()
            .collect();
        if externs.len() > 1 {
            return None;
        }
        let indices = self.sibling_module_indices(module);
        if indices.len() > 1 {
            // Two sibling files declare the same module:
            // ambiguous, so null instead of guessing.
            return None;
        }
        if indices.len() == 1 {
            let index = indices[0];
            let candidates: Vec<Decl> = self.siblings.as_ref().unwrap()[index]
                .decls
                .iter()
                .filter(|decl| item(*decl) && decl.public)
                .cloned()
                .collect();
            if candidates.len() > 1 {
                return None;
            }
            if candidates.len() == 1 {
                let decl = &candidates[0];
                if !generic_ok(decl) {
                    return None;
                }
                let (name_start, signature) = (decl.name_start, decl.signature.clone());
                return Some(self.sibling_resolved(index, name_start, signature));
            }
            // No public item by that name in the defining
            // file (missing, or a private function): only a
            // `ਬਾਹਰੀ` interface declaration can still answer.
        }
        if externs.len() == 1 && generic_ok(&externs[0]) {
            let decl = &externs[0];
            return Some(self.same(decl.name_start, decl.signature.clone()));
        }
        None
    }

    /// An enum variant, with explicit type arguments checked
    /// against the enum declaration's type-parameter count.
    fn variant_target(
        &mut self,
        enum_ref: &TypeRef,
        variant: &str,
        generic_args: Option<usize>,
        context: TypeContext,
    ) -> Option<Resolved> {
        let loc = self.type_decl(enum_ref, Some(DeclKind::Enum), context)?;
        if generic_args.is_some_and(|count| count != loc.decl().type_params) {
            return None;
        }
        let members: Vec<MemberDecl> = loc
            .decl()
            .members
            .iter()
            .filter(|member| member.name == variant)
            .cloned()
            .collect();
        if members.len() != 1 {
            return None;
        }
        let member = members.into_iter().next().unwrap();
        Some(match &loc {
            TypeLoc::Same(_) => self.same(member.name_start, member.signature.clone()),
            TypeLoc::Sibling(index, _) => {
                self.sibling_resolved(*index, member.name_start, member.signature.clone())
            }
        })
    }

    /// Explicit type arguments written after the identifier
    /// at `idx` (`ਨਾਂ<ਕਿਸਮ, ...>` in a call, construction,
    /// variant or type position): `Some(Some(count))` for a
    /// generic use, `Some(None)` when the `<` is a comparison
    /// or absent, and `None` for a malformed generic use,
    /// which fails closed.
    fn generic_args_after(&self, idx: usize) -> Option<Option<usize>> {
        let open = idx + 1;
        if !self.tokens.get(open).is_some_and(|t| is_symbol(t, "<")) {
            return Some(None);
        }
        let close = angle_close(&self.tokens, open)?;
        let after = self.tokens.get(close + 1);
        let generic_use = match after {
            None => true,
            Some(token) => match &token.kind {
                Kind::Symbol(symbol) => matches!(
                    symbol.as_str(),
                    "(" | "{" | "::" | ";" | "," | ")" | ">" | ">>" | "=" | ":" | "."
                ),
                _ => false,
            },
        };
        if !generic_use {
            return Some(None);
        }
        type_arg_count(&self.tokens, open, close).map(Some)
    }

    /// The identifier at `idx` is right of a `::`: an enum
    /// variant or a qualified module item, decided by what
    /// the qualifier can mean. A qualifier that could be
    /// both (an imported module and an enum/local
    /// declaration of the same name) is ambiguous and
    /// answers `None`.
    fn resolve_qualified_rhs(
        &mut self,
        idx: usize,
        name: &str,
        cursor: usize,
    ) -> Option<Resolved> {
        let prev = idx.checked_sub(1)?;
        if !is_symbol(&self.tokens[prev], "::") {
            return None;
        }
        let before = prev.checked_sub(1)?;
        // Generic enum variant: `ਚੋਣ<ਕਿਸਮ>::ਰੂਪ`,
        // `ਮੋਡੀਊਲ::ਚੋਣ<ਕਿਸਮ>::ਰੂਪ`.
        if matches!(
            &self.tokens[before].kind,
            Kind::Symbol(symbol) if matches!(symbol.as_str(), ">" | ">>")
        ) {
            let (enum_ref, _) = parse_head_backward(&self.tokens, before)?;
            let open = angle_open(&self.tokens, before)?;
            let args = type_arg_count(&self.tokens, open, before)?;
            return self.variant_target(&enum_ref, name, Some(args), TypeContext::Open);
        }
        let qualifier = word_of(&self.tokens[before])?;
        if is_keyword(qualifier) {
            return None;
        }
        let qualifier = normalize_name(qualifier);
        // Qualified enum variant: `ਮੋਡੀਊਲ::ਚੋਣ::ਰੂਪ`.
        if before >= 2 && is_symbol(&self.tokens[before - 1], "::") {
            let module = word_of(&self.tokens[before - 2])?;
            if is_keyword(module) {
                return None;
            }
            let enum_ref = TypeRef {
                module: Some(normalize_name(module)),
                name: qualifier,
            };
            return self.variant_target(&enum_ref, name, None, TypeContext::Open);
        }
        let generic_args = self.generic_args_after(idx)?;
        let module_candidate = self.is_own_or_imported(&qualifier);
        let enum_candidate = self.enum_named_exists(&qualifier);
        let local_other = self.decls.iter().any(|decl| {
            decl.name == qualifier
                && decl.scope.is_none()
                && decl.kind != DeclKind::Enum
        }) || self.binding_before(&qualifier, cursor).is_some();
        if module_candidate {
            if enum_candidate || local_other {
                return None;
            }
            return self.qualified_target(&qualifier, name, generic_args);
        }
        if enum_candidate {
            if local_other || generic_args.is_some() {
                return None;
            }
            let enum_ref = TypeRef {
                module: None,
                name: qualifier,
            };
            return self.variant_target(&enum_ref, name, None, TypeContext::Open);
        }
        // A `ਬਾਹਰੀ` interface declaration names the item even
        // without the defining module present or imported.
        let externs: Vec<Decl> = self
            .decls
            .iter()
            .filter(|decl| {
                decl.kind == DeclKind::Function
                    && decl.qualifier.as_deref() == Some(qualifier.as_str())
                    && decl.name == name
            })
            .cloned()
            .collect();
        if externs.len() == 1
            && generic_args.map_or(true, |count| count == externs[0].type_params)
        {
            let decl = &externs[0];
            return Some(self.same(decl.name_start, decl.signature.clone()));
        }
        None
    }

    /// The identifier at `idx` is a qualifier (before `::`,
    /// or a generic enum name before `<...>::`): an imported
    /// or own module resolves to its `ਮੋਡੀਊਲ ਨਾਂ;`
    /// declaration, anything else falls back to ordinary
    /// lookup (an enum/struct declaration, a sibling
    /// top-level declaration). A name that could be both a
    /// module and a local/enum declaration is ambiguous.
    fn resolve_qualifier(
        &mut self,
        idx: usize,
        name: &str,
        cursor: usize,
    ) -> Option<Resolved> {
        if self.is_own_or_imported(name) {
            let generic_qualifier = self
                .tokens
                .get(idx + 1)
                .is_some_and(|t| is_symbol(t, "<"));
            let local = self
                .decls
                .iter()
                .any(|decl| decl.name == name && decl.scope.is_none())
                || self.binding_before(name, cursor).is_some();
            if generic_qualifier || local || self.enum_named_exists(name) {
                return None;
            }
            if self.own_module() == Some(name) {
                let (_, name_start, signature) = self.module.name.clone().unwrap();
                return Some(self.same(name_start, signature));
            }
            let indices = self.sibling_module_indices(name);
            if indices.len() != 1 {
                return None;
            }
            let index = indices[0];
            let (_, name_start, signature) = self.siblings.as_ref().unwrap()[index]
                .module
                .name
                .clone()
                .unwrap();
            return Some(self.sibling_resolved(index, name_start, signature));
        }
        self.ordinary(name, cursor)
    }

    /// A field name in a struct-literal construction
    /// (`ਬਿੰਦੂ { x: ੧ }`, `ਗਣਿਤ::ਬਿੰਦੂ { x: ੧ }`): the
    /// outer `Some` means the pattern matched, so an unknown
    /// struct or field answers `None` instead of falling back
    /// to a same-named ordinary declaration.
    fn literal_field(&mut self, idx: usize, name: &str) -> Option<Option<Resolved>> {
        let prev_ok = idx > 0
            && (is_symbol(&self.tokens[idx - 1], "{")
                || is_symbol(&self.tokens[idx - 1], ","));
        let next_ok = self
            .tokens
            .get(idx + 1)
            .is_some_and(|t| is_symbol(t, ":"));
        if !prev_ok || !next_ok {
            return None;
        }
        // The enclosing unmatched `{`, without crossing a
        // statement or bracket boundary that would make this
        // a parameter or binding annotation instead.
        let mut depth = 0_i64;
        let mut brace = None;
        for j in (0..idx).rev() {
            if let Kind::Symbol(symbol) = &self.tokens[j].kind {
                match symbol.as_str() {
                    "}" | ")" | "]" => depth += 1,
                    "{" if depth == 0 => {
                        brace = Some(j);
                        break;
                    }
                    "(" | "[" if depth == 0 => return None,
                    ";" if depth == 0 => return None,
                    "{" | "(" | "[" => depth -= 1,
                    _ => {}
                }
            }
        }
        let brace = brace?;
        if brace == 0 {
            return Some(None);
        }
        let Some((head, head_start)) = parse_head_backward(&self.tokens, brace - 1)
        else {
            return Some(None);
        };
        if head_start > 0
            && matches!(
                self.tokens.get(head_start - 1).and_then(word_of),
                Some(
                    "ਬਣਤਰ"
                        | "ਢਾਂਚਾ"
                        | "ਸੀਬਣਤਰ"
                        | "ਸੀਢਾਂਚਾ"
                        | "ਚੋਣ"
                        | "ਚੁਣਾਅ"
                        | "ਮਿਲਾਨ"
                )
            )
        {
            // A declaration body: the declaration-site check
            // in `resolve` already owns those names; anything
            // reaching here is not a literal field.
            return Some(None);
        }
        Some(
            self.member(&head, name, DeclKind::Struct, TypeContext::Open)
                .map(|(resolved, _)| resolved),
        )
    }

    /// Slice 5: every field/variant of a nominal type as
    /// completion items (label, CompletionItemKind, detail),
    /// in declaration order. Explicit type arguments must
    /// match the declaration's type-parameter count, and a
    /// duplicate member name makes the whole list ambiguous,
    /// so both fail closed to `None` (an empty list).
    fn member_items(
        &mut self,
        type_ref: &TypeRef,
        kind: DeclKind,
        context: TypeContext,
        generic_args: Option<usize>,
    ) -> Option<Vec<(String, usize, String)>> {
        let loc = self.type_decl(type_ref, Some(kind), context)?;
        if generic_args.is_some_and(|count| count != loc.decl().type_params) {
            return None;
        }
        // CompletionItemKind 5 = Field, 20 = EnumMember.
        let item_kind = match kind {
            DeclKind::Struct => 5,
            _ => 20,
        };
        let mut seen = HashSet::new();
        let mut items = Vec::new();
        for member in &loc.decl().members {
            if seen.contains(&member.name) {
                return None;
            }
            seen.insert(member.name.clone());
            items.push((member.label.clone(), item_kind, member.signature.clone()));
        }
        Some(items)
    }

    /// Slice 5: the items a qualified `ਮੋਡੀਊਲ::` completion
    /// may offer, mirroring `qualified_target`: every
    /// function/struct/enum of the open document's own module
    /// (private included), or the public items of the unique
    /// sibling file declaring an imported module, plus
    /// `ਬਾਹਰੀ` interface names the sibling does not declare
    /// (or any of them when the defining file is not a
    /// sibling). Storage is not a qualified item, exactly as
    /// in slice 4. A duplicate offered name, a duplicate
    /// `ਬਾਹਰੀ` name, or two sibling files declaring the
    /// module fail closed to `None`.
    fn module_items(&mut self, module: &str) -> Option<Vec<(String, usize, String)>> {
        let item = |decl: &Decl| {
            decl.scope.is_none()
                && decl.qualifier.is_none()
                && matches!(
                    decl.kind,
                    DeclKind::Function | DeclKind::Struct | DeclKind::Enum
                )
        };
        let mut seen = HashSet::new();
        let mut items: Vec<(String, usize, String)> = Vec::new();
        let offer = |decl: &Decl,
                         seen: &mut HashSet<String>,
                         items: &mut Vec<(String, usize, String)>|
         -> Option<()> {
            if seen.contains(&decl.name) {
                return None;
            }
            seen.insert(decl.name.clone());
            items.push((
                decl.label.clone(),
                decl.kind.completion_kind(),
                decl.signature.clone(),
            ));
            Some(())
        };
        if self.own_module() == Some(module) {
            for decl in self.decls.iter().filter(|decl| item(decl)) {
                offer(decl, &mut seen, &mut items)?;
            }
            return Some(items);
        }
        if !self.module.imports.iter().any(|import| import == module) {
            return None;
        }
        let externs: Vec<Decl> = self
            .decls
            .iter()
            .filter(|decl| {
                decl.kind == DeclKind::Function
                    && decl.qualifier.as_deref() == Some(module)
            })
            .cloned()
            .collect();
        let mut extern_names: Vec<&str> = Vec::new();
        for decl in &externs {
            if extern_names.contains(&decl.name.as_str()) {
                return None;
            }
            extern_names.push(&decl.name);
        }
        let indices = self.sibling_module_indices(module);
        if indices.len() > 1 {
            return None;
        }
        if indices.len() == 1 {
            let index = indices[0];
            let candidates: Vec<Decl> = self.siblings.as_ref().unwrap()[index]
                .decls
                .iter()
                .filter(|decl| item(decl) && decl.public)
                .cloned()
                .collect();
            for decl in &candidates {
                offer(decl, &mut seen, &mut items)?;
            }
        }
        for decl in &externs {
            // The sibling declaration wins a shared name,
            // exactly as in `qualified_target`.
            if !seen.contains(&decl.name) {
                offer(decl, &mut seen, &mut items)?;
            }
        }
        Some(items)
    }

    /// Slice 5: member completion items for the `.` or `::`
    /// token at `sep_idx`, before prefix filtering. After
    /// `.` the receiver expression ending before the dot
    /// decides the struct type (slice 4 `receiver_type`);
    /// after `::` the qualifier decides between enum
    /// variants and module items with the same ambiguity
    /// rules as `resolve_qualified_rhs`. Anything unknown,
    /// ambiguous or private is an empty list, never a guess
    /// and never the ordinary keyword/name list.
    fn member_completion(
        &mut self,
        sep_idx: usize,
        cursor: usize,
    ) -> Vec<(String, usize, String)> {
        if is_symbol(&self.tokens[sep_idx], ".") {
            if sep_idx == 0 {
                return Vec::new();
            }
            let Some(ty) = self.receiver_type(sep_idx - 1, cursor) else {
                return Vec::new();
            };
            return self
                .member_items(&ty.0, DeclKind::Struct, ty.1, None)
                .unwrap_or_default();
        }
        let Some(before) = sep_idx.checked_sub(1) else {
            return Vec::new();
        };
        // Generic enum variant: `ਚੋਣ<ਕਿਸਮ>::`,
        // `ਮੋਡੀਊਲ::ਚੋਣ<ਕਿਸਮ>::`.
        if matches!(
            &self.tokens[before].kind,
            Kind::Symbol(symbol) if matches!(symbol.as_str(), ">" | ">>")
        ) {
            let Some((enum_ref, _)) = parse_head_backward(&self.tokens, before) else {
                return Vec::new();
            };
            let Some(open) = angle_open(&self.tokens, before) else {
                return Vec::new();
            };
            let Some(args) = type_arg_count(&self.tokens, open, before) else {
                return Vec::new();
            };
            return self
                .member_items(&enum_ref, DeclKind::Enum, TypeContext::Open, Some(args))
                .unwrap_or_default();
        }
        let Some(qualifier) = word_of(&self.tokens[before]) else {
            return Vec::new();
        };
        if is_keyword(qualifier) {
            return Vec::new();
        }
        let qualifier = normalize_name(qualifier);
        // Qualified enum variant: `ਮੋਡੀਊਲ::ਚੋਣ::`.
        if before >= 2 && is_symbol(&self.tokens[before - 1], "::") {
            let Some(module) = word_of(&self.tokens[before - 2]) else {
                return Vec::new();
            };
            if is_keyword(module) {
                return Vec::new();
            }
            let enum_ref = TypeRef {
                module: Some(normalize_name(module)),
                name: qualifier,
            };
            return self
                .member_items(&enum_ref, DeclKind::Enum, TypeContext::Open, None)
                .unwrap_or_default();
        }
        let module_candidate = self.is_own_or_imported(&qualifier);
        let enum_candidate = self.enum_named_exists(&qualifier);
        let local_other = self.decls.iter().any(|decl| {
            decl.name == qualifier
                && decl.scope.is_none()
                && decl.kind != DeclKind::Enum
        }) || self.binding_before(&qualifier, cursor).is_some();
        if module_candidate {
            if enum_candidate || local_other {
                return Vec::new();
            }
            return self.module_items(&qualifier).unwrap_or_default();
        }
        if enum_candidate {
            if local_other {
                return Vec::new();
            }
            let enum_ref = TypeRef {
                module: None,
                name: qualifier,
            };
            return self
                .member_items(&enum_ref, DeclKind::Enum, TypeContext::Open, None)
                .unwrap_or_default();
        }
        if local_other {
            return Vec::new();
        }
        // A `ਬਾਹਰੀ` interface declaration names the item even
        // without the defining module present or imported,
        // exactly as in `resolve_qualified_rhs`.
        let externs: Vec<Decl> = self
            .decls
            .iter()
            .filter(|decl| {
                decl.kind == DeclKind::Function
                    && decl.qualifier.as_deref() == Some(qualifier.as_str())
            })
            .cloned()
            .collect();
        let mut seen = HashSet::new();
        let mut items = Vec::new();
        for decl in &externs {
            if seen.contains(&decl.name) {
                return Vec::new();
            }
            seen.insert(decl.name.clone());
            items.push((
                decl.label.clone(),
                decl.kind.completion_kind(),
                decl.signature.clone(),
            ));
        }
        items
    }

    /// Resolve the identifier at `byte`, or `None` (hover/
    /// definition `null`) for anything unknown, ambiguous or
    /// not lexically determinable.
    fn resolve(&mut self, byte: usize) -> Option<Resolved> {
        let (start, end) = ident_at(&self.source, byte)?;
        if inside_literal(&self.tokens, start) {
            return None;
        }
        let name = normalize_name(&self.source[start..end]);
        let Some(idx) = self.tokens.iter().position(|token| {
            token.start == start && token.end == end && word_of(token).is_some()
        }) else {
            // No token: the identifier is inside a comment.
            // Ordinary lookup may still answer (slice 2
            // behaviour), but a member-looking name must not
            // resolve to a same-named declaration.
            if member_position(&self.source, start) {
                return None;
            }
            return self.ordinary(&name, byte);
        };
        // A field/variant name at its declaration site.
        for decl in &self.types {
            for member in &decl.members {
                if member.name_start == start {
                    return Some(self.same(member.name_start, member.signature.clone()));
                }
            }
        }
        // A declaration name at its own site (including a
        // `ਬਾਹਰੀ ਕੰਮ ਮੋਡੀਊਲ::ਨਾਂ;` interface name).
        if let Some(decl) = self.decls.iter().find(|decl| decl.name_start == start) {
            let (name_start, signature) = (decl.name_start, decl.signature.clone());
            return Some(self.same(name_start, signature));
        }
        let prev_dot = idx > 0 && is_symbol(&self.tokens[idx - 1], ".");
        let prev_colons = idx > 0 && is_symbol(&self.tokens[idx - 1], "::");
        let next_colons = self
            .tokens
            .get(idx + 1)
            .is_some_and(|t| is_symbol(t, "::"));
        let next_generic_qualifier = self
            .tokens
            .get(idx + 1)
            .is_some_and(|t| is_symbol(t, "<"))
            && angle_close(&self.tokens, idx + 1).is_some_and(|close| {
                self.tokens
                    .get(close + 1)
                    .is_some_and(|t| is_symbol(t, "::"))
            });
        if prev_dot {
            if idx < 2 {
                return None;
            }
            let ty = self.receiver_type(idx - 2, byte)?;
            return self
                .member(&ty.0, &name, DeclKind::Struct, ty.1)
                .map(|(resolved, _)| resolved);
        }
        if prev_colons {
            return self.resolve_qualified_rhs(idx, &name, byte);
        }
        if next_colons || next_generic_qualifier {
            return self.resolve_qualifier(idx, &name, byte);
        }
        if let Some(result) = self.literal_field(idx, &name) {
            return result;
        }
        self.ordinary(&name, byte)
    }
}

fn hover_result(uri: &str, source: &str, byte: usize) -> Json {
    let Some((start, _)) = ident_at(source, byte) else {
        return Json::Null;
    };
    let mut resolver = Resolver::new(uri, source);
    let Some(resolved) = resolver.resolve(byte) else {
        return Json::Null;
    };
    let mut value = format!(
        "```nirmal\n{}\n```",
        resolved.signature.replace("```", "")
    );
    if let Some(file_name) = &resolved.file_name {
        // Cross-file hover names its file; same-document hover
        // stays exactly as slice 2 rendered it.
        value.push_str(&format!("\n\n`{}`", file_name.replace('`', "")));
    }
    obj(vec![
        (
            "contents",
            obj(vec![("kind", text("markdown")), ("value", text(&value))]),
        ),
        ("range", range_json(source, start)),
    ])
}

fn definition_result(uri: &str, source: &str, byte: usize) -> Json {
    let mut resolver = Resolver::new(uri, source);
    let Some(resolved) = resolver.resolve(byte) else {
        return Json::Null;
    };
    obj(vec![
        ("uri", text(&resolved.uri)),
        ("range", range_json(&resolved.source, resolved.name_start)),
    ])
}


/// Slice 6: flat document outline. Top-level declarations in
/// source order, each struct/enum followed by its fields /
/// variants (SymbolKind 8 Field / 22 EnumMember) carrying the
/// type name as `containerName`. Locals/parameters are excluded.
/// An unlexable document yields an empty list, never a guess.
fn document_symbol_result(uri: &str, source: &str) -> Json {
    let (tokens, decls) = declarations(source);
    let types = type_declarations(source, &tokens);
    let mut items: Vec<Json> = Vec::new();
    for decl in decls.iter().filter(|d| d.scope.is_none()) {
        items.push(obj(vec![
            ("name", text(&decl.label)),
            ("kind", count(decl.kind.symbol_kind())),
            ("location", obj(vec![("uri", text(uri)), ("range", range_json(source, decl.name_start))])),
        ]));
        if matches!(decl.kind, DeclKind::Struct | DeclKind::Enum) {
            let next = decls.iter().filter(|d| d.scope.is_none() && d.name_start > decl.name_start)
                .map(|d| d.name_start).min().unwrap_or(usize::MAX);
            for ty in types.iter().filter(|t| t.name == decl.name && t.kind == decl.kind) {
                if !ty.members.is_empty()
                    && ty.members.iter().all(|m| decl.name_start < m.name_start && m.name_start < next)
                {
                    let kind = if decl.kind == DeclKind::Struct { 8 } else { 22 };
                    for member in &ty.members {
                        items.push(obj(vec![
                            ("name", text(&member.label)),
                            ("kind", count(kind)),
                            ("location", obj(vec![("uri", text(uri)), ("range", range_json(source, member.name_start))])),
                            ("containerName", text(&decl.label)),
                        ]));
                    }
                }
            }
        }
    }
    Json::Arr(items)
}

/// Slice 6: references within the open document to a declaration
/// in that same document. Member/qualified/cross-file targets,
/// unknown names and malformed positions answer `null` (not a
/// partial list). Word tokens only, so literals/comments never
/// count; member (`.x`/`::x`) and qualifier (`x::`) positions are
/// excluded. A local/parameter target only matches inside its
/// scope at/after its declaration; a top-level target excludes
/// uses shadowed by a same-named local/parameter declared before
/// the use, and other same-named declaration sites.
fn references_result(uri: &str, source: &str, byte: usize, include_decl: bool) -> Json {
    let Some((start, end)) = ident_at(source, byte) else { return Json::Null };
    let name = normalize_name(&source[start..end]);
    let mut resolver = Resolver::new(uri, source);
    let Some(resolved) = resolver.resolve(byte) else { return Json::Null };
    if resolved.file_name.is_some() || resolved.uri != uri {
        return Json::Null;
    }
    let Some(target) = resolver.decls.iter()
        .find(|d| d.name_start == resolved.name_start && d.name == name).cloned()
    else { return Json::Null };
    let decl_sites: HashSet<usize> = resolver.decls.iter().map(|d| d.name_start).collect();
    let member_sites: HashSet<usize> = resolver.types.iter()
        .flat_map(|t| t.members.iter().map(|m| m.name_start)).collect();
    let mut locations = Vec::new();
    for (i, token) in resolver.tokens.iter().enumerate() {
        let Some(word) = word_of(token) else { continue };
        if normalize_name(word) != name || is_keyword(word) { continue; }
        if i > 0 && (is_symbol(&resolver.tokens[i - 1], ".")
            || is_symbol(&resolver.tokens[i - 1], "::")) { continue; }
        if resolver.tokens.get(i + 1).is_some_and(|t| is_symbol(t, "::")) { continue; }
        if member_sites.contains(&token.start) { continue; }
        if decl_sites.contains(&token.start) {
            if token.start == target.name_start && include_decl {
                locations.push(obj(vec![("uri", text(uri)), ("range", range_json(source, token.start))]));
            }
            continue;
        }
        match target.scope {
            Some((scope_start, scope_end)) => {
                if !(scope_start <= token.start && token.start < scope_end
                    && token.start > target.name_start) { continue; }
                let shadowed = resolver.decls.iter().any(|d| {
                    d.name == name && d.name_start > target.name_start
                        && d.name_start < token.start && d.scope == target.scope
                });
                if shadowed { continue; }
            }
            None => {
                let shadowed = resolver.decls.iter().any(|d| {
                    d.name == name && d.name_start < token.start
                        && matches!(d.scope, Some((s, e)) if s <= token.start && token.start < e)
                });
                if shadowed { continue; }
            }
        }
        locations.push(obj(vec![("uri", text(uri)), ("range", range_json(source, token.start))]));
        if locations.len() >= 10000 { break; }
    }
    Json::Arr(locations)
}

fn completion_result(uri: &str, source: &str, byte: usize) -> Json {
    let empty = || {
        obj(vec![
            ("isIncomplete", Json::Bool(false)),
            ("items", Json::Arr(Vec::new())),
        ])
    };
    if byte > source.len() || !source.is_char_boundary(byte) {
        return empty();
    }
    // Prefix: identifier characters immediately before the
    // cursor (the rest of a word after the cursor is the
    // client's to replace, not part of the filter).
    let mut prefix_start = byte;
    while let Some(c) = source[..prefix_start].chars().next_back() {
        if !ident_char(c) {
            break;
        }
        prefix_start -= c.len_utf8();
    }
    let prefix = normalize_name(&source[prefix_start..byte]);
    let mut resolver = Resolver::new(uri, source);
    if inside_literal(&resolver.tokens, byte) {
        return empty();
    }
    // Slice 5 member completion: a `.`/`::` immediately
    // before the prefix offers only that receiver's fields,
    // that enum's variants or that module's items,
    // prefix-filtered; unknown/ambiguous/private is empty,
    // never keywords. A single `:` (a type annotation), a
    // separator with no token (inside a comment or literal),
    // or a prefix that is not a word token also stays empty.
    let before = &source[..prefix_start];
    if before.ends_with('.') || before.ends_with(':') {
        let sep_idx = resolver.tokens.iter().position(|token| {
            token.end == prefix_start
                && (is_symbol(token, ".") || is_symbol(token, "::"))
        });
        let Some(sep_idx) = sep_idx else {
            return empty();
        };
        if prefix_start < byte
            && !resolver
                .tokens
                .iter()
                .any(|token| token.start == prefix_start && word_of(token).is_some())
        {
            return empty();
        }
        let items = resolver
            .member_completion(sep_idx, byte)
            .into_iter()
            .filter(|(label, _, _)| normalize_name(label).starts_with(&prefix))
            .map(|(label, kind, detail)| {
                obj(vec![
                    ("label", text(&label)),
                    ("kind", count(kind)),
                    ("detail", text(&detail)),
                ])
            })
            .collect();
        return obj(vec![
            ("isIncomplete", Json::Bool(false)),
            ("items", Json::Arr(items)),
        ]);
    }
    // Locals/parameters of the enclosing function declared
    // before the cursor first, then top-level names, then
    // keywords; one item per label, nearest meaning wins.
    // Ordinary completion stays single-document (slice 2):
    // sibling names are not offered here.
    let mut items: Vec<Json> = Vec::new();
    let mut seen = HashSet::new();
    let mut offer = |label: &str, kind: usize, detail: &str, items: &mut Vec<Json>| {
        let normalized = normalize_name(label);
        if !normalized.starts_with(&prefix) || !seen.insert(normalized) {
            return;
        }
        items.push(obj(vec![
            ("label", text(label)),
            ("kind", count(kind)),
            ("detail", text(detail)),
        ]));
    };
    for decl in resolver.decls.iter().filter(|decl| match decl.scope {
        Some((start, end)) => start <= byte && byte < end && decl.name_start < byte,
        None => false,
    }) {
        offer(&decl.label, decl.kind.completion_kind(), &decl.signature, &mut items);
    }
    for decl in resolver.decls.iter().filter(|decl| decl.scope.is_none()) {
        offer(&decl.label, decl.kind.completion_kind(), &decl.signature, &mut items);
    }
    for (keyword, detail) in KEYWORDS {
        // CompletionItemKind 14 = Keyword (types included).
        offer(keyword, 14, detail, &mut items);
    }
    obj(vec![
        ("isIncomplete", Json::Bool(false)),
        ("items", Json::Arr(items)),
    ])
}

/// A non-negative integer parameter exactly as written; a
/// negative, fractional or huge position is malformed.
fn as_usize(value: Option<&Json>) -> Option<usize> {
    match value {
        Some(Json::Num(raw))
            if !raw.is_empty() && raw.bytes().all(|b| b.is_ascii_digit()) =>
        {
            raw.parse().ok()
        }
        _ => None,
    }
}

// ------------------------------------------------------------------
// Server state and message dispatch.
// ------------------------------------------------------------------
struct Server {
    documents: HashMap<String, String>,
    initialized: bool,
    shutdown: bool,
    exited: bool,
}

fn result_response(id: &Json, result: Json) -> String {
    obj(vec![
        ("jsonrpc", text("2.0")),
        ("id", id.clone()),
        ("result", result),
    ])
    .render()
}

fn error_response(id: &Json, code: i64, message: &str) -> String {
    obj(vec![
        ("jsonrpc", text("2.0")),
        ("id", id.clone()),
        (
            "error",
            obj(vec![
                ("code", Json::Num(code.to_string())),
                ("message", text(message)),
            ]),
        ),
    ])
    .render()
}

fn initialize_result() -> Json {
    obj(vec![
        (
            "capabilities",
            obj(vec![
                // 1 = Full sync: didChange carries the whole text.
                // Slice 2 advertises exactly what it implements:
                // hover, definition, completion (no resolve);
                // slice 5 adds the `.`/`:` member-completion
                // trigger characters (`::` triggers on `:`).
                ("textDocumentSync", count(1)),
                ("positionEncoding", text("utf-16")),
                ("hoverProvider", Json::Bool(true)),
                ("definitionProvider", Json::Bool(true)),
                // Slice 6: outline + same-document references.
                // Rename is still not implemented/advertised.
                ("documentSymbolProvider", Json::Bool(true)),
                ("referencesProvider", Json::Bool(true)),
                (
                    "completionProvider",
                    obj(vec![
                        ("resolveProvider", Json::Bool(false)),
                        (
                            "triggerCharacters",
                            Json::Arr(vec![text("."), text(":")]),
                        ),
                    ]),
                ),
            ]),
        ),
        (
            "serverInfo",
            obj(vec![
                ("name", text("nirmal")),
                ("version", text(env!("CARGO_PKG_VERSION"))),
            ]),
        ),
    ])
}

impl Server {
    fn new() -> Self {
        Server {
            documents: HashMap::new(),
            initialized: false,
            shutdown: false,
            exited: false,
        }
    }

    /// Handle one message body; returns the message bodies to
    /// send back (responses and publishDiagnostics), in order.
    fn handle(&mut self, body: &str) -> Vec<String> {
        let message = match parse_json(body) {
            Ok(message) => message,
            Err(()) => return vec![error_response(&Json::Null, -32700, "Parse error")],
        };
        if !matches!(message, Json::Obj(_)) {
            // LSP forbids batch requests; anything that is not a
            // single object is an invalid request, never a guess.
            return vec![error_response(&Json::Null, -32600, "Invalid Request")];
        }
        let id = message.get("id").cloned();
        if let Some(id) = &id {
            if !matches!(id, Json::Num(_) | Json::Str(_) | Json::Null) {
                return vec![error_response(&Json::Null, -32600, "Invalid Request")];
            }
        }
        let method = message
            .get("method")
            .and_then(|value| value.as_str())
            .map(|value| value.to_owned());
        let Some(method) = method else {
            // A response to a request we never sent is dropped; a
            // shapeless request is answered with Invalid Request.
            return match id {
                Some(id)
                    if message.get("result").is_none() && message.get("error").is_none() =>
                {
                    vec![error_response(&id, -32600, "Invalid Request")]
                }
                _ => Vec::new(),
            };
        };
        let params = message.get("params").cloned().unwrap_or(Json::Null);
        match method.as_str() {
            "exit" => {
                self.exited = true;
                Vec::new()
            }
            _ if self.shutdown => match id {
                Some(id) => vec![error_response(
                    &id,
                    -32600,
                    "Invalid Request: server is shut down",
                )],
                None => Vec::new(),
            },
            "initialize" => match id {
                Some(id) if self.initialized => {
                    vec![error_response(&id, -32600, "Invalid Request: already initialized")]
                }
                Some(id) => {
                    self.initialized = true;
                    vec![result_response(&id, initialize_result())]
                }
                None => Vec::new(),
            },
            _ if !self.initialized => match id {
                Some(id) => vec![error_response(&id, -32002, "Server not initialized")],
                None => Vec::new(),
            },
            "initialized" => Vec::new(),
            "shutdown" => match id {
                Some(id) => {
                    self.shutdown = true;
                    vec![result_response(&id, Json::Null)]
                }
                None => Vec::new(),
            },
            "textDocument/didOpen" => self.did_open(&params),
            "textDocument/didChange" => self.did_change(&params),
            "textDocument/didClose" => self.did_close(&params),
            // Slice 2/3/4/5 requests: an unknown document or malformed
            // params answer null/empty (fail closed), never an
            // error and never a panic. As notifications (no id)
            // they are ignored, like any other notification.
            "textDocument/hover" => match id {
                Some(id) => vec![result_response(&id, self.hover(&params))],
                None => Vec::new(),
            },
            "textDocument/definition" => match id {
                Some(id) => vec![result_response(&id, self.definition(&params))],
                None => Vec::new(),
            },
            "textDocument/completion" => match id {
                Some(id) => vec![result_response(&id, self.completion(&params))],
                None => Vec::new(),
            },
            "textDocument/documentSymbol" => match id {
                Some(id) => vec![result_response(&id, self.document_symbol(&params))],
                None => Vec::new(),
            },
            "textDocument/references" => match id {
                Some(id) => vec![result_response(&id, self.references(&params))],
                None => Vec::new(),
            },
            _ => match id {
                Some(id) => vec![error_response(&id, -32601, "Method not found")],
                None => Vec::new(),
            },
        }
    }

    fn did_open(&mut self, params: &Json) -> Vec<String> {
        let document = params.get("textDocument");
        let uri = document.and_then(|doc| doc.get("uri")).and_then(|v| v.as_str());
        let source = document
            .and_then(|doc| doc.get("text"))
            .and_then(|v| v.as_str());
        let (Some(uri), Some(source)) = (uri, source) else {
            return Vec::new();
        };
        self.documents.insert(uri.to_owned(), source.to_owned());
        vec![publish(uri, source)]
    }

    fn did_change(&mut self, params: &Json) -> Vec<String> {
        let uri = params
            .get("textDocument")
            .and_then(|doc| doc.get("uri"))
            .and_then(|v| v.as_str());
        let changes = params
            .get("contentChanges")
            .and_then(|value| value.as_arr());
        let (Some(uri), Some(changes)) = (uri, changes) else {
            return Vec::new();
        };
        let Some(last) = changes.last() else {
            return Vec::new();
        };
        if last.get("range").is_some() {
            // Incremental sync was never advertised; applying a
            // ranged edit as if it were the full text would
            // corrupt the document, so keep the old text and
            // publish nothing rather than guess.
            return Vec::new();
        }
        let Some(source) = last.get("text").and_then(|v| v.as_str()) else {
            return Vec::new();
        };
        self.documents.insert(uri.to_owned(), source.to_owned());
        vec![publish(uri, source)]
    }

    fn did_close(&mut self, params: &Json) -> Vec<String> {
        let uri = params
            .get("textDocument")
            .and_then(|doc| doc.get("uri"))
            .and_then(|v| v.as_str());
        let Some(uri) = uri else {
            return Vec::new();
        };
        self.documents.remove(uri);
        vec![publish_cleared(uri)]
    }

    /// (uri, source, byte offset) for a position request, or
    /// `None` for an unknown document or malformed params.
    fn document_position(&self, params: &Json) -> Option<(&str, &str, usize)> {
        let uri = params
            .get("textDocument")
            .and_then(|doc| doc.get("uri"))
            .and_then(|v| v.as_str())?;
        let (uri, source) = self.documents.get_key_value(uri)?;
        let position = params.get("position")?;
        let line = as_usize(position.get("line"))?;
        let character = as_usize(position.get("character"))?;
        let byte = byte_offset(source, line, character)?;
        Some((uri, source, byte))
    }

    fn hover(&self, params: &Json) -> Json {
        match self.document_position(params) {
            Some((uri, source, byte)) => hover_result(uri, source, byte),
            None => Json::Null,
        }
    }

    fn definition(&self, params: &Json) -> Json {
        match self.document_position(params) {
            Some((uri, source, byte)) => definition_result(uri, source, byte),
            None => Json::Null,
        }
    }

    fn document_symbol(&self, params: &Json) -> Json {
        let uri = params.get("textDocument").and_then(|d| d.get("uri")).and_then(|v| v.as_str());
        match uri.and_then(|u| self.documents.get_key_value(u)) {
            Some((uri, source)) => document_symbol_result(uri, source),
            None => Json::Arr(Vec::new()),
        }
    }

    fn references(&self, params: &Json) -> Json {
        let include_decl = match params.get("context").and_then(|c| c.get("includeDeclaration")) {
            Some(Json::Bool(value)) => *value,
            None => true,
            _ => return Json::Null,
        };
        match self.document_position(params) {
            Some((uri, source, byte)) => references_result(uri, source, byte, include_decl),
            None => Json::Null,
        }
    }

    fn completion(&self, params: &Json) -> Json {
        match self.document_position(params) {
            Some((uri, source, byte)) => completion_result(uri, source, byte),
            None => obj(vec![
                ("isIncomplete", Json::Bool(false)),
                ("items", Json::Arr(Vec::new())),
            ]),
        }
    }
}

// ------------------------------------------------------------------
// stdio framing: Content-Length headers, then the body bytes.
// ------------------------------------------------------------------
fn read_message<R: BufRead>(input: &mut R) -> Result<Option<Vec<u8>>, String> {
    let mut length: Option<usize> = None;
    const LINE_LIMIT: usize = 8192;
    let mut remaining = 64 * 1024usize;
    let mut saw_header = false;
    loop {
        let mut line = String::new();
        // Apply the bound before allocating a complete line.
        let read = (&mut *input)
            .take((LINE_LIMIT + 1) as u64)
            .read_line(&mut line)
            .map_err(|e| e.to_string())?;
        remaining = remaining.checked_sub(read).ok_or("lsp: headers too large")?;
        if read == 0 {
            if saw_header {
                return Err("lsp: unexpected EOF in headers".into());
            }
            return Ok(None);
        }
        if line.len() > LINE_LIMIT {
            return Err("lsp: header line too long".into());
        }
        let line = line.trim_end_matches(['\r', '\n']);
        if line.is_empty() {
            break;
        }
        saw_header = true;
        let Some((name, value)) = line.split_once(':') else {
            return Err(format!("lsp: malformed header {line:?}"));
        };
        if name.trim().eq_ignore_ascii_case("content-length") {
            if length.is_some() {
                return Err("lsp: duplicate Content-Length".into());
            }
            let parsed: usize = value
                .trim()
                .parse()
                .map_err(|_| "lsp: invalid Content-Length".to_string())?;
            if parsed > MAX_MESSAGE {
                return Err("lsp: message too large".into());
            }
            length = Some(parsed);
        }
        // Other headers (Content-Type) carry nothing we need.
    }
    let length = length.ok_or("lsp: missing Content-Length")?;
    let mut body = vec![0_u8; length];
    input
        .read_exact(&mut body)
        .map_err(|e| format!("lsp: truncated message: {e}"))?;
    Ok(Some(body))
}

/// Serve until `exit` or EOF. Returns whether a proper
/// `shutdown` request was received first, so the driver can exit
/// with success only for a clean lifecycle (per LSP, `exit`
/// without `shutdown` is an error exit).
pub fn serve<R: BufRead, W: Write>(mut input: R, mut output: W) -> Result<bool, String> {
    let mut server = Server::new();
    loop {
        let Some(body) = read_message(&mut input)? else {
            break;
        };
        let replies = match std::str::from_utf8(&body) {
            Ok(text) => server.handle(text),
            Err(_) => vec![error_response(&Json::Null, -32700, "Parse error")],
        };
        for reply in &replies {
            let frame = format!("Content-Length: {}\r\n\r\n{reply}", reply.len());
            output
                .write_all(frame.as_bytes())
                .map_err(|e| e.to_string())?;
        }
        output.flush().map_err(|e| e.to_string())?;
        if server.exited {
            break;
        }
    }
    Ok(server.shutdown)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn framing_bounds_lines_and_total_before_body() {
        let mut long = Cursor::new(vec![b'x'; 100_000]);
        assert_eq!(read_message(&mut long).unwrap_err(), "lsp: header line too long");
        assert_eq!(long.position(), 8193);
        let mut many = Cursor::new("X: value\r\n".repeat(7000));
        assert_eq!(read_message(&mut many).unwrap_err(), "lsp: headers too large");
        let line = format!("X:{}\r\nContent-Length: 2\r\n\r\n{{}}", "a".repeat(8188));
        assert_eq!(read_message(&mut Cursor::new(line)).unwrap().unwrap(), b"{}");
    }

    fn request(id: i64, method: &str, params: Json) -> String {
        obj(vec![
            ("jsonrpc", text("2.0")),
            ("id", Json::Num(id.to_string())),
            ("method", text(method)),
            ("params", params),
        ])
        .render()
    }

    fn notify(method: &str, params: Json) -> String {
        obj(vec![
            ("jsonrpc", text("2.0")),
            ("method", text(method)),
            ("params", params),
        ])
        .render()
    }

    fn initialized() -> Server {
        let mut server = Server::new();
        let replies = server.handle(&request(1, "initialize", obj(vec![])));
        assert_eq!(replies.len(), 1);
        assert!(server
            .handle(&notify("initialized", obj(vec![])))
            .is_empty());
        server
    }

    fn open(server: &mut Server, uri: &str, source: &str) -> Json {
        let replies = server.handle(&notify(
            "textDocument/didOpen",
            obj(vec![(
                "textDocument",
                obj(vec![
                    ("uri", text(uri)),
                    ("languageId", text("nirmal")),
                    ("version", count(1)),
                    ("text", text(source)),
                ]),
            )]),
        ));
        assert_eq!(replies.len(), 1);
        parse_json(&replies[0]).unwrap()
    }

    fn diagnostics_of(message: &Json) -> &[Json] {
        message
            .get("params")
            .and_then(|params| params.get("diagnostics"))
            .and_then(|value| value.as_arr())
            .unwrap()
    }

    fn num(value: Option<&Json>) -> &str {
        match value {
            Some(Json::Num(raw)) => raw,
            other => panic!("expected number, got {other:?}"),
        }
    }

    #[test]
    fn initialize_response_advertises_slice2() {
        let mut server = Server::new();
        let replies = server.handle(&request(1, "initialize", obj(vec![])));
        assert_eq!(replies.len(), 1);
        let reply = parse_json(&replies[0]).unwrap();
        assert_eq!(num(reply.get("id")), "1");
        let result = reply.get("result").unwrap();
        let capabilities = result.get("capabilities").unwrap();
        assert_eq!(num(capabilities.get("textDocumentSync")), "1");
        assert_eq!(
            capabilities.get("positionEncoding").and_then(|v| v.as_str()),
            Some("utf-16")
        );
        // Slice 2: exactly hover/definition/completion added.
        assert_eq!(capabilities.get("hoverProvider"), Some(&Json::Bool(true)));
        assert_eq!(
            capabilities.get("definitionProvider"),
            Some(&Json::Bool(true))
        );
        assert_eq!(
            capabilities
                .get("completionProvider")
                .and_then(|provider| provider.get("resolveProvider")),
            Some(&Json::Bool(false))
        );
        // Slice 5 member completion triggers after `.`/`::`.
        let triggers = capabilities
            .get("completionProvider")
            .and_then(|provider| provider.get("triggerCharacters"))
            .and_then(|value| value.as_arr())
            .unwrap();
        let triggers: Vec<&str> = triggers.iter().filter_map(|v| v.as_str()).collect();
        assert_eq!(triggers, vec![".", ":"]);
        // Not implemented, so not advertised.
        for absent in ["renameProvider", "formattingProvider"] {
            assert!(capabilities.get(absent).is_none(), "{absent}");
        }
        assert_eq!(
            result
                .get("serverInfo")
                .and_then(|info| info.get("name"))
                .and_then(|v| v.as_str()),
            Some("nirmal")
        );
        // A second initialize is an invalid request, and the
        // shutdown/exit lifecycle completes cleanly.
        let replies = server.handle(&request(2, "initialize", obj(vec![])));
        let reply = parse_json(&replies[0]).unwrap();
        assert_eq!(
            num(reply.get("error").and_then(|e| e.get("code"))),
            "-32600"
        );
        let replies = server.handle(&request(3, "shutdown", Json::Null));
        let reply = parse_json(&replies[0]).unwrap();
        assert_eq!(reply.get("result"), Some(&Json::Null));
        assert!(server.handle(&notify("exit", Json::Null)).is_empty());
        assert!(server.exited && server.shutdown);
    }

    #[test]
    fn lint_warnings_publish_as_severity_two() {
        // Clean-checking document with an unused local: one W001
        // warning, severity 2, never an error.
        let mut server = initialized();
        let source = "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {\n    ਰੱਖ x = 1;\n    ਵਾਪਸ 42;\n}\n";
        let message = open(&mut server, "file:///lint.nirmal", source);
        let diagnostics = diagnostics_of(&message);
        assert_eq!(diagnostics.len(), 1);
        assert_eq!(num(diagnostics[0].get("severity")), "2");
        assert_eq!(
            diagnostics[0].get("code").and_then(|v| v.as_str()),
            Some("W001")
        );
        assert_eq!(
            diagnostics[0].get("source").and_then(|v| v.as_str()),
            Some("nirmal-lint")
        );
    }

    #[test]
    fn diagnostics_for_immutable_source() {
        // The TOOLING.md acceptance case: ਰੱਖ binding reassigned.
        let mut server = initialized();
        let source = concat!(
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {\n",
            "    ਰੱਖ ਕੁੱਲ = 1;\n",
            "    ਕੁੱਲ = 2;\n",
            "    ਵਾਪਸ ਕੁੱਲ;\n",
            "}\n"
        );
        let message = open(&mut server, "file:///immutable.nirmal", source);
        assert_eq!(
            message.get("method").and_then(|v| v.as_str()),
            Some("textDocument/publishDiagnostics")
        );
        assert_eq!(
            message
                .get("params")
                .and_then(|params| params.get("uri"))
                .and_then(|v| v.as_str()),
            Some("file:///immutable.nirmal")
        );
        let diagnostics = diagnostics_of(&message);
        assert_eq!(diagnostics.len(), 1);
        let diagnostic = &diagnostics[0];
        assert_eq!(num(diagnostic.get("severity")), "1");
        assert_eq!(
            diagnostic.get("code").and_then(|v| v.as_str()),
            Some("E103")
        );
        assert_eq!(
            diagnostic.get("source").and_then(|v| v.as_str()),
            Some("nirmal")
        );
        let range = diagnostic.get("range").unwrap();
        let start = range.get("start").unwrap();
        let end = range.get("end").unwrap();
        // Line 3 (0-based 2), ਕੁੱਲ at UTF-16 characters 4..8.
        assert_eq!(num(start.get("line")), "2");
        assert_eq!(num(start.get("character")), "4");
        assert_eq!(num(end.get("line")), "2");
        assert_eq!(num(end.get("character")), "8");
        let shown = diagnostic.get("message").and_then(|v| v.as_str()).unwrap();
        assert!(shown.contains("ਗ਼ਲਤੀ[E103]"), "{shown}");
        assert!(shown.contains("cannot assign to immutable"), "{shown}");
        assert!(
            shown.contains("ਸੁਝਾਅ: ਰੱਖ ਨਾਲ ਬਣੀ ਚੀਜ਼ ਬਦਲੀ ਨਹੀਂ ਜਾ ਸਕਦੀ"),
            "{shown}"
        );
        // A ranged (incremental) change is refused, old text kept.
        let replies = server.handle(&notify(
            "textDocument/didChange",
            obj(vec![
                (
                    "textDocument",
                    obj(vec![("uri", text("file:///immutable.nirmal"))]),
                ),
                (
                    "contentChanges",
                    Json::Arr(vec![obj(vec![
                        ("range", obj(vec![])),
                        ("text", text("x")),
                    ])]),
                ),
            ]),
        ));
        assert!(replies.is_empty());
        // Fixing the file with a full change clears the squiggle.
        let fixed = concat!(
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {\n",
            "    ਬਦਲ ਕੁੱਲ = 1;\n",
            "    ਕੁੱਲ = 2;\n",
            "    ਵਾਪਸ ਕੁੱਲ;\n",
            "}\n"
        );
        let replies = server.handle(&notify(
            "textDocument/didChange",
            obj(vec![
                (
                    "textDocument",
                    obj(vec![("uri", text("file:///immutable.nirmal"))]),
                ),
                (
                    "contentChanges",
                    Json::Arr(vec![obj(vec![("text", text(fixed))])]),
                ),
            ]),
        ));
        assert_eq!(replies.len(), 1);
        let message = parse_json(&replies[0]).unwrap();
        assert!(diagnostics_of(&message).is_empty());
        // didClose clears diagnostics too.
        let replies = server.handle(&notify(
            "textDocument/didClose",
            obj(vec![(
                "textDocument",
                obj(vec![("uri", text("file:///immutable.nirmal"))]),
            )]),
        ));
        assert_eq!(replies.len(), 1);
        let message = parse_json(&replies[0]).unwrap();
        assert!(diagnostics_of(&message).is_empty());
        assert!(server.documents.is_empty());
    }

    #[test]
    fn clean_source_has_empty_diagnostics() {
        let mut server = initialized();
        let message = open(
            &mut server,
            "file:///sum42.nirmal",
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {\n    ਵਾਪਸ 42;\n}\n",
        );
        assert!(diagnostics_of(&message).is_empty());
    }

    #[test]
    fn json_escaping_gurmukhi() {
        // Gurmukhi passes through as UTF-8; quote, backslash,
        // newline and control characters are escaped.
        let value = Json::Str("ਕੰਮ \"x\"\\\n\u{1}".to_string());
        assert_eq!(value.render(), r#""ਕੰਮ \"x\"\\\n\u0001""#);
        // \u escapes decode, including a surrogate pair; a lone
        // surrogate and other malformed JSON fail closed.
        let parsed = parse_json(r#"{"text":"\u0a15\u0a70\u0a2e"}"#).unwrap();
        assert_eq!(parsed.get("text").and_then(|v| v.as_str()), Some("ਕੰਮ"));
        assert_eq!(
            parse_json(r#""\ud83d\ude00""#),
            Ok(Json::Str("😀".to_string()))
        );
        for bad in [
            r#""\ud83d""#,
            r#""\udc00""#,
            "{",
            "{} x",
            "[1,]",
            "{\"a\":1,}",
            "01",
            "\"\n\"",
        ] {
            assert!(parse_json(bad).is_err(), "{bad:?}");
        }
    }

    #[test]
    fn unknown_method_and_malformed_json_fail_closed() {
        // Requests before initialize: -32002, never served.
        let mut server = Server::new();
        let replies = server.handle(&request(1, "shutdown", Json::Null));
        let reply = parse_json(&replies[0]).unwrap();
        assert_eq!(
            num(reply.get("error").and_then(|e| e.get("code"))),
            "-32002"
        );
        let mut server = initialized();
        // Rename is not implemented: unknown method.
        let replies = server.handle(&request(7, "textDocument/rename", obj(vec![])));
        let reply = parse_json(&replies[0]).unwrap();
        assert_eq!(num(reply.get("id")), "7");
        assert_eq!(
            num(reply.get("error").and_then(|e| e.get("code"))),
            "-32601"
        );
        // Unknown notifications are ignored, per LSP.
        assert!(server
            .handle(&notify("$/cancelRequest", obj(vec![("id", count(7))])))
            .is_empty());
        // Malformed JSON: parse error with null id, server lives.
        let replies = server.handle("{not json");
        let reply = parse_json(&replies[0]).unwrap();
        assert_eq!(reply.get("id"), Some(&Json::Null));
        assert_eq!(
            num(reply.get("error").and_then(|e| e.get("code"))),
            "-32700"
        );
        // Framing: a clean lifecycle serves and reports shutdown;
        // exit without shutdown reports false; bad framing errs.
        let frame = |body: &str| format!("Content-Length: {}\r\n\r\n{body}", body.len());
        let input = format!(
            "{}{}{}",
            frame(&request(1, "initialize", obj(vec![]))),
            frame(&request(2, "shutdown", Json::Null)),
            frame(&notify("exit", Json::Null))
        );
        let mut out: Vec<u8> = Vec::new();
        assert_eq!(
            serve(Cursor::new(input.into_bytes()), &mut out),
            Ok(true)
        );
        let out = String::from_utf8(out).unwrap();
        assert!(out.contains("Content-Length: "), "{out}");
        assert!(out.contains("\"textDocumentSync\":1"), "{out}");
        assert!(out.contains("\"result\":null"), "{out}");
        let input = format!(
            "{}{}",
            frame(&request(1, "initialize", obj(vec![]))),
            frame(&notify("exit", Json::Null))
        );
        assert_eq!(
            serve(Cursor::new(input.into_bytes()), Vec::<u8>::new()),
            Ok(false)
        );
        for bad in [
            "Content-Length: nope\r\n\r\n{}",
            "Content-Type: application/vscode-jsonrpc; charset=utf-8\r\n\r\n{}",
            "Content-Length: 2\r\nContent-Length: 2\r\n\r\n{}",
            "Content-Length: 10\r\n\r\n{}",
        ] {
            assert!(
                serve(Cursor::new(bad.as_bytes().to_vec()), Vec::<u8>::new()).is_err(),
                "{bad:?}"
            );
        }
    }

    // ---- Slice 2: hover / definition / completion ----

    const SLICE2_SOURCE: &str = concat!(
        "ਬਣਤਰ ਬਿੰਦੂ { x: ਪੂਰਨ੩੨, y: ਪੂਰਨ੩੨ }\n",
        "ਚੋਣ ਰੰਗ { ਲਾਲ, ਹਰਾ }\n",
        "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਭੰਡਾਰ: [ਪੂਰਨ੩੨; ੪];\n",
        "ਕੰਮ ਜੋੜ(ਅ: ਪੂਰਨ੩੨, ਬ: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ {\n",
        "    ਵਾਪਸ ਅ + ਬ;\n",
        "}\n",
        "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {\n",
        "    ਰੱਖ ਬਿੰਦੂਮੁੱਲ = ਬਿੰਦੂ { x: ੧, y: ੨ };\n",
        "    ਰੱਖ ਰੰਗਮੁੱਲ = ਰੰਗ::ਲਾਲ;\n",
        "    ਰੱਖ ਕੁੱਲ = ਜੋੜ(ਬਿੰਦੂਮੁੱਲ.x, ਭੰਡਾਰ[੦]);\n",
        "    ਵਾਪਸ ਕੁੱਲ;\n",
        "}\n"
    );

    fn position_params(uri: &str, line: usize, character: usize) -> Json {
        obj(vec![
            ("textDocument", obj(vec![("uri", text(uri))])),
            (
                "position",
                obj(vec![("line", count(line)), ("character", count(character))]),
            ),
        ])
    }

    /// Send a request and return its `result`.
    fn call(server: &mut Server, method: &str, params: Json) -> Json {
        let replies = server.handle(&request(9, method, params));
        assert_eq!(replies.len(), 1, "{method}");
        let reply = parse_json(&replies[0]).unwrap();
        assert!(reply.get("error").is_none(), "{method}: {reply:?}");
        reply.get("result").unwrap().clone()
    }

    /// (line, UTF-16 character) of the `nth` occurrence of a
    /// needle, for positions that are not the point of a test.
    fn position_of(source: &str, needle: &str, nth: usize) -> (usize, usize) {
        let byte = source
            .match_indices(needle)
            .nth(nth)
            .map(|(i, _)| i)
            .unwrap();
        let line = source[..byte].matches('\n').count();
        let line_start = source[..byte].rfind('\n').map_or(0, |i| i + 1);
        let character: usize = source[line_start..byte]
            .chars()
            .map(|c| c.len_utf16())
            .sum();
        (line, character)
    }

    fn hover_value(result: &Json) -> &str {
        result
            .get("contents")
            .and_then(|contents| contents.get("value"))
            .and_then(|value| value.as_str())
            .unwrap()
    }

    // ---- Slice 6: documentSymbol / references ----

    #[test]
    fn document_symbol_outline_with_members() {
        let mut server = initialized();
        open(&mut server, "file:///slice6.nirmal", SLICE2_SOURCE);
        let result = call(
            &mut server,
            "textDocument/documentSymbol",
            obj(vec![("textDocument", obj(vec![("uri", text("file:///slice6.nirmal"))]))]),
        );
        let items = result.as_arr().unwrap();
        let names: Vec<(&str, &str, Option<&str>)> = items
            .iter()
            .map(|item| (
                item.get("name").and_then(|v| v.as_str()).unwrap(),
                num(item.get("kind")),
                item.get("containerName").and_then(|v| v.as_str()),
            ))
            .collect();
        assert_eq!(
            names,
            vec![
                ("ਬਿੰਦੂ", "23", None),
                ("x", "8", Some("ਬਿੰਦੂ")),
                ("y", "8", Some("ਬਿੰਦੂ")),
                ("ਰੰਗ", "10", None),
                ("ਲਾਲ", "22", Some("ਰੰਗ")),
                ("ਹਰਾ", "22", Some("ਰੰਗ")),
                ("ਭੰਡਾਰ", "13", None),
                ("ਜੋੜ", "12", None),
                ("ਮੁੱਖ", "12", None),
            ]
        );
        // Unknown document: empty list, never an error/panic.
        let result = call(
            &mut server,
            "textDocument/documentSymbol",
            obj(vec![("textDocument", obj(vec![("uri", text("file:///nope.nirmal"))]))]),
        );
        assert_eq!(result.as_arr().unwrap().len(), 0);
    }

    #[test]
    fn references_same_document_and_shadowing() {
        const SOURCE: &str = concat!(
            "ਕੰਮ ਜੋੜ(ਅ: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਅ; }\n",
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {\n",
            "    ਰੱਖ ਕੁੱਲ = ਜੋੜ(੧) + ਜੋੜ(੨);\n",
            "    ਵਾਪਸ ਕੁੱਲ;\n",
            "}\n",
            "ਕੰਮ ਛਾਂ() -> ਪੂਰਨ੩੨ {\n",
            "    ਰੱਖ ਜੋੜ = ੩;\n",
            "    ਵਾਪਸ ਜੋੜ;\n",
            "}\n",
        );
        let mut server = initialized();
        open(&mut server, "file:///refs.nirmal", SOURCE);
        let refs = |server: &mut Server, needle: &str, nth: usize, include: bool| {
            let (line, character) = position_of(SOURCE, needle, nth);
            let mut params = position_params("file:///refs.nirmal", line, character + 1);
            if let Json::Obj(pairs) = &mut params {
                pairs.push(("context".to_owned(), obj(vec![("includeDeclaration", Json::Bool(include))])));
            }
            call(server, "textDocument/references", params)
        };
        // Function: declaration + two calls; the shadowed local
        // and its use in ਛਾਂ are not references to the function.
        assert_eq!(refs(&mut server, "ਜੋੜ", 1, true).as_arr().unwrap().len(), 3);
        assert_eq!(refs(&mut server, "ਜੋੜ", 1, false).as_arr().unwrap().len(), 2);
        // Local ਕੁੱਲ: declaration + one use.
        assert_eq!(refs(&mut server, "ਕੁੱਲ", 0, true).as_arr().unwrap().len(), 2);
        // Member target and unknown name fail closed to null.
        let mut server2 = initialized();
        open(&mut server2, "file:///slice6.nirmal", SLICE2_SOURCE);
        let (line, character) = position_of(SLICE2_SOURCE, ".x", 0);
        let result = call(
            &mut server2,
            "textDocument/references",
            position_params("file:///slice6.nirmal", line, character + 1),
        );
        assert_eq!(result, Json::Null);
        let result = call(
            &mut server2,
            "textDocument/references",
            position_params("file:///unknown.nirmal", 0, 0),
        );
        assert_eq!(result, Json::Null);
    }

    #[test]
    fn hover_function_returns_signature() {
        let mut server = initialized();
        open(&mut server, "file:///slice2.nirmal", SLICE2_SOURCE);
        // Hover the ਜੋੜ call (second occurrence) in ਮੁੱਖ.
        let (line, character) = position_of(SLICE2_SOURCE, "ਜੋੜ", 1);
        let result = call(
            &mut server,
            "textDocument/hover",
            position_params("file:///slice2.nirmal", line, character + 1),
        );
        assert_eq!(
            result
                .get("contents")
                .and_then(|contents| contents.get("kind"))
                .and_then(|kind| kind.as_str()),
            Some("markdown")
        );
        assert!(
            hover_value(&result)
                .contains("ਕੰਮ ਜੋੜ(ਅ: ਪੂਰਨ੩੨, ਬ: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨"),
            "{}",
            hover_value(&result)
        );
        // Struct, enum and storage declarations hover too.
        for (needle, nth, signature) in [
            // Second ਬਿੰਦੂ is the construction in ਮੁੱਖ.
            ("ਬਿੰਦੂ {", 1, "ਬਣਤਰ ਬਿੰਦੂ { x: ਪੂਰਨ੩੨, y: ਪੂਰਨ੩੨ }"),
            ("ਰੰਗ::", 0, "ਚੋਣ ਰੰਗ { ਲਾਲ, ਹਰਾ }"),
            ("ਭੰਡਾਰ[", 0, "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਭੰਡਾਰ: [ਪੂਰਨ੩੨; ੪]"),
        ] {
            let (line, character) = position_of(SLICE2_SOURCE, needle, nth);
            let result = call(
                &mut server,
                "textDocument/hover",
                position_params("file:///slice2.nirmal", line, character),
            );
            assert!(
                hover_value(&result).contains(signature),
                "{needle}: {}",
                hover_value(&result)
            );
        }
        // A parameter use hovers its parameter declaration.
        let (line, character) = position_of(SLICE2_SOURCE, "ਅ +", 0);
        let result = call(
            &mut server,
            "textDocument/hover",
            position_params("file:///slice2.nirmal", line, character),
        );
        assert!(hover_value(&result).contains("ਅ: ਪੂਰਨ੩੨"), "{}", hover_value(&result));
    }

    #[test]
    fn definition_returns_declaration_location() {
        let mut server = initialized();
        open(&mut server, "file:///slice2.nirmal", SLICE2_SOURCE);
        let (line, character) = position_of(SLICE2_SOURCE, "ਜੋੜ", 1);
        let result = call(
            &mut server,
            "textDocument/definition",
            position_params("file:///slice2.nirmal", line, character + 1),
        );
        assert_eq!(
            result.get("uri").and_then(|uri| uri.as_str()),
            Some("file:///slice2.nirmal")
        );
        // Declaration name on line 3 (0-based): ਕੰਮ(3) + space,
        // so ਜੋੜ spans UTF-16 characters 4..7.
        let range = result.get("range").unwrap();
        let start = range.get("start").unwrap();
        let end = range.get("end").unwrap();
        assert_eq!(num(start.get("line")), "3");
        assert_eq!(num(start.get("character")), "4");
        assert_eq!(num(end.get("line")), "3");
        assert_eq!(num(end.get("character")), "7");
    }

    #[test]
    fn completion_filters_by_prefix() {
        let mut server = initialized();
        // Cursor right after the typed prefix ਜੋ inside ਮੁੱਖ,
        // after the ਕੁੱਲ binding above it.
        let source = concat!(
            "ਕੰਮ ਜੋੜ(ਅ: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ {\n",
            "    ਵਾਪਸ ਅ;\n",
            "}\n",
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {\n",
            "    ਰੱਖ ਕੁੱਲ = ੧;\n",
            "    ਵਾਪਸ ਜੋ\n",
            "}\n"
        );
        open(&mut server, "file:///complete.nirmal", source);
        let (line, character) = position_of(source, "ਜੋ\n", 0);
        let result = call(
            &mut server,
            "textDocument/completion",
            // After ਜੋ: 2 UTF-16 units past its start.
            position_params("file:///complete.nirmal", line, character + 2),
        );
        let items = result.get("items").and_then(|v| v.as_arr()).unwrap();
        let labels: Vec<&str> = items
            .iter()
            .filter_map(|item| item.get("label").and_then(|v| v.as_str()))
            .collect();
        assert_eq!(labels, vec!["ਜੋੜ"]);
        // Function kind (3) with its signature as detail.
        assert_eq!(num(items[0].get("kind")), "3");
        assert_eq!(
            items[0].get("detail").and_then(|v| v.as_str()),
            Some("ਕੰਮ ਜੋੜ(ਅ: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨")
        );
        // Empty prefix: keywords, top-level names and the local
        // in scope are all offered, each with a kind.
        let (line, character) = position_of(source, "ਵਾਪਸ ਜੋ", 0);
        let result = call(
            &mut server,
            "textDocument/completion",
            position_params("file:///complete.nirmal", line, character),
        );
        let items = result.get("items").and_then(|v| v.as_arr()).unwrap();
        let labels: Vec<&str> = items
            .iter()
            .filter_map(|item| item.get("label").and_then(|v| v.as_str()))
            .collect();
        for expected in ["ਕੰਮ", "ਰੱਖ", "ਪੂਰਨ੩੨", "ਜੋੜ", "ਮੁੱਖ", "ਕੁੱਲ"] {
            assert!(labels.contains(&expected), "{expected}: {labels:?}");
        }
        // ਅ is a parameter of ਜੋੜ, not of ਮੁੱਖ: not offered here.
        assert!(!labels.contains(&"ਅ"), "{labels:?}");
        assert!(items.iter().all(|item| item.get("kind").is_some()
            && item.get("detail").and_then(|v| v.as_str()).is_some()));
    }

    #[test]
    fn hover_unknown_identifier_is_null() {
        let mut server = initialized();
        let source = "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {\n    ਵਾਪਸ ਅਣਜਾਣ;\n}\n";
        open(&mut server, "file:///unknown.nirmal", source);
        let (line, character) = position_of(source, "ਅਣਜਾਣ", 0);
        for method in ["textDocument/hover", "textDocument/definition"] {
            let result = call(
                &mut server,
                method,
                position_params("file:///unknown.nirmal", line, character + 1),
            );
            assert_eq!(result, Json::Null, "{method}");
            // Unknown document: null, not an error.
            let result = call(
                &mut server,
                method,
                position_params("file:///never-opened.nirmal", 0, 0),
            );
            assert_eq!(result, Json::Null, "{method}");
            // Malformed params: null, never a panic.
            for params in [
                obj(vec![]),
                position_params("file:///unknown.nirmal", 99, 0),
                position_params("file:///unknown.nirmal", 1, 999),
            ] {
                assert_eq!(call(&mut server, method, params), Json::Null, "{method}");
            }
        }
        // Completion for an unknown document is an empty list.
        let result = call(
            &mut server,
            "textDocument/completion",
            position_params("file:///never-opened.nirmal", 0, 0),
        );
        assert!(result
            .get("items")
            .and_then(|items| items.as_arr())
            .unwrap()
            .is_empty());
    }

    #[test]
    fn gurmukhi_position_hover_and_definition() {
        // ਕੁੱਲ is ਕ + ੁ + ੱ + ਲ: combining marks are separate
        // UTF-16 units (and multi-byte in UTF-8). Hard-coded
        // positions, counted by hand, pin the conversion.
        let mut server = initialized();
        let source = concat!(
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {\n",
            "    ਰੱਖ ਕੁੱਲ = ੧;\n",
            "    ਵਾਪਸ ਕੁੱਲ;\n",
            "}\n"
        );
        open(&mut server, "file:///gurmukhi.nirmal", source);
        // Line 2: 4 spaces, ਵਾਪਸ (4 units), space, then ਕੁੱਲ at
        // characters 9..13; character 11 is the ੱ combining mark.
        let result = call(
            &mut server,
            "textDocument/hover",
            position_params("file:///gurmukhi.nirmal", 2, 11),
        );
        assert!(hover_value(&result).contains("ਰੱਖ ਕੁੱਲ"), "{}", hover_value(&result));
        // The hover range covers the whole identifier.
        let range = result.get("range").unwrap();
        assert_eq!(num(range.get("start").unwrap().get("character")), "9");
        assert_eq!(num(range.get("end").unwrap().get("character")), "13");
        // Definition: the binding name on line 1, characters
        // 8..12 (4 spaces, ਰੱਖ = 3 units, space).
        let result = call(
            &mut server,
            "textDocument/definition",
            position_params("file:///gurmukhi.nirmal", 2, 11),
        );
        let range = result.get("range").unwrap();
        let start = range.get("start").unwrap();
        let end = range.get("end").unwrap();
        assert_eq!(num(start.get("line")), "1");
        assert_eq!(num(start.get("character")), "8");
        assert_eq!(num(end.get("line")), "1");
        assert_eq!(num(end.get("character")), "12");
    }

    // ---- Slice 3: cross-file hover / definition ----

    /// A unique temp directory, removed on drop. The stored
    /// path is canonicalized so URIs built from it match the
    /// canonical sibling URIs the server hands back.
    struct TempDir(PathBuf);

    impl TempDir {
        fn new(label: &str) -> Self {
            use std::sync::atomic::{AtomicUsize, Ordering};
            static COUNTER: AtomicUsize = AtomicUsize::new(0);
            let unique = COUNTER.fetch_add(1, Ordering::SeqCst);
            let path = std::env::temp_dir().join(format!(
                "nirmal-lsp-{}-{label}-{unique}",
                std::process::id()
            ));
            fs::create_dir_all(&path).unwrap();
            TempDir(fs::canonicalize(&path).unwrap())
        }

        fn write(&self, name: &str, contents: &str) {
            fs::write(self.0.join(name), contents).unwrap();
        }

        fn uri(&self, name: &str) -> String {
            path_to_file_uri(&self.0.join(name)).unwrap()
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    const SIBLING_FN: &str = concat!(
        "// ਸਹਾਇਕ ਫਾਈਲ\n",
        "ਕੰਮ ਜੋੜ(ਅ: ਪੂਰਨ੩੨, ਬ: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ {\n",
        "    ਵਾਪਸ ਅ + ਬ;\n",
        "}\n"
    );
    const MAIN_CALLS_SIBLING: &str = concat!(
        "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {\n",
        "    ਵਾਪਸ ਜੋੜ(੧, ੨);\n",
        "}\n"
    );

    #[test]
    fn cross_file_definition_resolves_sibling_function() {
        // A space in the directory and a Gurmukhi sibling
        // filename both percent-encode in the returned URI.
        // The open document is never written to disk: an
        // unsaved buffer still resolves against its directory.
        let dir = TempDir::new("cross file");
        dir.write("ਸਹਾਇਕ.nirmal", SIBLING_FN);
        let main_uri = dir.uri("main.nirmal");
        let mut server = initialized();
        open(&mut server, &main_uri, MAIN_CALLS_SIBLING);
        let (line, character) = position_of(MAIN_CALLS_SIBLING, "ਜੋੜ", 0);
        let result = call(
            &mut server,
            "textDocument/definition",
            position_params(&main_uri, line, character + 1),
        );
        let uri = result.get("uri").and_then(|uri| uri.as_str()).unwrap();
        assert_eq!(uri, dir.uri("ਸਹਾਇਕ.nirmal"));
        assert!(uri.contains("%20"), "{uri}");
        assert!(!uri.contains(' '), "{uri}");
        assert!(uri.ends_with(".nirmal"), "{uri}");
        // Declaration name in the sibling: line 1 (after the
        // comment), ਕੰਮ(3) + space, so ਜੋੜ spans 4..7.
        let range = result.get("range").unwrap();
        let start = range.get("start").unwrap();
        let end = range.get("end").unwrap();
        assert_eq!(num(start.get("line")), "1");
        assert_eq!(num(start.get("character")), "4");
        assert_eq!(num(end.get("line")), "1");
        assert_eq!(num(end.get("character")), "7");
        // Ordinary completion stays single-document: the
        // sibling name is not offered for the ਜੋ prefix
        // (slice 5 member completion is a separate path).
        let result = call(
            &mut server,
            "textDocument/completion",
            position_params(&main_uri, line, character + 2),
        );
        let labels: Vec<&str> = result
            .get("items")
            .and_then(|items| items.as_arr())
            .unwrap()
            .iter()
            .filter_map(|item| item.get("label").and_then(|v| v.as_str()))
            .collect();
        assert!(!labels.contains(&"ਜੋੜ"), "{labels:?}");
    }

    #[test]
    fn cross_file_hover_resolves_sibling_declaration() {
        let dir = TempDir::new("cross-hover");
        dir.write(
            "lib.nirmal",
            concat!(
                "ਬਣਤਰ ਬਿੰਦੂ { x: ਪੂਰਨ੩੨, y: ਪੂਰਨ੩੨ }\n",
                "ਚੋਣ ਰੰਗ { ਲਾਲ, ਹਰਾ }\n",
                "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਭੰਡਾਰ: [ਪੂਰਨ੩੨; ੪];\n",
                "ਕੰਮ ਜੋੜ(ਅ: ਪੂਰਨ੩੨, ਬ: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ {\n",
                "    ਵਾਪਸ ਅ + ਬ;\n",
                "}\n"
            ),
        );
        let main = concat!(
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {\n",
            "    ਰੱਖ ਅ = ਬਿੰਦੂ { x: ੧, y: ੨ };\n",
            "    ਰੱਖ ਬ = ਰੰਗ::ਲਾਲ;\n",
            "    ਰੱਖ ਸ = ਜੋੜ(੧, ੨);\n",
            "    ਵਾਪਸ ਭੰਡਾਰ[੦];\n",
            "}\n"
        );
        let main_uri = dir.uri("main.nirmal");
        let mut server = initialized();
        open(&mut server, &main_uri, main);
        for (needle, signature) in [
            ("ਬਿੰਦੂ {", "ਬਣਤਰ ਬਿੰਦੂ { x: ਪੂਰਨ੩੨, y: ਪੂਰਨ੩੨ }"),
            ("ਰੰਗ::", "ਚੋਣ ਰੰਗ { ਲਾਲ, ਹਰਾ }"),
            ("ਜੋੜ(", "ਕੰਮ ਜੋੜ(ਅ: ਪੂਰਨ੩੨, ਬ: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨"),
            ("ਭੰਡਾਰ[", "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਭੰਡਾਰ: [ਪੂਰਨ੩੨; ੪]"),
        ] {
            let (line, character) = position_of(main, needle, 0);
            let result = call(
                &mut server,
                "textDocument/hover",
                position_params(&main_uri, line, character),
            );
            let value = hover_value(&result);
            assert!(value.contains(signature), "{needle}: {value}");
            // Cross-file hover names the declaring file.
            assert!(value.contains("`lib.nirmal`"), "{needle}: {value}");
        }
    }

    #[test]
    fn cross_file_local_declaration_shadows_sibling() {
        // Single-document behaviour wins: a local binding and a
        // same-document top-level declaration both shadow a
        // sibling declaration of the same name.
        let dir = TempDir::new("cross-shadow");
        dir.write("lib.nirmal", SIBLING_FN);
        let mut server = initialized();
        let local_main = concat!(
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {\n",
            "    ਰੱਖ ਜੋੜ = ੧;\n",
            "    ਵਾਪਸ ਜੋੜ;\n",
            "}\n"
        );
        let local_uri = dir.uri("main.nirmal");
        open(&mut server, &local_uri, local_main);
        let (line, character) = position_of(local_main, "ਜੋੜ;", 0);
        let result = call(
            &mut server,
            "textDocument/hover",
            position_params(&local_uri, line, character),
        );
        assert!(
            hover_value(&result).contains("ਰੱਖ ਜੋੜ"),
            "{}",
            hover_value(&result)
        );
        let result = call(
            &mut server,
            "textDocument/definition",
            position_params(&local_uri, line, character),
        );
        assert_eq!(
            result.get("uri").and_then(|uri| uri.as_str()),
            Some(local_uri.as_str())
        );
        // Top-level declaration in the open document shadows too.
        let top_main = concat!(
            "ਕੰਮ ਜੋੜ(ਅ: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ {\n",
            "    ਵਾਪਸ ਅ;\n",
            "}\n",
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {\n",
            "    ਵਾਪਸ ਜੋੜ(੧);\n",
            "}\n"
        );
        let top_uri = dir.uri("other.nirmal");
        open(&mut server, &top_uri, top_main);
        let (line, character) = position_of(top_main, "ਜੋੜ(੧)", 0);
        let result = call(
            &mut server,
            "textDocument/definition",
            position_params(&top_uri, line, character),
        );
        assert_eq!(
            result.get("uri").and_then(|uri| uri.as_str()),
            Some(top_uri.as_str())
        );
        let range = result.get("range").unwrap();
        assert_eq!(num(range.get("start").unwrap().get("line")), "0");
    }

    #[test]
    fn cross_file_missing_or_unreadable_sibling_is_null() {
        let dir = TempDir::new("cross-missing");
        // Non-UTF-8 sibling and a directory wearing a .nirmal
        // name: both skipped, never a panic or a guess.
        fs::write(dir.0.join("bad.nirmal"), [0xff, 0xfe, 0xfd]).unwrap();
        fs::create_dir(dir.0.join("dir.nirmal")).unwrap();
        let main_uri = dir.uri("main.nirmal");
        let mut server = initialized();
        open(&mut server, &main_uri, MAIN_CALLS_SIBLING);
        let (line, character) = position_of(MAIN_CALLS_SIBLING, "ਜੋੜ", 0);
        for method in ["textDocument/hover", "textDocument/definition"] {
            let result = call(
                &mut server,
                method,
                position_params(&main_uri, line, character),
            );
            assert_eq!(result, Json::Null, "{method}");
        }
        // Document in a directory that does not exist on disk.
        let missing_uri = path_to_file_uri(&dir.0.join("missing").join("main.nirmal")).unwrap();
        open(&mut server, &missing_uri, MAIN_CALLS_SIBLING);
        for method in ["textDocument/hover", "textDocument/definition"] {
            let result = call(
                &mut server,
                method,
                position_params(&missing_uri, line, character),
            );
            assert_eq!(result, Json::Null, "{method}");
        }
        // A non-file URI has no directory to scan, but its
        // single-document declarations still resolve.
        let untitled = "untitled:Untitled-1";
        let source = concat!(
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {\n",
            "    ਰੱਖ ਕੁੱਲ = ੧;\n",
            "    ਵਾਪਸ ਕੁੱਲ + ਜੋੜ(੧, ੨);\n",
            "}\n"
        );
        open(&mut server, untitled, source);
        let (line, character) = position_of(source, "ਜੋੜ", 0);
        let result = call(
            &mut server,
            "textDocument/definition",
            position_params(untitled, line, character),
        );
        assert_eq!(result, Json::Null);
        let (line, character) = position_of(source, "ਕੁੱਲ +", 0);
        let result = call(
            &mut server,
            "textDocument/hover",
            position_params(untitled, line, character),
        );
        assert!(hover_value(&result).contains("ਰੱਖ ਕੁੱਲ"), "{}", hover_value(&result));
    }

    #[test]
    fn cross_file_does_not_escape_document_directory() {
        // URI parsing itself rejects traversal shapes.
        for bad in [
            "file:///tmp/%2e%2e%2fetc/passwd.nirmal",
            "file:///tmp/../etc/passwd.nirmal",
            "file:///tmp/./main.nirmal",
            "file://example.com/tmp/main.nirmal",
            "https://example.com/main.nirmal",
            "file:relative/main.nirmal",
            "file:///tmp/main.nirmal?query",
        ] {
            assert!(file_uri_to_path(bad).is_none(), "{bad}");
        }
        assert_eq!(
            file_uri_to_path("file://localhost/tmp/main.nirmal"),
            Some(PathBuf::from("/tmp/main.nirmal"))
        );
        // A declaration in the parent directory is not a
        // sibling, and a symlink inside the directory pointing
        // out of it is not followed.
        let dir = TempDir::new("cross-escape");
        dir.write("outside.nirmal", SIBLING_FN);
        let proj = dir.0.join("proj");
        fs::create_dir(&proj).unwrap();
        #[cfg(unix)]
        std::os::unix::fs::symlink(dir.0.join("outside.nirmal"), proj.join("link.nirmal"))
            .unwrap();
        let main_uri = path_to_file_uri(&proj.join("main.nirmal")).unwrap();
        let mut server = initialized();
        open(&mut server, &main_uri, MAIN_CALLS_SIBLING);
        let (line, character) = position_of(MAIN_CALLS_SIBLING, "ਜੋੜ", 0);
        for method in ["textDocument/hover", "textDocument/definition"] {
            let result = call(
                &mut server,
                method,
                position_params(&main_uri, line, character),
            );
            assert_eq!(result, Json::Null, "{method}");
        }
    }

    #[test]
    fn cross_file_ambiguous_sibling_declarations_are_null() {
        // Two sibling files declare the same top-level name:
        // ambiguous, so null rather than picking one.
        let dir = TempDir::new("cross-ambiguous");
        dir.write("a.nirmal", SIBLING_FN);
        dir.write(
            "b.nirmal",
            "ਕੰਮ ਜੋੜ(ਅ: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ {\n    ਵਾਪਸ ਅ;\n}\n",
        );
        let main_uri = dir.uri("main.nirmal");
        let mut server = initialized();
        open(&mut server, &main_uri, MAIN_CALLS_SIBLING);
        let (line, character) = position_of(MAIN_CALLS_SIBLING, "ਜੋੜ", 0);
        for method in ["textDocument/hover", "textDocument/definition"] {
            let result = call(
                &mut server,
                method,
                position_params(&main_uri, line, character),
            );
            assert_eq!(result, Json::Null, "{method}");
        }
    }

    #[test]
    fn cross_file_caps_file_count_and_size() {
        // File-count cap: the declaring file sorts after
        // MAX_SIBLING_FILES empty siblings, so it is not
        // scanned and the answer is null.
        let dir = TempDir::new("cross-cap-count");
        for i in 0..MAX_SIBLING_FILES {
            dir.write(&format!("a{i:03}.nirmal"), "");
        }
        dir.write("zzz.nirmal", SIBLING_FN);
        let main_uri = dir.uri("main.nirmal");
        let mut server = initialized();
        open(&mut server, &main_uri, MAIN_CALLS_SIBLING);
        let (line, character) = position_of(MAIN_CALLS_SIBLING, "ਜੋੜ", 0);
        let result = call(
            &mut server,
            "textDocument/definition",
            position_params(&main_uri, line, character),
        );
        assert_eq!(result, Json::Null);
        // Size cap: an oversized sibling is skipped unread,
        // while a small sibling in the same directory still
        // resolves.
        let dir = TempDir::new("cross-cap-size");
        let big = format!(
            "ਕੰਮ ਵੱਡਾ() -> ਪੂਰਨ੩੨ {{\n    ਵਾਪਸ ੧;\n}}\n{}",
            "//x\n".repeat(300_000)
        );
        assert!(big.len() > MAX_SIBLING_BYTES);
        dir.write("big.nirmal", &big);
        dir.write(
            "small.nirmal",
            "ਕੰਮ ਛੋਟਾ() -> ਪੂਰਨ੩੨ {\n    ਵਾਪਸ ੨;\n}\n",
        );
        let main = concat!(
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {\n",
            "    ਰੱਖ ਅ = ਵੱਡਾ();\n",
            "    ਵਾਪਸ ਛੋਟਾ();\n",
            "}\n"
        );
        let main_uri = dir.uri("main.nirmal");
        open(&mut server, &main_uri, main);
        let (line, character) = position_of(main, "ਵੱਡਾ", 0);
        let result = call(
            &mut server,
            "textDocument/hover",
            position_params(&main_uri, line, character),
        );
        assert_eq!(result, Json::Null);
        let (line, character) = position_of(main, "ਛੋਟਾ", 0);
        let result = call(
            &mut server,
            "textDocument/hover",
            position_params(&main_uri, line, character),
        );
        assert!(
            hover_value(&result).contains("ਕੰਮ ਛੋਟਾ() -> ਪੂਰਨ੩੨"),
            "{}",
            hover_value(&result)
        );
    }

    #[test]
    fn cross_file_member_position_still_null() {
        // Slice 4 member resolution fails closed here: the
        // receiver binding and the enum are both unknown, so
        // a name after `.` or `::` stays null even when a
        // sibling declares a top-level name like it.
        let dir = TempDir::new("cross-member");
        dir.write("lib.nirmal", SIBLING_FN);
        let main = concat!(
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {\n",
            "    ਰੱਖ ਅ = ਬਿੰਦੂਮੁੱਲ.ਜੋੜ;\n",
            "    ਰੱਖ ਬ = ਰੰਗ::ਜੋੜ;\n",
            "    ਵਾਪਸ ਅ;\n",
            "}\n"
        );
        let main_uri = dir.uri("main.nirmal");
        let mut server = initialized();
        open(&mut server, &main_uri, main);
        for nth in [0, 1] {
            let (line, character) = position_of(main, "ਜੋੜ", nth);
            for method in ["textDocument/hover", "textDocument/definition"] {
                let result = call(
                    &mut server,
                    method,
                    position_params(&main_uri, line, character),
                );
                assert_eq!(result, Json::Null, "{method} nth={nth}");
            }
        }
    }
    // ---- Slice 4: field / variant / qualified resolution ----

    fn hover_at(
        server: &mut Server,
        uri: &str,
        source: &str,
        needle: &str,
        nth: usize,
        offset: usize,
    ) -> Json {
        let (line, character) = position_of(source, needle, nth);
        call(
            server,
            "textDocument/hover",
            position_params(uri, line, character + offset),
        )
    }

    fn definition_at(
        server: &mut Server,
        uri: &str,
        source: &str,
        needle: &str,
        nth: usize,
        offset: usize,
    ) -> Json {
        let (line, character) = position_of(source, needle, nth);
        call(
            server,
            "textDocument/definition",
            position_params(uri, line, character + offset),
        )
    }

    fn assert_member_null(
        server: &mut Server,
        uri: &str,
        source: &str,
        needle: &str,
        nth: usize,
        offset: usize,
    ) {
        for method in ["textDocument/hover", "textDocument/definition"] {
            let (line, character) = position_of(source, needle, nth);
            let result = call(
                server,
                method,
                position_params(uri, line, character + offset),
            );
            assert_eq!(result, Json::Null, "{method} {needle}");
        }
    }

    fn assert_definition_range(
        result: &Json,
        uri: &str,
        line: &str,
        start: &str,
        end: &str,
    ) {
        assert_eq!(result.get("uri").and_then(|uri| uri.as_str()), Some(uri));
        let range = result.get("range").unwrap();
        assert_eq!(num(range.get("start").unwrap().get("line")), line);
        assert_eq!(num(range.get("start").unwrap().get("character")), start);
        assert_eq!(num(range.get("end").unwrap().get("line")), line);
        assert_eq!(num(range.get("end").unwrap().get("character")), end);
    }

    #[test]
    fn field_hover_and_definition_from_param_and_local() {
        // Receiver types come from a parameter annotation, a
        // struct-literal initializer, a copy, a call result, a
        // chained nominal field, and a call receiver directly.
        // ਬਾਹਰ also has an `x` field: the receiver type, not
        // the field name alone, decides the answer.
        let source = concat!(
            "ਬਣਤਰ ਬਿੰਦੂ { x: ਪੂਰਨ੩੨, y: ਪੂਰਨ੩੨ }\n",
            "ਬਣਤਰ ਬਾਹਰ { inner: ਬਿੰਦੂ, x: ਤਰਕ }\n",
            "ਕੰਮ ਬਣਾਓ() -> ਬਿੰਦੂ { ਵਾਪਸ ਬਿੰਦੂ { x: ੧, y: ੨ }; }\n",
            "ਕੰਮ ਜੋੜ(p: ਬਿੰਦੂ, b: ਬਾਹਰ) -> ਪੂਰਨ੩੨ {\n",
            "    ਰੱਖ q = ਬਿੰਦੂ { x: ੩, y: ੪ };\n",
            "    ਰੱਖ r = q;\n",
            "    ਰੱਖ s = ਬਣਾਓ();\n",
            "    ਵਾਪਸ p.x + q.y + r.x + s.y + b.inner.x + ਬਣਾਓ().x;\n",
            "}\n"
        );
        let uri = "file:///field.nirmal";
        let mut server = initialized();
        open(&mut server, uri, source);
        for (needle, offset, signature) in [
            ("p.x", 2, "ਬਿੰਦੂ.x: ਪੂਰਨ੩੨"),
            ("q.y", 2, "ਬਿੰਦੂ.y: ਪੂਰਨ੩੨"),
            ("r.x", 2, "ਬਿੰਦੂ.x: ਪੂਰਨ੩੨"),
            ("s.y", 2, "ਬਿੰਦੂ.y: ਪੂਰਨ੩੨"),
            ("b.inner", 2, "ਬਾਹਰ.inner: ਬਿੰਦੂ"),
            ("inner.x", 6, "ਬਿੰਦੂ.x: ਪੂਰਨ੩੨"),
            ("ਬਣਾਓ().x", 7, "ਬਿੰਦੂ.x: ਪੂਰਨ੩੨"),
            // Field name in the struct-literal construction.
            ("q = ਬਿੰਦੂ { x:", 12, "ਬਿੰਦੂ.x: ਪੂਰਨ੩੨"),
            // Field name at its declaration site.
            ("ਬਣਤਰ ਬਿੰਦੂ { x:", 13, "ਬਿੰਦੂ.x: ਪੂਰਨ੩੨"),
        ] {
            let result = hover_at(&mut server, uri, source, needle, 0, offset);
            assert!(
                hover_value(&result).contains(signature),
                "{needle}: {}",
                hover_value(&result)
            );
        }
        // Definition of p.x: the field name in the ਬਿੰਦੂ
        // declaration, line 0, UTF-16 characters 13..14.
        let result = definition_at(&mut server, uri, source, "p.x", 0, 2);
        assert_definition_range(&result, uri, "0", "13", "14");
        // Slice 5 member completion: after `p.` the fields
        // of ਬਿੰਦੂ are offered (full coverage in the slice 5
        // tests below).
        let (line, character) = position_of(source, "p.x", 0);
        let result = call(
            &mut server,
            "textDocument/completion",
            position_params(uri, line, character + 2),
        );
        let labels: Vec<&str> = result
            .get("items")
            .and_then(|items| items.as_arr())
            .unwrap()
            .iter()
            .filter_map(|item| item.get("label").and_then(|v| v.as_str()))
            .collect();
        assert_eq!(labels, vec!["x", "y"]);
    }

    #[test]
    fn field_unknown_or_ambiguous_is_null() {
        // Duplicate struct declarations make the receiver type
        // ambiguous; unknown/scalar/reference receiver types,
        // an unknown call result, an unknown receiver binding
        // and an unknown field all fail closed, even though a
        // top-level function is named `x`.
        let source = concat!(
            "ਬਣਤਰ ਬਿੰਦੂ { x: ਪੂਰਨ੩੨ }\n",
            "ਬਣਤਰ ਬਿੰਦੂ { x: ਤਰਕ }\n",
            "ਕੰਮ x() -> ਪੂਰਨ੩੨ { ਵਾਪਸ ੧; }\n",
            "ਕੰਮ ਵੇਖੋ(d: &ਬਿੰਦੂ) -> ਪੂਰਨ੩੨ { ਵਾਪਸ d.x; }\n",
            "ਕੰਮ ਮੁੱਖ(a: ਬਿੰਦੂ, b: ਅਣਜਾਣ, c: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ {\n",
            "    ਰੱਖ s = ਅਣਜਾਣਕੰਮ();\n",
            "    ਵਾਪਸ a.x + a.z + b.x + c.x + s.x + ਅਣਜਾਣ.x;\n",
            "}\n"
        );
        let uri = "file:///field-null.nirmal";
        let mut server = initialized();
        open(&mut server, uri, source);
        for (needle, offset) in [
            ("a.x", 2),
            ("a.z", 2),
            ("b.x", 2),
            ("c.x", 2),
            ("d.x", 2),
            ("s.x", 2),
            ("ਅਣਜਾਣ.x", 6),
        ] {
            assert_member_null(&mut server, uri, source, needle, 0, offset);
        }
    }

    #[test]
    fn variant_hover_and_definition() {
        let source = concat!(
            "ਚੋਣ ਰੰਗ { ਲਾਲ, ਹਰਾ(ਪੂਰਨ੩੨) }\n",
            "ਚੋਣ ਡੱਬਾ<T> { ਭਰਿਆ(T), ਖਾਲੀਰੂਪ }\n",
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {\n",
            "    ਰੱਖ a = ਰੰਗ::ਲਾਲ;\n",
            "    ਰੱਖ b = ਰੰਗ::ਹਰਾ(੧);\n",
            "    ਰੱਖ c = ਡੱਬਾ<ਪੂਰਨ੩੨>::ਭਰਿਆ(੨);\n",
            "    ਰੱਖ d = ਡੱਬਾ::ਖਾਲੀਰੂਪ;\n",
            "    ਰੱਖ e = ਰੰਗ::ਨੀਲਾ;\n",
            "    ਰੱਖ f = ਅਣਜਾਣ::ਲਾਲ;\n",
            "    ਰੱਖ g = ਚੋਣਵਾਂ::ਕੁਝ(੧);\n",
            "    ਰੱਖ h = ਡੱਬਾ<ਪੂਰਨ੩੨, ਪੂਰਨ੩੨>::ਭਰਿਆ(੨);\n",
            "    ਵਾਪਸ ੧;\n",
            "}\n"
        );
        let uri = "file:///variant.nirmal";
        let mut server = initialized();
        open(&mut server, uri, source);
        for (needle, offset, signature) in [
            ("ਰੰਗ::ਲਾਲ", 5, "ਰੰਗ::ਲਾਲ"),
            ("ਰੰਗ::ਹਰਾ", 5, "ਰੰਗ::ਹਰਾ(ਪੂਰਨ੩੨)"),
            ("ਭਰਿਆ(੨);\n    ਰੱਖ d", 0, "ਡੱਬਾ::ਭਰਿਆ(T)"),
            ("ਖਾਲੀਰੂਪ;", 0, "ਡੱਬਾ::ਖਾਲੀਰੂਪ"),
            // Variant name at its declaration site.
            ("ਚੋਣ ਰੰਗ { ਲਾਲ,", 10, "ਰੰਗ::ਲਾਲ"),
        ] {
            let result = hover_at(&mut server, uri, source, needle, 0, offset);
            assert!(
                hover_value(&result).contains(signature),
                "{needle}: {}",
                hover_value(&result)
            );
        }
        // Definition of ਰੰਗ::ਲਾਲ: the variant name in the
        // declaration, line 0, UTF-16 characters 10..13.
        let result = definition_at(&mut server, uri, source, "ਰੰਗ::ਲਾਲ", 0, 5);
        assert_definition_range(&result, uri, "0", "10", "13");
        // Unknown variant, unknown enum, a built-in enum with
        // no source declaration, and a generic type-argument
        // count mismatch all fail closed.
        for (needle, offset) in [
            ("ਰੰਗ::ਨੀਲਾ", 5),
            ("ਅਣਜਾਣ::ਲਾਲ", 7),
            ("ਚੋਣਵਾਂ::ਕੁਝ", 8),
            ("ਭਰਿਆ(੨);\n    ਵਾਪਸ", 0),
        ] {
            assert_member_null(&mut server, uri, source, needle, 0, offset);
        }
    }

    #[test]
    fn qualified_module_hover_and_definition() {
        let dir = TempDir::new("qualified");
        dir.write(
            "math.nirmal",
            concat!(
                "ਮੋਡੀਊਲ ਗਣਿਤ;\n",
                "ਜਨਤਕ ਕੰਮ ਜੋੜ(ਅ: ਪੂਰਨ੩੨, ਬ: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ {\n",
                "    ਵਾਪਸ ਅ + ਬ;\n",
                "}\n",
                "ਜਨਤਕ ਕੰਮ ਪਛਾਣ<T>(ਮੁੱਲ: T) -> T {\n",
                "    ਵਾਪਸ ਮੁੱਲ;\n",
                "}\n",
                "ਬਣਤਰ ਬਿੰਦੂ { x: ਪੂਰਨ੩੨ }\n",
                "ਚੋਣ ਰੰਗ { ਲਾਲ, ਹਰਾ }\n",
                "ਕੰਮ ਲੁਕਿਆ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ ੧; }\n"
            ),
        );
        let main = concat!(
            "ਮੋਡੀਊਲ ਪਰਖ;\n",
            "ਵਰਤ ਗਣਿਤ;\n",
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {\n",
            "    ਰੱਖ a = ਗਣਿਤ::ਜੋੜ(੧, ੨);\n",
            "    ਰੱਖ b = ਗਣਿਤ::ਪਛਾਣ<ਪੂਰਨ੩੨>(੩);\n",
            "    ਰੱਖ c = ਗਣਿਤ::ਬਿੰਦੂ { x: ੪ };\n",
            "    ਰੱਖ d = ਗਣਿਤ::ਰੰਗ::ਲਾਲ;\n",
            "    ਰੱਖ e = c.x;\n",
            "    ਵਾਪਸ a + e;\n",
            "}\n"
        );
        let main_uri = dir.uri("main.nirmal");
        let math_uri = dir.uri("math.nirmal");
        let mut server = initialized();
        open(&mut server, &main_uri, main);
        // Qualified function: definition in the sibling module
        // file, line 1, ਜੋੜ at UTF-16 characters 9..12; hover
        // shows the signature and names the file.
        let result = definition_at(&mut server, &main_uri, main, "ਜੋੜ(੧", 0, 0);
        assert_definition_range(&result, &math_uri, "1", "9", "12");
        let result = hover_at(&mut server, &main_uri, main, "ਜੋੜ(੧", 0, 0);
        let value = hover_value(&result);
        assert!(
            value.contains("ਜਨਤਕ ਕੰਮ ਜੋੜ(ਅ: ਪੂਰਨ੩੨, ਬ: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨"),
            "{value}"
        );
        assert!(value.contains("`math.nirmal`"), "{value}");
        // The module qualifier itself resolves to the
        // `ਮੋਡੀਊਲ ਗਣਿਤ;` declaration, line 0, characters 7..11.
        let result = definition_at(&mut server, &main_uri, main, "ਗਣਿਤ::ਜੋੜ", 0, 0);
        assert_definition_range(&result, &math_uri, "0", "7", "11");
        let result = hover_at(&mut server, &main_uri, main, "ਗਣਿਤ::ਜੋੜ", 0, 0);
        assert!(hover_value(&result).contains("ਮੋਡੀਊਲ ਗਣਿਤ"), "{}", hover_value(&result));
        // Generic qualified function, qualified struct
        // construction, the enum in `ਮੋਡੀਊਲ::ਚੋਣ::ਰੂਪ`, the
        // variant itself, and a field through the qualified
        // struct type.
        for (needle, offset, signature) in [
            ("ਪਛਾਣ<", 0, "ਜਨਤਕ ਕੰਮ ਪਛਾਣ<T>(ਮੁੱਲ: T) -> T"),
            ("ਬਿੰਦੂ {", 0, "ਬਣਤਰ ਬਿੰਦੂ { x: ਪੂਰਨ੩੨ }"),
            ("ਰੰਗ::ਲਾਲ", 0, "ਚੋਣ ਰੰਗ { ਲਾਲ, ਹਰਾ }"),
            ("ਲਾਲ;", 0, "ਰੰਗ::ਲਾਲ"),
            ("c.x", 2, "ਬਿੰਦੂ.x: ਪੂਰਨ੩੨"),
        ] {
            let result = hover_at(&mut server, &main_uri, main, needle, 0, offset);
            let value = hover_value(&result);
            assert!(value.contains(signature), "{needle}: {value}");
            assert!(value.contains("`math.nirmal`"), "{needle}: {value}");
        }
        // Variant and field definitions land in the sibling.
        let result = definition_at(&mut server, &main_uri, main, "ਲਾਲ;", 0, 0);
        assert_definition_range(&result, &math_uri, "8", "10", "13");
        let result = definition_at(&mut server, &main_uri, main, "c.x", 0, 2);
        assert_definition_range(&result, &math_uri, "7", "13", "14");
        // A qualified name in the open document's own module
        // resolves without an import, private or not.
        let own = concat!(
            "ਮੋਡੀਊਲ ਪਰਖ;\n",
            "ਕੰਮ ਜੋੜ(ਅ: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਅ; }\n",
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਪਰਖ::ਜੋੜ(੧); }\n"
        );
        let own_uri = dir.uri("own.nirmal");
        open(&mut server, &own_uri, own);
        let result = definition_at(&mut server, &own_uri, own, "ਜੋੜ(੧", 0, 0);
        assert_definition_range(&result, &own_uri, "1", "4", "7");
    }

    #[test]
    fn qualified_private_missing_or_ambiguous_is_null() {
        let dir = TempDir::new("qualified-null");
        dir.write(
            "math.nirmal",
            concat!(
                "ਮੋਡੀਊਲ ਗਣਿਤ;\n",
                "ਜਨਤਕ ਕੰਮ ਜੋੜ(ਅ: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਅ; }\n",
                "ਜਨਤਕ ਕੰਮ ਪਛਾਣ<T>(ਮੁੱਲ: T) -> T { ਵਾਪਸ ਮੁੱਲ; }\n",
                "ਕੰਮ ਲੁਕਿਆ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ ੧; }\n"
            ),
        );
        let main = concat!(
            "ਮੋਡੀਊਲ ਪਰਖ;\n",
            "ਵਰਤ ਗਣਿਤ;\n",
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {\n",
            "    ਰੱਖ a = ਗਣਿਤ::ਲੁਕਿਆ();\n",
            "    ਰੱਖ b = ਗਣਿਤ::ਅਣਜਾਣਕੰਮ();\n",
            "    ਰੱਖ c = ਗਣਿਤ::ਪਛਾਣ<ਪੂਰਨ੩੨, ਪੂਰਨ੩੨>(੧);\n",
            "    ਰੱਖ d = ਹੋਰ::ਜੋੜ(੧);\n",
            "    ਵਾਪਸ ੧;\n",
            "}\n"
        );
        let main_uri = dir.uri("main.nirmal");
        let mut server = initialized();
        open(&mut server, &main_uri, main);
        // Private function, unknown item, generic
        // type-argument count mismatch, unimported module.
        for needle in ["ਲੁਕਿਆ()", "ਅਣਜਾਣਕੰਮ()", "ਪਛਾਣ<", "ਹੋਰ::ਜੋੜ"] {
            let offset = if needle == "ਹੋਰ::ਜੋੜ" { 5 } else { 0 };
            assert_member_null(&mut server, &main_uri, main, needle, 0, offset);
        }
        // Missing import: the sibling module exists, but
        // without `ਵਰਤ ਗਣਿਤ;` the qualified name is null.
        let no_import = concat!(
            "ਮੋਡੀਊਲ ਪਰਖ;\n",
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਗਣਿਤ::ਜੋੜ(੧); }\n"
        );
        let no_import_uri = dir.uri("no-import.nirmal");
        open(&mut server, &no_import_uri, no_import);
        assert_member_null(&mut server, &no_import_uri, no_import, "ਜੋੜ(੧", 0, 0);
        // Two sibling files declaring the same module are
        // ambiguous, even when both declare the item.
        let dir = TempDir::new("qualified-ambiguous-module");
        for name in ["a.nirmal", "b.nirmal"] {
            dir.write(
                name,
                concat!(
                    "ਮੋਡੀਊਲ ਗਣਿਤ;\n",
                    "ਜਨਤਕ ਕੰਮ ਜੋੜ(ਅ: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਅ; }\n"
                ),
            );
        }
        let main = concat!(
            "ਮੋਡੀਊਲ ਪਰਖ;\n",
            "ਵਰਤ ਗਣਿਤ;\n",
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਗਣਿਤ::ਜੋੜ(੧); }\n"
        );
        let main_uri = dir.uri("main.nirmal");
        open(&mut server, &main_uri, main);
        assert_member_null(&mut server, &main_uri, main, "ਜੋੜ(੧", 0, 0);
        // A qualifier that is both an imported module and a
        // local enum is ambiguous for both meanings.
        let dir = TempDir::new("qualified-ambiguous-qualifier");
        dir.write(
            "math.nirmal",
            concat!(
                "ਮੋਡੀਊਲ ਗਣਿਤ;\n",
                "ਜਨਤਕ ਕੰਮ ਜੋੜ(ਅ: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਅ; }\n"
            ),
        );
        let main = concat!(
            "ਮੋਡੀਊਲ ਪਰਖ;\n",
            "ਵਰਤ ਗਣਿਤ;\n",
            "ਚੋਣ ਗਣਿਤ { ਲਾਲ }\n",
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {\n",
            "    ਰੱਖ a = ਗਣਿਤ::ਜੋੜ(੧);\n",
            "    ਰੱਖ b = ਗਣਿਤ::ਲਾਲ;\n",
            "    ਵਾਪਸ a;\n",
            "}\n"
        );
        let main_uri = dir.uri("main.nirmal");
        open(&mut server, &main_uri, main);
        assert_member_null(&mut server, &main_uri, main, "ਜੋੜ(੧", 0, 0);
        assert_member_null(&mut server, &main_uri, main, "ਲਾਲ;", 0, 0);
    }

    #[test]
    fn cross_file_field_and_variant_resolution() {
        // A bare struct/enum type declared in a sibling file
        // (slice 3 universe) carries its fields/variants with
        // it; the same type declared in two siblings is
        // ambiguous and fails closed.
        let main = concat!(
            "ਕੰਮ ਮੁੱਖ(p: ਬਿੰਦੂ) -> ਪੂਰਨ੩੨ {\n",
            "    ਰੱਖ a = ਰੰਗ::ਲਾਲ;\n",
            "    ਵਾਪਸ p.x;\n",
            "}\n"
        );
        let dir = TempDir::new("cross-member-ok");
        dir.write(
            "lib.nirmal",
            concat!(
                "ਬਣਤਰ ਬਿੰਦੂ { x: ਪੂਰਨ੩੨, y: ਪੂਰਨ੩੨ }\n",
                "ਚੋਣ ਰੰਗ { ਲਾਲ, ਹਰਾ }\n"
            ),
        );
        let main_uri = dir.uri("main.nirmal");
        let lib_uri = dir.uri("lib.nirmal");
        let mut server = initialized();
        open(&mut server, &main_uri, main);
        let result = hover_at(&mut server, &main_uri, main, "p.x", 0, 2);
        let value = hover_value(&result);
        assert!(value.contains("ਬਿੰਦੂ.x: ਪੂਰਨ੩੨"), "{value}");
        assert!(value.contains("`lib.nirmal`"), "{value}");
        let result = definition_at(&mut server, &main_uri, main, "p.x", 0, 2);
        assert_definition_range(&result, &lib_uri, "0", "13", "14");
        let result = hover_at(&mut server, &main_uri, main, "ਲਾਲ;", 0, 0);
        let value = hover_value(&result);
        assert!(value.contains("ਰੰਗ::ਲਾਲ"), "{value}");
        assert!(value.contains("`lib.nirmal`"), "{value}");
        let result = definition_at(&mut server, &main_uri, main, "ਲਾਲ;", 0, 0);
        assert_definition_range(&result, &lib_uri, "1", "10", "13");

        let dir = TempDir::new("cross-member-ambiguous");
        for name in ["a.nirmal", "b.nirmal"] {
            dir.write(
                name,
                concat!(
                    "ਬਣਤਰ ਬਿੰਦੂ { x: ਪੂਰਨ੩੨ }\n",
                    "ਚੋਣ ਰੰਗ { ਲਾਲ }\n"
                ),
            );
        }
        let main_uri = dir.uri("main.nirmal");
        open(&mut server, &main_uri, main);
        assert_member_null(&mut server, &main_uri, main, "p.x", 0, 2);
        assert_member_null(&mut server, &main_uri, main, "ਲਾਲ;", 0, 0);
    }

    // ---- Slice 5: member completion ----

    /// Completion items at a needle+offset as
    /// (label, kind, detail) triples, in offered order.
    fn completion_at(
        server: &mut Server,
        uri: &str,
        source: &str,
        needle: &str,
        nth: usize,
        offset: usize,
    ) -> Vec<(String, String, String)> {
        let (line, character) = position_of(source, needle, nth);
        let result = call(
            server,
            "textDocument/completion",
            position_params(uri, line, character + offset),
        );
        result
            .get("items")
            .and_then(|items| items.as_arr())
            .unwrap()
            .iter()
            .map(|item| {
                (
                    item.get("label").and_then(|v| v.as_str()).unwrap().to_owned(),
                    num(item.get("kind")).to_owned(),
                    item.get("detail").and_then(|v| v.as_str()).unwrap().to_owned(),
                )
            })
            .collect()
    }

    fn completion_labels(
        server: &mut Server,
        uri: &str,
        source: &str,
        needle: &str,
        nth: usize,
        offset: usize,
    ) -> Vec<String> {
        completion_at(server, uri, source, needle, nth, offset)
            .into_iter()
            .map(|(label, _, _)| label)
            .collect()
    }

    #[test]
    fn field_completion_from_receiver_type() {
        // Receiver types come from a parameter annotation, a
        // struct-literal initializer, a copy, a chained
        // nominal field and a call receiver directly, exactly
        // the slice 4 inference. ਬਾਹਰ has its own fields, so
        // the receiver type decides the list.
        let source = concat!(
            "ਬਣਤਰ ਬਿੰਦੂ { x: ਪੂਰਨ੩੨, y: ਪੂਰਨ੩੨ }\n",
            "ਬਣਤਰ ਬਾਹਰ { inner: ਬਿੰਦੂ, z: ਤਰਕ }\n",
            "ਕੰਮ ਬਣਾਓ() -> ਬਿੰਦੂ { ਵਾਪਸ ਬਿੰਦੂ { x: ੧, y: ੨ }; }\n",
            "ਕੰਮ ਮੁੱਖ(p: ਬਿੰਦੂ, b: ਬਾਹਰ) -> ਪੂਰਨ੩੨ {\n",
            "    ਰੱਖ q = ਬਿੰਦੂ { x: ੩, y: ੪ };\n",
            "    ਰੱਖ r = q;\n",
            "    ਵਾਪਸ p. + q. + r. + b. + b.inner. + ਬਣਾਓ().;\n",
            "}\n"
        );
        let uri = "file:///field-complete.nirmal";
        let mut server = initialized();
        open(&mut server, uri, source);
        for (needle, offset, labels) in [
            ("p. +", 2, vec!["x", "y"]),
            ("q. +", 2, vec!["x", "y"]),
            ("r. +", 2, vec!["x", "y"]),
            ("b. +", 2, vec!["inner", "z"]),
            ("b.inner. +", 8, vec!["x", "y"]),
            ("ਬਣਾਓ().;", 7, vec!["x", "y"]),
        ] {
            assert_eq!(
                completion_labels(&mut server, uri, source, needle, 0, offset),
                labels,
                "{needle}"
            );
        }
        // Field kind (5) with the hover signature as detail.
        let items = completion_at(&mut server, uri, source, "p. +", 0, 2);
        assert_eq!(items[0].1, "5");
        assert_eq!(items[0].2, "ਬਿੰਦੂ.x: ਪੂਰਨ੩੨");
        assert_eq!(items[1].2, "ਬਿੰਦੂ.y: ਪੂਰਨ੩੨");
        // A typed prefix filters, as ordinary completion
        // does; a prefix no field matches is empty, never
        // keywords.
        let prefixed = concat!(
            "ਬਣਤਰ ਬਿੰਦੂ { x: ਪੂਰਨ੩੨, y: ਪੂਰਨ੩੨ }\n",
            "ਕੰਮ ਮੁੱਖ(p: ਬਿੰਦੂ) -> ਪੂਰਨ੩੨ { ਵਾਪਸ p.x + p.z; }\n"
        );
        let prefixed_uri = "file:///field-prefix.nirmal";
        open(&mut server, prefixed_uri, prefixed);
        assert_eq!(
            completion_labels(&mut server, prefixed_uri, prefixed, "p.x", 0, 3),
            vec!["x"]
        );
        assert!(completion_labels(&mut server, prefixed_uri, prefixed, "p.z", 0, 3)
            .is_empty());
    }

    #[test]
    fn field_completion_unknown_or_ambiguous_is_empty() {
        // Duplicate struct declarations make the receiver
        // type ambiguous; unknown/scalar receiver types and
        // an unknown receiver binding fail closed. A `.`
        // inside a comment or string literal and a single
        // `:` annotation colon offer nothing either.
        let source = concat!(
            "ਬਣਤਰ ਬਿੰਦੂ { x: ਪੂਰਨ੩੨ }\n",
            "ਬਣਤਰ ਬਿੰਦੂ { x: ਤਰਕ }\n",
            "ਕੰਮ ਮੁੱਖ(a: ਬਿੰਦੂ, b: ਅਣਜਾਣ, c: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ {\n",
            "    // p.x\n",
            "    ਰੱਖ s = \"p.x\";\n",
            "    ਰੱਖ t: ਪੂਰਨ੩੨ = ੧;\n",
            "    ਵਾਪਸ a. + b. + c. + ਅਣਜਾਣ.;\n",
            "}\n"
        );
        let uri = "file:///field-complete-null.nirmal";
        let mut server = initialized();
        open(&mut server, uri, source);
        for (needle, offset) in [
            ("a. +", 2),
            ("b. +", 2),
            ("c. +", 2),
            ("ਅਣਜਾਣ.;", 6),
            ("// p.x", 6),
            ("\"p.x\"", 4),
            ("ਰੱਖ t:", 6),
        ] {
            assert!(
                completion_labels(&mut server, uri, source, needle, 0, offset).is_empty(),
                "{needle}"
            );
        }
    }

    #[test]
    fn variant_completion_after_colons() {
        let source = concat!(
            "ਚੋਣ ਰੰਗ { ਲਾਲ, ਹਰਾ(ਪੂਰਨ੩੨) }\n",
            "ਚੋਣ ਡੱਬਾ<T> { ਭਰਿਆ(T), ਖਾਲੀਰੂਪ }\n",
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {\n",
            "    ਰੱਖ a = ਰੰਗ::;\n",
            "    ਰੱਖ b = ਰੰਗ::ਲਾ;\n",
            "    ਰੱਖ c = ਡੱਬਾ<ਪੂਰਨ੩੨>::;\n",
            "    ਰੱਖ d = ਡੱਬਾ<ਪੂਰਨ੩੨, ਪੂਰਨ੩੨>::;\n",
            "    ਰੱਖ e = ਅਣਜਾਣ::;\n",
            "    ਰੱਖ f = ਚੋਣਵਾਂ::;\n",
            "    ਵਾਪਸ ੧;\n",
            "}\n"
        );
        let uri = "file:///variant-complete.nirmal";
        let mut server = initialized();
        open(&mut server, uri, source);
        let items = completion_at(&mut server, uri, source, "ਰੰਗ::;", 0, 5);
        let labels: Vec<&str> = items.iter().map(|(label, _, _)| label.as_str()).collect();
        assert_eq!(labels, vec!["ਲਾਲ", "ਹਰਾ"]);
        // EnumMember kind (20) with the hover signature as
        // detail, payload included.
        assert_eq!(items[0].1, "20");
        assert_eq!(items[0].2, "ਰੰਗ::ਲਾਲ");
        assert_eq!(items[1].2, "ਰੰਗ::ਹਰਾ(ਪੂਰਨ੩੨)");
        // A typed prefix filters the variants.
        assert_eq!(
            completion_labels(&mut server, uri, source, "ਰੰਗ::ਲਾ;", 0, 7),
            vec!["ਲਾਲ"]
        );
        // Generic enum variants, with the type-argument
        // count checked exactly as hover checks it.
        assert_eq!(
            completion_labels(&mut server, uri, source, "ਡੱਬਾ<ਪੂਰਨ੩੨>::;", 0, 14),
            vec!["ਭਰਿਆ", "ਖਾਲੀਰੂਪ"]
        );
        assert!(completion_labels(
            &mut server,
            uri,
            source,
            "ਡੱਬਾ<ਪੂਰਨ੩੨, ਪੂਰਨ੩੨>::;",
            0,
            22
        )
        .is_empty());
        // Unknown enum and a built-in enum with no source
        // declaration fail closed.
        assert!(completion_labels(&mut server, uri, source, "ਅਣਜਾਣ::;", 0, 7).is_empty());
        assert!(completion_labels(&mut server, uri, source, "ਚੋਣਵਾਂ::;", 0, 8).is_empty());
    }

    #[test]
    fn module_member_completion_public_only() {
        // An imported sibling module offers its public
        // function/struct/enum items (never the private
        // function), its enum's variants after a second
        // `::`, and the fields of its qualified struct type.
        let dir = TempDir::new("module-complete");
        dir.write(
            "math.nirmal",
            concat!(
                "ਮੋਡੀਊਲ ਗਣਿਤ;\n",
                "ਜਨਤਕ ਕੰਮ ਜੋੜ(ਅ: ਪੂਰਨ੩੨, ਬ: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ {\n",
                "    ਵਾਪਸ ਅ + ਬ;\n",
                "}\n",
                "ਬਣਤਰ ਬਿੰਦੂ { x: ਪੂਰਨ੩੨, y: ਪੂਰਨ੩੨ }\n",
                "ਚੋਣ ਰੰਗ { ਲਾਲ, ਹਰਾ }\n",
                "ਕੰਮ ਲੁਕਿਆ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ ੧; }\n"
            ),
        );
        let main = concat!(
            "ਮੋਡੀਊਲ ਪਰਖ;\n",
            "ਵਰਤ ਗਣਿਤ;\n",
            "ਕੰਮ ਮੁੱਖ(p: ਗਣਿਤ::ਬਿੰਦੂ) -> ਪੂਰਨ੩੨ {\n",
            "    ਰੱਖ a = ਗਣਿਤ::;\n",
            "    ਰੱਖ b = ਗਣਿਤ::ਜੋ;\n",
            "    ਰੱਖ c = ਗਣਿਤ::ਰੰਗ::;\n",
            "    ਵਾਪਸ p.;\n",
            "}\n"
        );
        let main_uri = dir.uri("main.nirmal");
        let mut server = initialized();
        open(&mut server, &main_uri, main);
        let items = completion_at(&mut server, &main_uri, main, "ਗਣਿਤ::;", 0, 6);
        let labels: Vec<&str> = items.iter().map(|(label, _, _)| label.as_str()).collect();
        assert_eq!(labels, vec!["ਜੋੜ", "ਬਿੰਦੂ", "ਰੰਗ"]);
        assert!(!labels.contains(&"ਲੁਕਿਆ"), "{labels:?}");
        // Function/struct/enum kinds with signatures.
        let kinds: Vec<&str> = items.iter().map(|(_, kind, _)| kind.as_str()).collect();
        assert_eq!(kinds, vec!["3", "22", "13"]);
        assert_eq!(items[0].2, "ਜਨਤਕ ਕੰਮ ਜੋੜ(ਅ: ਪੂਰਨ੩੨, ਬ: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨");
        // A typed prefix filters module items too.
        assert_eq!(
            completion_labels(&mut server, &main_uri, main, "ਗਣਿਤ::ਜੋ;", 0, 8),
            vec!["ਜੋੜ"]
        );
        assert_eq!(
            completion_labels(&mut server, &main_uri, main, "ਗਣਿਤ::ਰੰਗ::;", 0, 11),
            vec!["ਲਾਲ", "ਹਰਾ"]
        );
        assert_eq!(
            completion_labels(&mut server, &main_uri, main, "p.;", 0, 2),
            vec!["x", "y"]
        );
        // The own module offers its items without an import,
        // private functions included.
        let own = concat!(
            "ਮੋਡੀਊਲ ਪਰਖ;\n",
            "ਕੰਮ ਜੋੜ(ਅ: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਅ; }\n",
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਪਰਖ::; }\n"
        );
        let own_uri = dir.uri("own.nirmal");
        open(&mut server, &own_uri, own);
        assert_eq!(
            completion_labels(&mut server, &own_uri, own, "ਪਰਖ::;", 0, 5),
            vec!["ਜੋੜ", "ਮੁੱਖ"]
        );
        // Without the import the sibling module offers
        // nothing, and a qualifier that is both an imported
        // module and a local enum is ambiguous: empty.
        let no_import = concat!(
            "ਮੋਡੀਊਲ ਪਰਖ;\n",
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਗਣਿਤ::; }\n"
        );
        let no_import_uri = dir.uri("no-import.nirmal");
        open(&mut server, &no_import_uri, no_import);
        assert!(completion_labels(
            &mut server,
            &no_import_uri,
            no_import,
            "ਗਣਿਤ::;",
            0,
            6
        )
        .is_empty());
        let ambiguous = concat!(
            "ਮੋਡੀਊਲ ਪਰਖ;\n",
            "ਵਰਤ ਗਣਿਤ;\n",
            "ਚੋਣ ਗਣਿਤ { ਲਾਲ }\n",
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਗਣਿਤ::; }\n"
        );
        let ambiguous_uri = dir.uri("ambiguous.nirmal");
        open(&mut server, &ambiguous_uri, ambiguous);
        assert!(completion_labels(
            &mut server,
            &ambiguous_uri,
            ambiguous,
            "ਗਣਿਤ::;",
            0,
            6
        )
        .is_empty());
        // A bare struct/enum type declared in a unique
        // sibling file carries its fields/variants into
        // completion, as it does into hover/definition.
        let dir = TempDir::new("module-complete-bare");
        dir.write(
            "lib.nirmal",
            concat!(
                "ਬਣਤਰ ਬਿੰਦੂ { x: ਪੂਰਨ੩੨, y: ਪੂਰਨ੩੨ }\n",
                "ਚੋਣ ਰੰਗ { ਲਾਲ, ਹਰਾ }\n"
            ),
        );
        let bare = concat!(
            "ਕੰਮ ਮੁੱਖ(p: ਬਿੰਦੂ) -> ਪੂਰਨ੩੨ {\n",
            "    ਰੱਖ a = ਰੰਗ::;\n",
            "    ਵਾਪਸ p.;\n",
            "}\n"
        );
        let bare_uri = dir.uri("main.nirmal");
        open(&mut server, &bare_uri, bare);
        assert_eq!(
            completion_labels(&mut server, &bare_uri, bare, "ਰੰਗ::;", 0, 5),
            vec!["ਲਾਲ", "ਹਰਾ"]
        );
        assert_eq!(
            completion_labels(&mut server, &bare_uri, bare, "p.;", 0, 2),
            vec!["x", "y"]
        );
    }

}
