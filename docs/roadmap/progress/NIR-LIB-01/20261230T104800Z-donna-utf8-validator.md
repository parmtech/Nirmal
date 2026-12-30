# Progress event

- Blueprint: v1
- Milestone ID: NIR-LIB-01
- Event: IN_PROGRESS
- UTC date/time: 2026-12-30T10:48:00Z
- Worker and role: Donna, systems software engineer (owner resumed Nirmal 2026-12-30, approved compiler tests, speed priority)
- Unique attempt/event ID: donna-utf8-validator-20261230
- Prior/superseded/reopened event paths: none (new component; byte ring PR #439 and byte slice PR #440 are separate NIR-LIB-01 components, not superseded)
- Scope / acceptance slice: freestanding UTF-8/text validator under NIR-LIB-01 ("UTF-8/text", "no accidental allocator/host symbols in freestanding object, boundary/reference tests")
- Dependencies and evidence paths: NIR-CORE-05 (blueprint dependency; this slice uses only existing checked arithmetic, fixed plain-cell state and explicit errors, no unsafe pointer work); lib/freestanding/utf8_validator.nirmal, utf8_validator_test.nirmal, README-utf8-validator.md
- Base SHA: 169f4ed6048ad1fd3a8e3bcf21f69768e57df573
- Tested exact SHA: base 169f4ed plus the three new files in this branch (unmerged)
- Branch / PR: donna/nir-lib-01-utf8-validator, draft PR (link in PR body)
- Integrated main SHA: not applicable (not COMPLETE, owner review pending)
- Test environment: Linux x86-64, repo compiler built offline (`cargo build --manifest-path compiler/Cargo.toml --offline --locked`), clang-linked native test binaries
- Approval references: owner resumed Nirmal 2026-12-30 and approved compiler tests; no spend, no merge

## Changes and evidence

Eligibility check before work: no UTF-8 validator existed under
`lib/` on main (code search `UTF-8 path:lib` hits only
`lib/json/json.nirmal`; compiler-internal `compiler/src/utf8.h`
and `compiler/native/utf8-memory.nirmal` are not a freestanding
library API). Open PR #439 is the byte ring, #440 byte slice,
#437/#438 are linguistic-scope / owner-authorization docs; none
contains a UTF-8 validator.

Component: allocation-free O(1)-memory (36 bytes state) streaming
validator. `ਜਾਂਚਸ਼ੁਰੂ` / `ਜਾਂਚਬਾਈਟ(b)` / `ਜਾਂਚਸਮਾਪਤ`, plus bounded
whole-text `ਲਿਖਤਜਾਂਚੋਸੀਮਾ(s, limit)`. Explicit latched error
codes 1 invalid lead, 2 invalid continuation, 3 overlong,
4 surrogate, 5 above U+10FFFF, 6 truncated, 7 byte out of
0..255, 8 feed after finish, 9 limit exceeded, with exact byte
position and completed-codepoint count. Single instance, plain
cells (not atomic), spellings PROPOSED.

| Criterion | Test and expected outcome | Actual result / exit status | Evidence |
|---|---|---|---|
| Valid 1/2/3/4-byte + boundaries U+0080/U+0800/U+10000/U+10FFFF, empty/ASCII/Gurmukhi text | `nirmal build utf8_validator_test.nirmal utf8_validator.nirmal --single-core -O0/-O2`, run, exit 42 | PASS exit 42 at -O0 and -O2 | local run 2026-12-30; percpu control also exit 42 |
| Every error code 1-9 with exact position, first-error latching, limit | same test binary, negative cases | PASS (in exit 42) | utf8_validator_test.nirmal cases 4-5, 11, 13-35 |
| Reference differential | transliterated logic vs Python strict UTF-8 decoder: all 1-byte, sampled 2-byte, 200k random (seed 42) | PASS 202816 cases, 0 mismatches | local script 2026-12-30 (not committed) |
| No allocator/host symbols | `nirmal emit-obj utf8_validator.nirmal --single-core -O2`, `nm -u` | PASS zero undefined symbols; 9 T functions + 36 bytes b state | nm output 2026-12-30 |

## Gate results

Compiler-test gate PASS. G1-G7 otherwise NOT APPLICABLE /
not claimed for this slice: no hardware, hosted, concurrency or
performance claim (O(n) time, O(1) memory by construction; no
benchmark number claimed). NIR-LIB-01 as a whole is not
COMPLETE: integers/bit ops/align/option-result/slices/math and
other components remain with their owners.

## Review and next action

Owner review of the draft PR; do not merge without owner.
Limitations: single instance, not atomic/thread-safe, position
is ਪੂਰਨ੩੨ (reset before 2^31-1 bytes; ceiling is error 9),
no UTF-16/normalization/grapheme handling. Next: remaining
NIR-LIB-01 components (bitwise/integer, fixed buffer, error
handling, memory align) by their assigned workers.
