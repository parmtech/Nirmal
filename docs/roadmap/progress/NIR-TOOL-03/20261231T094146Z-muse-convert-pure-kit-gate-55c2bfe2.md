# Progress event

- Blueprint: v1
- Milestone ID: NIR-TOOL-03
- Event: IN_PROGRESS
- UTC date/time: 2026-12-31T09:41:46Z
- Worker and role: Muse subagent (conversion slice, draft only)
- Unique attempt/event ID: 55c2bfe2
- Prior/superseded/reopened event paths: none; new slice, no prior record edited
- Scope / acceptance slice: convert the pure-kit gate definition from shell-only
  knowledge in `compiler/selfhost/pure-kit-ci.sh` to an authoritative manifest
  (`pure-kit-gate-manifest.txt`) validated in Nirmal
  (`pure_kit_gate.nirmal` + runner + test). Shell keeps process orchestration
  only (poisoned PATH, timeouts, environment, capture) and cross-checks the
  manifest against the tree, fail closed.
- Dependencies and evidence paths: NIR-TOOL-03 (manifest/test runner);
  gate proof on main is library 56/56, extra sample/mobile/kernel 8
  (python gate total 64), differential corpus 67. No 51/52 gate exists on
  this main; the stronger current counts are preserved, not downgraded.
- Base SHA: 9a44763935b1b947eaa980d8c71ff7d71bfb4eba
- Tested exact SHA: pending draft PR CI on branch head (recorded in PR)
- Branch / PR: muse/convert-pure-kit-gate-nirmal (draft, owner merges)
- Integrated main SHA (required for COMPLETE): not applicable, not complete
- Test environment (OS, hardware or emulator, compiler/toolchain versions):
  GitHub Actions ubuntu-24.04 pure-kit workflow with pinned seed kit;
  local execution was not used (clone flagged by execution-risk check,
  removed; inventory and file reads via Parmtech GitHub Remote connector)
- Approval references (only when required): owner 100%-Nirmal conversion
  direction; draft only, no merge, no new shell/python files

## Changes and evidence

Inventory of main 9a44763 (786 blobs): nirmal 305, C 47, py 41, h 18,
sh 17, rs 11, zig 9, assembly 12, workflow yml 8. The 143
C/py/h/sh/rs/zig files split production 60 / test 47 / benchmark 36;
by domain kernel 60, benchmark 36, compiler 17, dictionary 16,
Android/mobile 11, tools 3. Open-PR check: #488/#512/#513/#514 and
#518-#524/#527/#528 closed/merged, #525/#526 open draft unrelated
(PE/Mach-O, RISC-V/ARM64); no open PR duplicates this slice.

| Criterion | Test and expected outcome | Actual result / exit status | Evidence |
|---|---|---|---|
| Gate definition in Nirmal, fail closed | `pure_kit_gate_test` exit 42: real manifest+seed pass; empty/version/count/order/duplicate/unknown/unpublished-seed negatives exact codes; forbidden-word audit whole-word only | pending CI | pure-kit workflow step "Validate the gate manifest in Nirmal with the rebuilt kit" |
| 56/56 proof preserved | pure-kit-ci.sh manifest cross-check + unchanged bootstrap/library/differential/formatter gate | pending CI | pure-kit workflow bootstrap step |
| No new shell/python | diff adds only .nirmal/.txt/.md and edits existing .sh/.yml | by construction | PR diff |
| YAML boundary honest | workflow `run:` shell remains the invocation boundary; shell decides less | documented | this entry + PR body |

## Gate results

Gates G1-G7: BLOCKED pending draft PR CI exact-head results; no gate
claimed passed from code reading. Remaining shell orchestration is a
documented blocker for full conversion: hosted Nirmal has no directory
listing, no exec with captured output / controlled environment /
timeout, and at most four exec arguments, so poison-PATH, per-test
build+run with dependency closure, differential capture and formatter
exit checks cannot yet move without new driver/hosted primitives.
Next slice after this: add those primitives (readdir, exec-capture with
env/timeout/argv list) in Nirmal, then move orchestration and delete
pure-kit-ci.sh in a separate reviewed PR.

## Review and next action

Independent reviewer: owner. Draft only; do not merge until pure-kit CI
is green on the exact head and the owner reviews. If CI fails, fix on
this branch and record a new progress event; never edit this record.
