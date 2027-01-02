# Progress event

- Milestone ID: NIR-LIB-08 (A-Z N06 continuation, also NIR-LIB-03/05 scope)
- Unique attempt/event ID: az-n06-indexed-records-20270102T054316Z
- Prior/superseded/reopened event paths: docs/roadmap/progress/NIR-LIB-08/20270102T020438Z-claude-az-n06-txn-journal.md (not superseded; this fills its named gaps)
- Scope / acceptance slice: sorted-key index with rank/range search, secondary tag index (count + nth in key order), update/delete reindex, pinned-reader generation isolation across writer commits, whole-snapshot backup export/import verified completely (magic, version, bounds, strictly sorted unique keys, CRC32) before replacing the live set; damaged/truncated snapshot rejected whole with prior set intact. Bounds: 24 records, key 1..16 B, tag 1..8 B, snapshot 1024 B, single instance, caller serializes and owns durable persistence/fsync
- Dependencies and evidence paths: lib/storage/indexed_records.nirmal, lib/storage/indexed_records_test.nirmal
- Blueprint: v1
- Event: TESTED
- UTC date/time: 20270102T054316Z
- Worker and role: Muse (Donna), implementation worker; owner/Codex review pending, Muse never merges
- Base SHA: ce42361326a29f9ffda5199fb9f0f15db7c0fe0a (branch muse/nirmal-platform-readiness, draft PR #586)
- Tested exact SHA: containing commit on muse/nirmal-n06-n08 (recorded in report; integrator merges into PR #586 branch)
- Branch / PR: muse/nirmal-n06-n08 / draft PR #586 (via integrator)
- Integrated main SHA (required for COMPLETE): not integrated; not COMPLETE
- Test environment: x86-64 Linux VM, pure kit rebuilt from published seed (digests verified)
- Approval references: owner A-Z assignment + explicit 2027-01-02 confirmation to apply/build/test/commit/push cloned Nirmal code

## Changes and evidence

Library gate deliberately raised 82 -> 84 together with N07
(manifest + validator + driver + workflow). N08 test is
compiler/native, outside the library gate, run directly.

| Criterion | Test and expected outcome | Actual result / exit status | Evidence |
|---|---|---|---|
| sorted index, rank, range, tag count/nth | indexed_records_test | exit 42 | pure-kit library gate PASS42 |
| pinned reader sees old generation after update/delete/add | same | exit 42 | pure-kit library gate |
| snapshot export/import restores exact set | same | exit 42 | pure-kit library gate |
| damaged snapshot CRC code 3, commit refused, prior set intact; truncated refused | same | exit 42 | pure-kit library gate |
| whole gate | bootstrap ci | library 84/84, differential mismatch=0, rc 0 | ci log |

## Gate results

G1 PASS (pure-kit ci 84/84). G2 PASS for bounded slice. G3 NOT
APPLICABLE. G4 PARTIAL: CRC is corruption detection only, not a MAC.
G5 NOT APPLICABLE. G6 BLOCKED (no release). G7 NOT APPLICABLE.

## Review and next action

N06 IN PROGRESS, not VERIFIED: durable fsync persistence, true
concurrent processes/readers, SQL/query engine, large database and
real-disk crash/disk-full remain open. Independent Codex/owner
review required. Overall A-Z INCOMPLETE.
