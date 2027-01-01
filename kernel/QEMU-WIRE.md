# QEMU wiring proof — GDT + IDT + handle + IPC in one boot

NIR-OS-01 slice (feeds NIR-OS-03 interrupt entry and NIR-OS-04
typed IPC/handles). One Multiboot image boots in QEMU, builds its
live GDT and IDT with the checked Nirmal builders, exercises the
handle table and IPC endpoint queue in-guest, reloads segments
from the Nirmal-built GDT, fires `int3` + `int 0x42` through the
Nirmal-built IDT, prints serial markers and exits cleanly via
isa-debug-exit. No scheduler, no userspace, no timer IRQ yet —
this is the wiring proof those slices stand on, not an OS.

## Pieces

| Piece | Source |
|---|---|
| `lib/freestanding/gdt.nirmal` | draft PR #457, storage renamed `ਸਲਾਟ` → `ਜੀਡੀਟੀਸਲਾਟ` (cross-module clash) |
| `lib/freestanding/idt_gate.nirmal` | draft PR #451, unchanged |
| `kernel/handle_table.nirmal` | draft PR #450, unchanged |
| `kernel/ipc_endpoint.nirmal` | draft PR #456, storage renamed `ਪੀੜ੍ਹੀ` → `ਪੀੜ੍ਹੀਸੈੱਲ` (duplicate-storage clash) |
| `kernel/qemu_wire.nirmal` | new: composes the four, stage-coded checks |
| `compiler/native/kernel-shims-x86-64.nirmal` | wire shim writer (mode 36, Multiboot, W^X identity map, bootstrap GDT, COM1); replaced `qemu_wire.s` |
| `nirmal-self kernel-wire` | build + boot + timing proof command; replaced `qemu_wire.sh` |

The builders keep their tables in private storage, so the shim
copies the built descriptor words (via exported accessors) into
its own GDT/IDT arrays and loads those with `lgdt`/`lidt`. The
words the CPU runs on are exactly the builder output; only the
table memory is the shim's. Only vectors 3 and 0x42 are present
in the IDT — an unexpected exception triple-faults instead of
being silently masked. Entry signature is fixed no-arg, so the
IDT build (which needs the handler address) and the handle/IPC
exercise are separate qualified exports; plain export names do
not resolve across modules (measured, E106).

In-guest exercise: GDT kernel/user code+data installed and
validated; IDT gates installed, validated, handler address
round-tripped; handle mint/rights/attenuate/stale-reject plus
256 mint-use-close churn; IPC open, typed FIFO, owner-only
receive, 1000 send/receive pairs, close. Any failure returns a
stage code and the shim exits 0x20 (QEMU status 65) with the
serial stopping at the last good marker.

## Verify

```sh
/path/to/kit/nirmal-self kernel-wire /path/to/kit /path/to/out 9
```

Requires exact serial on every run and QEMU status 33:

```
NIRMAL_QEMU_WIRE_BOOT
HANDLE_IPC_OK
GDT_IDT_OK
INT_OK
NIRMAL_OS_QEMU_OK
```

Measured 2026-12-30 UTC (stage0 compiler, QEMU 8.2.2 TCG, shared-CPU
Linux VM, `-machine pc -cpu qemu64 -m 64M`, wall time from QEMU
process start to isa-debug-exit; final marker is written
immediately before the exit): median of 9 = 219.0 ms in one
session, 174.7 ms in a second, 172.3 ms median of 7 in a
third (runs 146–439 ms; first-run and
host contention dominate). Image 27,916 bytes; payload object
text 9,288 B, bss 6,452 B, 0 undefined symbols.

Honest comparison: the PR #451 Linux QEMU boot baseline is
228/231 ms median. These numbers are the same magnitude, but
the work is not comparable — this image is a 28 KB proof kernel
with no init, drivers, scheduler or userspace, timed to a
debug-exit, while the Linux figure boots a full general-purpose
kernel. No fastest-boot claim. The number only shows QEMU
process + firmware + Multiboot overhead dominates at this size,
so boot-time work needs an in-guest timestamp (rdtsc at entry
vs marker) before any OS-level comparison means anything.

## Next slice

Page-table builder in Nirmal replacing the shim's hand-built
identity map, then syscall entry (`syscall`/`sysret` or int
0x80 gate at DPL 3) with rdtsc timing in-guest against the
PR #451 Linux syscall baseline (600–633 ns). Timer IRQ through
this IDT is the NIR-OS-03 step after that.
