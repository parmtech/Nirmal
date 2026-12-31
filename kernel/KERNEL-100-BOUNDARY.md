# Kernel 100% boundary — slice B, base main 6e4d6da

Owner order: 100% matlab 100%, no unowned dependency. Every
foreign kernel file is named below with its replacement
route or its exact unavoidable boundary. Nothing is
deleted in this slice: deletion needs the full parity gate
(golden tests, differential run, clean-checkout proof,
caller search, second-check) per group, and the C callers
named below still exist. Draft PR only; no merge, publish,
spend or flash. Blueprint frozen; this file is append-only
progress, not a blueprint change.

## Exact counts

Kernel at base `6e4d6dab1fa8f948e468c42e502a56cb57a0451c`:
155 files = 43 `.md` + 112 code. Code bytes 547,218:
`.nirmal` 37 files / 219,269 B (40.07% of kernel code
bytes), `.c` 31 / 173,272, `.h` 17 / 25,770, `.s` 12 /
53,524, `.sh` 8 / 47,702, `.py` 4 / 25,604, `.ld` 3 /
2,077. Foreign kernel code = 75 files.

This slice adds 6 Nirmal files / 32,532 B
(`acpi.nirmal`, `acpi_test.nirmal`, `mmio.nirmal`,
`mmio_test.nirmal`, `utf8.nirmal`, `utf8_test.nirmal`).
After: kernel code 118 files / 579,750 B, Nirmal 43 files
/ 251,801 B = 43.43%. Whole-repo code (plan denominator
4,954,090 B, Nirmal 4,087,437 B = 82.51%) becomes
4,986,622 B, Nirmal 4,119,969 B = 82.62%, 365 `.nirmal`
files. Foreign files deleted: 0. Test count rises, never
falls: pure-kit gate extra tests 21 -> 24.

## Converted in this slice (logic parity, headers stay)

Pure logic first, per plan Phase 4. Each module is
branch-for-branch the C header on inputs that fit its
fixed buffer, with golden tests (exit 42) registered in
the pure-kit gate manifest.

- `kernel/utf8.h` -> `kernel/utf8.nirmal`
  (`ਕਰਨਲਅੱਖਰਜਾਂਚ::ਜਾਂਚੋ`). Boundary: C takes a caller pointer
  of any length; Nirmal module is one 1024-byte instance,
  longer input fails closed. Callers still C:
  `kernel/app_io.c`, `kernel/files.c`.
- `kernel/acpi.h` -> `kernel/acpi.nirmal`
  (`ਫਰਮਵੇਅਰਟੇਬਲ`: RSDP valid/scan, SDT valid, MADT CPU
  count). Boundary: firmware tables live in physical
  memory (EBDA, 0xE0000..0xFFFFF) that C dereferences;
  the module validates a 1024-byte copy, so copying
  firmware memory in still needs a physical-memory
  surface, and longer tables fail closed. Callers still
  C: `kernel/console.c`, `kernel/fuzz_validators.c`,
  `kernel/acpi_test.c`.
- `kernel/mmio.h` -> `kernel/mmio.nirmal`
  (`ਡਿਵਾਈਸਖਿੜਕੀ`: MMIO PTE, offset check, DMA cap/phys).
  Boundary: decision only; writing a PTE, mapping a page
  and touching a device register still need the
  page-table/volatile-MMIO surface. Callers still C:
  `kernel/ap.c`, `kernel/console.c`,
  `kernel/fuzz_validators.c`, `kernel/mmio_test.c`.

## Already has a Nirmal twin; C/asm stays for its caller

`app_io.c`, `calc.s`, `loader.c`, `loader.h`, `map.c`,
`map.h`, `qemu_enforce.s`, `qemu_pt_syscall.s`,
`qemu_pt_syscall.sh`, `qemu_wire.s`, `qemu_wire.sh`,
`queues.h`, `ring.h`, `shell.c`, `shell.h`, `shell.ld`,
`shell.s`, `timer.s`, `user.ld`, `user.s`, `user.sh`.
Retirement route: convert the remaining C/asm caller,
prove QEMU boot parity, then delete. `ring.h` also needs
atomic shared cells (its Nirmal twin is plain-cell logic
only, stated in `kernel/ring.nirmal`).

## Pure logic convertible next (no twin yet)

- `handle.h` — twin exists as `handle_table.nirmal` with
  a different handle encoding; needs a parity decision,
  not a blind copy.
