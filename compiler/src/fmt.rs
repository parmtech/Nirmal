// SPDX-License-Identifier: Apache-2.0
//! Deterministic formatter slices 1+2 (Phase E).
//!
//! Slice 1: whitespace normalization. CRLF/CR become LF,
//! trailing whitespace is removed, leading tabs expand to
//! four spaces, runs of blank lines collapse to at most
//! two, and the file ends with exactly one newline.
//!
//! Slice 2: brace-depth re-indentation on top of slice 1.
//! Every non-blank line is indented four spaces per brace
//! nesting level; a line whose first non-whitespace
//! characters are closing braces dedents by that many
//! levels first (so `} ਨਹੀਂਤਾਂ {` sits at the outer level).
//! Braces inside string literals (`"..."`, backslash
//! escapes), char literals (`'...'`, including `'\u{...}'`
//! escapes), line comments (`//`) and block comments
//! (`/* ... */`, non-nested, matching the lexer in
//! `lib.rs`) do not change the depth. Literal and comment
//! contents, blank lines and each line's non-leading text
//! are preserved; only leading whitespace is rewritten.
//! Lines that begin inside a block comment are left
//! exactly as slice 1 left them, so comment interiors are
//! never shifted. There is no continuation-line alignment
//! and no token spacing: a wrapped expression line gets
//! plain depth indentation. This is not an AST re-print.
//!
//! Fail-safe: if the braces do not balance (depth would go
//! negative, final depth is non-zero, a string/char literal
//! is unterminated on its line, or a block comment is
//! unterminated at end of file) the file is broken, so no
//! partial re-indentation is attempted: the slice-1
//! normalized text is returned unchanged. The formatter
//! never panics on such input. Idempotent by construction:
//! re-indenting already re-indented text recomputes the
//! same depths from the same braces.
pub fn format_source(source: &str) -> String {
    let normalized = normalize_whitespace(source);
    match reindent(&normalized) {
        Some(reindented) => reindented,
        None => normalized,
    }
}

/// Slice 1: whitespace normalization only.
fn normalize_whitespace(source: &str) -> String {
    if source.is_empty() {
        return String::new();
    }
    let normalized = source.replace("\r\n", "\n").replace('\r', "\n");
    let mut out = String::with_capacity(normalized.len());
    let mut blank_run = 0usize;
    for line in normalized.split('\n') {
        let trimmed_end = line.trim_end_matches([' ', '\t']);
        if trimmed_end.is_empty() {
            blank_run += 1;
            if blank_run > 2 {
                continue;
            }
            out.push('\n');
            continue;
        }
        blank_run = 0;
        let mut rest = trimmed_end;
        while let Some(stripped) = rest.strip_prefix('\t') {
            out.push_str("    ");
            rest = stripped;
        }
        out.push_str(rest);
        out.push('\n');
    }
    while out.ends_with("\n\n") {
        out.pop();
    }
    if !out.is_empty() && !out.ends_with('\n') {
        out.push('\n');
    }
    out
}

