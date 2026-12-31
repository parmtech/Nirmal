# Progress event

- Blueprint: v1
- Milestone ID: NIR-LIB-02
- Event: TESTED
- UTC date/time: 2026-12-31 13:04 UTC
- Worker and role: Muse worker, P1 libraries tests-first fixes
- Unique attempt/event ID: p1-libs-alloc-a1b2c3d4
- Prior/superseded/reopened event paths: none
- Scope / acceptance slice: Allocator minimum-block fix: 1-cell alloc/realloc-shrink created a 3-cell block every later heap scan rejected as corrupt, bricking the heap. Need is now max(cells+2, 4). Arena extreme-index boundary coverage added (checked safe, no code change).
- Dependencies and evidence paths: tests named below; draft PR only, owner merges
- Base SHA: 4f477f34a0b9665df7d708000debbc3c9b5f50db
- Tested exact SHA: working tree on base 4f477f34 (this commit)
- Branch / PR: muse/p1-libs-tests-first-fixes, draft PR
- Integrated main SHA (required for COMPLETE): n/a, not COMPLETE
- Test environment: x86-64 Linux, pure kit rebuilt from published seed (sha256 verified)
- Approval references: owner approval to continue, draft PR only

## Changes and evidence

Tests were added first and failed on the unfixed code, then the
fix was applied and the same tests passed. Full library suite:
`python3 compiler/selfhost/pure_kit_library_test.py kit .`
PASS 68/68. dx end-to-end: 41 passed, 0 failed, exit 0.

| Criterion | Test and expected outcome | Actual result / exit status | Evidence |
|---|---|---|---|
| NIR-LIB-02 slice above | regression test in the named test file, exit 42 | block_allocator_test exit 61 before, 42 after; arena_test 42 | this PR diff |

## Gate results

Applicable local gates PASS as above. CI on the draft PR is the
remaining gate; no performance, hardware or COMPLETE claim.

## Review and next action

Second review done by the worker (boundary re-checks found the
HTTP exact-max trap and path trailing-separator case, both
fixed and tested). Independent/owner review of the draft PR is
next; do not merge without owner approval.
