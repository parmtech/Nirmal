// SPDX-License-Identifier: Apache-2.0
//! Deterministic formatter slices 1+2+3+4+5 (Phase E).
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
//! Slice 5: declaration/match item-per-line
//! canonicalization on top of slices 1+2+3+4, for
//! the subset whose brace is unambiguous token-wise.
//! A top-level struct/enum declaration whose header
//! fits on one author line (`ਬਣਤਰ`/`ਢਾਂਚਾ`/
//! `ਸੀਬਣਤਰ`/`ਸੀਢਾਂਚਾ`/`ਚੋਣ`/`ਚੁਣਾਅ`, name,
//! optional `<...>` type parameters, `{`) gets one
//! field/variant per line: a new line after the
//! opening `{`, after each item-separating comma,
//! and before the closing `}` when it shares a line
//! with an item, all at the item brace indent; a
//! trailing comma is kept as written. A `ਮਿਲਾਨ`/
//! `ਚੁਣੋ` whose opening brace is on the header line
//! likewise puts a first arm sharing that line on
//! its own line and the closing `}` on its own line
//! when it shares a line with an arm body (later
//! arms already split after `}` in slice 4; match
//! arms have no commas in the grammar). The context
//! is tracked across author lines until the matching
//! `}`, so items sharing a line inside an already
//! multi-line declaration split too. A comma only
//! splits when the following tokens start a
//! classifiable next item on the same line (struct:
//! name then `:`; enum: name then `(`, `,`, `}` or
//! the end of the line,
//! block comments allowed between), or close the
//! declaration, so commas inside generic types
//! (`ਸੀਮਤਨਕਸ਼ਾ<K, V>`), calls, arrays and struct
//! literals never split, and neither do commas
//! inside literals/comments (single tokens). A
//! trailing line comment stays with its item. When
//! the header is split across lines, or the next
//! item/arm cannot be classified on the same line,
//! that boundary keeps the slice-4 rendering (fail
//! closed, never guess).
//!
//! This is still not an AST re-print (the parser AST
//! carries no comments, so re-printing from it would
//! drop them; no parse is attempted and invalid code
//! is never rejected): lines are never joined or
//! wrapped, a statement after an ordinary block `{`
//! on the same line stays there (a block brace
//! cannot be told from a struct-literal brace
//! token-wise, so splitting there would guess),
//! struct-literal/call/array/generic comma items are
//! not split, declarations are not reordered, and
//! there is no continuation-line alignment.
//! Idempotent by construction: after splitting,
//! every split point is at a line end, and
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
//! spacing or splitting is attempted: the slice-4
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

