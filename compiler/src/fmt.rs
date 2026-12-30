// SPDX-License-Identifier: Apache-2.0
//! Deterministic formatter slices 1+2+3+4+5+6 (Phase E).
//!
//! Slice 1: whitespace normalization. CRLF/CR become LF,
//! trailing whitespace is removed, leading tabs expand to
//! four spaces, runs of blank lines collapse to at most
//! two, and the file ends with exactly one newline.
//! Beyond newline conversion, whitespace inside block
//! comments is not normalized.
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
//! Slice 6: comment attachment canonicalization and
//! preservation, the trivia step toward an AST
//! re-print. Every comment is classified from its
//! line context (see `comment_trivia`): leading
//! (own-line group immediately before code, or a
//! block comment before code on its line), trailing
//! (code before it on its line and only closers or
//! nothing after it), inline (code on both sides),
//! detached (own-line, blank line before the code
//! it precedes) or dangling (own-line before a
//! closing brace or end of file). At a split
//! boundary a block-comment run attaches leading to
//! the following statement/declaration/item/arm
//! only when a classifiable such token follows it
//! on the same line; when only comments remain on
//! the line, or only a closing `}` follows, the run
//! attaches trailing to the preceding
//! statement/item instead (`x = 1; /*c*/` and
//! `x: T, /*c*/ }` keep the comment on that line,
//! the `}` taking its own line), so a comment is
//! never stranded on a line of its own by a split
//! and never moves across a closer. Blank lines
//! next to an own-line comment group collapse to
//! at most one (the general slice-1 cap of two
//! still applies between code lines), blank lines
//! before the first line of the file are removed,
//! and attachment itself is preserved: a leading
//! group stays glued to its code (no blank line is
//! inserted) and a detached group stays detached
//! (exactly one blank line, never merged into the
//! code and never widened). Blank lines inside a
//! multi-line block comment are comment interior
//! and are never collapsed. Finally the formatted
//! output is verified against the slice-1 text:
//! the exact sequence of comment texts and of
//! string/char literal texts must be identical, in
//! order, or the slice-1 text is returned instead
//! (fail closed: slices 2-6 can never drop,
//! duplicate, reorder or rewrite a comment or a
//! literal, whatever boundary they split at).
//!
//! This is still not an AST re-print (the lexer drops
//! comments before the parser, so the parser AST
//! carries none and re-printing from it would drop
//! them; slice 6 keeps the comment trivia model in
//! the formatter instead, and no parse is attempted
//! and invalid code is never rejected): lines are
//! never joined or wrapped, a statement after an
//! ordinary block `{`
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
//! spacing or splitting is attempted: the slice-1
//! normalized text is returned unchanged. The same
//! fallback applies if the slice-6 preservation check
//! finds any comment or literal text changed. The
//! formatter never panics on such input.
pub fn format_source(source: &str) -> String {
    let normalized = normalize_whitespace(source);
    match reindent_and_space(&normalized) {
        Some(formatted) if comments_and_literals_preserved(&normalized, &formatted) => {
            formatted
        }
        _ => normalized,
    }
}

