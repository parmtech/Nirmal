# Progress event

- Blueprint: v1
- Milestone ID: NIR-OS-01 (slice; feeds NIR-OS-03/04 privilege boundary)
- Event: TESTED
- UTC date/time: 2026-12-30T13:59:48Z
- Worker and role: Donna worker G, next OS component
- Unique attempt/event ID: gdt-worker-g-20261230
- Prior/superseded/reopened event paths: none
- Scope / acceptance slice: pure Nirmal x86-64 GDT descriptor builder/validator (16 slots; flat code/data DPL 0/3 only, 16-byte available-TSS descriptor, selector + GDTR-limit helpers, exact encode/decode, TSS two-slot overlap rules) producing bit-identical words to the hardcoded kernel/rings.c table. No lgdt/ltr/kernel wiring, no blueprint change.
- Dependencies and evidence paths: NIR-LIB-01 freestanding discipline (percpu precedent); open PRs 439-454 checked first (libraries, handle table #450, IDT gate #451, compiler work; no GDT duplicate — GDT existed only as hardcoded C in kernel/rings.c, the form this component checks; selector 8 assumed by #451 is slot 1 here).
- Base SHA: 169f4ed
- Tested exact SHA: base 169f4ed + this branch's files (hashes below)
- Branch / PR: donna/nir-os-01-gdt (draft PR, owner review)
- Integrated main SHA (required for COMPLETE): n/a, TESTED only
- Test environment (OS, hardware or emulator, compiler/toolchain versions): shared-CPU Linux VM; stage0 compiler from main 169f4ed; gcc -O2 for the C benchmark equivalent
- Approval references (only when required): owner fastest-OS-first direction, separate draft branch/PR, never merge

## Changes and evidence

Files: `lib/freestanding/gdt.nirmal`
(sha256 2ee4cdd3a26b6da55c72925aea0a9d5a11ac44a5566b503788c1319df8a42201),
`lib/freestanding/gdt_test.nirmal`
(sha256 0d247b0349532369cd7f5de8ac033cfb29a17d3bde36e0ef3e9e4fb67f85de04),
`lib/freestanding/README-gdt.md`,
`lib/freestanding/gdt_bench.nirmal`, `lib/freestanding/gdt_bench.c`,
this entry.

| Criterion | Test and expected outcome | Actual result / exit status | Evidence |
|---|---|---|---|
| Exact descriptor encoding | test asserts words bit-identical to kernel/rings.c (kernel code/data 0x08/0x10, user code/data 0x1b/0x23) and high-canonical TSS at slot 5 (selector 0x28, limit 103) | exit 42 at -O0 and -O2 (stage0, --single-core) | gdt_test.nirmal |
| Fail-closed validation | null slot install, DPL 1/2, bad kind/slot, null/non-canonical TSS base, TSS limit <103 or >0xfffff, TSS high-half overwrite/install-over refused, live slots not overwritten; clear + TSS-replace clears high half | included in exit-42 test | gdt_test.nirmal |
| Freestanding object | emit-obj -O2, no hosted symbols | 0 undefined symbols; text 1914 B, bss 128 B (16 slots) | nm/size on gdt.o |
| Benchmark vs C | gdt_bench.nirmal vs gdt_bench.c, same install+validate+decode, 20M ops, checksum-matched (exit 84), median of 5 | Nirmal 93.3 ms = 4.67 ns/op; C -O2 101.5 ms = 5.07 ns/op; shared/contended VM, parity-class, no fastest claim | README-gdt.md |

Not measured, explicitly: lgdt/ltr/segment-reload behaviour,
in-guest anything, real hardware. No fastest-OS claim is made.

## Gate results

G1 (correctness): PASS for this slice (exit 42 O0/O2, exact words).
G3 (OS boot): NOT APPLICABLE to this component (no kernel image
change). G5 (performance): PARTIAL — one checksum-matched
micro-benchmark vs C recorded above. Others: NOT APPLICABLE.
Skipped: kernel wiring (next slice), STATUS/CONFORMANCE (no
verified-status change claimed for the milestone as a whole).

## Review and next action

Owner review of draft PR. Next: wire builder into rings.c
(replace hardcoded GDT array + hand-packed TSS) with QEMU boot
proof; then page-table entry builder (NIR-OS-02) or syscall
gate descriptor, both still missing.
