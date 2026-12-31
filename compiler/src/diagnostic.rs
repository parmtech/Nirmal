// SPDX-License-Identifier: Apache-2.0
//! Shared diagnostics (docs/DIAGNOSTICS.md): stable code + Punjabi
//! hint + byte span, in exactly one place. The CLI driver prints
//! `Diagnostic::format`; the LSP server (crate::lsp) publishes the
//! same code/hint/message with an LSP range. Moved verbatim from
//! main.rs for LSP slice 1; wording and codes are unchanged.
use std::path::Path;

/// Stable diagnostic code + Punjabi hint (docs/DIAGNOSTICS.md).
/// English detail stays for searchability; codes never change meaning.
pub fn punjabi_diagnostic(error: &str) -> Option<(&'static str, &'static str)> {
    let found = if error.contains("unsupported character") || error.contains("mixed identifier") {
        ("E001", "ਇਹ ਅੱਖਰ ਇੱਥੇ ਨਹੀਂ ਚੱਲਦਾ — ਨਾਂ ਵਿੱਚ ਇੱਕੋ ਲਿਪੀ ਦੇ ਅੱਖਰ ਰੱਖੋ।")
    } else if error.contains("mixed") {
        (
            "E002",
            "ਇੱਕੋ ਅੰਕ ਵਿੱਚ ਗੁਰਮੁਖੀ ਤੇ ਅੰਗਰੇਜ਼ੀ ਅੰਕ ਨਾ ਮਿਲਾਓ — ਇੱਕੋ ਤਰ੍ਹਾਂ ਦੇ ਅੰਕ ਵਰਤੋ।",
        )
    } else if error.contains("unterminated") {
        (
            "E003",
            "ਕੁਝ ਬੰਦ ਕਰਨਾ ਰਹਿ ਗਿਆ ਹੈ — ਬਰੈਕਟ, ਲਿਖਤ ਜਾਂ ਟਿੱਪਣੀ ਦਾ ਅੰਤ ਵੇਖੋ।",
        )
    } else if error.contains("out of range") || error.contains("too large") {
        ("E004", "ਅੰਕ ਹੱਦ ਤੋਂ ਵੱਡਾ ਹੈ — ਛੋਟਾ ਅੰਕ ਵਰਤੋ।")
    } else if error.contains("invalid base-")
        || error.contains("invalid char escape")
        || error.contains("invalid text escape")
        || error.contains("empty char literal")
        || error.contains("char literal must hold")
        || error.contains("unescaped control")
        || error.contains("not a Unicode scalar")
        || error.contains("expected a digit")
        || error.contains("invalid literal")
    {
        (
            "E116",
            "ਲਿਖਤ/ਅੱਖਰ ਦਾ ਰੂਪ ਵੇਖੋ — escape, ਇਕੱਲਾ ਅੱਖਰ ਤੇ ਅੰਕ ਦਾ ਅਧਾਰ ਸਹੀ ਹੋਣਾ ਚਾਹੀਦਾ ਹੈ।",
        )
    } else if error.contains("entry must have signature") || error.contains("unknown entry") {
        (
            "E105",
            "ਸ਼ੁਰੂਆਤੀ ਕੰਮ ਦੀ ਸ਼ਕਲ ਵੇਖੋ — ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ ਹੋਣਾ ਚਾਹੀਦਾ ਹੈ।",
        )
    } else if error.contains("never guessed") || error.contains("from context") {
        (
            "E118",
            "ਇੱਥੇ ਕਿਸਮ/ਮਤਲਬ ਸਾਫ਼ ਲਿਖੋ — compiler ਅੰਦਾਜ਼ਾ ਨਹੀਂ ਲਾਉਂਦਾ, ਪੱਕੀ ਜਾਣਕਾਰੀ ਚਾਹੀਦੀ ਹੈ।",
        )
    } else if error.contains("prohibited in safe code")
        || error.contains("unsynchronized")
        || error.contains("never null")
        || error.contains("unsupported atomic")
        || error.contains("invalid atomic")
        || error.contains("unknown atomic")
        || error.contains("volatile access")
    {
        (
            "E117",
            "ਸੁਰੱਖਿਆ ਨਿਯਮ ਟੁੱਟਿਆ ਹੈ — ਸਾਂਝੀ ਥਾਂ ਪਰਮਾਣੂ (atomic) ਤਰੀਕੇ ਨਾਲ ਵਰਤੋ, ਜਾਂ ਅਸੁਰੱਖਿਅਤ ਖੇਤਰ ਵੇਖੋ।",
        )
    } else if error.contains("declaration limit")
        || error.contains("height limit")
        || error.contains("limit exceeded")
    {
        (
            "E115",
            "ਹੱਦ ਪਾਰ ਹੋ ਗਈ ਹੈ — ਘੋਸ਼ਣਾਵਾਂ/ਡੂੰਘਾਈ ਘਟਾਓ ਜਾਂ ਕੰਮ ਨੂੰ ਹਿੱਸਿਆਂ ਵਿੱਚ ਵੰਡੋ।",
        )
    } else if error.contains("borrow")
        || error.contains("moved")
        || error.contains("returning a reference")
        || error.contains("outlive")
    {
        (
            "E111",
            "ਉਧਾਰ (borrow) ਦਾ ਨਿਯਮ ਟੁੱਟਿਆ ਹੈ — ਇੱਕੋ ਸਮੇਂ ਇੱਕੋ ਬਦਲਣ ਵਾਲਾ ਉਧਾਰ, ਜਾਂ ਮੁੱਲ ਪਹਿਲਾਂ ਹੀ ਦਿੱਤਾ ਜਾ ਚੁੱਕਾ ਹੈ।",
        )
    } else if error.contains("raw pointer")
        || error.contains("outside unsafe")
        || error.contains("mutation through shared")
    {
        (
            "E112",
            "ਕੱਚਾ ਪੁਆਇੰਟਰ (raw pointer) ਸਿਰਫ਼ ਅਸੁਰੱਖਿਅਤ ਖੇਤਰ ਵਿੱਚ, ਤੇ ਬਦਲਣ ਲਈ *ਬਦਲ ਚਾਹੀਦਾ ਹੈ।",
        )
    } else if error.contains("non-exhaustive")
        || error.contains("has no variant")
        || error.contains("has no field")
        || error.contains("no variant")
        || error.contains("no field")
        || error.contains("given more than once")
        || error.contains("payload")
    {
        (
            "E113",
            "ਰੂਪ/ਖੇਤਰ (variant/field) ਵੇਖੋ — ਮਿਲਾਨ ਵਿੱਚ ਸਾਰੇ ਰੂਪ ਇੱਕ-ਇੱਕ ਵਾਰ ਆਉਣੇ ਚਾਹੀਦੇ ਹਨ।",
        )
    } else if error.contains("module") || error.contains("missing import") {
        (
            "E114",
            "ਮੋਡੀਊਲ ਵੇਖੋ — ਵਰਤ ਨਾਲ ਲਿਆਓ, ਨਾਂ ਤੇ ਜਨਤਕ ਹੋਣਾ ਵੇਖੋ।",
        )
    } else if error.contains("immutable") {
        ("E103", "ਰੱਖ ਨਾਲ ਬਣੀ ਚੀਜ਼ ਬਦਲੀ ਨਹੀਂ ਜਾ ਸਕਦੀ — ਨਵਾਂ ਨਾਂ ਰੱਖੋ।")
    } else if error.contains("missing return") {
        ("E102", "ਕੰਮ ਦੇ ਅੰਤ ਵਿੱਚ ਵਾਪਸ ਨਾਲ ਜਵਾਬ ਦੇਣਾ ਰਹਿ ਗਿਆ ਹੈ।")
    } else if error.contains("unreachable") {
        (
            "E119",
            "ਇਹ ਲਾਈਨ ਕਦੇ ਨਹੀਂ ਚੱਲੇਗੀ — ਵਾਪਸ/ਰੋਕ/ਜਾਰੀ ਤੋਂ ਬਾਅਦ ਹੈ, ਇਸਨੂੰ ਹਟਾਓ ਜਾਂ ਪਹਿਲਾਂ ਲੈ ਜਾਓ।",
        )
    } else if error.contains("loop") {
        ("E104", "ਰੋਕ/ਜਾਰੀ ਸਿਰਫ਼ ਚੱਕਰ (loop) ਦੇ ਅੰਦਰ ਹੀ ਚੱਲਦੇ ਹਨ।")
    } else if error.contains("unknown local") || error.contains("unknown function") {
        (
            "E106",
            "ਇਹ ਨਾਂ ਪਹਿਲਾਂ ਬਣਾਇਆ ਨਹੀਂ ਗਿਆ — ਸਪੈਲਿੰਗ ਵੇਖੋ, ਜਾਂ ਪਹਿਲਾਂ ਰੱਖ/ਕੰਮ ਨਾਲ ਬਣਾਓ।",
        )
    } else if error.contains("unknown storage") || error.contains("requires an index") {
        ("E110", "ਸਾਂਭੀ ਥਾਂ (storage) ਦਾ ਨਾਂ ਜਾਂ ਉਸਦਾ ਨੰਬਰ (index) ਵੇਖੋ।")
    } else if error.contains("duplicate") || error.contains("shadow") || error.contains("conflicts")
    {
        ("E107", "ਇਹ ਨਾਂ ਪਹਿਲਾਂ ਹੀ ਵਰਤਿਆ ਜਾ ਚੁੱਕਾ ਹੈ — ਕੋਈ ਹੋਰ ਨਾਂ ਰੱਖੋ।")
    } else if error.contains("argument count") {
        (
            "E108",
            "ਕੰਮ ਨੂੰ ਦਿੱਤੀਆਂ ਚੀਜ਼ਾਂ ਦੀ ਗਿਣਤੀ ਮੇਲ ਨਹੀਂ ਖਾਂਦੀ — ਕੰਮ ਦੀ ਪਰਿਭਾਸ਼ਾ ਵੇਖੋ।",
        )
    } else if error.contains("unknown") {
        (
            "E106",
            "ਇਹ ਨਾਂ ਪਹਿਲਾਂ ਬਣਾਇਆ ਨਹੀਂ ਗਿਆ — ਸਪੈਲਿੰਗ ਵੇਖੋ, ਜਾਂ ਪਹਿਲਾਂ ਰੱਖ/ਕੰਮ ਨਾਲ ਬਣਾਓ।",
        )
    } else if error.contains("type")
        || error.contains("does not match")
        || error.contains("signature")
    {
        (
            "E101",
            "ਕਿਸਮ ਮੇਲ ਨਹੀਂ ਖਾਂਦੀ — ਪੂਰਨ੩੨, ਲਿਖਤ ਜਾਂ ਸੱਚ/ਝੂਠ ਵਾਲੀ ਕਿਸਮ ਵੇਖੋ।",
        )
    } else if error.contains("expected") {
        (
            "E109",
            "ਇੱਥੇ ਕੁਝ ਹੋਰ ਆਉਣਾ ਚਾਹੀਦਾ ਸੀ — ਇਸ ਥਾਂ ਤੋਂ ਪਹਿਲਾਂ ਵਾਲੀ ਲਾਈਨ ਵੇਖੋ।",
        )
    } else {
        return None;
    };
    Some(found)
}

