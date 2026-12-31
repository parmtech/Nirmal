# Progress event

- Blueprint: v1
- Milestone ID: NIR-TOOL-03
- Event: TESTED
- UTC date/time: 2026-12-31 13:04 UTC
- Worker and role: Muse worker, P1 libraries tests-first fixes
- Unique attempt/event ID: p1-libs-package-a1b2c3d4
- Prior/superseded/reopened event paths: none
- Scope / acceptance slice: dx package version validation accepted leading zeros and over-6-digit components (01.2.3, 1000000.0.0), unlike strict lib/pkg semver. dx_valid_version now enforces the same strict rule.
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
| NIR-TOOL-03 slice above | regression test in the named test file, exit 42 | dx_test 39 passed/2 failed before, 41 passed/0 failed exit 0 after | this PR diff |

## Gate results

Applicable local gates PASS as above. CI on the draft PR is the
remaining gate; no performance, hardware or COMPLETE claim.

## Review and next action

Second review done by the worker (boundary re-checks found the
HTTP exact-max trap and path trailing-separator case, both
fixed and tested). Independent/owner review of the draft PR is
next; do not merge without owner approval.
