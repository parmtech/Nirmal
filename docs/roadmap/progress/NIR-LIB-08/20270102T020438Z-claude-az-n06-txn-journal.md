# Progress event

- Blueprint: v1
- Milestone ID: NIR-LIB-08 (A-Z N06, also NIR-LIB-03/05 scope)
- Event: TESTED
- UTC date/time: 20270102T020438Z
- Worker and role: Muse (Donna), implementation worker; owner/Codex review pending, Muse never merges
- Unique attempt/event ID: az-n06-txn-journal-20270102T020438Z
- Prior/superseded/reopened event paths: none for this slice
- Scope / acceptance slice: N06 durable storage slice: transactional KV with append-only CRC journal, atomic multi-record commit, rollback, quota whole-transaction failure, one-step schema migration, export/import recovery. Bounds: 32 entries, key 1..16 B, value 0..32 B, 8 ops/txn, journal 4096 B, single instance, caller serializes and owns durable persistence (fsync/block flush is NIR-LIB-05 platform slice, not claimed)
- Dependencies and evidence paths: lib/storage/txn_journal.nirmal, lib/storage/txn_journal_test.nirmal
- Base SHA: 5a559549a8806e504d64f299eaf77fd22ec45b0c (branch muse/nirmal-platform-readiness, PR #586 draft)
- Tested exact SHA: containing commit on muse/nirmal-platform-readiness (recorded in PR)
- Branch / PR: muse/nirmal-platform-readiness / draft PR #586
- Integrated main SHA (required for COMPLETE): not integrated; not COMPLETE
- Test environment: x86-64 Linux VM, pure kit rebuilt from published seed
- Approval references: owner A-Z assignment + explicit go-ahead to build/test cloned code

## Changes and evidence

Gate deliberately raised 70 -> 72 library tests together with N07
(manifest + validator + driver + workflow). Integration fixes vs the
audit patch: immutable slot reassignment in tj_apply_op, and CRC reader
no longer reads the 64 B record buffer at journal offsets (OOB trap).

| Criterion | Test and expected outcome | Actual result / exit status | Evidence |
|---|---|---|---|
| staged invisibility, atomic delete+add, rollback | txn_journal_test | exit 42 | pure-kit library gate PASS42 |
| quota/disk-full whole commit fails, store unchanged | same | exit 42 | pure-kit library gate |
| migration skip rejected, one step, torn migration recovers old schema | same | exit 42 | pure-kit library gate |
| full recovery 3 txns; corrupt commit CRC; damaged first record 0 applied; newer schema -2 fail closed | same | exit 42 | pure-kit library gate |
| whole gate | bootstrap ci | library 72/72, differential mismatch=0, rc 0 | ci log |

## Gate results

G1 PASS (pure-kit ci 72/72). G2 PASS for bounded slice. G3 NOT
APPLICABLE. G4 PARTIAL: CRC is corruption detection only, not a MAC.
G5 NOT APPLICABLE. G6 BLOCKED (no release). G7 NOT APPLICABLE.

## Review and next action

Not VERIFIED for N06 overall: durable fsync persistence, concurrent
readers/writers, SQL/index queries, large database engine, real-disk
crash/disk-full remain open. Independent Codex/owner review required.
Overall A-Z INCOMPLETE.
