# Progress event

- Blueprint: v1
- Milestone ID: NIR-OS-04
- Event: TESTED
- UTC date/time: 2026-12-30T13:45:45Z
- Worker and role: Donna worker D, OS foundation
- Unique attempt/event ID: 20261230T134545Z-donna-handletable-os04
- Prior/superseded/reopened event paths: none
- Scope / acceptance slice: typed handle table component of
  NIR-OS-04 (typed IPC/handles): rights-checked handles with
  per-slot generation, attenuation-only delegation, explicit
  failure. Not the whole milestone: no process loader, syscall
  wiring, or IPC endpoints in this slice.
- Dependencies and evidence paths: NIR-OS-03 scheduler exists
  in tree (`kernel/scheduler.nirmal`); C prototype
  `kernel/handle.h` was the only prior handle table. Evidence:
  `kernel/handle_table.nirmal`, `kernel/handle_table_test.nirmal`,
  `kernel/HANDLE-TABLE.md`. No duplication: open PRs 437-449
  checked 2026-12-30, none touches handles.
- Base SHA: 169f4ed
- Tested exact SHA: working tree on 169f4ed (branch head at PR)
- Branch / PR: nir-os-04-handle-table (draft PR, link in PR)
- Integrated main SHA (required for COMPLETE): not applicable,
  not COMPLETE
- Test environment (OS, hardware or emulator, compiler/toolchain versions):
  Linux x86_64 VM, stage0 built with rustc 1.88.0, clang
  23.1.8, pure-kit emitter from local kit build
- Approval references (only when required): owner OS-first
  direction 2026-12-30; draft PR for owner review, no merge

## Changes and evidence

| Criterion | Test and expected outcome | Actual result / exit status | Evidence |
|---|---|---|---|
| Rights enforced, invalid input explicit | `handle_table_test.nirmal` 30 checks, exit 42 | exit 42 at -O0 and -O2 | kernel/HANDLE-TABLE.md |
| Freestanding, no hosted symbols | `emit-obj` + `nm -u` = 0 undefined | 0 undefined, 4,544 B (-O0) / 5,136 B (-O2) | HANDLE-TABLE.md |
| Pure-kit cross-module | Nirmal emitter on both modules; IR run | emitter exit 42 (success convention), clang-linked IR run exit 42; `nirmal-native --emit-object` exit 2 — pure native object NOT claimed | HANDLE-TABLE.md |
| Performance vs C | 5M create+use+close, 11 interleaved runs | Nirmal -O2 min 34.0 / median 36.3 ns/cycle; C handle.h min 4.7 / median 5.0 ns/cycle (~7x gap, trap checks + no cross-module inline; no speed claim) | HANDLE-TABLE.md |
| C prototype limit found | C bench at 10M cycles | fails: global generation overflows `gen << 8` after ~8.4M creates; Nirmal per-slot generation caps fail-closed at 33,554,431 reuses/slot | HANDLE-TABLE.md |

## Gate results

G1 (tests): PASS for this component slice. G3/G4 (kernel/QEMU
integration): NOT APPLICABLE yet — not wired into kernel image
or syscall path. G5 (performance): measured, gap recorded, no
claim. G2/G6/G7: NOT APPLICABLE. Skipped: QEMU boot with this
component, SMP/atomic use, multi-process tables, object
refcounting, physical hardware.

## Review and next action

Owner review of draft PR. Next component: wire handle table
into syscall/IPC path (NIR-OS-04) or packed-word optimization
measured against the numbers above. Dependency acceptance
(NIR-OS-03) not revisited.
