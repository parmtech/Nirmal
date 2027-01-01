# QEMU page-table + ring-3 syscall proof

NIR-OS-02/03/04 slice — the "next slice" named in
`kernel/QEMU-WIRE.md`. One Multiboot image boots in QEMU, builds
its **live** GDT (kernel/user segments + TSS), IDT (DPL-3 trap
gate for `int 0x80`, DPL-0 page-fault gate) and a fresh 4-level
page table with the checked Nirmal builders, switches CR3 to
the Nirmal-built identity map, drops to ring 3, and services
syscalls through the Nirmal ABI decision. No scheduler, no
timer IRQ (IF stays 0 in ring 3 — there is no IRQ gate yet, and
a timer tick into a not-present vector triple-faults; measured),
one user process. This is the wiring proof, not an OS.

## Pieces

| Piece | Source |
|---|---|
| `lib/freestanding/pagetable.nirmal` | NIR-OS-02 builder + new `ਉੱਪਰਨਕਸ਼ਾ` non-leaf entry (below) |
| `lib/freestanding/gdt.nirmal` | GDT + TSS descriptor builder |
| `lib/freestanding/idt_gate.nirmal` | IDT gate builder |
| `lib/freestanding/syscall_abi.nirmal` | SYSCALL-ABI.md v1 grant/shape decision |
| `kernel/qemu_pt_syscall.nirmal` | new: composes the four, stage-coded checks |
| `compiler/native/kernel-shims-x86-64.nirmal` | pt shim writer (mode 37); replaced `qemu_pt_syscall.s` |
| `nirmal-self kernel-pt` | build + boot + timing proof command; replaced `qemu_pt_syscall.sh` |

The builders keep tables in private storage, so the shim copies
the built words into its own tables (ORing the separate NX flag
into bit 63 of each page-table entry) and loads those with
`lgdt`/`ltr`/`lidt`/CR3. The words the CPU runs on are exactly
the builder output; only the table memory is the shim's.

Page map (first 2 MiB identity, W^X leaves): below 1 MiB
RW+NX, kernel code/rodata RX, kernel data/bss/stack RW+NX, one
user code page RX+US, one user stack page RW+NX+US, the kernel
stack guard page and page 0 unmapped. 510 of 512 leaf entries
present; every table passes the builder's own `ਜਾਂਚ`.

### The non-leaf entry fix (measured, not theoretical)

The first version built upper levels as P|US without RW, to
keep "writable ⇒ NX" on every entry. After the CR3 switch the
first kernel stack write page-faulted (error 0x3): x86 ANDs
RW/US across levels and ORs NX, so a read-only or NX upper
entry silently revokes leaf permissions below it. W^X is a
leaf property. `ਉੱਪਰਨਕਸ਼ਾ` therefore builds non-leaf entries
(tables 0–2 only) fixed P|RW|US without NX — they grant
nothing by themselves; the leaf still decides, and no actual
page is writable+executable. `ਜਾਂਚ` accepts that fixed form
only above the leaf table. Unit checks in
`lib/freestanding/pagetable_test.nirmal` (exit 42).

## Ring-3 exercise

User code (own page, no kernel data access) must, in order:
get `ABI_VERSION` (service 9) = 1; `PRINT` `USER_PRINT_OK`
(bytes copied to COM1 by the shim only after the Nirmal
decision passes grant mask + shape + user-page range); get
-38 for reserved service 2; get -22 for `PRINT` of a kernel
pointer; time 10000 `ABI_VERSION` traps with `rdtsc`; then
write a kernel data page and page-fault with error 0x7
(present+write+user) at that address — the US-isolation proof.
Any other outcome exits QEMU with status 65 (or triple-faults);
success is status 33 with exact serial except the cycle count:

```
NIRMAL_PT_SYSCALL_BOOT
GDT_IDT_TSS_OK
PAGETABLE_CR3_OK
USER_PRINT_OK
USER_ISOLATION_PF_OK
SYSCALL_10000_CYCLES=<n>
NIRMAL_PT_SYSCALL_OK
```

Known ABI wart, recorded not hidden: SYSCALL-ABI.md says QUIT
carries its code in RDI, but `syscall_abi.nirmal` shape-checks
it in the length slot with ptr=0. This proof follows the
checked code (len slot); reconciling doc vs code is an owner
decision. Services 4–8 are shape-checked but have no handler
in this image and fail closed with -38.

## Verify

```sh
/path/to/kit/nirmal-self kernel-pt /path/to/kit /path/to/out 9
```

Measured 2026-12-31 (stage0 compiler, QEMU 8.2.2 TCG,
shared-CPU Linux VM, `-machine pc -cpu qemu64 -m 64M`):
9/9 runs exact serial, status 33, image 36,540 bytes.
Boot-to-exit wall median 406.5 ms (min 332.5, max 705.9) —
QEMU process + firmware + Multiboot overhead dominates, same
magnitude as `qemu_wire.sh` (384.2 ms median of 5 same
session); no fastest-boot claim. In-guest `int 0x80` cost:
median 1218 TCG-virtual rdtsc cycles/call over 10000 calls
(min 1105, max 9642 — host contention). TCG rdtsc is virtual
and is **not** host nanoseconds.

Honest Linux comparison (same VM, same session, native —
`kernel/bench_linux_baseline.c`, median of 9 reps):
`getpid` syscall 1481–1521 ns, vDSO `clock_gettime` 49–62 ns,
pipe ping-pong round trip 21.9–29.2 µs, `sched_yield`
1.7–3.8 µs. These are a full kernel on real (shared) CPU with
Meltdown-era entry costs; the Nirmal number is a trap gate
into a proof handler under TCG emulation. The two are not
comparable and no syscall-speed claim is made. A meaningful
comparison needs KVM or bare metal with the same rdtsc method
on both sides — that is the next measurement step, after a
timer IRQ gate exists.

## Next slice

Timer IRQ through this IDT (PIC/APIC + vector 32 gate, IF=1 in
ring 3), then a second user process and a context switch on
the TSS stack; KVM rdtsc syscall timing vs Linux on the same
host.
