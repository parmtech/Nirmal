# Progress event (copy this template; never edit it in place)

- Blueprint: v1
- Milestone ID: NIR-CODE-02
- Event: TESTED
- UTC date/time: 2026-12-31T22:46:02Z
- Worker and role: Donna (Muse subagent, slice D retry)
- Unique attempt/event ID: 9941693a
- Prior/superseded/reopened event paths: none; supersedes the
  "intent parity unmeasured" note in docs/STAGE0-RETIREMENT.md
  item 5 for the editorial corpus surface only
- Scope / acceptance slice: 100% Nirmal conversion slice D —
  editorial Rust tools ported to Nirmal with parity proof, and
  benchmark competitor files removed with a pinned proof manifest
- Dependencies and evidence paths: benchmarks/PROOF-MANIFEST.md,
  tools/editorial/audit.nirmal, compiler/selfhost/intent.nirmal,
  compiler/selfhost/intent_test.nirmal, .github/workflows/corpus-audit.yml
- Base SHA: 6e4d6dab1fa8f948e468c42e502a56cb57a0451c
- Tested exact SHA: branch head of this draft PR (see PR)
- Branch / PR: muse/conv-d-rust-benchmark-100 (draft, owner merges)
- Integrated main SHA (required for COMPLETE): n/a, TESTED only
- Test environment (OS, hardware or emulator, compiler/toolchain versions):
  Linux x86-64 container; pinned seed kit
  seed-20261231-48bd34b (all four SHA-256 verified against
  compiler/selfhost/seed-manifest.txt), driver rebuilt from this
  tree with rebuild-native-driver.sh; rustc 1.75.0 local for the
  golden reference only (CI previously used 1.88.0)
- Approval references (only when required): owner explicit
  approval 2027-01-01 to run repo code locally for testing and to
  continue past security notices; draft PR only, no merge,
  publish or spend

## Changes and evidence

Editorial port: `tools/editorial/intent.rs` (30,900 B) and
`tools/editorial/audit.rs` (8,361 B) deleted. The resolver already
existed as `compiler/selfhost/intent.nirmal` but could not build
with the native backend (three `ਰੋਕ`/break sites, unsupported IR)
and its parity was unmeasured. This change rewrites those three
loops with flag conditions (same semantics), makes the file module
`ਇਰਾਦਾ` with public `ਹੱਲ`/`ਸਕਰਿਪਟ`/`ਸੰਖਿਆ`, moves its self-test
`ਮੁੱਖ` verbatim to `compiler/selfhost/intent_test.nirmal`
(380 qualified calls), and adds `tools/editorial/audit.nirmal`
replicating every audit.rs assertion and output line.
`canonical_call` is represented by the packed-resolution shape
assertions (only open/show act, only delete confirms, remove
never acts or aliases delete); `score_by_variety` was dead code in
Rust (compiler warning) and is subsumed by the audit scoring.
`corpus-audit.yml` now builds with the pinned pure kit (seed
digest verification, no Rust fallback) and runs intent_test
(exit 42) plus the audit.

Benchmark removal: 37 foreign files deleted (C 11, Rust 9, Zig 9,
Python 8; 83,226 B). `benchmarks/PROOF-MANIFEST.md` pins every
file's SHA-256 at base commit `6e4d6da`, gives the restore
command, and flags the separate-benchmark-repo proposal
(plan section 5 option a) as an owner decision not yet taken;
no repository was created. Nirmal benchmark programs and evidence
notes stay. No CI workflow referenced the removed files.

Counts (code denominator .nirmal/.py/.c/.s/.S/.sh/.rs/.h/.zig):
base 903 files, Nirmal 359 files / 4,087,437 B = 82.51%;
after: 867 files, Nirmal 361 / 4,126,348 B = 84.72%;
Rust 11 -> 0, Zig 9 -> 0, C 47 -> 36, Python 40 -> 32.
Repo is not yet literal 100% (other slices own the rest).

| Criterion | Test and expected outcome | Actual result / exit status | Evidence |
|---|---|---|---|
| Rust golden | `rustc --edition=2021 --test tools/editorial/audit.rs` at base, run `--nocapture` | exit 0; candidates raw=0 corrected=0; 53 summary lines | local log, reproduced in PR |
| Nirmal audit parity | build audit.nirmal + intent.nirmal + lib/std with rebuilt kit, run on pinned TSV | exit 0 in 0.57 s; 53/53 summary lines byte-identical to Rust golden | diff empty |
| Per-utterance differential | Rust harness over intent.rs `resolve` vs `audit.nirmal ... dump`, 2,752 rows x raw/corrected | 5,504/5,504 kind+intent+referent identical | diff empty |
| Intent self-tests | build intent_test.nirmal + intent.nirmal, run | exit 42 | local run; also wired into corpus-audit.yml |
| Negative | no argument; missing corpus; truncated corpus (200,000 B) | exit 2 usage; exit 1 corpus-unreadable; exit 1 row-width row=761 | local runs |
| Benchmark manifest | sha256 of all 37 files at 6e4d6da vs manifest table | generated from the pinned tree; counts C11/Rust9/Zig9/Python8 verified | benchmarks/PROOF-MANIFEST.md |
| Caller search | grep workflows/scripts for removed benchmark paths and audit.rs/intent.rs | no CI caller; historical docs only (PERFORMANCE.md, PUNJABI-CORPUS-AUDIT.md, STAGE0-RETIREMENT.md) | grep output in PR |

Known language limits found while porting (worked around, not
hidden): native backend rejects `ਰੋਕ` (break); text literals have
no tab escape and a raw tab is an invalid token, so the audit
prints the corpus header's own tab byte; parameters cannot be
reassigned. New files are not `fmt --check` clean; neither was
the pre-existing intent.nirmal (244 diff lines), so no reformat
was applied to keep the diff reviewable.

## Gate results

G1-G7: not claimed. This is a TESTED slice record for owner/Codex
review; corpus remains editorial-only, production NOT APPROVED,
332 held rows and owner boli verification untouched. No speed
claim is made or re-stated; historical benchmark numbers now
require a restored checkout of 6e4d6da to reproduce.

## Review and next action

Independent reviewer: Codex/owner on the draft PR. Next actions:
owner decides the separate benchmark repository (manifest flag),
merge order with slices A/B/C, and whether historical docs
(PERFORMANCE.md benchmark commands, STAGE0-RETIREMENT.md item 5)
get a follow-up correction entry. Nothing here is COMPLETE until
merged and re-verified on integrated main.