- `spinlock.h` — ticket logic is pure, but the lock
  itself needs atomic fetch-add/acquire-load and `pause`;
  smallest missing feature: atomic cells in freestanding
  Nirmal. Same feature blocks `ring.h` retirement.
- `volume_poll.h` — poll-budget logic is pure, but it is
  wired to port I/O (`get8`, `REJECT`, `pause`); needs a
  port-I/O surface or an injected reader.
- `files.h`, `guest.h`, `rings.h`, `volume.h` — headers
  for the C drivers below; convert with their drivers.

## Drivers and boot C (convert after pure logic)

`ap.c`, `console.c`, `files.c`, `fuzz_validators.c`,
`guest.c`, `memory.c`, `migrate.c`, `process.c`, `rings.c`,
`smp.c`,
`tasks.c`, `volume.c`. These touch serial/port I/O, page
tables, LAPIC MMIO, block devices and process state.
Route: one driver at a time behind its existing Nirmal
logic twin where one exists, QEMU boot proof each step
(`kernel/smoke.sh --native-boot` in pure-kit CI), caller
search clean before any deletion.

## CPU/firmware assembly boundary (exact, not assumed)

These 12 `.s` files execute before or outside any
language runtime; a Nirmal replacement means a Nirmal
encoder emitting the same machine-code bytes with
recorded provenance and byte-identical proof, per plan
section 6. Until that encoder exists they are the named
boundary, not hidden dependency:

- `start.s` — Multiboot v1 entry, 32-bit protected mode,
  BSS clear, W^X identity map, long-mode transition.
- `window.s` — included from `start.s`; IDT gate install
  (`lidt`), probe dispatch in 64-bit mode.
- `switch.s` — interrupt/request stubs, GPR + `fxsave64`
  context save/restore, stack switch.
- `ap.s` — 16-bit SIPI real-mode stub, GDT load, CR0/CR4/
  CR3 setup for application processors.
- `rings.s`, `shell.s`, `calc.s`, `timer.s`, `user.s`,
  `qemu_enforce.s`, `qemu_pt_syscall.s`, `qemu_wire.s` —
  ring/user/timer entry and QEMU payload glue; each
  needs the same encoder-plus-byte-proof route, or a
  compiler feature for interrupt/entry functions.
- `context.h`, `lapic.h` — context frame layout asserted
  against `switch.s`, port I/O inline asm, LAPIC/IPI/
  per-CPU GS declarations; convert with `switch.s`/`ap.c`.

## Harness shell, Python and linker scripts

- Shell (8): `console.sh`, `memory.sh`, `migrate.sh`,
  `qemu_pt_syscall.sh`, `qemu_wire.sh`, `scheduler.sh`,
  `smoke.sh`, `user.sh`. Route: Nirmal driver commands
  once subprocess/directory/timeout/capture facilities
  exist (plan Phase 1, slice A); `smoke.sh` is the QEMU
  boot proof and converts last, keeping identical checks.
- Python (4): `console_test.py`, `multiboot_test.py`,
  `terminal.py`, `volume_init.py`. Route: Nirmal tests/
  tools with identical inputs and exit codes.
- Linker (3): `layout.ld`, `shell.ld`, `user.ld`. Route:
  Nirmal linker/emitter owns section layout; proof is a
  byte-identical or layout-identical image plus QEMU
  boot. `layout.ld` also asserts the 2 MiB bootstrap
  bound the boot asm relies on.

## C tests (convert, never delete to raise the %)

`acpi_test.c`, `files_test.c`, `frames_test.c`,
`handle_test.c`, `loader_test.c`, `map_test.c`,
`mmio_test.c`, `queues_test.c`, `ring_test.c`,
`scheduler_test.c`, `shell_confirmation_test.c`,
`shell_test.c`, `spinlock_test.c`, `volume_poll_test.c`,
`volume_test.c`. Each becomes a Nirmal golden test
against the converted module; the C test is retired only
when the Nirmal test covers the same cases.

## QEMU proof status

No local QEMU in this worker environment, and no local
build was run. QEMU boot proof for this slice is the
pure-kit CI job on the exact PR head: it builds the
gen2 kit, runs every gate extra test (now 24, including
the 3 new kernel tests) and boots native payloads with
`bash kernel/smoke.sh --native-boot`. CI result on the
exact head is reported with the PR; a green local claim
is not made.