/// Closest known name to a mistyped one (did-you-mean), by
/// character edit distance. Deterministic: smallest distance,
/// then lexicographically smallest, so HashMap iteration order in
/// the checker can never change the suggestion. Only a genuinely
/// close name is suggested — a wrong guess is worse than none
/// (docs/DIAGNOSTICS.md: sure na hove taan guess nahi).
pub fn closest_name<'a>(
    name: &str,
    candidates: impl Iterator<Item = &'a str>,
) -> Option<&'a str> {
    fn distance(a: &[char], b: &[char]) -> usize {
        let mut row: Vec<usize> = (0..=b.len()).collect();
        for (i, ca) in a.iter().enumerate() {
            let mut prev = row[0];
            row[0] = i + 1;
            for (j, cb) in b.iter().enumerate() {
                let next = row[j + 1];
                row[j + 1] = (prev + usize::from(ca != cb))
                    .min(row[j] + 1)
                    .min(row[j + 1] + 1);
                prev = next;
            }
        }
        row[b.len()]
    }
    let name_chars: Vec<char> = name.chars().collect();
    // One edit for short names, up to a third of the name for long
    // ones; never suggest a name that is mostly different.
    let limit = (name_chars.len() / 3).max(1);
    let mut best: Option<(usize, &str)> = None;
    for candidate in candidates {
        if candidate == name {
            continue;
        }
        // Qualified names (ਮੋਡੀਊਲ::ਕੰਮ) compare by their last segment;
        // the suggestion shows the full name the user must write.
        let segment = candidate.rsplit("::").next().unwrap_or(candidate);
        let d = distance(&name_chars, &segment.chars().collect::<Vec<_>>());
        if d <= limit && best.is_none_or(|(bd, bc)| d < bd || (d == bd && candidate < bc)) {
            best = Some((d, candidate));
        }
    }
    best.map(|(_, candidate)| candidate)
}

