# Progress event

- Blueprint: v1
- Milestone ID: NIR-OS-02 (feeds NIR-OS-03/04)
- Event: TESTED
- UTC date/time: 2026-12-30T22:33Z
- Worker and role: Donna P1 kernel/OS + performance/security
- Unique attempt/event ID: p1-qemu-pt-syscall
- Prior/superseded/reopened event paths: NIR-OS-01 qemu_wire next-slice note
- Scope / acceptance slice: Nirmal-built page table live via CR3, ring-3 int 0x80 syscall, US isolation, rdtsc timing vs Linux baseline
- Dependencies and evidence paths: kernel/QEMU-PT-SYSCALL.md
- Base SHA: 91d1650
- Tested exact SHA: working tree on 91d1650 (branch head in PR)
- Branch / PR: donna/qemu-pt-syscall (draft, owner review)
- Integrated main SHA (required for COMPLETE): n/a
- Test environment: QEMU 8.2.2 TCG pc/q64/64M, stage0 release compiler
- Approval references: owner resumed Nirmal 2026-12-30; draft PR only

## Changes and evidence

| Criterion | Test | Actual | Evidence |
|---|---|---|---|
| Live PT | qemu_pt_syscall.sh 9 | 9/9 exact serial status 33, boot median 406.5ms | kernel/QEMU-PT-SYSCALL.md |
| Syscall | ring3 ABI_VERSION/PRINT/-38/-22 | all exact in-guest | serial markers |
| Isolation | ring3 kernel-page write | #PF error 0x7 at kernel addr | USER_ISOLATION_PF_OK |
| Timing | 10000 int80 rdtsc | median 1218 TCG-virtual cycles/call; Linux getpid native median 1481-1521ns same VM; NOT comparable, no claim | doc |
| Regression | qemu_wire.sh 5; cargo test --release | PASS; exit 0 | PR |

Non-leaf page-table fix measured: P|US upper entries faulted
first kernel stack write after CR3 (x86 ANDs RW/US, ORs NX);
added pagetable ਉੱਪਰਨਕਸ਼ਾ fixed P|RW|US for tables 0-2, leaf
W^X unchanged, unit checks exit 42.

## Gate results

Correctness/security PASS for this slice. Performance:
measured, no superiority claim (TCG vs native). Not verified:
timer IRQ, SMP, KVM/bare-metal timing, second process.
No COMPLETE claim.

## Review and next action

Owner review of draft PR. Next: timer IRQ gate, then KVM
rdtsc vs Linux same-host.
