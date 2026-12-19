// SPDX-License-Identifier: Apache-2.0
//! Deterministic formatter slices 1+2+3+4 (Phase E).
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
//! `lib.rs`) do not change the depth. Lines that begin
//! inside a block comment are left exactly as slice 1
//! left them, so comment interiors are never shifted.
//!
//! Slice 3: token-aware spacing on top of slices 1+2.
//! Each line that does not begin inside a block comment
//! is split into tokens (words, numbers including float
//! exponents, string/char literals, line/block comments
//! and the lexer's symbol set) and re-rendered with
//! canonical spacing between tokens; interior runs of
//! spaces/tabs collapse accordingly. Binary operators
//! (`= == != < <= > >= << >> && || + - * / % & | ^`,
//! plus `->` and `=>`) get one space on each side.
//! Unary prefixes stay tight to their operand (`-1`,
//! `!x`, `~x`, `&x`, `&ਬਦਲ x`, `*p`): `+ - * &` count
//! as binary only after a value-ending token, so
//! `a*-b` becomes `a * -b` and `x=&ਬਦਲ y` becomes
//! `x = &ਬਦਲ y`. Commas, semicolons and single colons
//! are tight before and spaced after (`f(a, b)`,
//! `x: T`, `a; b`); `.` and `::` are tight on both
//! sides; calls and indexing are tight (`f(x)`, `a[0]`)
//! while a keyword before `(` keeps its space
//! (`ਜੇ (x)`); `{` is spaced before and after
//! (`{ ਵਾਪਸ 0; }`). Generic angle brackets stay tight
//! (`ਸੂਚੀ<ਪੂਰਨ੩੨>`, `ਵੱਡਾ<T>(a, b)`, nested
//! `ਸੂਚੀ<ਸੂਚੀ<T>>`): a `<` after a name is generic
//! only when a matching `>` on the same line encloses
//! type-shaped tokens (names, numbers, commas, `*`,
//! `&`, `::`, nested angles) and is followed by a
//! token that can follow a type or generic call;
//! otherwise `<`/`>` are spaced comparisons. A generic
//! argument list split across lines, or holding a
//! function type or a negative constant, is therefore
//! spaced like a comparison — token-equivalent, just
//! not tightened. Literal and comment contents are
//! never rewritten: spacing inside `"a+b"`, `'+'`,
//! `// x=1` and `/* x=1 */` is preserved verbatim, and
//! code after a block comment that ends a line which
//! began inside the comment is left as slice 1 left it.
//!
//! Slice 4: statement/declaration-per-line
//! normalization on top of slices 1+2+3. Within one
//! author line, a new line starts after a
//! `;`-terminated statement and after a `}` that is
//! followed by a statement or declaration, so
//! `ਰੱਖ x = 1; ਰੱਖ y = 2;` and `} ਕੰਮ ਅਗਲਾ() { ... }`
//! each get one statement/declaration per line, at the
//! brace indent of the segment's first token (a
//! segment starting with closing braces dedents by
//! that many levels, as in slice 2). "Top-level" here
//! means outside parentheses and brackets at any brace
//! depth: the `;` in an array type `[ਪੂਰਨ੩੨; 4]` or a
//! call argument list never splits, and neither do
//! `;`/`}` inside string/char literals or comments
//! (they are single tokens, never split points). A
//! trailing line comment stays with its statement
//! (`x = 1; // note`); a block comment before the next
//! statement moves with it. Continuations never
//! split: `} ਨਹੀਂਤਾਂ {` (else, also with a block
//! comment between), `};` and `},` (struct literal),
//! `})`/`}]`, and a `}` followed by an operator all
//! stay on one line — when the following token cannot
//! be classified as a new statement/declaration, the
//! slice-3 rendering of the line is kept (fail
//! closed, never guess). Lines beginning inside a
//! block comment are still preserved exactly and are
//! not split.
//!
//! This is still not an AST re-print: lines are never
//! joined or wrapped, a statement after `{` on the
//! same line stays there (a block brace cannot be
//! told from a struct-literal brace token-wise, so
//! splitting there would guess), comma-separated
//! items (match arms, fields, variants) are not
//! split, and there is no continuation-line
//! alignment. Idempotent by construction: after
//! splitting, every split point is at a line end, and
//! re-rendering already rendered tokens recomputes
//! the same classification, spacing and indent.
//!
//! Fail-safe: if braces, parentheses or brackets do not
//! balance (depth would go negative, or final depth is
//! non-zero), a string/char literal is unterminated on
//! its line, a block comment is unterminated at end of
//! file, or a character outside the lexer's symbol set
//! appears outside a literal/comment, the file is
//! broken or unrecognized, so no partial re-indentation,
//! spacing or splitting is attempted: the slice-3
//! result is returned, which for such input is its own
//! fail-safe, the slice-1 normalized text unchanged.
//! The formatter never panics on such input.
pub fn format_source(source: &str) -> String {
    let normalized = normalize_whitespace(source);
    match reindent_and_space(&normalized) {
        Some(formatted) => formatted,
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

/// Slices 2+3+4: brace-depth re-indentation, token
/// spacing and statement-per-line splitting of
/// slice-1 output. `None` means the
/// braces/brackets/literals/comments do not balance
/// (or an unrecognized character appears) and the
/// caller must fall back to the slice-1 text (the
/// slice-3 fail-safe; no partial splitting either).
fn reindent_and_space(normalized: &str) -> Option<String> {
    let mut out = String::with_capacity(normalized.len());
    let mut brace_depth: i64 = 0;
    let mut paren_depth: i64 = 0;
    let mut bracket_depth: i64 = 0;
    let mut in_block_comment = false;
    for line in normalized.lines() {
        if line.is_empty() {
            out.push('\n');
            continue;
        }
        let content = line.trim_start_matches([' ', '\t']);
        if in_block_comment {
            // Comment interior: preserve the line exactly
            // (never split it), but still track balance
            // for the code that follows the closing
            // `*/`, if any.
            in_block_comment = scan_preserved_line(
                content,
                &mut brace_depth,
                &mut paren_depth,
                &mut bracket_depth,
            )?;
            out.push_str(line);
            out.push('\n');
            continue;
        }
        let (tokens, ends_in_block_comment) = tokenize_line(content)?;
        // Slice 4 segments: (first token index, brace
        // depth before that token) for each output line
        // this author line splits into.
        let mut segments: Vec<(usize, i64)> = vec![(0, brace_depth)];
        for (i, token) in tokens.iter().enumerate() {
            match token.symbol() {
                Some("{") => brace_depth += 1,
                Some("}") => brace_depth -= 1,
                Some("(") => paren_depth += 1,
                Some(")") => paren_depth -= 1,
                Some("[") => bracket_depth += 1,
                Some("]") => bracket_depth -= 1,
                _ => {}
            }
            if brace_depth < 0 || paren_depth < 0 || bracket_depth < 0 {
                return None;
            }
            if i + 1 < tokens.len()
                && splits_after(&tokens, i, paren_depth, bracket_depth)
            {
                segments.push((i + 1, brace_depth));
            }
        }
        in_block_comment = ends_in_block_comment;
        for (s, &(start, depth_at_start)) in segments.iter().enumerate() {
            let end = segments
                .get(s + 1)
                .map_or(tokens.len(), |&(next, _)| next);
            let segment = &tokens[start..end];
            if segment.is_empty() {
                // Unreachable for a non-blank line (split
                // points always have a following token);
                // fail closed rather than drop a line.
                return None;
            }
            // A segment starting with closing braces
            // dedents first: count the leading run of
            // `}` (block comments between them allowed,
            // e.g. `} /*x*/ }`), so `} ਨਹੀਂਤਾਂ {` and a
            // split-off `}` sit at the outer level.
            let leading_closes = segment
                .iter()
                .take_while(|t| {
                    t.symbol() == Some("}") || t.kind == Kind::BlockComment
                })
                .filter(|t| t.symbol() == Some("}"))
                .count() as i64;
            let indent_level = depth_at_start - leading_closes;
            if indent_level < 0 {
                return None;
            }
            for _ in 0..indent_level {
                out.push_str("    ");
            }
            out.push_str(&render_line(segment));
            out.push('\n');
        }
    }
    if brace_depth != 0 || paren_depth != 0 || bracket_depth != 0 || in_block_comment {
        return None;
    }
    Some(out)
}

/// Slice 4: whether a new line starts after token
/// `i`, given the paren/bracket depths after it.
/// Only two boundaries split, and only at top level
/// (outside parentheses and brackets, at any brace
/// depth): after a `;` that ends a statement, and
/// after a `}` followed by a new statement or
/// declaration. Anything that could be a continuation
/// — `} ਨਹੀਂਤਾਂ` (else), `};`/`},`/`})` (struct
/// literal), an operator after `}`, a trailing line
/// comment after `;`, an empty `;;` — does not split,
/// keeping the slice-3 rendering of the line. Literal
/// and comment tokens are never split points, so
/// `;`/`}` inside them cannot split.
fn splits_after(
    tokens: &[Tok],
    i: usize,
    paren_depth: i64,
    bracket_depth: i64,
) -> bool {
    if paren_depth != 0 || bracket_depth != 0 {
        return false;
    }
    let next = &tokens[i + 1];
    match tokens[i].symbol() {
        Some(";") => match next.kind {
            // A line comment stays trailing, and it
            // consumes the rest of the line anyway.
            Kind::LineComment => false,
            Kind::Word | Kind::Number | Kind::Literal | Kind::BlockComment => {
                true
            }
            // A following statement may start with a
            // block, a closing brace (split off onto
            // its own line) or a unary prefix; any
            // other symbol is a continuation or broken
            // input, so do not guess.
            Kind::Symbol => matches!(
                next.text.as_str(),
                "{" | "}" | "-" | "*" | "&" | "!" | "~" | "(" | "["
            ),
        },
        Some("}") => {
            // Block comments before the next statement
            // move with it; look past them to classify.
            // A word (keyword, name or declaration), a
            // number or a literal starts a statement,
            // declaration or match arm — except
            // `ਨਹੀਂਤਾਂ`, which continues the `ਜੇ`. An
            // operator could continue a block/if
            // expression, so it never splits.
            match tokens[i + 1..]
                .iter()
                .find(|t| t.kind != Kind::BlockComment)
            {
                Some(t) if t.kind == Kind::Word => t.text != "ਨਹੀਂਤਾਂ",
                Some(t) => matches!(t.kind, Kind::Number | Kind::Literal),
                None => false,
            }
        }
        _ => false,
    }
}

/// Scan a line that begins inside a block comment for
/// the net brace/paren/bracket change, ignoring
/// delimiters in literals and comments. Returns
/// whether the line ends still inside a block comment,
/// or `None` for an unterminated literal, an
/// unrecognized character, or a depth going negative.
/// Only block comments carry state across lines; string
/// and char literals cannot span lines in Nirmal (the
/// lexer rejects raw control characters in them), so an
/// unterminated literal means a broken file.
fn scan_preserved_line(
    content: &str,
    brace_depth: &mut i64,
    paren_depth: &mut i64,
    bracket_depth: &mut i64,
) -> Option<bool> {
    #[derive(Clone, Copy, PartialEq)]
    enum Scan {
        Normal,
        Str,
        Chr,
        BlockComment,
    }
    let mut scan = Scan::BlockComment;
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
                '{' => *brace_depth += 1,
                '}' => *brace_depth -= 1,
                '(' => *paren_depth += 1,
                ')' => *paren_depth -= 1,
                '[' => *bracket_depth += 1,
                ']' => *bracket_depth -= 1,
                _ if is_unrecognized(c) => return None,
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
        if *brace_depth < 0 || *paren_depth < 0 || *bracket_depth < 0 {
            return None;
        }
    }
    match scan {
        Scan::Normal => Some(false),
        Scan::BlockComment => Some(true),
        Scan::Str | Scan::Chr => None,
    }
}

/// Characters the lexer has no token for: ASCII
/// punctuation outside its symbol set, and control
/// characters other than tab. Outside a literal or
/// comment these mean the formatter must not guess.
fn is_unrecognized(c: char) -> bool {
    (c.is_ascii_punctuation() && c != '_' && !"(){}[]:;,+-*/%=!<>|&.^~\"'".contains(c))
        || (c.is_control() && c != '\t')
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Word,
    Number,
    Literal,
    LineComment,
    BlockComment,
    Symbol,
}

struct Tok {
    text: String,
    kind: Kind,
}

impl Tok {
    fn symbol(&self) -> Option<&str> {
        if self.kind == Kind::Symbol {
            Some(&self.text)
        } else {
            None
        }
    }
}

fn is_digit(c: char) -> bool {
    c.is_ascii_digit() || ('\u{0a66}'..='\u{0a6f}').contains(&c)
}

/// Split one line (which does not begin inside a block
/// comment) into tokens. Literal and comment text is
/// kept verbatim. Returns the tokens and whether the
/// line ends inside a block comment (the rest of the
/// line is then one comment token), or `None` for an
/// unterminated literal or an unrecognized character.
fn tokenize_line(content: &str) -> Option<(Vec<Tok>, bool)> {
    let chars: Vec<char> = content.chars().collect();
    let mut tokens = Vec::new();
    let mut i = 0usize;
    let take = |chars: &[char], start: usize, end: usize| -> String {
        chars[start..end].iter().collect()
    };
    while i < chars.len() {
        let c = chars[i];
        if c == ' ' || c == '\t' {
            i += 1;
            continue;
        }
        if is_unrecognized(c) {
            return None;
        }
        let start = i;
        if c == '/' && chars.get(i + 1) == Some(&'/') {
            tokens.push(Tok {
                text: take(&chars, start, chars.len()),
                kind: Kind::LineComment,
            });
            i = chars.len();
        } else if c == '/' && chars.get(i + 1) == Some(&'*') {
            i += 2;
            let mut closed = false;
            while i < chars.len() {
                if chars[i] == '*' && chars.get(i + 1) == Some(&'/') {
                    i += 2;
                    closed = true;
                    break;
                }
                i += 1;
            }
            tokens.push(Tok {
                text: take(&chars, start, i),
                kind: Kind::BlockComment,
            });
            if !closed {
                return Some((tokens, true));
            }
        } else if c == '"' || c == '\'' {
            i += 1;
            let mut closed = false;
            while i < chars.len() {
                match chars[i] {
                    '\\' => i += 2,
                    x if x == c => {
                        i += 1;
                        closed = true;
                        break;
                    }
                    _ => i += 1,
                }
            }
            if !closed {
                return None;
            }
            tokens.push(Tok {
                text: take(&chars, start, i),
                kind: Kind::Literal,
            });
        } else if is_digit(c) {
            // Number: digits/letters/underscores (hex,
            // separators), then an optional fraction and
            // exponent, mirroring the lexer so `1.5e-3`
            // stays one token and its `-` is never
            // mistaken for an operator.
            while i < chars.len()
                && (chars[i].is_ascii_alphanumeric() || chars[i] == '_' || is_digit(chars[i]))
            {
                i += 1;
            }
            if chars.get(i) == Some(&'.')
                && chars.get(i + 1).is_some_and(|&x| is_digit(x))
            {
                i += 1;
                while i < chars.len() && (is_digit(chars[i]) || chars[i] == '_') {
                    i += 1;
                }
                if matches!(chars.get(i), Some('e' | 'E')) {
                    let mut j = i + 1;
                    if matches!(chars.get(j), Some('+' | '-')) {
                        j += 1;
                    }
                    if chars.get(j).is_some_and(|&x| is_digit(x)) {
                        i = j;
                        while i < chars.len() && is_digit(chars[i]) {
                            i += 1;
                        }
                    }
                }
            }
            tokens.push(Tok {
                text: take(&chars, start, i),
                kind: Kind::Number,
            });
        } else if "(){}[]:;,+-*/%=!<>|&.^~".contains(c) {
            // The lexer's two-character symbols.
            // `ਸੂਚੀ<T>=x`: the `>` closes generics and `=`
            // is assignment, not `>=`. Split when an
            // earlier `<` on this line is still unmatched.
            let generic_depth: i64 = tokens
                .iter()
                .map(|t| match t.symbol() {
                    Some("<") => 1,
                    Some(">") => -1,
                    Some(">>") => -2,
                    _ => 0,
                })
                .sum();
            let two = !(c == '>' && chars.get(i + 1) == Some(&'=') && generic_depth > 0 && tokens.iter().any(|t| t.symbol() == Some(":")))
                && matches!(
                (c, chars.get(i + 1)),
                ('-', Some('>'))
                    | ('=', Some('='))
                    | ('!', Some('='))
                    | ('<', Some('='))
                    | ('>', Some('='))
                    | ('<', Some('<'))
                    | ('>', Some('>'))
                    | ('&', Some('&'))
                    | ('|', Some('|'))
                    | (':', Some(':'))
                    | ('=', Some('>'))
            );
            i += if two { 2 } else { 1 };
            tokens.push(Tok {
                text: take(&chars, start, i),
                kind: Kind::Symbol,
            });
        } else {
            // Word: identifiers and keywords, including
            // Gurmukhi combining marks and digits.
            while i < chars.len() {
                let x = chars[i];
                if x == ' '
                    || x == '\t'
                    || x == '"'
                    || x == '\''
                    || "(){}[]:;,+-*/%=!<>|&.^~".contains(x)
                    || is_unrecognized(x)
                {
                    break;
                }
                i += 1;
            }
            tokens.push(Tok {
                text: take(&chars, start, i),
                kind: Kind::Word,
            });
        }
    }
    Some((tokens, false))
}

/// Keywords after which an operator is unary and `(`
/// keeps a separating space. Type names and literals
/// such as `ਸੱਚ` are values, not keywords here.
fn is_keyword(text: &str) -> bool {
    matches!(
        text,
        "ਵਾਪਸ"
            | "ਜੇ"
            | "ਜਦਤੱਕ"
            | "ਨਹੀਂਤਾਂ"
            | "ਮਿਲਾਨ"
            | "ਰੱਖ"
            | "ਬਦਲ"
            | "ਕੰਮ"
            | "ਬਣਤਰ"
            | "ਚੋਣ"
            | "ਜਨਤਕ"
            | "ਮੋਡੀਊਲ"
            | "ਵਰਤ"
            | "ਬਾਹਰੀ"
            | "ਅਸੁਰੱਖਿਅਤ"
            | "ਸਫਾਈ"
            | "ਜਾਰੀ"
    )
}

/// Whether a token can end a value (or a type), so a
/// following `+ - * &` is binary and a following `(`
/// or `[` is a call or index.
fn value_ending(token: &Tok, generic_close: bool) -> bool {
    match token.kind {
        Kind::Word => !is_keyword(&token.text),
        Kind::Number | Kind::Literal => true,
        Kind::Symbol => {
            generic_close || matches!(token.text.as_str(), ")" | "]" | "}")
        }
        Kind::LineComment | Kind::BlockComment => false,
    }
}

/// Whether the `<` at `i` opens generic arguments:
/// the previous token is a name, a matching `>` on
/// this line encloses only type-shaped tokens, and
/// the token after the match can follow a type or a
/// generic call (or the line ends). Anything else is
/// a comparison. Nested angles are counted, and a
/// `>>` only closes two levels at once, so
/// `ਸੂਚੀ<ਸੂਚੀ<T>>` matches but `a<b>>c` does not.
fn is_generic_angle(tokens: &[Tok], i: usize) -> bool {
    if i == 0 {
        return false;
    }
    let prev = &tokens[i - 1];
    if prev.kind != Kind::Word || is_keyword(&prev.text) {
        return false;
    }
    let mut depth = 1i64;
    let mut j = i + 1;
    while j < tokens.len() {
        let token = &tokens[j];
        match token.kind {
            Kind::Word | Kind::Number => {}
            Kind::Symbol => match token.text.as_str() {
                "," | "*" | "&" | "::" | "[" | "]" | ";" => {}
                "<" => depth += 1,
                ">" => {
                    depth -= 1;
                    if depth == 0 {
                        break;
                    }
                }
                ">>" => {
                    if depth < 2 {
                        return false;
                    }
                    depth -= 2;
                    if depth == 0 {
                        break;
                    }
                }
                _ => return false,
            },
            Kind::Literal | Kind::LineComment | Kind::BlockComment => return false,
        }
        j += 1;
    }
    if depth != 0 || j == i + 1 {
        return false;
    }
    match tokens.get(j + 1) {
        None => true,
        Some(next) => match next.kind {
            Kind::LineComment | Kind::BlockComment => true,
            Kind::Symbol => matches!(
                next.text.as_str(),
                "(" | "{" | "=" | "," | ")" | "]" | ";" | ":" | "->" | "=>" | "}"
            ),
            Kind::Word | Kind::Number | Kind::Literal => false,
        },
    }
}

/// Render one tokenized line with canonical spacing.
fn render_line(tokens: &[Tok]) -> String {
    let n = tokens.len();
    let mut binary = vec![false; n];
    let mut unary = vec![false; n];
    let mut generic_open = vec![false; n];
    let mut generic_close = vec![false; n];
    let mut generic_depth = 0i64;
    // Previous token that is not a block comment, for
    // classification (`a /*x*/ - b` keeps `-` binary).
    let effective_prev = |i: usize| -> Option<usize> {
        (0..i).rev().find(|&k| tokens[k].kind != Kind::BlockComment)
    };
    for i in 0..n {
        let symbol = tokens[i].symbol();
        // Inside a proven generic argument list, a `<`
        // after a name is a nested generic open even
        // when a closing `>>` would defeat the
        // standalone lookahead.
        generic_open[i] = symbol == Some("<")
            && (is_generic_angle(tokens, i)
                || (generic_depth > 0
                    && i > 0
                    && tokens[i - 1].kind == Kind::Word
                    && !is_keyword(&tokens[i - 1].text)));
        generic_close[i] =
            generic_depth > 0 && matches!(symbol, Some(">") | Some(">>"));
        binary[i] = match symbol {
            Some(
                "==" | "!=" | "<=" | ">=" | "&&" | "||" | "=>" | "->" | "=" | "|"
                | "^" | "/" | "%",
            ) => true,
            Some("<" | ">" | "<<" | ">>") => !generic_open[i] && !generic_close[i],
            Some("+" | "-" | "*" | "&") => effective_prev(i)
                .is_some_and(|k| value_ending(&tokens[k], generic_close[k])),
            _ => false,
        };
        unary[i] = matches!(symbol, Some("!" | "~"))
            || (matches!(symbol, Some("+" | "-" | "*" | "&")) && !binary[i]);
        if generic_open[i] {
            generic_depth += 1;
        } else if generic_close[i] {
            generic_depth -= if symbol == Some(">>") { 2 } else { 1 };
        }
    }

    let mut out = String::new();
    for i in 0..n {
        if i > 0 && space_before(tokens, i, &binary, &unary, &generic_open, &generic_close) {
            out.push(' ');
        }
        out.push_str(&tokens[i].text);
    }
    out
}

/// Whether one space goes before token `i`.
fn space_before(
    tokens: &[Tok],
    i: usize,
    binary: &[bool],
    unary: &[bool],
    generic_open: &[bool],
    generic_close: &[bool],
) -> bool {
    let prev = &tokens[i - 1];
    let curr = &tokens[i];
    if curr.kind == Kind::LineComment {
        return true;
    }
    if matches!(curr.symbol(), Some("," | ";" | ")" | "]" | ":" | "." | "::")) {
        return false;
    }
    if generic_open[i] || generic_close[i] {
        return false;
    }
    if matches!(prev.symbol(), Some("(" | "[" | "." | "::")) || generic_open[i - 1] {
        return false;
    }
    if unary[i - 1] {
        // Tight to its operand: `-1`, `!x`, `&ਬਦਲ`.
        return false;
    }
    if matches!(curr.symbol(), Some("{" | "}")) {
        return true;
    }
    if matches!(curr.symbol(), Some("(" | "[")) {
        // Call/index after a value, spaced after a
        // keyword, operator or punctuation. A block
        // comment in between is transparent.
        let k = (0..i)
            .rev()
            .find(|&k| tokens[k].kind != Kind::BlockComment);
        return match k {
            Some(k) => !value_ending(&tokens[k], generic_close[k]),
            None => false,
        };
    }
    if binary[i] || binary[i - 1] {
        return true;
    }
    if curr.kind == Kind::BlockComment || prev.kind == Kind::BlockComment {
        return true;
    }
    // After `, ; : {`, and between two word-like
    // tokens, one space. Everything else reaching
    // here (e.g. `) ਨਹੀਂਤਾਂ`) also takes one space.
    true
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

    #[test]
    fn spaces_binary_operators_and_punctuation() {
        let input = "ਕੰਮ ਜੋੜ(a:ਪੂਰਨ੩੨,b:ਪੂਰਨ੩੨)->ਪੂਰਨ੩੨{\nਵਾਪਸ a+b*2==42&&a!=b||a<=b;\n}\nਕੰਮ ਮੁੱਖ()->ਪੂਰਨ੩੨{\nਬਦਲ p=ਬਿੰਦੂ{x:40,y:2};\nਰੱਖ v=ਗਣਿਤ::ਜੋੜ(p.x,p.y);\nਰੱਖ w=v<<1|3&1^2;\nਜੇ w>=0{ਵਾਪਸ w;}ਨਹੀਂਤਾਂ{ਵਾਪਸ 0;}\n}\n";
        let expected = "ਕੰਮ ਜੋੜ(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ {\n    ਵਾਪਸ a + b * 2 == 42 && a != b || a <= b;\n}\nਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {\n    ਬਦਲ p = ਬਿੰਦੂ { x: 40, y: 2 };\n    ਰੱਖ v = ਗਣਿਤ::ਜੋੜ(p.x, p.y);\n    ਰੱਖ w = v << 1 | 3 & 1 ^ 2;\n    ਜੇ w >= 0 { ਵਾਪਸ w;\n    } ਨਹੀਂਤਾਂ { ਵਾਪਸ 0;\n    }\n}\n";
        assert_eq!(format_source(input), expected);
        assert_eq!(format_source(expected), expected);
    }

    #[test]
    fn keeps_unary_and_borrow_prefixes_tight() {
        let input = "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {\nਬਦਲ x=0-1;\nਰੱਖ r=&ਬਦਲ x;\nਰੱਖ p=&x;\nਜੇ !ਸੱਚ||x==-1{ਵਾਪਸ -x;}\nਅਸੁਰੱਖਿਅਤ{*p=~x;}\nਵਾਪਸ *p;\n}\n";
        let expected = "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {\n    ਬਦਲ x = 0 - 1;\n    ਰੱਖ r = &ਬਦਲ x;\n    ਰੱਖ p = &x;\n    ਜੇ !ਸੱਚ || x == -1 { ਵਾਪਸ -x;\n    }\n    ਅਸੁਰੱਖਿਅਤ { *p = ~x;\n    }\n    ਵਾਪਸ *p;\n}\n";
        assert_eq!(format_source(input), expected);
        assert_eq!(format_source(expected), expected);
    }

    #[test]
    fn keeps_generic_angles_tight_but_spaces_comparisons() {
        let input = "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {\nਰੱਖ a:ਸੂਚੀ<ਪੂਰਨ੩੨>=ਕੁਝਨਹੀਂ;\nਰੱਖ b=ਵੱਡਾ<ਪੂਰਨ੩੨>(40,42);\nਰੱਖ c:ਚੋਣਵਾਂ<*ਬਦਲ ਕੁਦਰਤੀ੮>=ਕੁਝਨਹੀਂ;\nਰੱਖ d:ਸੂਚੀ<ਸੂਚੀ<ਪੂਰਨ੩੨>>=ਕੁਝਨਹੀਂ;\nਜੇ b<42&&b>0{ਵਾਪਸ b;}\nਵਾਪਸ 0;\n}\n";
        let expected = "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {\n    ਰੱਖ a: ਸੂਚੀ<ਪੂਰਨ੩੨> = ਕੁਝਨਹੀਂ;\n    ਰੱਖ b = ਵੱਡਾ<ਪੂਰਨ੩੨>(40, 42);\n    ਰੱਖ c: ਚੋਣਵਾਂ<*ਬਦਲ ਕੁਦਰਤੀ੮> = ਕੁਝਨਹੀਂ;\n    ਰੱਖ d: ਸੂਚੀ<ਸੂਚੀ<ਪੂਰਨ੩੨>> = ਕੁਝਨਹੀਂ;\n    ਜੇ b < 42 && b > 0 { ਵਾਪਸ b;\n    }\n    ਵਾਪਸ 0;\n}\n";
        assert_eq!(format_source(input), expected);
        assert_eq!(format_source(expected), expected);
    }

    #[test]
    fn spacing_preserves_literals_and_comments() {
        // Operators and punctuation inside string/char
        // literals and line/block comments are data,
        // never respaced.
        let input = "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {\nਰੱਖ s=\"a+b==c, d: e\"; // x=1+2, y:z\nਰੱਖ c:ਅੱਖਰ='+';\n/* a+b, c:d */ ਰੱਖ x=1;/*y=2*/ਰੱਖ y=2;\nਵਾਪਸ x+y;\n}\n";
        let expected = "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {\n    ਰੱਖ s = \"a+b==c, d: e\"; // x=1+2, y:z\n    ਰੱਖ c: ਅੱਖਰ = '+';\n    /* a+b, c:d */ ਰੱਖ x = 1;\n    /*y=2*/ ਰੱਖ y = 2;\n    ਵਾਪਸ x + y;\n}\n";
        assert_eq!(format_source(input), expected);
        assert_eq!(format_source(expected), expected);
    }

    #[test]
    fn collapses_interior_whitespace_and_blank_lines() {
        let input = "ਕੰਮ   ਮੁੱਖ( )\t->\tਪੂਰਨ੩੨   {\n\n\n\n\n\tਵਾਪਸ\t\t42 ;   \n}";
        let expected = "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {\n\n\n    ਵਾਪਸ 42;\n}\n";
        assert_eq!(format_source(input), expected);
        // Exactly one trailing newline, however many
        // blank lines the input ends with.
        assert_eq!(format_source(&format!("{expected}\n\n\n")), expected);
        assert_eq!(format_source(expected), expected);
    }

    #[test]
    fn unbalanced_or_unknown_tokens_fall_back_to_slice1_only() {
        // Unclosed parenthesis, extra closing bracket
        // and an unrecognized character each leave the
        // slice-1 text (indentation included) untouched:
        // no partial spacing of a broken file.
        let bad_paren = "ਕੰਮ ਮੁੱਖ() {\n        ਵਾਪਸ (1;\n}\n";
        assert_eq!(format_source(bad_paren), bad_paren);
        let bad_bracket = "ਕੰਮ ਮੁੱਖ() {\n        ਰੱਖ a = b[0]];\n}\n";
        assert_eq!(format_source(bad_bracket), bad_bracket);
        let unknown = "ਕੰਮ ਮੁੱਖ() {\n        ਰੱਖ a = b ? c;\n}\n";
        assert_eq!(format_source(unknown), unknown);
    }

    #[test]
    fn spacing_is_idempotent_on_mixed_input() {
        // Float exponents stay one token, array types
        // and indexing keep their punctuation tight.
        let input = "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {\nਰੱਖ f=1.5e-3+੧.੫;\nਰੱਖ a:[ਪੂਰਨ੩੨;4]=[1,2,3,4];\nਜੇ a[0]==1&&f>0.0{ਵਾਪਸ a[0];}\nਵਾਪਸ 0;\n}\n";
        let expected = "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {\n    ਰੱਖ f = 1.5e-3 + ੧.੫;\n    ਰੱਖ a: [ਪੂਰਨ੩੨; 4] = [1, 2, 3, 4];\n    ਜੇ a[0] == 1 && f > 0.0 { ਵਾਪਸ a[0];\n    }\n    ਵਾਪਸ 0;\n}\n";
        let once = format_source(input);
        assert_eq!(once, expected);
        assert_eq!(format_source(&once), once);
    }

    #[test]
    fn splits_semicolon_statements_and_declarations_per_line() {
        // Slice 4: each `;`-terminated statement or
        // declaration on a shared line gets its own
        // line, at top level and inside a block.
        let input = "ਰੱਖ a=1;ਰੱਖ b=2;\nਕੰਮ ਮੁੱਖ()->ਪੂਰਨ੩੨{\nਬਦਲ x=a;ਬਦਲ y=b;x=x+y;ਵਾਪਸ x;\n}\n";
        let expected = "ਰੱਖ a = 1;\nਰੱਖ b = 2;\nਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {\n    ਬਦਲ x = a;\n    ਬਦਲ y = b;\n    x = x + y;\n    ਵਾਪਸ x;\n}\n";
        assert_eq!(format_source(input), expected);
        assert_eq!(format_source(expected), expected);
    }

    #[test]
    fn splits_after_closing_brace_before_statement_or_declaration() {
        // `} ਕੰਮ ...` and `} ਵਾਪਸ ...` split; the
        // statement after `{` stays on the header line
        // (block vs struct-literal brace is not guessed).
        let input = "ਕੰਮ ਪਹਿਲਾ()->ਪੂਰਨ੩੨{ਵਾਪਸ 1;}ਕੰਮ ਮੁੱਖ()->ਪੂਰਨ੩੨{\nਜੇ ਸੱਚ{\nਵਾਪਸ 42;\n}ਵਾਪਸ 0;\n}\n";
        let expected = "ਕੰਮ ਪਹਿਲਾ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 1;\n}\nਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {\n    ਜੇ ਸੱਚ {\n        ਵਾਪਸ 42;\n    }\n    ਵਾਪਸ 0;\n}\n";
        assert_eq!(format_source(input), expected);
        assert_eq!(format_source(expected), expected);
        // A block comment moves with the following
        // statement, but `} /*...*/ ਨਹੀਂਤਾਂ` is still
        // an else continuation and never splits.
        let input = "ਕੰਮ ਮੁੱਖ()->ਪੂਰਨ੩੨{\nਜੇ ਸੱਚ{\nਵਾਪਸ 1;\n}/*ਨਹੀਂ*/ਨਹੀਂਤਾਂ{\nਵਾਪਸ 0;\n}/*ਅਗਲਾ*/ਵਾਪਸ 2;\n}\n";
        let expected = "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {\n    ਜੇ ਸੱਚ {\n        ਵਾਪਸ 1;\n    } /*ਨਹੀਂ*/ ਨਹੀਂਤਾਂ {\n        ਵਾਪਸ 0;\n    }\n    /*ਅਗਲਾ*/ ਵਾਪਸ 2;\n}\n";
        assert_eq!(format_source(input), expected);
        assert_eq!(format_source(expected), expected);
        // A bare literal statement after `}` splits too.
        let input = "ਕੰਮ ਮੁੱਖ()->ਪੂਰਨ੩੨{\nਜੇ ਸੱਚ{\nਵਾਪਸ 1;\n}42;\n}\n";
        let expected = "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {\n    ਜੇ ਸੱਚ {\n        ਵਾਪਸ 1;\n    }\n    42;\n}\n";
        assert_eq!(format_source(input), expected);
        assert_eq!(format_source(expected), expected);
    }

    #[test]
    fn continuations_do_not_split() {
        // `};` and `},` (struct literals) and
        // `} ਨਹੀਂਤਾਂ {` (else) stay joined; only the
        // statement-ending `;` splits. An empty `;;`
        // is not split apart either.
        let input = "ਕੰਮ ਮੁੱਖ()->ਪੂਰਨ੩੨{\nਬਦਲ p=ਬਿੰਦੂ{x:40,y:2};ਰੱਖ v=ਜੋੜ(ਬਿੰਦੂ{x:1,y:2},3);\nਜੇ v==42{ਵਾਪਸ p.x;}ਨਹੀਂਤਾਂ{ਵਾਪਸ 0;}\n}\n";
        let expected = "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {\n    ਬਦਲ p = ਬਿੰਦੂ { x: 40, y: 2 };\n    ਰੱਖ v = ਜੋੜ(ਬਿੰਦੂ { x: 1, y: 2 }, 3);\n    ਜੇ v == 42 { ਵਾਪਸ p.x;\n    } ਨਹੀਂਤਾਂ { ਵਾਪਸ 0;\n    }\n}\n";
        assert_eq!(format_source(input), expected);
        assert_eq!(format_source(expected), expected);
        assert_eq!(
            format_source("ਰੱਖ x=1;;ਰੱਖ y=2;\n"),
            "ਰੱਖ x = 1;;\nਰੱਖ y = 2;\n"
        );
    }

    #[test]
    fn splitting_is_literal_and_comment_safe() {
        // `;`/`}` inside string/char literals and
        // comments are data, never split points; a
        // trailing line comment stays with its
        // statement, and a block comment before the
        // next statement moves with it.
        let input = "ਕੰਮ ਮੁੱਖ()->ਪੂਰਨ੩੨{\nਰੱਖ s=\"; } ਵਾਪਸ\";ਰੱਖ c:ਅੱਖਰ=';';/* ; } */ਰੱਖ y=2; // ; } ਵਾਪਸ\nਵਾਪਸ y;\n}\n";
        let expected = "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {\n    ਰੱਖ s = \"; } ਵਾਪਸ\";\n    ਰੱਖ c: ਅੱਖਰ = ';';\n    /* ; } */ ਰੱਖ y = 2; // ; } ਵਾਪਸ\n    ਵਾਪਸ y;\n}\n";
        assert_eq!(format_source(input), expected);
        assert_eq!(format_source(expected), expected);
        // A line beginning inside a block comment is
        // preserved exactly, statements and all.
        let input = "ਕੰਮ ਮੁੱਖ()->ਪੂਰਨ੩੨{\n/* ਸ਼ੁਰੂ\nਰੱਖ x=1;ਰੱਖ y=2;\n*/\nਵਾਪਸ 42;\n}\n";
        let expected = "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {\n    /* ਸ਼ੁਰੂ\nਰੱਖ x=1;ਰੱਖ y=2;\n*/\n    ਵਾਪਸ 42;\n}\n";
        assert_eq!(format_source(input), expected);
        assert_eq!(format_source(expected), expected);
    }

    #[test]
    fn split_segments_get_correct_brace_indent() {
        // Nested one-liners: each split segment is
        // indented by its own brace depth, and a
        // segment of closing braces dedents by the
        // number of closers.
        let input = "ਕੰਮ ਮੁੱਖ()->ਪੂਰਨ੩੨{\nਬਦਲ x=0;ਜਦਤੱਕ x<3{x=x+1;ਜੇ x==2{ਵਾਪਸ x;}}ਵਾਪਸ 0;\n}\n";
        let expected = "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {\n    ਬਦਲ x = 0;\n    ਜਦਤੱਕ x < 3 { x = x + 1;\n        ਜੇ x == 2 { ਵਾਪਸ x;\n    } }\n    ਵਾਪਸ 0;\n}\n";
        assert_eq!(format_source(input), expected);
        assert_eq!(format_source(expected), expected);
    }

    #[test]
    fn does_not_split_inside_parens_or_brackets() {
        // The `;` in an array type is inside brackets
        // and never splits; the statement after it
        // does. A statement ending a multi-line call
        // still splits from the next statement.
        let input = "ਕੰਮ ਮੁੱਖ()->ਪੂਰਨ੩੨{\nਰੱਖ a:[ਪੂਰਨ੩੨;4]=[1,2,3,4];ਰੱਖ b=a[0];\nਵਾਪਸ b;\n}\n";
        let expected = "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {\n    ਰੱਖ a: [ਪੂਰਨ੩੨; 4] = [1, 2, 3, 4];\n    ਰੱਖ b = a[0];\n    ਵਾਪਸ b;\n}\n";
        assert_eq!(format_source(input), expected);
        assert_eq!(format_source(expected), expected);
        let input = "ਕੰਮ ਮੁੱਖ()->ਪੂਰਨ੩੨{\nਰੱਖ v=ਜੋੜ(40,\n2);ਰੱਖ w=v;\nਵਾਪਸ w;\n}\n";
        let expected = "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {\n    ਰੱਖ v = ਜੋੜ(40,\n    2);\n    ਰੱਖ w = v;\n    ਵਾਪਸ w;\n}\n";
        assert_eq!(format_source(input), expected);
        assert_eq!(format_source(expected), expected);
    }

    #[test]
    fn splitting_falls_back_on_unbalanced_or_unknown() {
        // Broken or unrecognized input gets the
        // slice-3 fail-safe (slice-1 text unchanged):
        // no partial splitting of a broken file.
        let unclosed = "ਕੰਮ ਮੁੱਖ(){\nਰੱਖ x=1;ਰੱਖ y=2;\n";
        assert_eq!(format_source(unclosed), unclosed);
        let extra = "ਕੰਮ ਮੁੱਖ() {\nਰੱਖ x = 1; ਰੱਖ y = 2;\n}\n}\n";
        assert_eq!(format_source(extra), extra);
        let unknown = "ਕੰਮ ਮੁੱਖ() {\n        ਰੱਖ x = 1; ਰੱਖ y = b ? c;\n}\n";
        assert_eq!(format_source(unknown), unknown);
    }
}