/// `; ਕੀ ਤੁਹਾਡਾ ਮਤਲਬ 'x' ਸੀ? (did you mean 'x'?)` or empty. Appended
/// after the `at byte N` tail, which `byte_position` still parses.
pub fn did_you_mean<'a>(name: &str, candidates: impl Iterator<Item = &'a str>) -> String {
    match closest_name(name, candidates) {
        Some(candidate) => {
            format!("; ਕੀ ਤੁਹਾਡਾ ਮਤਲਬ '{candidate}' ਸੀ? (did you mean '{candidate}'?)")
        }
        None => String::new(),
    }
}

/// Byte offset named in a lexer error ("... at byte N"), if any.
pub fn byte_position(error: &str) -> Option<usize> {
    let tail = error.rsplit("at byte ").next()?;
    if tail.len() == error.len() {
        return None;
    }
    let digits: String = tail
        .trim()
        .chars()
        .take_while(|c| c.is_ascii_digit())
        .collect();
    digits.parse().ok()
}

pub(crate) fn is_combining(c: char) -> bool {
    // Gurmukhi vowel signs/virama/nukta and generic combining marks:
    // they ride on the previous akhar, so they add no column.
    matches!(c, '\u{0a01}'..='\u{0a02}' | '\u{0a3c}' | '\u{0a3e}'..='\u{0a42}'
        | '\u{0a47}'..='\u{0a48}' | '\u{0a4b}'..='\u{0a4d}' | '\u{0a51}'
        | '\u{0a70}'..='\u{0a71}' | '\u{0a75}' | '\u{0a81}'..='\u{0a82}'
        | '\u{0300}'..='\u{036f}' | '\u{200d}')
}

