# Progress event

- Blueprint: v1
- Milestone ID: NIR-OS-06
- Event: TESTED
- UTC date/time: 2026-12-31T15:45:00Z
- Worker and role: Donna OS worker (block persistence)
- Unique attempt/event ID: block-persist-20261231
- Prior/superseded/reopened event paths: none (append-only)
- Scope / acceptance slice: block persistence crash recovery
  in Nirmal (`kernel/block_persist.nirmal`): two-bank journal
  over four 512-byte sectors, data sector first, flush, commit
  sector last, CRC32 both sectors. Interrupted write (data
  only), torn/corrupted commit and corrupted active bank
  recover the previous generation on remount; both banks
  corrupt fails closed; blank mounts empty. QEMU shim moves
  the same sectors by ATA PIO to a disposable IDE image only
  (sector 0 disposable marker required, never written;
  unmarked image refused byte-identical).
- Dependencies and evidence paths:
  `kernel/volume_image.nirmal` (CRC32),
  `kernel/block_persist_test.nirmal` (exit 42),
  `kernel/qemu_enforce.nirmal`, `kernel/qemu_enforce.s`,
  `kernel/smoke.sh` enforce boots (6 boots: commit,
  interrupted, recovery, corruption, fallback, final),
  `kernel/REAL-MACHINE-ENFORCE.md`.
- Base SHA: 4f477f34a0b9665df7d708000debbc3c9b5f50db
- Tested exact SHA: branch head at draft PR (see PR)
- Branch / PR: stacked on #555 (draft, see PR)
- Integrated main SHA (required for COMPLETE): not applicable,
  not COMPLETE
- Test environment: Linux x86-64 VM, QEMU 8.2.2 disposable
  1 MiB IDE image 6/6 boots status 33 exact serial; no live
  disk, no physical device. Real-machine package prepared,
  not run.
- Blockers: physical disk run, AHCI/NVMe/USB drivers, DMA/IRQ,
  filesystem/VFS on top of the journal.