/// Unified diff for `nirmal fmt --diff`: what `--check` would
/// reject, line by line, with three lines of context. Hand-written
/// LCS, zero dependency like the rest of the tooling. Very large
/// inputs fall back to a one-line summary instead of an O(n·m)
/// table — a diff is a courtesy, never a hang.
pub fn unified_diff(old: &str, new: &str, label: &str) -> String {
    if old == new {
        return String::new();
    }
    let old_lines: Vec<&str> = old.lines().collect();
    let new_lines: Vec<&str> = new.lines().collect();
    if old_lines.len().saturating_mul(new_lines.len()) > 4_000_000 {
        return format!(
            "--- {label}\n+++ {label} (formatted)\n@@ file too large to diff line by line @@\n"
        );
    }
    // LCS lengths, then backtrack into an edit script.
    let (n, m) = (old_lines.len(), new_lines.len());
    let mut lcs = vec![vec![0usize; m + 1]; n + 1];
    for i in (0..n).rev() {
        for j in (0..m).rev() {
            lcs[i][j] = if old_lines[i] == new_lines[j] {
                lcs[i + 1][j + 1] + 1
            } else {
                lcs[i + 1][j].max(lcs[i][j + 1])
            };
        }
    }
    #[derive(Clone, Copy, PartialEq)]
    enum Edit {
        Keep(usize, usize),
        Del(usize),
        Add(usize),
    }
    let mut edits = Vec::new();
    let (mut i, mut j) = (0, 0);
    while i < n && j < m {
        if old_lines[i] == new_lines[j] {
            edits.push(Edit::Keep(i, j));
            i += 1;
            j += 1;
        } else if lcs[i + 1][j] >= lcs[i][j + 1] {
            edits.push(Edit::Del(i));
            i += 1;
        } else {
            edits.push(Edit::Add(j));
            j += 1;
        }
    }
    while i < n {
        edits.push(Edit::Del(i));
        i += 1;
    }
    while j < m {
        edits.push(Edit::Add(j));
        j += 1;
    }
    // Group into hunks with 3 context lines; merge overlapping ones.
    const CONTEXT: usize = 3;
    let changed: Vec<usize> = edits
        .iter()
        .enumerate()
        .filter(|(_, e)| !matches!(e, Edit::Keep(..)))
        .map(|(idx, _)| idx)
        .collect();
    if changed.is_empty() {
        // Only a trailing-newline difference: lines() hides it.
        return format!("--- {label}\n+++ {label} (formatted)\n@@ trailing newline @@\n");
    }
    let mut hunks: Vec<(usize, usize)> = Vec::new();
    for &idx in &changed {
        let start = idx.saturating_sub(CONTEXT);
        let end = (idx + CONTEXT + 1).min(edits.len());
        match hunks.last_mut() {
            Some((_, last_end)) if start <= *last_end => *last_end = end.max(*last_end),
            _ => hunks.push((start, end)),
        }
    }
    let mut out = format!("--- {label}\n+++ {label} (formatted)\n");
    for (start, end) in hunks {
        let old_start = edits[start..end]
            .iter()
            .filter_map(|e| match e {
                Edit::Keep(o, _) | Edit::Del(o) => Some(o + 1),
                Edit::Add(_) => None,
            })
            .next()
            .unwrap_or(1);
        let new_start = edits[start..end]
            .iter()
            .filter_map(|e| match e {
                Edit::Keep(_, w) | Edit::Add(w) => Some(w + 1),
                Edit::Del(_) => None,
            })
            .next()
            .unwrap_or(1);
        let old_count = edits[start..end]
            .iter()
            .filter(|e| !matches!(e, Edit::Add(_)))
            .count();
        let new_count = edits[start..end]
            .iter()
            .filter(|e| !matches!(e, Edit::Del(_)))
            .count();
        out.push_str(&format!(
            "@@ -{old_start},{old_count} +{new_start},{new_count} @@\n"
        ));
        for edit in &edits[start..end] {
            match edit {
                Edit::Keep(o, _) => out.push_str(&format!(" {}\n", old_lines[*o])),
                Edit::Del(o) => out.push_str(&format!("-{}\n", old_lines[*o])),
                Edit::Add(w) => out.push_str(&format!("+{}\n", new_lines[*w])),
            }
        }
    }
    out
}

