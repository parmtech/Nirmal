# Progress event

- Blueprint: v1
- Milestone ID: NIR-LIB-01
- Event: TESTED
- UTC date/time: 2026-12-30T21:43:45Z
- Worker and role: Donna, stdlib completeness gaps worker (owner-resumed 2026-12-30)
- Unique attempt/event ID: stdlib-gaps-glob_match-91d1650
- Prior/superseded/reopened event paths: none; audit of lib/ + open PRs at base found no duplicate (full audit in the hash32 entry of this batch)
- Scope / acceptance slice: lib/freestanding/glob_match.nirmal + glob_match_test.nirmal + README-glob-match.md; byte-wise glob with star/question/classes/escapes, -1 invalid pattern, iterative backtracking
- Dependencies and evidence paths: lib/freestanding/glob_match.nirmal, glob_match_test.nirmal; checksum16_test route as pattern
- Base SHA: 91d1650 (main, as assigned; full SHA verified at push)
- Tested exact SHA: branch head at push (files byte-identical to tested local copies)
- Branch / PR: donna/nir-lib-01-glob-match / draft PR (owner review)
- Integrated main SHA (required for COMPLETE): n/a, not COMPLETE, no merge
- Test environment (OS, hardware or emulator, compiler/toolchain versions): Linux x86_64; pure Nirmal kit driver (nirmal-self) and stage0 repo compiler built from main 91d1650
- Approval references (only when required): owner MANJINDER resumed Nirmal 2026-12-30; draft branch only, never merge main, no blueprint/compiler change, no spend

## Changes and evidence

| Criterion | Test and expected outcome | Actual result / exit status | Evidence |
|---|---|---|---|
| Pure kit acceptance | `nirmal-self build lib/freestanding/glob_match_test.nirmal lib/freestanding/glob_match.nirmal --single-core -o prog`, exit 42 only if exact | build exit 0, program exit 42, binary 12563 bytes | glob_match_test.nirmal |
| Stage0 acceptance | stage0 `nirmal build ... --single-core -O0/-O2`, exit 42 | build exit 0, program exit 42 at -O0 and -O2 | glob_match_test.nirmal |
| Freestanding object, zero undefined | stage0 `nirmal emit-obj lib/freestanding/glob_match.nirmal --single-core -O0/-O2`, then `nm -u` empty | emit-obj exit 0, 0 undefined symbols at -O0 and -O2 | stateless pure functions, no globals |
| Negative cases | invalid inputs in test file return explicit -1/sentinel, never trap/wrap | covered in exit-42 test | glob_match_test.nirmal |

## Gate results

Compiler evidence gate for this slice: PASS (pure + stage0
exit 42, zero undefined symbols). TESTED for this component
slice only — not milestone COMPLETE, no STATUS/CONFORMANCE
tick, spellings remain PROPOSED, draft PR for owner review.
No secret, PII, spend or hardware claim.

## Review and next action

Owner review of the draft PR. Remaining stdlib gaps are
listed in the audit (hash32 entry); integration is an owner
decision; do not merge without owner review.
