# Progress event

- Blueprint: v1
- Milestone ID: NIR-OS-02
- Event: TESTED
- UTC date/time: 2026-12-31T15:45:00Z
- Worker and role: Donna OS worker (page-table enforcement)
- Unique attempt/event ID: page-enforce-20261231
- Prior/superseded/reopened event paths: none (append-only)
- Scope / acceptance slice: page-table enforcement in Nirmal
  (`kernel/page_enforce.nirmal`): two address spaces, W^X
  leaves, user/supervisor separation, no frame writable in
  both spaces, no remap over live, revoke bumps TLB
  generation, exact x86 #PF error codes from policy. QEMU
  payload (`kernel/qemu_enforce.nirmal` + `.s` shim) installs
  two real CR3 roots whose private VA page maps different
  frames; ring 3 stages prove A/B private isolation, A intact
  after B write, and hardware faults for kernel-page write,
  read-only write, NX execute, guard read and revoked private
  read, each checked against policy error code + CR2.
- Dependencies and evidence paths:
  `lib/freestanding/pagetable.nirmal`,
  `kernel/page_enforce_test.nirmal` (exit 42),
  `kernel/qemu_enforce.nirmal`, `kernel/qemu_enforce.s`,
  `kernel/smoke.sh` enforce boots, `kernel/REAL-MACHINE-ENFORCE.md`.
- Base SHA: 4f477f34a0b9665df7d708000debbc3c9b5f50db
- Tested exact SHA: branch head at draft PR (see PR)
- Branch / PR: stacked on #555 (draft, see PR)
- Integrated main SHA (required for COMPLETE): not applicable,
  not COMPLETE
- Test environment: Linux x86-64 VM, QEMU 8.2.2 disposable
  IDE image 6/6 boots status 33 exact serial; no physical
  device. Real-machine package prepared, not run.
- Blockers: physical hardware run, SMP TLB shootdown,
  demand paging / copy-on-write, UEFI boot.