/// Slice 1: whitespace normalization only.
fn normalize_whitespace(source: &str) -> String {
    if source.is_empty() {
        return String::new();
    }
    let normalized = source.replace("\r\n", "\n").replace('\r', "\n");
    let Some(scanned) = scan_comments_and_literals(&normalized) else {
        // With an unterminated comment or literal, no whitespace
        // beyond newline conversion is safe to normalize.
        return normalized;
    };
    let line_count = normalized.split('\n').count();
    let mut starts_in_block = vec![false; line_count];
    let mut ends_in_block = vec![false; line_count];
    for comment in scanned
        .comments
        .iter()
        .filter(|c| c.block && c.start_line < c.end_line)
    {
        starts_in_block[comment.start_line + 1..=comment.end_line].fill(true);
        ends_in_block[comment.start_line..comment.end_line].fill(true);
    }
    let mut out = String::with_capacity(normalized.len());
    let mut blank_run = 0usize;
    for (line_no, line) in normalized.split('\n').enumerate() {
        let trimmed_end = if ends_in_block[line_no] {
            line
        } else {
            line.trim_end_matches([' ', '\t'])
        };
        if starts_in_block[line_no] {
            // Leading whitespace here belongs to the comment, even
            // when the line is otherwise empty or has its closing */.
            out.push_str(trimmed_end);
            out.push('\n');
            blank_run = 0;
            continue;
        }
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

/// Slices 2+3+4+5+6: brace-depth re-indentation,
/// token spacing, statement-per-line splitting,
/// declaration/match item-per-line canonicalization
/// and comment attachment/blank-line rules, over
/// slice-1 output. `None` means the
/// braces/brackets/literals/comments do not balance
/// (or an unrecognized character appears) and the
/// caller must fall back to the slice-1 text (no
/// partial splitting either).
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
    // Slice 6: lines that hold only own-line comments
    // (a multi-line block comment counts on its first
    // and last lines), from the trivia model. Blank
    // lines next to such a line collapse to at most
    // one; blank lines before the first line go away.
    let trivia = comment_trivia(normalized)?;
    let line_count = normalized.lines().count();
    let mut own_line_comment = vec![false; line_count];
    for comment in &trivia {
        if comment.own_line
            && matches!(
                comment.attachment,
                Attachment::Leading | Attachment::Detached | Attachment::Dangling
            )
        {
            own_line_comment[comment.start_line] = true;
            own_line_comment[comment.end_line] = true;
        }
    }
    let mut pending_blanks = 0usize;
    let mut prev_nonblank: Option<usize> = None;
    for (line_no, line) in normalized.lines().enumerate() {
        if line.is_empty() {
            if in_block_comment {
                // Blank line inside a block comment is
                // comment interior: preserve it exactly,
                // never collapse it.
                out.push('\n');
            } else {
                pending_blanks += 1;
            }
            continue;
        }
        if let Some(prev) = prev_nonblank {
            let cap = if own_line_comment[prev] || own_line_comment[line_no] {
                1
            } else {
                2
            };
            for _ in 0..pending_blanks.min(cap) {
                out.push('\n');
            }
        }
        pending_blanks = 0;
        prev_nonblank = Some(line_no);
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
    if out.is_empty() {
        // Empty or all-blank input: slice 1 already
        // canonicalized it ("" or a single newline);
        // the leading-blank rule must not eat that.
        return Some(normalized.to_string());
    }
    Some(out)
}

/// Slice 4 (+ slice 6 attachment): whether a new
/// line starts after token `i`, given the
/// paren/bracket depths after it. Only two
/// boundaries split, and only at top level (outside
/// parentheses and brackets, at any brace depth):
/// after a `;` that ends a statement, and after a
/// `}` followed by a new statement or declaration.
/// Anything that could be a continuation —
/// `} ਨਹੀਂਤਾਂ` (else), `};`/`},`/`})` (struct
/// literal), an operator after `}`, a trailing line
/// comment after `;`, an empty `;;` — does not split,
/// keeping the slice-3 rendering of the line. Literal
/// tokens are never split points, so `;`/`}` inside
/// them cannot split. Slice 6: a block-comment run
/// after `;` attaches leading to the next statement
/// only when a classifiable statement-start token
/// follows it on the line; when only comments (and
/// an optional line comment) remain, it attaches
/// trailing and no split happens, and when only a
/// closing `}` follows, it attaches trailing and
/// the split happens after the comment run, before
/// the `}` — a comment never ends up alone on a
/// split-off line or across a closer.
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
    if tokens[i].kind == Kind::BlockComment {
        // Slice 6 trailing attachment: `x = 1; /*c*/ }`
        // splits after the comment run, before the
        // closer, so the comment stays with its
        // statement. (`} /*c*/ }` does not split here,
        // matching `} }`; a declaration/match closing
        // split is the caller's context rule.)
        return next.symbol() == Some("}")
            && (0..i)
                .rev()
                .find(|&k| tokens[k].kind != Kind::BlockComment)
                .is_some_and(|k| tokens[k].symbol() == Some(";"));
    }
    match tokens[i].symbol() {
        Some(";") => {
            // Slice 6: classify by the first token past
            // any block-comment run. The run attaches
            // leading only to a classifiable next
            // statement; comments alone to end of line
            // (or before a line comment) attach
            // trailing with no split, and a following
            // `}` is handled by the trailing split
            // after the run, not here.
            let after_comments = skip_block_comments(tokens, i + 1);
            if next.kind == Kind::BlockComment {
                return match after_comments {
                    None => false,
                    Some(j) => match tokens[j].kind {
                        Kind::LineComment => false,
                        Kind::Word | Kind::Number | Kind::Literal => true,
                        Kind::Symbol => matches!(
                            tokens[j].text.as_str(),
                            "{" | "-" | "*" | "&" | "!" | "~" | "(" | "["
                        ),
                        Kind::BlockComment => false,
                    },
                };
            }
            match next.kind {
                // A line comment stays trailing, and it
                // consumes the rest of the line anyway.
                Kind::LineComment => false,
                Kind::Word | Kind::Number | Kind::Literal => true,
                // A following statement may start with a
                // block, a closing brace (split off onto
                // its own line) or a unary prefix; any
                // other symbol is a continuation or broken
                // input, so do not guess.
                Kind::Symbol => matches!(
                    next.text.as_str(),
                    "{" | "}" | "-" | "*" | "&" | "!" | "~" | "(" | "["
                ),
                Kind::BlockComment => false,
            }
        }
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

/// Slice 5 (+ slice 6 attachment): whether a new
/// line starts after token `i` for item
/// canonicalization: after a recognized
/// declaration/match `{` when an item/arm starts on
/// the same line, and after an item-separating comma
/// directly inside a declaration when a classifiable
/// next item (or the closing `}` after a trailing
/// comma) follows on the same line. Commas inside
/// parentheses/brackets, generic types, struct
/// literals, calls and arrays, and a comma before a
/// trailing line comment, never split. Slice 6: a
/// block-comment run after the comma attaches
/// leading only to a classifiable next item; before
/// the closing `}` it attaches trailing to the item
/// (no split at the comma — the closing-`}` split
/// in the caller then puts `}` on its own line with
/// the comment left on the item line).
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
                || tokens[i + 1].symbol() == Some("}")
        }
        _ => false,
    }
}

