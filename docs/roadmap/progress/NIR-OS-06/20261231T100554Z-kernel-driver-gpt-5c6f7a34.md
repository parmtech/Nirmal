# Progress event

- Blueprint: v1
- Milestone ID: NIR-OS-06
- Event: TESTED
- UTC date/time: 2026-12-31T10:05:54Z
- Worker and role: KERNEL-DRIVER worker (Muse subagent 5c6f7a34)
- Unique attempt/event ID: 5c6f7a34-gpt
- Prior/superseded/reopened event paths: none; follows the NIR-OS-05
  MBR slice (docs/roadmap/progress/NIR-OS-05/20261231T062508Z-taskc-mbr-4a17ed1c.md),
  whose protective-MBR detection explicitly deferred GPT parsing.
- Scope / acceptance slice: GPT partition-table validation in pure
  Nirmal (`lib/storage/gpt.nirmal` + `lib/storage/gpt_test.nirmal`):
  bounded 2560-byte buffer (512-byte header + up to 16 entries of
  128 bytes), allocation-free, no disk IO. Validates "EFI PART"
  signature, revision 1.0, header size 92..512, header and entries
  CRC-32, my-LBA 1, alternate header at the caller's last disk LBA,
  entry count 1..16 (larger tables refused explicitly, not
  truncated), entry size 128, entries LBA before first usable LBA,
  usable-range bounds, overlap, first > last, dirty empty entries,
  duplicate unique partition GUIDs, and 64-bit LBA fields with the
  top byte set (refused, never wrapped). All failures are explicit
  false/-1. This is a parser/validator only: no block driver, no
  filesystem, no QEMU boot and no hardware claim.
- Dependencies and evidence paths: NIR-OS-05 (driver model / MBR
  slice on main); open PRs #437, #438, #461-#466, #525, #526 checked
  2026-12-31, none touches GPT/storage parsing; #531-#535 untouched.
- Base SHA: 5457be5c9bd8e54837031e7e4379454714a03ba2 (rebased after #535 merged during the slice; originally based on 9a44763935b1b947eaa980d8c71ff7d71bfb4eba, no storage overlap)
- Tested exact SHA: branch head at PR creation (see PR); source files
  as committed on muse/nir-os-06-gpt.
- Branch / PR: muse/nir-os-06-gpt, draft PR (link in PR body)
- Integrated main SHA (required for COMPLETE): not applicable, TESTED only
- Test environment (OS, hardware or emulator, compiler/toolchain versions):
  Linux x86-64 VM; pinned pure-kit seed from
  compiler/selfhost/seed-manifest.txt (seed-20261231-48bd34b,
  asset SHA-256 verified against manifest) plus a gen1 kit rebuilt
  from that seed with compiler/selfhost/rebuild-native-driver.sh.
  No emulator or hardware: not applicable to a pure parser slice.
- Approval references (only when required): owner assignment file
  Muse-Nirmal-Next (draft PRs only, no merge).

## Changes and evidence

Tests were written first: building gpt_test.nirmal without
gpt.nirmal failed (exit 1, invalid declaration/module), reproducing
the gap. The test fills CRC fields with its own independent CRC-32
and pins the algorithm with the known "123456789" -> 0xCBF43926
vector, so a shared CRC bug cannot pass silently. A second review
pass added entries-LBA, top-byte-LBA and header-size-512 cases.

| Criterion | Test and expected outcome | Actual result / exit status | Evidence |
|---|---|---|---|
| Valid GPT accepted at exact boundaries | gpt_test: 2 partitions, second ending exactly at last usable LBA, exact LBA/sector counts | exit 42 | seed kit build+run below |
| Fail-closed negatives | bad signature/revision/header-size/CRCs, count 0/17, entry size 64, overlap, out-of-usable-range, first>last, dirty empty, duplicate unique GUID, wrong alternate LBA, truncated buffer, capacity 2561st byte, entries-LBA 1/34, top-byte LBA | all refused, exit 42 overall | gpt_test.nirmal cases 17-66 |
| No library regression | pure_kit_library_test.py auto-discovers gpt_test | PASS 67/67 on rebased main (65/65 before rebase) | command below |
| Bootstrap parity | gen1 kit rebuilt from seed builds+runs gpt_test | exit 42 | command below |

Exact commands (repo root, seed kit in /tmp/nk-seed):

    nirmal-self build lib/storage/gpt_test.nirmal lib/storage/gpt.nirmal --single-core -o /tmp/gpt_test && /tmp/gpt_test   # exit 42
    python3 compiler/selfhost/pure_kit_library_test.py /tmp/nk-seed .   # PASS 67/67 on rebased main (65/65 before rebase)
    sh compiler/selfhost/rebuild-native-driver.sh /tmp/nk-seed /tmp/nk-gen1
    /tmp/nk-gen1/nirmal-self build lib/storage/gpt_test.nirmal lib/storage/gpt.nirmal --single-core -o /tmp/gpt_gen1 && /tmp/gpt_gen1   # exit 42
    nirmal-self build lib/storage/mbr_test.nirmal lib/storage/mbr.nirmal --single-core -o /tmp/mbr_test && /tmp/mbr_test   # baseline exit 42

## Gate results

G1-G7: functional slice TESTED; hardware/emulator gates NOT
APPLICABLE to this pure parser (no device, boot or IO code) and
remain BLOCKED for NIR-OS-06 as a whole. Remaining NIR-OS-06 work:
block driver (virtio-blk/ATA) filling the buffer, >16-entry tables,
backup-header recovery, VFS/filesystem, journaling/power-loss and
permission tests. No skipped tests in the library gate (67/67 after rebase). First CI run on the PR head failed closed at the gate-manifest cross-check (new library test not yet in the manifest); fixed deliberately in the same PR: manifest + validator constants + shell gate + workflow counts 56 -> 57, then the exact CI script passed locally (bootstrap byte-identical, library 57/57, differential mismatch=0) and the Nirmal gate validator passed (57/57).
No secret, PII or hardware claim.

## Review and next action

Self-reviewed twice (correctness/bounds, then adversarial cases
added above). Independent reviewer: Codex/owner via draft PR.
Not verified: real-disk images, QEMU, physical hardware, tables
with more than 16 entries. Next slice candidates in dependency
order: virtio-blk descriptor/queue validation or FAT BPB parsing,
only after checking open PRs again.
