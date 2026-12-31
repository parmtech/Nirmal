# Progress event

- Blueprint: v1
- Milestone ID: NIR-TOOL-02
- Event: TESTED
- UTC date/time: 2026-12-31T00:38:51Z
- Worker and role: Donna conversion worker C (Rust/Python to Nirmal)
- Unique attempt/event ID: conv-c-diagnostic-7c41e9a2
- Prior/superseded/reopened event paths: none
- Scope / acceptance slice: port compiler/src/diagnostic.rs to
  compiler/selfhost/diagnostic.nirmal; no deletion, no driver wiring
- Dependencies and evidence paths: docs/STAGE0-RETIREMENT.md gap 6;
  compiler/selfhost/diagnostic_test.nirmal;
  compiler/selfhost/diagnostic_differential.py
- Base SHA: 48bd34b155fcd55ecf35e5dcb024cb0195d27977
- Tested exact SHA: base plus this branch diff (diagnostic.nirmal
  521 lines, diagnostic_test.nirmal, diagnostic_differential.py,
  STAGE0-RETIREMENT.md gap-6 note, this entry)
- Branch / PR: conv-c-diagnostic-nirmal, draft PR (owner merges)
- Integrated main SHA (required for COMPLETE): not applicable
- Test environment: Linux x86-64 VM, pure kit nirmal-self
  (gen3 kit), rustc 1.88.0 for the Rust reference only
- Approval references: owner direction 2026-12-31, repo 100%
  Nirmal; draft PR only, owner merges

## Changes and evidence

diagnostic.rs is the shared diagnostics module (stable E-code +
Punjabi hint, did-you-mean, caret rendering) used by the stage0
CLI and LSP. The Nirmal port keeps the 24-branch classification
order and substring set verbatim, Levenshtein closest-name with
qualified-segment compare and byte-lexicographic tie-break,
byte-position parsing (i64), line/akhar-column location,
tab-expanding caret rendering, and the exact error/warning
format printed through the hosted text builtins.

Bounded deviations, documented in the file header: closest-name
names/segments over 128 codepoints fail closed; byte positions
above i64 max return -1 (Rust usize is unsigned); caret token
chars cover ASCII/Gurmukhi/combining plus non-ASCII letters
instead of full Unicode alphanumeric tables; byte-position trim
is ASCII whitespace.

| Criterion | Test and expected outcome | Actual result / exit status | Evidence |
|---|---|---|---|
| Pure-kit build + known answers | nirmal-self build diagnostic_test.nirmal diagnostic.nirmal --single-core, run, exit 42 | exit 42 | this entry |
| Byte parity vs Rust | python3 compiler/selfhost/diagnostic_differential.py KIT_DIR, 82 cases byte-identical | PASS 82/82 | diagnostic_differential.py |
| Check | nirmal-self check diagnostic.nirmal --single-core, exit 0 | exit 0 | this entry |

Cases: every classification branch and precedence overlaps,
unknown/no-code, byte-position edges (last occurrence, trailing
junk, overflow), format with/without code/byte/source, tab +
CRLF source, mid-char and past-end bytes, warning format,
closest-name distance/tie/qualified/exact-skip/empty, locate
line/column.

## Gate results

G1-G7: not claimed. No deletion: diagnostic.rs stays until the
pure driver prints through the port and the owner reviews.
The differential harness is Python (like fmt_differential.py)
and retires with stage0.

## Review and next action

Owner review of the draft PR. Next slice: wire nirmal-self
error printing through diagnostic.nirmal, then lint.rs
(W001-W004, needs parser AST surface) or pkg.rs manifest.
Not verified: driver integration, LSP use, full Unicode
alphanumeric caret tokens.
