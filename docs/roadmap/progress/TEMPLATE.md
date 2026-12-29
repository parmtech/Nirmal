# Progress event (copy this template; never edit it in place)

- Blueprint: v1
- Milestone ID:
- Event: CLAIMED / IN_PROGRESS / TESTED / BLOCKED / REVIEWED / COMPLETE / REOPENED / CORRECTION
- UTC date/time:
- Worker and role:
- Unique attempt/event ID:
- Prior/superseded/reopened event paths:
- Scope / acceptance slice:
- Dependencies and evidence paths:
- Base SHA:
- Tested exact SHA:
- Branch / PR:
- Integrated main SHA (required for COMPLETE):
- Test environment (OS, hardware or emulator, compiler/toolchain versions):
- Approval references (only when required):

## Changes and evidence

List the exact applicable blueprint acceptance criteria, file scope and why.
For each test provide command, expected and actual outcome, exit status, exact
tested source, and evidence link/hash. Record positive, negative and regression
tests. For performance include raw measurements and comparable configuration.

| Criterion | Test and expected outcome | Actual result / exit status | Evidence |
|---|---|---|---|
| | | | |

## Gate results

Gates G1–G7: PASS / FAIL / BLOCKED / NOT APPLICABLE (with rationale). Record
skipped tests, blockers, caveats, outstanding dependencies and test restrictions.
No secret, PII or unsupported hardware claim.

## Review and next action

Independent reviewer, reviewed exact SHA, findings, validation and decision.
Say what is not verified and whether dependency acceptance must be revisited.
For COMPLETE, show every criterion and required gate passed at compatible
integrated revision; record owner approval when mandated. Otherwise give
specific next action and blocker owner when known.
