// SPDX-License-Identifier: Apache-2.0
//! LSP slice 1 (docs/TOOLING.md): stdio JSON-RPC, hand-written,
//! zero dependencies (`compiler/Cargo.toml` stays empty).
//! Diagnostics only: `initialize`/`initialized`, `shutdown`/`exit`,
//! and full-sync `textDocument/didOpen`/`didChange`/`didClose`
//! answered with `textDocument/publishDiagnostics`. Hover,
//! completion and go-to-definition are NOT implemented and are
//! not advertised in the capabilities.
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
use crate::{check, modules, parser};
use std::collections::HashMap;
use std::io::{BufRead, Read, Write};

/// Largest accepted message body. A source document bigger than
/// this is refused, never truncated into a guessed parse.
const MAX_MESSAGE: usize = 64 * 1024 * 1024;
/// Deepest accepted JSON nesting; deeper input is malformed for
/// our purposes, not a stack-overflow invitation.
const MAX_DEPTH: usize = 128;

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
                // Nothing else is advertised because nothing else
                // is implemented (no hover/completion/definition).
                ("textDocumentSync", count(1)),
                ("positionEncoding", text("utf-16")),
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
    fn initialize_response_advertises_diagnostics_only() {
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
        // Not implemented, so not advertised.
        for absent in ["hoverProvider", "completionProvider", "definitionProvider"] {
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
        // Hover is not implemented: unknown method, -32601.
        let replies = server.handle(&request(7, "textDocument/hover", obj(vec![])));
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
}
