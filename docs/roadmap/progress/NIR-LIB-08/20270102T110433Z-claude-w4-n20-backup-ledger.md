# Progress event

- Blueprint: v1
- Milestone ID: NIR-LIB-08 (host milestone; A-Z tracking label N20 has no official NIR milestone yet - numbered extension proposal required, not invented here)
- Event: TESTED
- UTC date/time: 20270102T110433Z
- Worker and role: Muse worker 4 (Donna), implementation worker; owner/Codex review pending, Muse never merges
- Unique attempt/event ID: w4-n20-backup-ledger-20270102T110433Z
- Prior/superseded/reopened event paths: earlier N20 slices on muse/nirmal-platform-readiness (PR #586); this entry extends them, nothing superseded
- Scope / acceptance slice: N20 continuation, pure allocation-free Nirmal logic only, existing tests preserved and extended, no foreign code
- Dependencies and evidence paths: lib/storage/backup_gate.nirmal + backup_gate_test.nirmal
- Base SHA: 3e6ed760831288d9e6f6e604b25c0263a60eea67 (muse/nirmal-platform-readiness head, draft PR #586)
- Tested exact SHA: containing commit on muse/nirmal-w4-release (recorded in branch report)
- Branch / PR: muse/nirmal-w4-release (sub-branch for integrator into PR #586; not pushed to PR #586 branch directly, never main)
- Integrated main SHA (required for COMPLETE): not integrated; not COMPLETE
- Test environment: x86-64 Linux VM, pure kit rebuilt from published seed (hashes verified against seed-manifest), baseline ci PASS library 84/84 differential mismatch=0 before changes; no device/hardware/keystore touched
- Approval references: owner A-Z assignment file + explicit owner confirmation 2027-01-02 to apply/build/test/commit/push despite execution-risk notice (draft only, never merge, no publish/spend)

## Changes and evidence

Snapshot registry (max 16, strictly increasing versions, stale/replayed/malformed refused with state preserved, byte-total overflow cap, newest = restore candidate, expiry count never includes newest) plus exact integer accounting ledger (reserve/settle-with-remainder-return/refund/cancel, monotonic receipt idempotency: duplicate moves nothing, stale refused, balance invariant available+reserved+settled-net == opening).
Library gate unchanged at 84 test files (existing tests extended,
none removed, no threshold lowered); full library-test 136/136.

| Criterion | Test and expected outcome | Actual result / exit status | Evidence |
|---|---|---|---|
| N20 continuation acceptance incl. negative/boundary | module test built with --single-core, run | exit 42 exact | individual build/run |
| Full regression | nirmal-self library-test results/gen2 | PASS 136/136 (84 library + 52 extra) | library-test log in report |

## Gate results

G1 PASS for this slice (seed bootstrap byte-identical baseline).
G2 PASS pure-logic slice. G3 NOT APPLICABLE.
G4 PARTIAL: refusal/idempotency logic tested; independent
security review still BLOCKED. G5 NOT APPLICABLE (no perf claim).
G6 BLOCKED (no release, no signing). G7 NOT APPLICABLE.

## Review and next action

Independent Codex/owner review of exact candidate SHA required.
Remaining BLOCKED: encrypted snapshots/key custody/receipt signatures (no cryptography invented, independent security review required), real export/import/restore on device storage, real payments (never run).
Overall A-Z status INCOMPLETE, VERIFIED 0/22; this package is
IN PROGRESS, not VERIFIED.
