// SPDX-License-Identifier: Apache-2.0
//! LSP slices 1+2+3 (docs/TOOLING.md): stdio JSON-RPC,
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
//! read from disk at request time (see `sibling_lookup` for the
//! caps and fail-closed rules). Declaration lookup is lexical
//! (the AST carries no declaration spans): it finds top-level
//! functions/structs/enums/storage plus `ਰੱਖ`/`ਬਦਲ` bindings
//! and parameters of the enclosing function, declared before
//! the cursor. It does not resolve fields, enum variants,
//! qualified (`::`) names, subdirectories, or `ਮਿਲਾਨ` arm
//! bindings, and a document that does not lex yields no
//! declarations (hover/definition `null`, completion keywords
//! only).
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
use crate::{check, lex, modules, normalize_name, parser, Kind, Token};
use std::collections::HashMap;
use std::fs;
use std::io::{BufRead, Read, Write};
use std::path::{Path, PathBuf};

/// Largest accepted message body. A source document bigger than
/// this is refused, never truncated into a guessed parse.
const MAX_MESSAGE: usize = 64 * 1024 * 1024;
/// Deepest accepted JSON nesting; deeper input is malformed for
/// our purposes, not a stack-overflow invitation.
const MAX_DEPTH: usize = 128;
/// Slice 3 caps: at most this many sibling `.nirmal` files are
/// scanned for one hover/definition request (in sorted filename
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