/// Slice 6: how a comment attaches to the code
/// around it, classified from line context only
/// (the lexer drops comments, so the parser AST
/// carries none; this trivia model is the
/// formatter-side step toward an AST re-print).
#[derive(Clone, Copy, PartialEq, Debug)]
enum Attachment {
    /// Own-line group immediately before a code
    /// line, or a block comment before code on its
    /// line: moves with the following
    /// declaration/statement/item/arm.
    Leading,
    /// Code before it on its line and only closers
    /// (`}`, `;`, `,`, `)`, `]`) or nothing after
    /// it: stays with the preceding code.
    Trailing,
    /// Code on both sides on the same line.
    Inline,
    /// Own-line, with a blank line between it and
    /// the code it precedes: a section header, kept
    /// detached (exactly one blank line).
    Detached,
    /// Own-line before a closing brace or end of
    /// file: belongs to the enclosing block.
    Dangling,
}

/// One comment with its exact text, line span and
/// attachment. `own_line` means no code before it
/// on its first line and no code after it on its
/// last line.
struct CommentTrivia {
    text: String,
    block: bool,
    own_line: bool,
    start_line: usize,
    end_line: usize,
    attachment: Attachment,
}

struct Scanned {
    comments: Vec<CommentTrivia>,
    literals: Vec<String>,
}

