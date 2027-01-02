# Progress event

- Blueprint: v1
- Milestone ID: NIR-QA-01
- Event: TESTED
- UTC date/time: 20270102T015925Z
- Worker and role: Muse (Donna), implementation worker; owner/Codex review pending, Muse never merges
- Unique attempt/event ID: az-n22-soak-gate-20270102T015925Z
- Prior/superseded/reopened event paths: none for this slice
- Scope / acceptance slice: N22 whole-system soak/verification gate slice: required elapsed durations (media 600 min, impairment 60 min, relay lab 1440 min), simulated time never counts, lost sessions/duplicates fail, recovery-gap vs deadline. No soak run is claimed.
- Dependencies and evidence paths: lib/platform/soak_gate.nirmal, lib/platform/soak_gate_test.nirmal
- Base SHA: 5a559549a8806e504d64f299eaf77fd22ec45b0c (branch muse/nirmal-platform-readiness, draft PR #586)
- Tested exact SHA: containing commit on muse/nirmal-platform-readiness (recorded in PR)
- Branch / PR: muse/nirmal-platform-readiness / draft PR #586
- Integrated main SHA (required for COMPLETE): not integrated; not COMPLETE
- Test environment: x86-64 Linux VM, pure kit rebuilt from published seed (seed digests verified against seed-manifest.txt), no hardware, no signing keys
- Approval references: owner A-Z assignment file + explicit owner go-ahead to apply/build/test/commit/push this slice

## Changes and evidence

New lib/platform/soak_gate.nirmal (pure Nirmal): required minutes per kind; verdict 0 candidate only with real elapsed time met + every attempted session succeeded + zero duplicates, 1 BLOCKED simulated time, 2 elapsed short, 3 criteria failed, -1 invalid counters; recovery-gap check against stated deadline.

| Criterion | Test and expected outcome | Actual result / exit status | Evidence |
|---|---|---|---|
| required durations 600/60/1440 exact | soak_gate_test | exit 42 | pure-kit library gate |
| simulated time refused; 599 min incomplete | same test | exit 42 | pure-kit library gate |
| lost session/duplicate fail; gap vs 15s deadline | same test | exit 42 | pure-kit library gate |

## Gate results

G1 PASS (pure-kit ci). G2 PASS for gate slice. G3 BLOCKED (actual 10h/1h/24h elapsed runs on approved hardware not done; accelerated simulation not substituted). G4 PARTIAL. G5 BLOCKED (latency/thermal/battery evidence needs real runs). G6 BLOCKED. G7 NOT APPLICABLE.

## Review and next action

Independent Codex/owner review of exact candidate SHA required.
Remaining N22: real 10h clean soak + 1h impairment per media route, 24h relay lab run, integrated-candidate full-suite evidence. N22 NOT VERIFIED.
Overall A-Z status INCOMPLETE.
