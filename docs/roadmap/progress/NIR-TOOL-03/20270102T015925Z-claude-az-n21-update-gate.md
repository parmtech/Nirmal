# Progress event

- Blueprint: v1
- Milestone ID: NIR-TOOL-03
- Event: TESTED
- UTC date/time: 20270102T015925Z
- Worker and role: Muse (Donna), implementation worker; owner/Codex review pending, Muse never merges
- Unique attempt/event ID: az-n21-update-gate-20270102T015925Z
- Prior/superseded/reopened event paths: none for this slice
- Scope / acceptance slice: N21 update/signing-continuity gate slice: no signer evidence = BLOCKED (never signed), wrong signer refused, downgrade/unsafe rollback refused, added permissions need consent, stable identity + strictly greater version code. No private key read/generated/uploaded.
- Dependencies and evidence paths: lib/pkg/update_gate.nirmal, lib/pkg/update_gate_test.nirmal, lib/pkg/semver.nirmal
- Base SHA: 5a559549a8806e504d64f299eaf77fd22ec45b0c (branch muse/nirmal-platform-readiness, draft PR #586)
- Tested exact SHA: containing commit on muse/nirmal-platform-readiness (recorded in PR)
- Branch / PR: muse/nirmal-platform-readiness / draft PR #586
- Integrated main SHA (required for COMPLETE): not integrated; not COMPLETE
- Test environment: x86-64 Linux VM, pure kit rebuilt from published seed (seed digests verified against seed-manifest.txt), no hardware, no signing keys
- Approval references: owner A-Z assignment file + explicit owner go-ahead to apply/build/test/commit/push this slice

## Changes and evidence

New lib/pkg/update_gate.nirmal (pure Nirmal, no IO): update decision 0 proceed / 1 BLOCKED no signer evidence / 2 wrong signer / 3 downgrade or below minimum safe code / 4 permissions need consent / -1 invalid codes; identity check requires same package id and strictly greater code. Signing stays an explicit owner-controlled boundary.

| Criterion | Test and expected outcome | Actual result / exit status | Evidence |
|---|---|---|---|
| clean upgrade same signer passes | update_gate_test | exit 42 | pure-kit library gate |
| no signer evidence BLOCKED; wrong signer refused | same test | exit 42 | pure-kit library gate |
| downgrade/same-version/unsafe rollback refused; consent gate | same test | exit 42 | pure-kit library gate |

## Gate results

G1 PASS (pure-kit ci). G2 PASS for gate slice. G3 NOT APPLICABLE. G4 BLOCKED (owner-held signing keys/evidence unavailable; marked BLOCKED, not signed). G5 NOT APPLICABLE. G6 BLOCKED (no release, no data-preserving update proof on device). G7 NOT APPLICABLE.

## Review and next action

Independent Codex/owner review of exact candidate SHA required.
Remaining N21: signer evidence with owner keys, data-preserving update + interrupted migration proof, profiler, source maps, release manifest. N21 NOT VERIFIED.
Overall A-Z status INCOMPLETE.