/// (line, akhar column, line text) for a byte offset, both 1-based.
/// Column counts akhar (base chars), not bytes: a Punjabi reader
/// does not count bytes (docs/DIAGNOSTICS.md).
pub fn locate(source: &str, byte: usize) -> (usize, usize, &str) {
    let byte = byte.min(source.len());
    let byte = (0..=byte)
        .rev()
        .find(|b| source.is_char_boundary(*b))
        .unwrap_or(0);
    let before = &source[..byte];
    let line = before.matches('\n').count() + 1;
    let line_start = before.rfind('\n').map_or(0, |i| i + 1);
    let col = source[line_start..byte]
        .chars()
        .filter(|c| !is_combining(*c))
        .count()
        + 1;
    let line_end = source[line_start..]
        .find('\n')
        .map_or(source.len(), |i| line_start + i);
    let text = source[line_start..line_end]
        .strip_suffix('\r')
        .unwrap_or(&source[line_start..line_end]);
    (line, col, text)
}

/// Akhar width of one char on the caret line: combining marks ride
/// on the previous akhar (0), a tab is shown as four spaces so the
/// source line and the caret line always expand it identically.
fn display_width(c: char) -> usize {
    if c == '\t' {
        4
    } else if is_combining(c) {
        0
    } else {
        1
    }
}

