# Progress event

- Blueprint: v1
- Milestone ID: NIR-QA-01
- Event: TESTED
- UTC date/time: 2026-12-30T22:33Z
- Worker and role: Donna P1 kernel/OS + performance/security
- Unique attempt/event ID: p1-checker-quadratic
- Prior/superseded/reopened event paths: PR #482 audit F1 (not fixed there)
- Scope / acceptance slice: fix quadratic checker DoS; fuzz regression
- Dependencies and evidence paths: compiler/tests/check_scaling.py
- Base SHA: 91d1650
- Tested exact SHA: working tree on 91d1650 (branch head in PR)
- Branch / PR: donna/checker-quadratic-fix (draft, owner review)
- Integrated main SHA (required for COMPLETE): n/a
- Test environment: Linux VM shared CPU, cargo/rustc 1.88.0 release
- Approval references: owner resumed Nirmal 2026-12-30; draft PR only

## Changes and evidence

Root cause: check_module called module_is_threaded(functions)
per function; it rescans every body, so checking was O(N^2) in
declaration count. Hoisted to once. Struct/enum name conflicts
and drop-destructor counts also hash-indexed (were
O(functions*(structs+enums)) / O(drop_fns*functions)).

| Criterion | Test | Actual | Evidence |
|---|---|---|---|
| Linear scaling | check_scaling.py median-of-5 | 5k=0.067s 20k=0.120s 50k=0.284s, growth 4.3x (was 20k=5.96s local / 18.62s audit, 50k>60s) PASS | script output in PR |
| No regression | cargo +1.88.0 test --release | exit 0, all suites pass | PR |
| Fuzz | main harness 300x2; PR #482 extended harness seed 20261231 300x3 | fuzz_bad=0 both; slowest 32ms (was 900ms) | PR |

## Gate results

Gates: correctness PASS, performance PASS (measured above),
security PASS for F1 slice. Not verified: other hostile shapes
(many-module linking, generic instantiation blowup) not
profiled here. No COMPLETE claim.

## Review and next action

Owner review of draft PR; merge decision owner only. After
merge, PR #482 F1 can be marked fixed and its fuzz
many-declaration bound raised.