fn publish(uri: &str, source: &str) -> String {
    let diagnostics = match check_source(source) {
        Ok(()) => Vec::new(),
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
// Slices 2+3: hover, definition, completion. Completion stays
// single-document; hover/definition fall back to sibling files
// (slice 3 section below).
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
    fn completion_kind(self) -> usize {
        match self {
            DeclKind::Function => 3,
            DeclKind::Local | DeclKind::Parameter | DeclKind::Storage => 6,
            DeclKind::Enum => 13,
            DeclKind::Struct => 22,
        }
    }
}

/// One declaration found by scanning the document's tokens.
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
    let mut segment_start = open_paren + 1;
    let mut depth = 0_i64;
    let mut segments = Vec::new();
    for i in open_paren + 1..close {
        if let Kind::Symbol(symbol) = &tokens[i].kind {
            // `>>` closing nested generics is one token; count
            // its characters so depth stays honest.
            for c in symbol.chars() {
                match c {
                    '(' | '[' | '{' | '<' => depth += 1,
                    ')' | ']' | '}' | '>' => depth -= 1,
                    _ => {}
                }
            }
            if symbol == "," && depth == 0 {
                segments.push((segment_start, i));
                segment_start = i + 1;
            }
        }
    }
    segments.push((segment_start, close));
    for (start, end) in segments {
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
        if let Some(decl) = make_decl(
            source,
            tokens,
            start,
            DeclKind::Parameter,
            signature,
            Some(scope),
        ) {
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
                if let Some(decl) = make_decl(source, &tokens, i + 1, kind, signature, None) {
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
                if let Some(decl) =
                    make_decl(source, &tokens, name_idx, DeclKind::Function, signature, None)
                {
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
                if let Some(decl) = make_decl(
                    source,
                    &tokens,
                    i + 1,
                    DeclKind::Local,
                    signature,
                    Some(scope),
                ) {
                    decls.push(decl);
                }
            }
            _ => {}
        }
    }
    (tokens, decls)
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

/// A name right after `.`/`::` is a field or variant, which
/// slices 2+3 do not resolve; answering with a same-named
/// local, top-level or sibling declaration would be a wrong
/// guess.
fn member_position(source: &str, start: usize) -> bool {
    let before = &source[..start];
    before.ends_with('.') || before.ends_with(':')
}

// ------------------------------------------------------------------
// Slice 3: cross-file hover/definition. Only consulted when the
// open document itself has no declaration for the identifier,
// so single-document behaviour (including a local or top-level
// declaration shadowing a sibling of the same name) is exactly
// slice 2. Siblings are the `.nirmal` files in the same
// directory as the open document's `file://` URI, read from
// disk at request time; only their top-level declarations
// (functions/structs/enums/storage) resolve, never another
// function's locals or parameters. Everything fails closed to
// `null`: a non-`file://` URI, a missing/unreadable directory,
// an unreadable/oversized/non-UTF-8/unlexable sibling, or the
// same name declared top-level in two different sibling files
// (ambiguous, so no guess). No path traversal beyond the
// document directory: the directory is canonicalized, entries
// come from listing it (single-component names only), and each
// candidate is canonicalized and required to sit directly in
// that directory, so a symlink escaping the directory is
// skipped. Percent-encoded separators (`%2F`/`%5C`) and `.`/`..`
// segments in the document URI are rejected outright. The scan
// is capped (see MAX_SIBLING_FILES/MAX_SIBLING_BYTES) in sorted
// filename order, so results are deterministic.
// ------------------------------------------------------------------

/// A top-level declaration found in a sibling file.
struct SiblingDecl {
    /// `file://` URI of the sibling file.
    uri: String,
    /// Sibling filename, shown in cross-file hover.
    file_name: String,
    /// Sibling source, for computing the definition range.
    source: String,
    name_start: usize,
    signature: String,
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

/// The sibling declaration for `name`, or `None` (fail closed)
/// when there is none or more than one sibling file declares
/// it top-level. The open document's own file is excluded: its
/// in-memory text already had first say via `lookup`, and an
/// unsaved buffer must not be shadowed by its stale disk copy.
fn sibling_lookup(uri: &str, name: &str) -> Option<SiblingDecl> {
    let name = normalize_name(name);
    let doc_path = file_uri_to_path(uri)?;
    let doc_name = doc_path.file_name()?.to_str()?.to_owned();
    let canonical_dir = fs::canonicalize(doc_path.parent()?).ok()?;
    if !canonical_dir.is_dir() {
        return None;
    }
    let doc_canonical = fs::canonicalize(&doc_path).ok();
    let mut names: Vec<String> = Vec::new();
    for entry in fs::read_dir(&canonical_dir).ok()? {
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
    let mut found: Option<SiblingDecl> = None;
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
        let (_, decls) = declarations(&source);
        let Some(decl) = decls
            .iter()
            .find(|decl| decl.scope.is_none() && decl.name == name)
        else {
            continue;
        };
        if found.is_some() {
            // A second sibling file declares the same name:
            // ambiguous, so answer null instead of guessing
            // which file the program means.
            return None;
        }
        found = Some(SiblingDecl {
            uri: path_to_file_uri(&canonical)?,
            file_name,
            source,
            name_start: decl.name_start,
            signature: decl.signature.clone(),
        });
    }
    found
}

fn hover_result(uri: &str, source: &str, byte: usize) -> Json {
    let (tokens, decls) = declarations(source);
    let Some((start, end)) = ident_at(source, byte) else {
        return Json::Null;
    };
    if inside_literal(&tokens, start) || member_position(source, start) {
        return Json::Null;
    }
    let (signature, file_name) = match lookup(&decls, &source[start..end], byte) {
        Some(decl) => (decl.signature.clone(), None),
        None => match sibling_lookup(uri, &source[start..end]) {
            Some(sibling) => (sibling.signature, Some(sibling.file_name)),
            None => return Json::Null,
        },
    };
    let mut value = format!("```nirmal\n{}\n```", signature.replace("```", ""));
    if let Some(file_name) = file_name {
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
    let (tokens, decls) = declarations(source);
    let Some((start, end)) = ident_at(source, byte) else {
        return Json::Null;
    };
    if inside_literal(&tokens, start) || member_position(source, start) {
        return Json::Null;
    }
    if let Some(decl) = lookup(&decls, &source[start..end], byte) {
        return obj(vec![
            ("uri", text(uri)),
            ("range", range_json(source, decl.name_start)),
        ]);
    }
    match sibling_lookup(uri, &source[start..end]) {
        Some(sibling) => obj(vec![
            ("uri", text(&sibling.uri)),
            ("range", range_json(&sibling.source, sibling.name_start)),
        ]),
        None => Json::Null,
    }
}

fn completion_result(source: &str, byte: usize) -> Json {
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
    // Field/variant completion after `.`/`::` is not
    // implemented; offering keywords there would be wrong.
    let before = &source[..prefix_start];
    if before.ends_with('.') || before.ends_with(':') {
        return empty();
    }
    let (tokens, decls) = declarations(source);
    if inside_literal(&tokens, byte) {
        return empty();
    }
    // Locals/parameters of the enclosing function declared
    // before the cursor first, then top-level names, then
    // keywords; one item per label, nearest meaning wins.
    let mut items: Vec<Json> = Vec::new();
    let mut seen: Vec<String> = Vec::new();
    let mut offer = |label: &str, kind: usize, detail: &str, items: &mut Vec<Json>| {
        let normalized = normalize_name(label);
        if !normalized.starts_with(&prefix) || seen.contains(&normalized) {
            return;
        }
        seen.push(normalized);
        items.push(obj(vec![
            ("label", text(label)),
            ("kind", count(kind)),
            ("detail", text(detail)),
        ]));
    };
    for decl in decls.iter().filter(|decl| match decl.scope {
        Some((start, end)) => start <= byte && byte < end && decl.name_start < byte,
        None => false,
    }) {
        offer(&decl.label, decl.kind.completion_kind(), &decl.signature, &mut items);
    }
    for decl in decls.iter().filter(|decl| decl.scope.is_none()) {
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
                // hover, definition, completion (no resolve).
                ("textDocumentSync", count(1)),
                ("positionEncoding", text("utf-16")),
                ("hoverProvider", Json::Bool(true)),
                ("definitionProvider", Json::Bool(true)),
                (
                    "completionProvider",
                    obj(vec![("resolveProvider", Json::Bool(false))]),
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
            // Slice 2/3 requests: an unknown document or malformed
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
        let (uri, source) = (uri.to_owned(), source.to_owned());
        self.documents.insert(uri.clone(), source.clone());
        vec![publish(&uri, &source)]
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
        let (uri, source) = (uri.to_owned(), source.to_owned());
        self.documents.insert(uri.clone(), source.clone());
        vec![publish(&uri, &source)]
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
    fn document_position(&self, params: &Json) -> Option<(String, String, usize)> {
        let uri = params
            .get("textDocument")
            .and_then(|doc| doc.get("uri"))
            .and_then(|v| v.as_str())?;
        let source = self.documents.get(uri)?;
        let position = params.get("position")?;
        let line = as_usize(position.get("line"))?;
        let character = as_usize(position.get("character"))?;
        let byte = byte_offset(source, line, character)?;
        Some((uri.to_owned(), source.clone(), byte))
    }

    fn hover(&self, params: &Json) -> Json {
        match self.document_position(params) {
            Some((uri, source, byte)) => hover_result(&uri, &source, byte),
            None => Json::Null,
        }
    }

    fn definition(&self, params: &Json) -> Json {
        match self.document_position(params) {
            Some((uri, source, byte)) => definition_result(&uri, &source, byte),
            None => Json::Null,
        }
    }

    fn completion(&self, params: &Json) -> Json {
        match self.document_position(params) {
            Some((_, source, byte)) => completion_result(&source, byte),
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
    let mut saw_header = false;
    loop {
        let mut line = String::new();
        let read = input.read_line(&mut line).map_err(|e| e.to_string())?;
        if read == 0 {
            if saw_header {
                return Err("lsp: unexpected EOF in headers".into());
            }
            return Ok(None);
        }
        if line.len() > 8192 {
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
        // Not implemented, so not advertised.
        for absent in ["documentSymbolProvider", "referencesProvider", "renameProvider"] {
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
        // Document symbols are not implemented: unknown method.
        let replies = server.handle(&request(7, "textDocument/documentSymbol", obj(vec![])));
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
        // Completion stays single-document in slice 3: the
        // sibling name is not offered for the ਜੋ prefix.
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
        // Field/variant/qualified resolution is still not
        // claimed: a name after `.` or `::` stays null even
        // when a sibling declares a top-level name like it.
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
}