/// Scan whole text for comments and string/char
/// literals, mirroring the lexer in `lib.rs`: line
/// comments to end of line, block comments
/// non-nested, literals single-line with backslash
/// escapes. Delimiters are ASCII and UTF-8
/// continuation bytes never are, so byte scanning
/// is exact. `None` for an unterminated block
/// comment or literal (fail closed).
fn scan_comments_and_literals(text: &str) -> Option<Scanned> {
    let bytes = text.as_bytes();
    // (start, end, start_line, end_line, block)
    let mut raw: Vec<(usize, usize, usize, usize, bool)> = Vec::new();
    let mut literals: Vec<String> = Vec::new();
    let mut i = 0usize;
    let mut line = 0usize;
    while i < bytes.len() {
        match bytes[i] {
            b'\n' => {
                line += 1;
                i += 1;
            }
            b'/' if bytes.get(i + 1) == Some(&b'/') => {
                let start = i;
                while i < bytes.len() && bytes[i] != b'\n' {
                    i += 1;
                }
                raw.push((start, i, line, line, false));
            }
            b'/' if bytes.get(i + 1) == Some(&b'*') => {
                let (start, start_line) = (i, line);
                i += 2;
                loop {
                    if i >= bytes.len() {
                        return None;
                    }
                    if bytes[i] == b'*' && bytes.get(i + 1) == Some(&b'/') {
                        i += 2;
                        break;
                    }
                    if bytes[i] == b'\n' {
                        line += 1;
                    }
                    i += 1;
                }
                raw.push((start, i, start_line, line, true));
            }
            b'"' | b'\'' => {
                let (start, quote) = (i, bytes[i]);
                i += 1;
                loop {
                    if i >= bytes.len() || bytes[i] == b'\n' {
                        return None;
                    }
                    if bytes[i] == b'\\' {
                        if bytes.get(i + 1).map_or(true, |&b| b == b'\n') {
                            return None;
                        }
                        i += 2;
                    } else if bytes[i] == quote {
                        i += 1;
                        break;
                    } else {
                        i += 1;
                    }
                }
                literals.push(text[start..i].to_string());
            }
            _ => i += 1,
        }
    }
    // Byte mask of comment interiors, so code on a
    // line can be told from comment text on it.
    let mut in_comment = vec![false; bytes.len()];
    for &(start, end, _, _, _) in &raw {
        in_comment[start..end].fill(true);
    }
    let is_code = |p: usize| {
        !in_comment[p] && !matches!(bytes[p], b' ' | b'\t' | b'\r' | b'\n')
    };
    let is_closer = |p: usize| matches!(bytes[p], b'}' | b';' | b',' | b')' | b']');
    // Line byte ranges, excluding the newline.
    let mut line_ranges: Vec<(usize, usize)> = Vec::new();
    let mut line_start = 0usize;
    for (p, &b) in bytes.iter().enumerate() {
        if b == b'\n' {
            line_ranges.push((line_start, p));
            line_start = p + 1;
        }
    }
    if line_start < bytes.len() {
        line_ranges.push((line_start, bytes.len()));
    }
    let has_code: Vec<bool> = line_ranges
        .iter()
        .map(|&(s, e)| (s..e).any(|p| is_code(p)))
        .collect();
    let closer_only: Vec<bool> = line_ranges
        .iter()
        .enumerate()
        .map(|(n, &(s, e))| {
            has_code[n] && (s..e).filter(|&p| is_code(p)).all(|p| is_closer(p))
        })
        .collect();
    let mut comments = Vec::with_capacity(raw.len());
    for &(start, end, start_line, end_line, block) in &raw {
        let code_before = (line_ranges[start_line].0..start).any(|p| is_code(p));
        let after = end..line_ranges[end_line].1;
        let code_after = after.clone().any(|p| is_code(p));
        let closer_after =
            code_after && after.filter(|&p| is_code(p)).all(|p| is_closer(p));
        let own_line = !code_before && !code_after;
        let attachment = if code_before && code_after && !closer_after {
            Attachment::Inline
        } else if code_before {
            Attachment::Trailing
        } else if code_after {
            if closer_after {
                Attachment::Dangling
            } else {
                Attachment::Leading
            }
        } else {
            // Own-line: look past blank lines and
            // further comment-only lines to the next
            // code line. Any blank line on the way
            // detaches the group from that code.
            let mut blank_between = false;
            let mut next = end_line + 1;
            loop {
                if next >= line_ranges.len() {
                    break Attachment::Dangling;
                }
                let (s, e) = line_ranges[next];
                if text[s..e].trim().is_empty() {
                    blank_between = true;
                    next += 1;
                } else if !has_code[next] {
                    next += 1;
                } else if closer_only[next] {
                    break Attachment::Dangling;
                } else if blank_between {
                    break Attachment::Detached;
                } else {
                    break Attachment::Leading;
                }
            }
        };
        comments.push(CommentTrivia {
            text: text[start..end].to_string(),
            block,
            own_line,
            start_line,
            end_line,
            attachment,
        });
    }
    Some(Scanned {
        comments,
        literals,
    })
}

/// Slice 6 trivia for `text`, or `None` if a comment
/// or literal is unterminated.
fn comment_trivia(text: &str) -> Option<Vec<CommentTrivia>> {
    scan_comments_and_literals(text).map(|scanned| scanned.comments)
}