/// Slice 2: brace-depth re-indentation of slice-1 output.
/// `None` means the braces/literals/comments do not balance
/// and the caller must fall back to the slice-1 text.
fn reindent(normalized: &str) -> Option<String> {
    let mut out = String::with_capacity(normalized.len());
    let mut depth: i64 = 0;
    let mut in_block_comment = false;
    for line in normalized.lines() {
        if line.is_empty() {
            out.push('\n');
            continue;
        }
        let starts_in_block_comment = in_block_comment;
        let content = line.trim_start_matches([' ', '\t']);
        // A line starting with closing braces dedents first:
        // count the leading run of `}` (spaces/tabs between
        // them allowed, e.g. `} }`). A line starting inside a
        // block comment is comment text, not closers.
        let mut leading_closes: i64 = 0;
        if !starts_in_block_comment {
            for c in content.chars() {
                match c {
                    '}' => leading_closes += 1,
                    ' ' | '\t' => {}
                    _ => break,
                }
            }
        }
        let indent_level = depth - leading_closes;
        if indent_level < 0 {
            return None;
        }
        // Scan the line for the net brace change, ignoring
        // braces in literals and comments. Only block
        // comments carry state across lines; string and char
        // literals cannot span lines in Nirmal (the lexer
        // rejects raw control characters in them), so an
        // unterminated literal means a broken file.
        #[derive(Clone, Copy, PartialEq)]
        enum Scan {
            Normal,
            Str,
            Chr,
            BlockComment,
        }
        let mut scan = if starts_in_block_comment {
            Scan::BlockComment
        } else {
            Scan::Normal
        };
        let mut chars = content.chars().peekable();
        while let Some(c) = chars.next() {
            match scan {
                Scan::Normal => match c {
                    '"' => scan = Scan::Str,
                    '\'' => scan = Scan::Chr,
                    '/' if chars.peek() == Some(&'/') => break,
                    '/' if chars.peek() == Some(&'*') => {
                        chars.next();
                        scan = Scan::BlockComment;
                    }
                    '{' => depth += 1,
                    '}' => {
                        depth -= 1;
                        if depth < 0 {
                            return None;
                        }
                    }
                    _ => {}
                },
                Scan::Str => match c {
                    // An escape consumes the next character
                    // verbatim, valid escape or not, so `\"`
                    // never ends the literal here.
                    '\\' => {
                        chars.next();
                    }
                    '"' => scan = Scan::Normal,
                    _ => {}
                },
                Scan::Chr => match c {
                    '\\' => {
                        chars.next();
                    }
                    '\'' => scan = Scan::Normal,
                    _ => {}
                },
                Scan::BlockComment => {
                    if c == '*' && chars.peek() == Some(&'/') {
                        chars.next();
                        scan = Scan::Normal;
                    }
                }
            }
        }
        match scan {
            Scan::Normal => in_block_comment = false,
            Scan::BlockComment => in_block_comment = true,
            Scan::Str | Scan::Chr => return None,
        }
        if starts_in_block_comment {
            // Comment interior: preserve the line exactly.
            out.push_str(line);
        } else {
            for _ in 0..indent_level {
                out.push_str("    ");
            }
            out.push_str(content);
        }
        out.push('\n');
    }
    if depth != 0 || in_block_comment {
        return None;
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::format_source;

    #[test]
    fn normalizes_whitespace_idempotently() {
        let input = "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {\r\n\tਵਾਪਸ 42;   \r\n}\r\n\r\n\r\n\r\n// ਅੰਤ";
        let once = format_source(input);
        assert_eq!(
            once,
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {\n    ਵਾਪਸ 42;\n}\n\n\n// ਅੰਤ\n"
        );
        assert_eq!(format_source(&once), once);
    }

    #[test]
    fn preserves_literals_and_comments() {
        let input = "ਰੱਖ s = \"a  b\"; // ਟਿੱਪਣੀ  \n";
        assert_eq!(format_source(input), "ਰੱਖ s = \"a  b\"; // ਟਿੱਪਣੀ\n");
        assert_eq!(format_source(""), "");
        assert_eq!(format_source("\n\n\n"), "\n");
    }

    #[test]
    fn reindents_nested_blocks() {
        let input = "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {\nਬਦਲ x = 1;\n        ਜੇ x == 1 {\nਵਾਪਸ 1;\n            } ਨਹੀਂਤਾਂ {\n    ਜਦਤੱਕ x < 3 {\nx = x + 1;\n}\nਵਾਪਸ 42;\n}\n}\n";
        let expected = "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {\n    ਬਦਲ x = 1;\n    ਜੇ x == 1 {\n        ਵਾਪਸ 1;\n    } ਨਹੀਂਤਾਂ {\n        ਜਦਤੱਕ x < 3 {\n            x = x + 1;\n        }\n        ਵਾਪਸ 42;\n    }\n}\n";
        assert_eq!(format_source(input), expected);
        assert_eq!(format_source(expected), expected);
    }

    #[test]
    fn braces_in_literals_and_comments_are_ignored() {
        // Braces in a string, char literals (including the
        // `\u{...}` escape), a line comment and block
        // comments must not change the depth. The line that
        // begins inside the block comment is preserved as-is.
        let input = "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {\nਰੱਖ s = \"{}} //\";\n        ਰੱਖ c: ਅੱਖਰ = '{';\nਰੱਖ d: ਅੱਖਰ = '\\u{7d}'; // }}}\n/* { */ ਰੱਖ e = 1;\n/* multi\n   } still comment\n*/\nਵਾਪਸ 42;\n}\n";
        let expected = "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {\n    ਰੱਖ s = \"{}} //\";\n    ਰੱਖ c: ਅੱਖਰ = '{';\n    ਰੱਖ d: ਅੱਖਰ = '\\u{7d}'; // }}}\n    /* { */ ਰੱਖ e = 1;\n    /* multi\n   } still comment\n*/\n    ਵਾਪਸ 42;\n}\n";
        assert_eq!(format_source(input), expected);
        assert_eq!(format_source(expected), expected);
    }

    #[test]
    fn unbalanced_input_falls_back_to_slice1_only() {
        // Unclosed block: indentation left as written.
        let unclosed = "ਕੰਮ ਮੁੱਖ() {\n        ਵਾਪਸ 1;\n";
        assert_eq!(format_source(unclosed), unclosed);
        // Negative depth (extra closer first, and after a
        // balanced block): no partial re-indentation.
        let negative = "}\n        ਵਾਪਸ 1;\n";
        assert_eq!(format_source(negative), negative);
        let extra = "ਕੰਮ ਮੁੱਖ() {\nਵਾਪਸ 1;\n}\n}\n";
        assert_eq!(format_source(extra), extra);
        // Unterminated string literal / block comment.
        let bad_string = "ਕੰਮ ਮੁੱਖ() {\nਰੱਖ s = \"unterminated;\n}\n";
        assert_eq!(format_source(bad_string), bad_string);
        let bad_comment = "ਕੰਮ ਮੁੱਖ() {\n/* never ends\nਵਾਪਸ 1;\n}\n";
        assert_eq!(format_source(bad_comment), bad_comment);
    }

    #[test]
    fn blank_lines_and_comment_lines_keep_depth() {
        let input = "ਕੰਮ ਮੁੱਖ() {\n\n// ਟਿੱਪਣੀ\n\n\nਵਾਪਸ 42;\n}\n";
        let expected = "ਕੰਮ ਮੁੱਖ() {\n\n    // ਟਿੱਪਣੀ\n\n\n    ਵਾਪਸ 42;\n}\n";
        assert_eq!(format_source(input), expected);
        assert_eq!(format_source(expected), expected);
    }
}
