# Progress event

- Blueprint: v1
- Milestone ID: NIR-LIB-01
- Event: TESTED
- UTC date/time: 2026-12-30T13:12:51Z
- Worker and role: Donna worker 4/5 (integer/math check, fallback slice)
- Unique attempt/event ID: 268bd35a
- Prior/superseded/reopened event paths: none; complements open PRs #439-#445, supersedes none
- Scope / acceptance slice: freestanding text/byte search (substring first/last/from, contains, prefix/suffix, non-overlapping count, byte first/last), allocation-free, byte-indexed
- Dependencies and evidence paths: NIR-CORE-05 (per blueprint); lib/freestanding/text_search.nirmal, text_search_test.nirmal, README-text-search.md
- Base SHA: 169f4ed6048ad1fd3a8e3bcf21f69768e57df573 (main)
- Tested exact SHA: base above plus the three files in this PR (branch head recorded in PR)
- Branch / PR: donna/nir-lib-01-text-search / draft PR (this PR)
- Integrated main SHA (required for COMPLETE): not applicable, TESTED only
- Test environment (OS, hardware or emulator, compiler/toolchain versions): Linux VM x86-64, repo compiler built from base SHA with cargo --offline --locked
- Approval references (only when required): owner resumed Nirmal 2026-12-30, draft-PR-only, no merge

## Changes and evidence

Duplicate check first: saturating add/sub/mul, min/max/clamp
and guarded ceil/floor division already exist in open PR #445
(bits.nirmal); single-byte find in a fixed buffer in PR #440.
Substring search over ਲਿਖਤ was missing from lib/ and open
PRs #439-#445, so this is the fallback slice, no duplicate.

| Criterion | Test and expected outcome | Actual result / exit status | Evidence |
|---|---|---|---|
| Boundary/reference tests | text_search_test.nirmal: exact indices, overlap, empty/absent/longer needle, invalid start/byte (-2), prefix/suffix, counts, Gurmukhi byte offsets; exit 42 only if all exact | exit 42 | sha256 text_search.nirmal 65f3ba4f21fa168538235c319a59569a0f44b142c109ff14fd6a3593088cc856; test db786230f8c213219c11d3f0b1c4ac1fd7a6dfe9ff27904e9994a506fd08f390 |
| No accidental allocator/host symbols | emit-obj --single-core -O2, nm -u empty | nm -u printed nothing, exit 0 | command in README-text-search.md |

Commands:
`nirmal build lib/freestanding/text_search_test.nirmal lib/freestanding/text_search.nirmal --single-core -O2 -o text_search_test && ./text_search_test` -> exit 42.
`nirmal emit-obj lib/freestanding/text_search.nirmal --single-core -O2 -o text_search.o && nm -u text_search.o` -> no output.

## Gate results

Gates G1-G7: NOT APPLICABLE to this bounded slice except
correctness evidence above; no performance claim (naive
O(n*m), documented), no completion claim for NIR-LIB-01.

## Review and next action

Owner review of draft PR. Not verified: code-point indices,
case folding, KMP-class algorithm, integration with the
other NIR-LIB-01 slices (#439-#445) once merged.