/// Slice 6 preservation check: the exact sequence of
/// comment texts (with line/block kind) and of
/// string/char literal texts, in order, must be
/// identical before and after formatting. Anything
/// else — including an unscannable side — fails
/// closed to the slice-1 text.
fn comments_and_literals_preserved(before: &str, after: &str) -> bool {
    let (Some(before), Some(after)) = (
        scan_comments_and_literals(before),
        scan_comments_and_literals(after),
    ) else {
        return false;
    };
    before.literals == after.literals
        && before.comments.len() == after.comments.len()
        && before
            .comments
            .iter()
            .zip(&after.comments)
            .all(|(a, b)| a.text == b.text && a.block == b.block)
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
            // Only a local type annotation can turn `>=` into a
            // generic close followed by assignment.
            let joined_type_assignment = c == '>'
                && chars.get(i + 1) == Some(&'=')
                && closes_binding_type(&tokens);
            let two = !joined_type_assignment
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

/// Whether the next `>` finishes a same-line generic binding type.
/// Never look through the binding's `=` into a value expression.
fn closes_binding_type(tokens: &[Tok]) -> bool {
    let mut suffix = tokens.iter().rev().filter(|t| t.kind != Kind::BlockComment);
    let mut unclosed = 0i64;
    for token in suffix.by_ref() {
        match token.symbol() {
            Some(">") => unclosed -= 1,
            Some(">>") => unclosed -= 2,
            Some("<") => unclosed += 1,
            Some(":") => {
                return unclosed == 1
                    && suffix.next().is_some_and(|name| name.kind == Kind::Word)
                    && suffix
                        .next()
                        .is_some_and(|keyword| matches!(keyword.text.as_str(), "ਰੱਖ" | "ਬਦਲ"));
            }
            Some("," | "*" | "&" | "::" | "[" | "]" | ";" | "(" | ")" | "->") => {}
            None if matches!(token.kind, Kind::Word | Kind::Number) => {}
            _ => return false,
        }
    }
    false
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
    use super::{format_source, unified_diff};

    #[test]
    fn unified_diff_shows_changed_lines_with_context() {
        let old = "a\nb\nc\nd\ne\nf\ng\n";
        let new = "a\nb\nc\nD\ne\nf\ng\n";
        assert_eq!(
            unified_diff(old, new, "x.nirmal"),
            "--- x.nirmal\n+++ x.nirmal (formatted)\n@@ -1,7 +1,7 @@\n a\n b\n c\n-d\n+D\n e\n f\n g\n"
        );
        assert_eq!(unified_diff(old, old, "x.nirmal"), "");
        // Insertion at the end, context clipped.
        assert_eq!(
            unified_diff("a\n", "a\nb\n", "x.nirmal"),
            "--- x.nirmal\n+++ x.nirmal (formatted)\n@@ -1,1 +1,2 @@\n a\n+b\n"
        );
    }

    #[test]
    fn normalizes_whitespace_idempotently() {
        // Slice 6: blank lines next to the trailing
        // own-line comment collapse to one, not two.
        let input = "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {\r\n\tਵਾਪਸ 42;   \r\n}\r\n\r\n\r\n\r\n// ਅੰਤ";
        let once = format_source(input);
        assert_eq!(
            once,
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {\n    ਵਾਪਸ 42;\n}\n\n// ਅੰਤ\n"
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
        // The comment keeps the block indent; slice 6
        // caps the blank run after it at one (it stays
        // detached from the statement, never merged),
        // while the single blank before it is kept.
        let input = "ਕੰਮ ਮੁੱਖ() {\n\n// ਟਿੱਪਣੀ\n\n\nਵਾਪਸ 42;\n}\n";
        let expected = "ਕੰਮ ਮੁੱਖ() {\n\n    // ਟਿੱਪਣੀ\n\n    ਵਾਪਸ 42;\n}\n";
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

    #[test]
    fn comment_attachment_at_split_boundaries() {
        // Slice 6 trailing attachment: a block comment
        // after `;` with only comments left on the line
        // stays with its statement instead of being
        // split onto a line of its own.
        let input = "ਕੰਮ ਮੁੱਖ()->ਪੂਰਨ੩੨{\nਰੱਖ x=1;/*ਅੰਤ*/\nਰੱਖ y=2;/*ਅੰਤ੨*/ // ਲਾਈਨ\nਵਾਪਸ x+y;\n}\n";
        let expected = "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {\n    ਰੱਖ x = 1; /*ਅੰਤ*/\n    ਰੱਖ y = 2; /*ਅੰਤ੨*/ // ਲਾਈਨ\n    ਵਾਪਸ x + y;\n}\n";
        assert_eq!(format_source(input), expected);
        assert_eq!(format_source(expected), expected);
        // Before a closing `}` the comment attaches
        // trailing and the split happens after it, so
        // it never moves across the closer; the else
        // continuation still does not split.
        let input = "ਕੰਮ ਮੁੱਖ()->ਪੂਰਨ੩੨{\nਜੇ ਸੱਚ{ਵਾਪਸ 1;/*ਅੰਤ*/}ਨਹੀਂਤਾਂ{ਵਾਪਸ 0;}\n}\n";
        let expected = "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {\n    ਜੇ ਸੱਚ { ਵਾਪਸ 1; /*ਅੰਤ*/\n    } ਨਹੀਂਤਾਂ { ਵਾਪਸ 0;\n    }\n}\n";
        assert_eq!(format_source(input), expected);
        assert_eq!(format_source(expected), expected);
        // Leading attachment is unchanged: a comment
        // before a classifiable next statement, item
        // or arm moves with it, while one before the
        // closing `}` of a declaration or match stays
        // trailing on the last item/arm line.
        let input = "ਰੱਖ x=1;/*ਅਗਲਾ*/ਰੱਖ y=2;\nਬਣਤਰ ਜੋੜਾ{x:ਪੂਰਨ੩੨,/*ਅਗਲਾ*/y:ਪੂਰਨ੩੨,/*ਅੰਤ*/}\n";
        let expected = "ਰੱਖ x = 1;\n/*ਅਗਲਾ*/ ਰੱਖ y = 2;\nਬਣਤਰ ਜੋੜਾ {\n    x: ਪੂਰਨ੩੨,\n    /*ਅਗਲਾ*/ y: ਪੂਰਨ੩੨, /*ਅੰਤ*/\n}\n";
        assert_eq!(format_source(input), expected);
        assert_eq!(format_source(expected), expected);
        let input = "ਕੰਮ ਮੁੱਖ()->ਪੂਰਨ੩੨{\nਮਿਲਾਨ r{ਸਫਲ(x)=>{ਵਾਪਸ x;}/*ਅਗਲਾ*/ਕੁਝਨਹੀਂ=>{ਵਾਪਸ 0;}/*ਅੰਤ*/}\n}\n";
        let expected = "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {\n    ਮਿਲਾਨ r {\n        ਸਫਲ(x) => { ਵਾਪਸ x;\n        }\n        /*ਅਗਲਾ*/ ਕੁਝਨਹੀਂ => { ਵਾਪਸ 0;\n        } /*ਅੰਤ*/\n    }\n}\n";
        assert_eq!(format_source(input), expected);
        assert_eq!(format_source(expected), expected);
        // A comment alone inside an empty declaration
        // is dangling: it stays on the header line and
        // the `}` takes its own line, idempotently.
        let expected = "ਬਣਤਰ ਖਾਲੀ { /*c*/\n}\n";
        assert_eq!(format_source("ਬਣਤਰ ਖਾਲੀ{/*c*/}\n"), expected);
        assert_eq!(format_source(expected), expected);
    }

    #[test]
    fn comment_blank_line_rules_preserve_attachment() {
        // No blank lines before the first line; blank
        // runs next to an own-line comment group cap
        // at one; a leading group stays glued to its
        // code and a detached group stays detached
        // with exactly one blank line.
        let input = "\n\n// ਸਿਰਲੇਖ\n\n\nਕੰਮ ਪਹਿਲਾ()->ਪੂਰਨ੩੨{ਵਾਪਸ 1;}\n\n\n// ਦੂਜਾ\nਕੰਮ ਦੂਜਾ()->ਪੂਰਨ੩੨{\n// ਅੰਦਰ\nਵਾਪਸ 2;\n\n\n// ਅੰਤ\n}\n";
        let expected = "// ਸਿਰਲੇਖ\n\nਕੰਮ ਪਹਿਲਾ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 1;\n}\n\n// ਦੂਜਾ\nਕੰਮ ਦੂਜਾ() -> ਪੂਰਨ੩੨ {\n    // ਅੰਦਰ\n    ਵਾਪਸ 2;\n\n    // ਅੰਤ\n}\n";
        assert_eq!(format_source(input), expected);
        assert_eq!(format_source(expected), expected);
        // The general two-blank cap between code lines
        // is unchanged, and a comment-only file loses
        // only its leading blank lines.
        assert_eq!(
            format_source("ਰੱਖ a=1;\n\n\nਰੱਖ b=2;\n"),
            "ਰੱਖ a = 1;\n\n\nਰੱਖ b = 2;\n"
        );
        assert_eq!(format_source("\n\n// ਸਿਰਫ਼\n"), "// ਸਿਰਫ਼\n");
        // Blank lines inside a multi-line block comment
        // are comment interior and are never collapsed.
        let input = "ਕੰਮ ਮੁੱਖ()->ਪੂਰਨ੩੨{\n/* ਸ਼ੁਰੂ\n\n\nਅੰਦਰ */\nਵਾਪਸ 42;\n}\n";
        let expected = "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {\n    /* ਸ਼ੁਰੂ\n\n\nਅੰਦਰ */\n    ਵਾਪਸ 42;\n}\n";
        assert_eq!(format_source(input), expected);
        assert_eq!(format_source(expected), expected);
    }

    #[test]
    fn annotated_initializers_keep_comparison_operators() {
        let input = "ਕੰਮ ਮੁੱਖ()->ਪੂਰਨ੩੨{\nਰੱਖ ok:ਤਰਕ=1<2&&3>=2;\nਜੇ ok {ਵਾਪਸ 42;}\nਵਾਪਸ 1;\n}\n";
        let formatted = format_source(input);
        assert!(
            formatted.contains("ਰੱਖ ok: ਤਰਕ = 1 < 2 && 3 >= 2;"),
            "{formatted}"
        );
        for src in [input, &formatted] {
            crate::check::check(&crate::parser::parse(src).unwrap()).unwrap();
        }
        assert_eq!(format_source(&formatted), formatted);
    }

    #[test]
    fn multiline_block_comment_whitespace_remains_exact() {
        let comment = "/* ਸ਼ੁਰੂ  \n\tਅੰਦਰ \t\n\n\n\n\t */";
        let input = format!("ਕੰਮ ਮੁੱਖ()->ਪੂਰਨ੩੨{{\n{comment} \t\nਵਾਪਸ 42; \t\n}}\n");
        let expected = format!("ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {{\n    {comment}\n    ਵਾਪਸ 42;\n}}\n");
        let formatted = format_source(&input);
        assert_eq!(formatted, expected);
        assert_eq!(format_source(&formatted), formatted);
    }

    #[test]
    fn comment_trivia_classifies_attachment() {
        use super::{comment_trivia, Attachment};
        let source = "// ਅਗਵਾਈ\nਕੰਮ ਮੁੱਖ() { // ਪਿੱਛੇ\n    ਰੱਖ x = /*ਵਿਚਕਾਰ*/ 1; /*ਅੰਤ*/\n    // ਵੱਖਰਾ\n\n    ਵਾਪਸ x;\n    // ਲਟਕਦਾ\n}\n// ਫਾਈਲ ਅੰਤ\n";
        let trivia = comment_trivia(source).expect("scannable");
        let classified: Vec<(&str, Attachment)> = trivia
            .iter()
            .map(|c| (c.text.as_str(), c.attachment))
            .collect();
        assert_eq!(
            classified,
            vec![
                ("// ਅਗਵਾਈ", Attachment::Leading),
                ("// ਪਿੱਛੇ", Attachment::Trailing),
                ("/*ਵਿਚਕਾਰ*/", Attachment::Inline),
                ("/*ਅੰਤ*/", Attachment::Trailing),
                ("// ਵੱਖਰਾ", Attachment::Detached),
                ("// ਲਟਕਦਾ", Attachment::Dangling),
                ("// ਫਾਈਲ ਅੰਤ", Attachment::Dangling),
            ]
        );
        // Comment lookalikes inside literals are data,
        // and comment markers inside comments do not
        // start a second comment.
        let trivia = comment_trivia(
            "ਰੱਖ s = \"// ਨਹੀਂ\"; // ਹਾਂ /* ਨਹੀਂ\nਰੱਖ c: ਅੱਖਰ = '/'; /* ਹਾਂ */\n",
        )
        .expect("scannable");
        let texts: Vec<&str> = trivia.iter().map(|c| c.text.as_str()).collect();
        assert_eq!(texts, vec!["// ਹਾਂ /* ਨਹੀਂ", "/* ਹਾਂ */"]);
        // Unterminated comment/literal fails closed.
        assert!(comment_trivia("/* never ends").is_none());
        assert!(comment_trivia("ਰੱਖ s = \"unterminated;").is_none());
    }

    #[test]
    fn preservation_check_fails_closed() {
        use super::comments_and_literals_preserved;
        // Moving a comment across a split boundary is
        // fine; dropping, reordering or rewriting a
        // comment or a literal is not.
        assert!(comments_and_literals_preserved(
            "ਰੱਖ s=\"a\"; //x\n",
            "ਰੱਖ s = \"a\";\n//x\n"
        ));
        assert!(!comments_and_literals_preserved(
            "//x\nਰੱਖ a=1;\n",
            "ਰੱਖ a=1;\n"
        ));
        assert!(!comments_and_literals_preserved("//x\n//y\n", "//y\n//x\n"));
        assert!(!comments_and_literals_preserved(
            "ਰੱਖ s=\"a\";\n",
            "ਰੱਖ s=\"b\";\n"
        ));
        assert!(!comments_and_literals_preserved(
            "ਰੱਖ c=';';\n",
            "ਰੱਖ c=',';\n"
        ));
        assert!(!comments_and_literals_preserved("/*x*/\n", "/*x\n"));
        // Broken input with comments still falls back
        // to the slice-1 text, comments intact: no
        // partial attachment or splitting.
        let unclosed = "ਕੰਮ ਮੁੱਖ(){\nਰੱਖ x=1;/*c*/ਰੱਖ y=2;\n";
        assert_eq!(format_source(unclosed), unclosed);
        let unknown = "ਰੱਖ x=1; // c\nਰੱਖ y=b?c;\n";
        assert_eq!(format_source(unknown), unknown);
    }
}
