# Progress event

- Blueprint: v1
- Milestone ID: NIR-LIB-01 (freestanding primitives host milestone; A-Z tracking label N14 has no official NIR milestone yet - numbered extension proposal required, not invented here)
- Event: TESTED
- UTC date/time: 20270102T021059Z
- Worker and role: Muse (Donna), implementation worker; owner/Codex review pending, Muse never merges
- Unique attempt/event ID: az-n14-message-queue-20270102T021059Z
- Prior/superseded/reopened event paths: none
- Scope / acceptance slice: N14 reliable messages/file streams foundation slice of the A-Z assignment, pure allocation-free Nirmal state machine/primitives only
- Dependencies and evidence paths: lib/freestanding/message_queue.nirmal, lib/freestanding/message_queue_test.nirmal
- Base SHA: 5a559549a8806e504d64f299eaf77fd22ec45b0c (branch head, PR #586 draft)
- Tested exact SHA: containing commit on muse/nirmal-platform-readiness (recorded in PR)
- Branch / PR: muse/nirmal-platform-readiness / draft PR #586
- Integrated main SHA (required for COMPLETE): not integrated; not COMPLETE
- Test environment: x86-64 Linux VM, pure kit rebuilt from published seed, no socket/device touched by this module
- Approval references: owner A-Z assignment file + explicit owner go-ahead to apply/build/test/commit/push this slice (draft only, never merge)

## Changes and evidence

New lib/freestanding/message_queue.nirmal: immutable-id dedup, ordered send, ack only from sent-unacked (no false receipt), idempotent re-ack, requeue after interruption, expiry, recipient-removal cancel, checksum compare, file-chunk completeness/resume; slot-reuse fix: empty slots preferred so acked records survive until full.
Library gate deliberately raised 70 -> 76 (manifest + validator +
driver + workflow together) for the six N13-N18 tests.

| Criterion | Test and expected outcome | Actual result / exit status | Evidence |
|---|---|---|---|
| N14 reliable messages/file streams acceptance cases incl. negative/boundary | message_queue_test built with --single-core, run | exit 42 | pure-kit library gate |
| Full regression | bootstrap/nirmal-self ci seed results | PASS (pure-kit ci exit 0, library 82/82, bootstrap byte-identical, differential mismatch=0) | ci log in PR report |

## Gate results

G1 PASS (pure-kit ci exit 0, library 82/82, bootstrap byte-identical, differential mismatch=0). G2 PASS for pure-logic slice. G3 NOT APPLICABLE.
G4 PARTIAL: consent/revocation/no-unauthorized-fallback logic tested
where applicable; independent security review still BLOCKED.
G5 NOT APPLICABLE (no perf claim). G6 BLOCKED (no release).
G7 NOT APPLICABLE.

## Review and next action

Independent Codex/owner review of exact candidate SHA required.
Remaining: durable persistence (N06), authenticated transport (N07), disk-full BLOCKED. Overall A-Z status INCOMPLETE; this package
is IN PROGRESS, not VERIFIED, until its device/network/hardware
gates pass.
