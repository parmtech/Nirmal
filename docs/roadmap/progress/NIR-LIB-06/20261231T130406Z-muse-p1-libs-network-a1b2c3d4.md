# Progress event

- Blueprint: v1
- Milestone ID: NIR-LIB-06
- Event: TESTED
- UTC date/time: 2026-12-31 13:04 UTC
- Worker and role: Muse worker, P1 libraries tests-first fixes
- Unique attempt/event ID: p1-libs-network-a1b2c3d4
- Prior/superseded/reopened event paths: none
- Scope / acceptance slice: HTTP Content-Length 2147483648 overflow-trapped (SIGILL) instead of returning -2; the exact-max value also trapped via value*10+ascii before subtracting. Guard is now exact and digit is parenthesized. Milestone NIR-LIB-10 smuggling slice, recorded here with the network libraries.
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
| NIR-LIB-06 slice above | regression test in the named test file, exit 42 | http_parse_test SIGILL (132) before, 42 after; 2147483647 valid, 2147483648 = -2 | this PR diff |

## Gate results

Applicable local gates PASS as above. CI on the draft PR is the
remaining gate; no performance, hardware or COMPLETE claim.

## Review and next action

Second review done by the worker (boundary re-checks found the
HTTP exact-max trap and path trailing-separator case, both
fixed and tested). Independent/owner review of the draft PR is
next; do not merge without owner approval.