/// Slices 2+3+4+5: brace-depth re-indentation, token
/// spacing, statement-per-line splitting and
/// declaration/match item-per-line canonicalization
/// of slice-1 output. `None` means the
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
    // Slice 5 contexts (recognized declaration/match
    // braces not yet closed), innermost last. Each
    // records the brace depth just inside its `{`, so
    // items are exactly the tokens at that depth.
    let mut contexts: Vec<Ctx> = Vec::new();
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
            let (ends_in_comment, min_brace_depth) = scan_preserved_line(
                content,
                &mut brace_depth,
                &mut paren_depth,
                &mut bracket_depth,
            )?;
            in_block_comment = ends_in_comment;
            // A context whose brace closed in code after
            // the comment ends here (the depth dipped
            // below its interior, even if another brace
            // reopened on the same line); one opened
            // there is not recognized (fail closed).
            contexts.retain(|ctx| ctx.depth <= min_brace_depth);
            out.push_str(line);
            out.push('\n');
            continue;
        }
        let (tokens, ends_in_block_comment) = tokenize_line(content)?;
        // Slice 4+5 segments: (first token index, brace
        // depth before that token) for each output line
        // this author line splits into.
        let mut segments: Vec<(usize, i64)> = vec![(0, brace_depth)];
        // Slice 5: `{` token index -> context it opens,
        // filled in when a declaration/match keyword on
        // this line is recognized.
        let mut pending: Vec<Option<CtxKind>> = vec![None; tokens.len()];
        for (i, token) in tokens.iter().enumerate() {
            let brace_before = brace_depth;
            if token.kind == Kind::Word && paren_depth == 0 && bracket_depth == 0 {
                if brace_depth == 0 {
                    if let Some((brace, kind)) = decl_header_brace(&tokens, i) {
                        // Only at a declaration boundary:
                        // line start, or after `}`/`;`
                        // (block comments transparent).
                        let boundary = (0..i)
                            .rev()
                            .find(|&k| tokens[k].kind != Kind::BlockComment)
                            .map_or(true, |k| {
                                matches!(tokens[k].symbol(), Some("}" | ";"))
                            });
                        if boundary {
                            pending[brace] = Some(CtxKind::Decl(kind));
                        }
                    }
                }
                if matches!(token.text.as_str(), "ਮਿਲਾਨ" | "ਚੁਣੋ")
                    && !matches!(
                        contexts.last().map(|ctx| ctx.kind),
                        Some(CtxKind::Decl(_))
                    )
                {
                    // A field/variant named like the
                    // keyword (`x.ਮਿਲਾਨ`) is not a match.
                    let field_name = (0..i)
                        .rev()
                        .find(|&k| tokens[k].kind != Kind::BlockComment)
                        .is_some_and(|k| {
                            matches!(tokens[k].symbol(), Some("." | "::"))
                        });
                    if !field_name {
                        if let Some(brace) = match_header_brace(&tokens, i) {
                            pending[brace] = Some(CtxKind::Match);
                        }
                    }
                }
            }
            // Slice 5: the `}` closing a declaration or
            // match gets its own line when it shares the
            // line with an item/arm (but `{ }` stays
            // inline, and a split already made after a
            // trailing comma is not duplicated).
            if token.symbol() == Some("}")
                && i > 0
                && tokens[i - 1].symbol() != Some("{")
                && contexts
                    .last()
                    .is_some_and(|ctx| ctx.depth == brace_before)
                && segments.last().map_or(true, |&(start, _)| start != i)
            {
                segments.push((i, brace_before));
            }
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
            if token.symbol() == Some("}")
                && contexts
                    .last()
                    .is_some_and(|ctx| ctx.depth == brace_before)
            {
                contexts.pop();
            }
            let opened = if token.symbol() == Some("{") {
                pending[i]
            } else {
                None
            };
            if let Some(kind) = opened {
                contexts.push(Ctx {
                    kind,
                    depth: brace_depth,
                });
            }
            if i + 1 < tokens.len()
                && (splits_after(&tokens, i, paren_depth, bracket_depth)
                    || splits_after_item(
                        &tokens,
                        i,
                        opened,
                        &contexts,
                        brace_depth,
                        paren_depth,
                        bracket_depth,
                    ))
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

/// Slice 5 declaration kinds: fields (`name: type`)
/// versus variants (`name`, `name(type)`).
#[derive(Clone, Copy, PartialEq)]
enum DeclKind {
    Struct,
    Enum,
}

#[derive(Clone, Copy, PartialEq)]
enum CtxKind {
    Decl(DeclKind),
    Match,
}

/// A recognized declaration/match brace not yet
/// closed; `depth` is the brace depth just inside
/// its `{`, where its items/arms sit.
struct Ctx {
    kind: CtxKind,
    depth: i64,
}

/// Index of the first token at or after `i` that is
/// not a block comment, if any.
fn skip_block_comments(tokens: &[Tok], mut i: usize) -> Option<usize> {
    while tokens.get(i).is_some_and(|t| t.kind == Kind::BlockComment) {
        i += 1;
    }
    if i < tokens.len() {
        Some(i)
    } else {
        None
    }
}

/// Slice 5: if token `i` starts a struct/enum
/// declaration whose header fits on this line
/// (keyword, name, optional `<...>` type parameters,
/// `{`), the index of its `{` and its kind. Anything
/// else — including a header split across lines —
/// is not recognized and keeps the slice-4 rendering.
fn decl_header_brace(tokens: &[Tok], i: usize) -> Option<(usize, DeclKind)> {
    let kind = match tokens[i].text.as_str() {
        "ਬਣਤਰ" | "ਢਾਂਚਾ" | "ਸੀਬਣਤਰ" | "ਸੀਢਾਂਚਾ" => DeclKind::Struct,
        "ਚੋਣ" | "ਚੁਣਾਅ" => DeclKind::Enum,
        _ => return None,
    };
    let name = skip_block_comments(tokens, i + 1)?;
    if tokens[name].kind != Kind::Word {
        return None;
    }
    let mut j = skip_block_comments(tokens, name + 1)?;
    if tokens[j].symbol() == Some("<") {
        // Type parameters are names separated by commas
        // (parser `struct_decl`/`enum_decl`); scan to
        // the matching `>`, counting nested angles.
        let mut depth = 0i64;
        loop {
            match tokens.get(j) {
                Some(t) if t.kind == Kind::Word || t.kind == Kind::Number => {}
                Some(t) => match t.symbol() {
                    Some("<") => depth += 1,
                    Some(">") => depth -= 1,
                    Some(">>") => depth -= 2,
                    Some("," | "*" | "&" | "::" | "[" | "]" | ";") => {}
                    _ if t.kind == Kind::BlockComment => {}
                    _ => return None,
                },
                None => return None,
            }
            j += 1;
            if depth == 0 {
                break;
            }
            if depth < 0 {
                return None;
            }
        }
        j = skip_block_comments(tokens, j)?;
    }
    if tokens[j].symbol() == Some("{") {
        Some((j, kind))
    } else {
        None
    }
}

/// Whether tokens from `i` start a match arm on this
/// line: `name =>` or `name(binding) =>`, block
/// comments allowed between the parts.
fn arm_start(tokens: &[Tok], i: usize) -> bool {
    let Some(name) = skip_block_comments(tokens, i) else {
        return false;
    };
    if tokens[name].kind != Kind::Word {
        return false;
    }
    let Some(mut j) = skip_block_comments(tokens, name + 1) else {
        return false;
    };
    if tokens[j].symbol() == Some("(") {
        let Some(binding) = skip_block_comments(tokens, j + 1) else {
            return false;
        };
        if tokens[binding].kind != Kind::Word {
            return false;
        }
        let Some(close) = skip_block_comments(tokens, binding + 1) else {
            return false;
        };
        if tokens[close].symbol() != Some(")") {
            return false;
        }
        let Some(arrow) = skip_block_comments(tokens, close + 1) else {
            return false;
        };
        j = arrow;
    }
    tokens[j].symbol() == Some("=>")
}

/// Slice 5: if token `i` is `ਮਿਲਾਨ`/`ਚੁਣੋ`, the index
/// of its opening `{` on this line. The brace is the
/// first `{` outside parentheses/brackets and any
/// struct-literal brace in the scrutinee, and must be
/// followed by an arm start, a `}` (empty match) or
/// the end of the line; a `;` or enclosing `}` first
/// means the header is not on this line and nothing
/// is recognized (fail closed).
fn match_header_brace(tokens: &[Tok], i: usize) -> Option<usize> {
    let (mut paren, mut bracket, mut brace) = (0i64, 0i64, 0i64);
    for j in i + 1..tokens.len() {
        match tokens[j].symbol() {
            Some("(") => paren += 1,
            Some(")") => paren -= 1,
            Some("[") => bracket += 1,
            Some("]") => bracket -= 1,
            Some("{") if paren == 0 && bracket == 0 && brace == 0 => {
                match skip_block_comments(tokens, j + 1) {
                    None => return Some(j),
                    Some(next) if tokens[next].symbol() == Some("}") => {
                        return Some(j)
                    }
                    Some(next) if arm_start(tokens, next) => return Some(j),
                    // A struct literal in the scrutinee;
                    // keep scanning for the match brace.
                    Some(_) => brace += 1,
                }
            }
            Some("{") => brace += 1,
            Some("}") => {
                if brace == 0 {
                    return None;
                }
                brace -= 1;
            }
            Some(";") if paren == 0 && bracket == 0 && brace == 0 => {
                return None
            }
            _ => {}
        }
        if paren < 0 || bracket < 0 {
            return None;
        }
    }
    None
}

/// Whether tokens from `i` start a declaration item
/// on this line: a struct field (`name:`) or an enum
/// variant (`name` followed by `(`, `,`, `}` or the
/// end of the line — a payload type is always in
/// parentheses, so a bare name inside enum braces
/// can only be a variant), block comments allowed
/// between the parts. A generic argument
/// (`ਸੀਮਤਨਕਸ਼ਾ<K, V>`: `V` is followed by `>`) is
/// therefore never an item.
fn decl_item_start(tokens: &[Tok], i: usize, kind: DeclKind) -> bool {
    let Some(name) = skip_block_comments(tokens, i) else {
        return false;
    };
    if tokens[name].kind != Kind::Word {
        return false;
    }
    let next = skip_block_comments(tokens, name + 1);
    match kind {
        DeclKind::Struct => {
            next.is_some_and(|next| tokens[next].symbol() == Some(":"))
        }
        DeclKind::Enum => next.map_or(true, |next| {
            matches!(tokens[next].symbol(), Some("(" | "," | "}"))
        }),
    }
}

/// Slice 5: whether a new line starts after token
/// `i` for item canonicalization: after a recognized
/// declaration/match `{` when an item/arm starts on
/// the same line, and after an item-separating comma
/// directly inside a declaration when a classifiable
/// next item (or the closing `}` after a trailing
/// comma) follows on the same line. Commas inside
/// parentheses/brackets, generic types, struct
/// literals, calls and arrays, and a comma before a
/// trailing line comment, never split.
fn splits_after_item(
    tokens: &[Tok],
    i: usize,
    opened: Option<CtxKind>,
    contexts: &[Ctx],
    brace_depth: i64,
    paren_depth: i64,
    bracket_depth: i64,
) -> bool {
    if paren_depth != 0 || bracket_depth != 0 {
        return false;
    }
    match tokens[i].symbol() {
        Some("{") => match opened {
            Some(CtxKind::Decl(kind)) => decl_item_start(tokens, i + 1, kind),
            Some(CtxKind::Match) => arm_start(tokens, i + 1),
            None => false,
        },
        Some(",") => {
            let Some(ctx) = contexts.last() else {
                return false;
            };
            let CtxKind::Decl(kind) = ctx.kind else {
                return false;
            };
            if ctx.depth != brace_depth
                || tokens[i + 1].kind == Kind::LineComment
            {
                return false;
            }
            decl_item_start(tokens, i + 1, kind)
                || skip_block_comments(tokens, i + 1)
                    .is_some_and(|next| tokens[next].symbol() == Some("}"))
        }
        _ => false,
    }
}

/// Scan a line that begins inside a block comment for
/// the net brace/paren/bracket change, ignoring
/// delimiters in literals and comments. Returns
/// whether the line ends still inside a block comment
/// and the minimum brace depth reached on the line,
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
) -> Option<(bool, i64)> {
    #[derive(Clone, Copy, PartialEq)]
    enum Scan {
        Normal,
        Str,
        Chr,
        BlockComment,
    }
    let mut scan = Scan::BlockComment;
    let mut min_brace_depth = *brace_depth;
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
        min_brace_depth = min_brace_depth.min(*brace_depth);
    }
    match scan {
        Scan::Normal => Some((false, min_brace_depth)),
        Scan::BlockComment => Some((true, min_brace_depth)),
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
            | "ਚੁਣੋ"
            | "ਰੱਖ"
            | "ਬਦਲ"
            | "ਕੰਮ"
            | "ਬਣਤਰ"
            | "ਢਾਂਚਾ"
            | "ਸੀਬਣਤਰ"
            | "ਸੀਢਾਂਚਾ"
            | "ਚੋਣ"
            | "ਚੁਣਾਅ"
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

    #[test]
    fn splits_declaration_items_per_line() {
        // Slice 5: a one-line struct/enum declaration
        // gets one field/variant per line, header `{`
        // ending its line and `}` on its own line;
        // generic type parameters stay on the header.
        let input = "ਬਣਤਰ ਬਿੰਦੂ{x:ਪੂਰਨ੩੨,y:ਪੂਰਨ੩੨}\nਚੋਣ ਨਤੀਜਾ{ਸਫਲ(ਪੂਰਨ੩੨),ਅਸਫਲ(ਪੂਰਨ੩੨),ਕੁਝਨਹੀਂ}\nਬਣਤਰ ਸੂਚੀ<T>{a0:T,n:ਪੂਰਨ੩੨,}\n";
        let expected = "ਬਣਤਰ ਬਿੰਦੂ {\n    x: ਪੂਰਨ੩੨,\n    y: ਪੂਰਨ੩੨\n}\nਚੋਣ ਨਤੀਜਾ {\n    ਸਫਲ(ਪੂਰਨ੩੨),\n    ਅਸਫਲ(ਪੂਰਨ੩੨),\n    ਕੁਝਨਹੀਂ\n}\nਬਣਤਰ ਸੂਚੀ<T> {\n    a0: T,\n    n: ਪੂਰਨ੩੨,\n}\n";
        assert_eq!(format_source(input), expected);
        assert_eq!(format_source(expected), expected);
        // Single-item declarations canonicalize too, and
        // the dialect/C-layout keywords are recognized.
        let input = "ਬਣਤਰ ਸਾਧਨ{ਮੁੱਲ:ਪੂਰਨ੩੨}\nਸੀਬਣਤਰ ਰਿਕਾਰਡ{a:ਕੁਦਰਤੀ੮,b:ਪੂਰਨ੬੪}\nਢਾਂਚਾ ਜੋੜਾ{x:ਪੂਰਨ੩੨,y:ਪੂਰਨ੩੨}ਚੁਣਾਅ ਰੰਗ{ਲਾਲ,ਨੀਲਾ(ਪੂਰਨ੩੨)}\n";
        let expected = "ਬਣਤਰ ਸਾਧਨ {\n    ਮੁੱਲ: ਪੂਰਨ੩੨\n}\nਸੀਬਣਤਰ ਰਿਕਾਰਡ {\n    a: ਕੁਦਰਤੀ੮,\n    b: ਪੂਰਨ੬੪\n}\nਢਾਂਚਾ ਜੋੜਾ {\n    x: ਪੂਰਨ੩੨,\n    y: ਪੂਰਨ੩੨\n}\nਚੁਣਾਅ ਰੰਗ {\n    ਲਾਲ,\n    ਨੀਲਾ(ਪੂਰਨ੩੨)\n}\n";
        assert_eq!(format_source(input), expected);
        assert_eq!(format_source(expected), expected);
    }

    #[test]
    fn splits_items_sharing_lines_inside_multiline_declarations() {
        // The declaration context is tracked across
        // author lines: items sharing a line inside an
        // already multi-line declaration split, and a
        // closing `}` sharing the last item's line gets
        // its own line. Already-canonical input is
        // unchanged.
        let input = "ਬਣਤਰ ਬਾਹਰ {\n    s: ਲਿਖਤ, p: *ਬਦਲ ਕੁਦਰਤੀ੮,\n    inner: ਬਿੰਦੂ }\nਚੋਣ ਰੰਗ {\n    ਲਾਲ(ਪੂਰਨ੩੨), ਨੀਲਾ\n}\n";
        let expected = "ਬਣਤਰ ਬਾਹਰ {\n    s: ਲਿਖਤ,\n    p: *ਬਦਲ ਕੁਦਰਤੀ੮,\n    inner: ਬਿੰਦੂ\n}\nਚੋਣ ਰੰਗ {\n    ਲਾਲ(ਪੂਰਨ੩੨),\n    ਨੀਲਾ\n}\n";
        assert_eq!(format_source(input), expected);
        assert_eq!(format_source(expected), expected);
    }

    #[test]
    fn declaration_commas_in_generic_types_do_not_split() {
        // Only the item-separating comma splits: commas
        // inside a generic field type or a variant
        // payload type stay, as do struct-literal, call
        // and array commas (not declarations).
        let input = "ਬਣਤਰ ਨਕਸ਼ਾਧਾਰਕ{ਨਕਸ਼ਾ:ਸੀਮਤਨਕਸ਼ਾ<ਪੂਰਨ੩੨,ਪੂਰਨ੩੨>,n:ਪੂਰਨ੩੨}\nਚੋਣ ਡੱਬਾ{ਭਰਿਆ(ਸੀਮਤਨਕਸ਼ਾ<ਪੂਰਨ੩੨,ਪੂਰਨ੩੨>),ਖਾਲੀ}\nਕੰਮ ਮੁੱਖ()->ਪੂਰਨ੩੨{\nਬਦਲ p=ਬਿੰਦੂ{x:40,y:2};ਰੱਖ a=[1,2];\nਵਾਪਸ ਜੋੜ(p.x,a[0]);\n}\n";
        let expected = "ਬਣਤਰ ਨਕਸ਼ਾਧਾਰਕ {\n    ਨਕਸ਼ਾ: ਸੀਮਤਨਕਸ਼ਾ<ਪੂਰਨ੩੨, ਪੂਰਨ੩੨>,\n    n: ਪੂਰਨ੩੨\n}\nਚੋਣ ਡੱਬਾ {\n    ਭਰਿਆ(ਸੀਮਤਨਕਸ਼ਾ<ਪੂਰਨ੩੨, ਪੂਰਨ੩੨>),\n    ਖਾਲੀ\n}\nਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {\n    ਬਦਲ p = ਬਿੰਦੂ { x: 40, y: 2 };\n    ਰੱਖ a = [1, 2];\n    ਵਾਪਸ ਜੋੜ(p.x, a[0]);\n}\n";
        assert_eq!(format_source(input), expected);
        assert_eq!(format_source(expected), expected);
    }

    #[test]
    fn splits_match_arms_per_line() {
        // A one-line match: the first arm leaves the
        // header line, later arms split after `}`
        // (slice 4), and the match `}` gets its own
        // line. The scrutinee call comma never splits.
        let input = "ਕੰਮ ਮੁੱਖ()->ਪੂਰਨ੩੨{\nਮਿਲਾਨ ਵੰਡ(84,2){ਸਫਲ(x)=>{ਵਾਪਸ x;}ਅਸਫਲ(e)=>{ਵਾਪਸ e;}ਕੁਝਨਹੀਂ=>{ਵਾਪਸ 0;}}\n}\n";
        let expected = "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {\n    ਮਿਲਾਨ ਵੰਡ(84, 2) {\n        ਸਫਲ(x) => { ਵਾਪਸ x;\n        }\n        ਅਸਫਲ(e) => { ਵਾਪਸ e;\n        }\n        ਕੁਝਨਹੀਂ => { ਵਾਪਸ 0;\n        }\n    }\n}\n";
        assert_eq!(format_source(input), expected);
        assert_eq!(format_source(expected), expected);
        // Already-canonical multi-line match is
        // unchanged, closing braces on their own lines.
        let canonical = "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {\n    ਮਿਲਾਨ r {\n        ਸਫਲ(x) => { ਵਾਪਸ x;\n        }\n        ਕੁਝਨਹੀਂ => { ਵਾਪਸ 0;\n        }\n    }\n}\n";
        assert_eq!(format_source(canonical), canonical);
        // A match closing on the last arm's line splits
        // before its `}`; the dialect alias works too.
        let input = "ਕੰਮ ਮੁੱਖ()->ਪੂਰਨ੩੨{\nਚੁਣੋ r{\nਸਫਲ(x)=>{ਵਾਪਸ x;}}\nਵਾਪਸ 0;\n}\n";
        let expected = "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {\n    ਚੁਣੋ r {\n        ਸਫਲ(x) => { ਵਾਪਸ x;\n        }\n    }\n    ਵਾਪਸ 0;\n}\n";
        assert_eq!(format_source(input), expected);
        assert_eq!(format_source(expected), expected);
    }

    #[test]
    fn item_splitting_is_literal_and_comment_safe() {
        // Commas/braces inside literals and comments
        // never split; a block comment moves with the
        // following item, and a trailing line comment
        // stays with its item.
        let input = "ਬਣਤਰ ਨੋਟ{s:ਲਿਖਤ,/* x: T, y: U */n:ਪੂਰਨ੩੨} // ਬਣਤਰ ਜਾਅਲੀ{a:ਪੂਰਨ੩੨,b:ਪੂਰਨ੩੨}\nਕੰਮ ਮੁੱਖ()->ਪੂਰਨ੩੨{\nਰੱਖ t=\"x: 1, y: 2\";ਰੱਖ c:ਅੱਖਰ=',';\nਵਾਪਸ 0;\n}\n";
        let expected = "ਬਣਤਰ ਨੋਟ {\n    s: ਲਿਖਤ,\n    /* x: T, y: U */ n: ਪੂਰਨ੩੨\n} // ਬਣਤਰ ਜਾਅਲੀ{a:ਪੂਰਨ੩੨,b:ਪੂਰਨ੩੨}\nਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {\n    ਰੱਖ t = \"x: 1, y: 2\";\n    ਰੱਖ c: ਅੱਖਰ = ',';\n    ਵਾਪਸ 0;\n}\n";
        assert_eq!(format_source(input), expected);
        assert_eq!(format_source(expected), expected);
        let input = "ਬਣਤਰ ਜੋੜਾ {\n    x: ਪੂਰਨ੩੨, // ਪਹਿਲਾ\n    y: ਪੂਰਨ੩੨\n}\n";
        assert_eq!(format_source(input), input);
    }

    #[test]
    fn item_splitting_fails_closed_when_unclassifiable() {
        // A declaration header split across lines is not
        // recognized: the slice-4 rendering is kept.
        let input = "ਬਣਤਰ ਬਿੰਦੂ\n{ x: ਪੂਰਨ੩੨, y: ਪੂਰਨ੩੨ }\n";
        let expected = "ਬਣਤਰ ਬਿੰਦੂ\n{ x: ਪੂਰਨ੩੨, y: ਪੂਰਨ੩੨ }\n";
        assert_eq!(format_source(input), expected);
        assert_eq!(format_source(expected), expected);
        // An empty declaration/match stays inline, and
        // unbalanced input still falls back to the
        // slice-1 text with no partial item splitting.
        assert_eq!(format_source("ਬਣਤਰ ਖਾਲੀ{}\n"), "ਬਣਤਰ ਖਾਲੀ { }\n");
        let unclosed = "ਬਣਤਰ ਬਿੰਦੂ { x: ਪੂਰਨ੩੨, y: ਪੂਰਨ੩੨\n";
        assert_eq!(format_source(unclosed), unclosed);
    }
}