/// (source line, caret line) for a byte offset. The caret underlines
/// the whole name/number token at the offset (`^^^`), not one akhar,
/// so the reader sees exactly which word is wrong; any other char
/// gets a single caret. Tabs expand the same in both lines.
pub fn render_caret(source: &str, byte: usize) -> (String, String) {
    let (_, _, text) = locate(source, byte);
    let byte = byte.min(source.len());
    let byte = (0..=byte)
        .rev()
        .find(|b| source.is_char_boundary(*b))
        .unwrap_or(0);
    let line_start = source[..byte].rfind('\n').map_or(0, |i| i + 1);
    let shown: String = text
        .chars()
        .flat_map(|c| {
            if c == '\t' {
                "    ".chars().collect::<Vec<_>>()
            } else {
                vec![c]
            }
        })
        .collect();
    let pad: usize = source[line_start..byte].chars().map(display_width).sum();
    let token: usize = source[byte..]
        .chars()
        .take_while(|c| c.is_alphanumeric() || *c == '_' || is_combining(*c))
        .map(display_width)
        .sum();
    let carets = "^".repeat(token.max(1));
    (shown, format!("{}{carets}", " ".repeat(pad)))
}

/// One structured diagnostic (docs/DIAGNOSTICS.md migration step 1):
/// stable code + Punjabi hint + byte span + original message. The
/// formatter and the future LSP `publishDiagnostics` read this same
/// struct, so line/akhar math lives in exactly one place. Built
/// only on the error path: a correct program pays nothing.
pub struct Diagnostic<'a> {
    pub code: Option<&'static str>,
    pub hint: Option<&'static str>,
    pub byte: Option<usize>,
    pub message: &'a str,
}

impl<'a> Diagnostic<'a> {
    pub fn from_error(message: &'a str) -> Self {
        let (code, hint) = match punjabi_diagnostic(message) {
            Some((code, hint)) => (Some(code), Some(hint)),
            None => (None, None),
        };
        Diagnostic {
            code,
            hint,
            byte: byte_position(message),
            message,
        }
    }

    /// Exact user-facing text: `file:line:col: ਗ਼ਲਤੀ[code]: message`,
    /// source line, caret line, `ਸੁਝਾਅ:` line. Location + caret show
    /// even when no stable code matches yet: where is never hidden.
    /// Without a byte span (or source), code + hint still show.
    pub fn format(&self, file: &Path, source: &str) -> String {
        let file = file.display();
        let mut out = String::new();
        match self.byte {
            Some(byte) if !source.is_empty() => {
                let (line, col, _) = locate(source, byte);
                let (text, caret) = render_caret(source, byte);
                match self.code {
                    Some(code) => out.push_str(&format!(
                        "{file}:{line}:{col}: ਗ਼ਲਤੀ[{code}]: {}\n",
                        self.message
                    )),
                    None => {
                        out.push_str(&format!("{file}:{line}:{col}: ਗ਼ਲਤੀ: {}\n", self.message))
                    }
                }
                out.push_str(&format!("  {text}\n  {caret}\n"));
            }
            _ => match self.code {
                Some(code) => {
                    out.push_str(&format!("{file}: ਗ਼ਲਤੀ[{code}]: {}\n", self.message))
                }
                None => out.push_str(&format!("{file}: ਗ਼ਲਤੀ: {}\n", self.message)),
            },
        }
        if let Some(hint) = self.hint {
            out.push_str(&format!("ਸੁਝਾਅ: {hint}\n"));
        }
        out
    }
}

/// Exact user-facing text for one lint warning (crate::lint):
/// same shape as an error, `ਚੇਤਾਵਨੀ[W001]` instead of `ਗ਼ਲਤੀ[E106]`,
/// so a reader learns one format for both.
pub fn format_warning(
    file: &Path,
    source: &str,
    code: &str,
    byte: usize,
    message: &str,
    hint: &str,
) -> String {
    let (line, col, _) = locate(source, byte);
    let (text, caret) = render_caret(source, byte);
    format!(
        "{}:{line}:{col}: ਚੇਤਾਵਨੀ[{code}]: {message}\n  {text}\n  {caret}\nਸੁਝਾਅ: {hint}\n",
        file.display()
    )
}
