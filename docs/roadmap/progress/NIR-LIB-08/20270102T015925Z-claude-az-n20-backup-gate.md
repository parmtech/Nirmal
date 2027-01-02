# Progress event

- Blueprint: v1
- Milestone ID: NIR-LIB-08
- Event: TESTED
- UTC date/time: 20270102T015925Z
- Worker and role: Muse (Donna), implementation worker; owner/Codex review pending, Muse never merges
- Unique attempt/event ID: az-n20-backup-gate-20270102T015925Z
- Prior/superseded/reopened event paths: none for this slice
- Scope / acceptance slice: N20 backup/recovery + exact-accounting gate slice: manifest shape, restore preconditions, retention expiry, integer micro-unit reserve/settle/idempotent-refund. No cryptography invented or claimed.
- Dependencies and evidence paths: lib/storage/backup_gate.nirmal, lib/storage/backup_gate_test.nirmal
- Base SHA: 5a559549a8806e504d64f299eaf77fd22ec45b0c (branch muse/nirmal-platform-readiness, draft PR #586)
- Tested exact SHA: containing commit on muse/nirmal-platform-readiness (recorded in PR)
- Branch / PR: muse/nirmal-platform-readiness / draft PR #586
- Integrated main SHA (required for COMPLETE): not integrated; not COMPLETE
- Test environment: x86-64 Linux VM, pure kit rebuilt from published seed (seed digests verified against seed-manifest.txt), no hardware, no signing keys
- Approval references: owner A-Z assignment file + explicit owner go-ahead to apply/build/test/commit/push this slice

## Changes and evidence

New lib/storage/backup_gate.nirmal (pure Nirmal): manifest version/entries/bytes/checksum-length validation; restore decision refuses wrong key (1), corrupt (2), revoked (3), unpreviewed (4), invalid manifest (5), only all-good may atomically replace (caller keeps prior valid state); retention boundary; reserve/settle/refund exact integer transitions, duplicate refund pays 0. Encryption, key custody and receipt signatures stay BLOCKED pending independent security review.

| Criterion | Test and expected outcome | Actual result / exit status | Evidence |
|---|---|---|---|
| manifest valid/invalid shapes | backup_gate_test | exit 42 | pure-kit library gate |
| restore wrong-key/corrupt/revoked/no-preview refuse | same test | exit 42 | pure-kit library gate |
| retention boundary; reserve/settle/idempotent refund exact | same test | exit 42 | pure-kit library gate |

## Gate results

G1 PASS (pure-kit ci). G2 PASS for gate slice. G3 NOT APPLICABLE. G4 BLOCKED for real encryption/key custody/receipt signatures (independent review required). G5 NOT APPLICABLE. G6 BLOCKED. G7 NOT APPLICABLE.

## Review and next action

Independent Codex/owner review of exact candidate SHA required.
Remaining N20: encrypted snapshot implementation, atomic transfer, export/import wiring, verified receipts. N20 NOT VERIFIED.
Overall A-Z status INCOMPLETE.
