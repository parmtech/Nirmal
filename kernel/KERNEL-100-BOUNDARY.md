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

## Slice B continued: spinlock, volume_poll, handle parity

Gate extra tests 24 -> 27 (manifest + validator together).
Kernel code 118 -> 124 files, 579,750 -> 604,009 B;
Nirmal 43 -> 49 files, 251,801 -> 276,060 B = 45.70%.
Whole-repo code (plan denominator) 4,986,622 ->
5,010,881 B, Nirmal 4,144,228 B = 82.70%. Foreign
kernel files still 75, deleted 0: `kernel/scheduler.sh`
still compiles `spinlock_test.c`/`handle_test.c`, and
`kernel/volume.c` still includes `volume_poll.h`, so the
deletion gate is not met for any of the three.

- `kernel/spinlock.h` -> `kernel/spinlock.nirmal`
  (ਟਿਕਟਤਾਲਾ): ticket FIFO, order levels, trylock,
  bounded spin, acquire load + spin hint, two-thread
  200,000-acquisition golden mirroring the C test.
  Exact compiler gaps probed on the rebuilt gen2 kit:
  atomic fetch-add and compare-exchange with non-literal
  operands are rejected by the native backend, so ticket
  hand-out/unlock advance are guard-lock serialized;
  lock-free hand-out is not claimed. Smallest missing
  feature: fetch-add (or variable-operand CAS) in the
  native backend. That feature also unblocks `ring.h`.
- `kernel/volume_poll.h` -> `kernel/volume_poll.nirmal`
  (ਡਿਸਕਉਡੀਕ): status classification + scripted poll
  loop, exact nine cases of `volume_poll_test.c`.
  Boundary: real port I/O (`get8`/`inb`, `pause`) and
  the `volume.c` caller stay C until a port-I/O surface
  exists.
- `kernel/handle.h` -> `kernel/handle_parity.nirmal`
  (ਕਰਨਲਹੈਂਡਲ): exact slot | generation<<8 encoding,
  resolving the parity decision above (`handle_table`
  encoding differs). Goldens mirror `handle_test.c`
  plus exact handle values; generation capped at
  8388607 fail-closed where C wraps negative.

Remaining foreign kernel groups unchanged: C drivers
(ap/console/files/guest/memory/migrate/process/rings/
smp/tasks/volume + fuzz), 12 `.s` CPU/firmware entry
files needing a Nirmal encoder with byte-identical
proof, 8 shell + 4 Python harness files, 3 linker
scripts, remaining C tests. Physical-memory surface
(firmware table copy, PTE write, device touch) still
C-owned; no QEMU SMP proof of the Nirmal lock yet --
QEMU proof for this slice is pure-kit CI on the exact
PR head (`kernel/smoke.sh --native-boot` step).

## Slice B continued: backend atomics, physmem, asm encoder

Gate extra tests 27 -> 30 (atomic, physmem, asm_encode).
Native backend (`compiler/native/x86-64.nirmal`) now
lowers i32 `atomicrmw` add/sub (lock xadd), xchg, and
and/or/xor/nand/min/max/umin/umax (lock cmpxchg retry
loop), variable-operand strong/weak `cmpxchg` under
every emitter ordering pair, and atomic load/store
under monotonic/acquire/release/seq_cst (mfence after
seq_cst store). Operand may be literal or SSA variable;
address may be module storage, fixed gep, variable gep
or a raw pointer cell. Differential gate: the five
atomic corpus fixtures are seed-reject / rebuilt-exit-42
new-capability transitions, named exactly in
`pure-kit-ci.sh`; any other one-sided build still fails.

- `kernel/spinlock.nirmal`: guard lock removed; ticket
  hand-out is lock-free fetch-add relaxed, trylock is
  variable CAS, unlock is fetch-add release, as C.
- `kernel/ring.nirmal`: head/tail are i32 atomic cells
  with C ordering (release tail, acquire load, release
  head); SPSC synchronisation parity, descriptors plain
  as in C. Shared-memory placement/QEMU proof still owed.
- `kernel/physmem.nirmal`: physical range/firmware
  window/frame/identity-PTE/copy-window decisions for
  the C drivers, fail closed. Dereference/PTE-write/
  device touch still C-owned; no driver deleted.
- `kernel/asm_encode.nirmal`: Nirmal encoder emitting
  byte-identical `calc.s` (16 B) and `shell.s` (8 B)
  entry stubs with computed call rel32, golden-proven.
  Remaining 10 `.s` files (start, window, switch, ap,
  rings, timer, user, qemu_enforce, qemu_pt_syscall,
  qemu_wire) not yet encoded; no `.s` deleted until
  its encoder bytes replace it in the boot image and
  QEMU boot parity passes.

Foreign kernel files still 75, deleted 0: every group
above still has a C/asm/shell/Python/ld caller or boot
role, so the deletion gate (parity + caller search
clean + QEMU proof) is not met for any file yet.
Shell (8), Python (4) and linker (3) replacements and
the C drivers (ap/console/files/guest/memory/migrate/
process/rings/smp/tasks/volume + fuzz) remain named
above with their routes; this slice does not claim them.

## Slice B continued: C driver decisions, rings stubs

Gate extra tests 30 -> 33 (driver_guest, driver_volume,
driver_system; asm_encode goldens extended in place).
Kernel code 129 -> 135 files, 622,549 -> 659,445 B;
Nirmal 54 -> 60 files, 294,600 -> 331,496 B = 50.27%
(was 47.32%). Foreign kernel files still 75, deleted 0:
every C driver still owns its CPU/port/MMIO surface and
its callers, so the deletion gate (parity + caller
search clean + QEMU boot-image replacement) is not met
for any file yet. This slice is decision parity, named
as such, not driver retirement.

- `kernel/driver_guest.nirmal`: guest.c slots/PTEs,
  trap-frame acceptance, buffer/print bounds;
  process.c private address, cookie, fault and syscall
  tables; rings.c GDT entries, TSS descriptor, gate
  fields/attributes, user frame values. CR3/MSR/PTE
  write/lgdt/lidt/ltr and frame clearing stay C/boot.
- `kernel/driver_volume.nirmal`: volume.c transfer
  acceptance, bank/data sectors, header bytes, CRC-32
  byte step (123456789 check value golden), IDENTIFY
  eligibility inputs, torn-bank and mount choice.
  Port I/O and polling stay C (volume_poll twin exists).
- `kernel/driver_system.nirmal`: tasks.c weights/order,
  migrate.c budget/tag/state claims, smp.c job
  batching, ap.c LAPIC offsets/xAPIC/IPI values,
  console.c line byte classes, shell/files operation
  numbers, memory.c window slots. Context switch,
  LAPIC MMIO, PIT waits stay C/boot.
- `kernel/asm_encode.nirmal`: rings.s trap stubs
  (rings_ud/gp/pf/call) and kernel_fault exact bytes,
  including pushq 128 as imm32. user_enter/from_user
  bodies and the other 9 .s files (start, window,
  switch, ap, timer, user, qemu_enforce,
  qemu_pt_syscall, qemu_wire) not yet encoded; no .s
  deleted until encoder bytes replace it in the boot
  image and QEMU boot parity passes. calc/shell stubs
  remain encoded 2 of the original 12, rings partial.

Remaining named groups unchanged: physical deref/PTE
write/device touch surface, shell (8), Python (4) and
linker (3) replacements, C tests, and full driver/boot
replacement behind the decision twins above. QEMU
proof for this slice is pure-kit CI on the exact PR
head (`kernel/smoke.sh --native-boot` step); no local
repo execution, read/push via Parmtech GitHub Remote.

## Slice B continued: user boot object, volatile surface

Gate extra tests stay 33, aggregate 96/96. Kernel code
135 files, 659,445 -> 673,241 B; Nirmal 60 files,
331,496 -> 345,039 B = 51.25% (was 50.27%). Foreign
kernel files still 75, deleted 0: `kernel/user.s`
still has the non-native smoke path as caller, and
every other group still has its named caller, so the
deletion gate (parity + caller search clean + QEMU
boot-image replacement) is not met for any file yet.

- Boot-image replacement: `nirmal-native
  --write-user-start` (mode 19, kernel-shims) emits
  the ring-3 user entry object byte-identical to
  `kernel/user.s` (917 B, fault probes at fixed
  0x300..0x390, one PLT32 call to
  nirmal_export_user_byte; cmp-proven against the
  assembled .s and against the smoke output object).
  `kernel/user.sh` native path uses it; QEMU native
  smoke 30/30 boots pass locally on the rebuilt kit.
  Remaining 8 .s not encoded as boot objects: start,
  window, switch, ap, timer, qemu_enforce, qemu_wire,
  qemu_pt_syscall (switch/ap/rings already have native
  shims; start/window/timer and qemu_enforce are the
  native-boot `as` remainder). `asm_encode.nirmal`
  also gains golden-proven user probe encoders.
- Physical surface in Nirmal: native backend now
  lowers volatile load/store i8/i32/i64 and fence
  (acquire/release/acq_rel/seq_cst, all mfence), plus
  address-of i64/i8/i1/ptr locals. Differential:
  hardware.nirmal and mmio-mock.nirmal flip from
  seed-reject to rebuilt-exit-42, named exactly in
  pure-kit-ci.sh (seven transition fixtures);
  ordered-fence/sync still both-reject (thread spawn
  surface), not claimed. `kernel/physmem.nirmal`
  gains the touch itself: raw volatile deref
  8/32/64 through an unsafe-cast address, checked
  wrappers failing closed outside [1 MiB, 128 MiB)
  or unaligned (all-ones sentinel on read), PTE
  write with fence, device-page register read/write
  with fence. Goldens run the raw touch on live
  local cells and every checked rejection; a positive
  checked touch needs a real mapped physical page and
  is QEMU/driver-conversion proof, not hosted proof.
  C drivers still own their call sites.
- C tests: queues/scheduler/map/frames/loader twins
  have no module declaration; adding one breaks the
  driver-library --export build (probed: emitter
  rejects), so their C tests stay until export naming
  supports modules. That is the exact blocker, named
  rather than worked around with a duplicate twin.
- Shell (8), Python (4), linker (3) unchanged with
  routes above. Local proof on the exact tree:
  pure-kit CI PASS (bootstrap gen2=gen3 byte-identical,
  library 63/63, differential mismatch 0), aggregate
  96/96, QEMU native smoke 30/30. CI on the PR head
  is the route proof; draft only, no merge.

## Slice B continued: rings driver, queues export route

Gate extra tests 33 -> 35 (rings_driver, queues),
aggregate 96 -> 98. Kernel code 135 -> 139 files,
673,241 -> 696,548 B; Nirmal 60 -> 64 files,
345,039 -> 365,960 B = 52.54% (was 51.25%). Foreign
kernel files still 75, deleted 0: `kernel/rings.c`
keeps the non-native smoke path as caller and
`kernel/queues_test.c` keeps the two-instance host
proof, so the deletion gate (parity + caller search
clean + QEMU proof) is not met for either yet.

- First C driver behind its twin using physmem:
  `kernel/rings_driver.nirmal` provides every GDT,
  IDT-gate, TSS and initial user-frame word behind
  the `driver_guest` decision twin, and
  `kernel/rings_boot.nirmal` (`rings_init`/`user_init`)
  writes them through the physmem volatile surface
  with the C refusals (interrupts enabled, TSS slot
  already populated, pid outside 1..2, null frame).
  The exact CPU boundary is one new shim object,
  `nirmal-native --write-rings-tables` (mode 20):
  GDT/IDT/TSS storage, entry-stub addresses, pushfq
  and lgdt/lidt/ltr/str. Native `kernel/user.sh`
  links the Nirmal driver + shim instead of compiling
  `kernel/rings.c`; the two QEMU process boots are
  the proof, and the positive checked physmem touch
  is now exercised in-guest by this driver.
- C-test export blocker, root cause and fix: adding
  a module to a queues-class twin needs qualified
  `--export module::name=alias` (emitter
  resolve_bindings, as qemu_wire used hosted), and
  the native backend `read_export` only accepted an
  internal `@f<id>` wrapper callee, rejecting the
  `@pub<hash>m<module-hash>` callee a module export
  emits. read_export now accepts both, publishing
  the public function itself under the export alias. `kernel/queues.nirmal` now
  declares `ਮੋਡੀਊਲ ਕਰਨਲਕਤਾਰ` with public functions,
  `kernel/migrate.sh` exports qualified names, and
  `kernel/queues_test.nirmal` mirrors the C oracle
  (boundaries, share, wraparound, 16x8192 randomized
  steps) for one instance. The same route applies to
  scheduler/map/frames/loader next; their C tests
  stay until each twin takes it and the golden covers
  the C cases.

Remaining named groups unchanged: start/window/timer
and qemu_enforce are the native `as` remainder
(qemu_wire/qemu_pt_syscall standalone shims), the
other C drivers (ap/console/files/guest/memory/
migrate/process/smp/tasks/volume + fuzz) behind
their twins using physmem, shell (8), Python (4) and
linker (3) replacements, and per-file deletion only
on parity + caller-clean + QEMU proof. QEMU proof
for this slice is pure-kit CI on the exact PR head
(`kernel/smoke.sh --native-boot` step, 30 boots);
no local repo execution, read/push via Parmtech
GitHub Remote.

## Slice B continued: memory driver, scheduler/frames module route

Gate extra tests 35 -> 38 (memory_driver, frames,
scheduler), aggregate 98 -> 101. Kernel code
139 -> 144 files, 696,548 -> 731,590 B; Nirmal
64 -> 69 files, 365,960 -> 397,692 B = 54.36%
(was 52.54%). Foreign kernel files still 75,
deleted 0: `kernel/memory.c` keeps the non-native
smoke path as caller, and the C tests keep their
forked/multi-mode host proofs, so the deletion gate
(parity + caller-clean + QEMU proof) is not met yet.

- Second C driver behind its twin using physmem:
  `kernel/memory_driver.nirmal` (window slot/PTE/
  ownership/drain-bitset decisions behind the
  driver_system twin) + `kernel/memory_boot.nirmal`
  (`memory_probe`/`bad_map_probe` seeding, draining,
  acquiring/protecting/releasing window mappings
  with generations through the physmem volatile
  surface, stale rejection and timer, exact serial
  result). Exact CPU boundary is one new shim
  object, `nirmal-native --write-memory-surface`
  (mode 21: COM1 serial port I/O, invlpg, window_pt
  address). Native `kernel/memory.sh` links the
  Nirmal driver + shim instead of compiling
  `kernel/memory.c`, so every K2+ native image
  (memory, badmap, scheduler, SMP, migration,
  process, console) boots through it; memory.c
  stays non-native. Driver objects localize their
  twin pub symbols (keep-global probe symbols only)
  so physmem/driver twins can link into one image
  more than once.
- Module route continued: `kernel/scheduler.nirmal`
  (`ਕਰਨਲਸਮਾਂਸਾਰਣੀ`) and `kernel/frames.nirmal`
  (`ਕਰਨਲਫਰੇਮ`) declare modules with public
  functions, boot exports are qualified, and
  `kernel/scheduler_test.nirmal` /
  `kernel/frames_test.nirmal` mirror the C oracles
  for one instance (weighted shares, sleep/wake,
  predictor, quota, exit, invalid; sparse offer,
  double release, drain/refill, 100000 randomized
  operations). scheduler_test.c/frames_test.c stay
  for forked empty/full/randomized-trial modes.
  map/loader still need a hosted extern-stub route
  (map_offer, loader_copy/fill) before their
  goldens can run hosted; named, not claimed.

Remaining named groups unchanged: start/window/timer
and qemu_enforce are the native `as` remainder
(qemu_wire/qemu_pt_syscall standalone shims), the
other C drivers (ap/console/files/guest/migrate/
process/smp/tasks/volume + fuzz) behind their
twins using physmem, shell (8), Python (4) and
linker (3) replacements, and per-file deletion only
on parity + caller-clean + QEMU proof. Local proof
on the exact tree: pure-kit CI PASS (bootstrap
gen2=gen3, library 63/63, differential 0),
aggregate 101/101, native smoke images all link;
QEMU proof is pure-kit CI on the exact PR head
(`kernel/smoke.sh --native-boot`, 30 boots).

## Slice B continued: nine drivers behind twins

Gate extra tests 38 -> 39 (driver_boot), aggregate
101 -> 102. Kernel code 144 -> 156 files,
731,590 -> 902,869 B; Nirmal 69 -> 81 files,
397,692 -> 552,728 B = 61.22% (was 54.36%).
Foreign kernel files still 75 (31 C, 17 headers,
12 asm, 8 shell, 4 Python, 3 linker), deleted 0.

- All nine named C drivers converted in the native
  path behind their twins using physmem:
  ap/console/files/guest/migrate/process/smp/tasks/
  volume (`kernel/*_boot.nirmal`), sharing
  `kernel/cpu_surface.nirmal` (ports/flags/IDT/CR/
  CPUID/MSR/fxsave/invlpg/pause/rdtsc/GS/exit, four
  64 KiB storage slots, serial, window PTE, gate
  install, task stacks) and pure layout module
  `kernel/driver_boot.nirmal` (hosted golden).
  Exact CPU boundary is five new shim objects:
  `--write-cpu-surface` (mode 22, 32 exports),
  `--write-embed-user` (23), `--write-embed-apps`
  (24), `--write-task-surface` (25),
  `--write-ap-symbols` (26, owns the `ap_online`
  BSS cell). Native shell paths link Nirmal driver
  objects (pub symbols renamed to the C ABI, rest
  localized) instead of compiling the C drivers;
  variant wrappers replace compile-time variants.
  files_test/shell_test host oracles link the native
  files object; volume_test stays the C oracle.
- Twin corrections proven by the oracles:
  driver_guest fault errors 5/7/4 (was shifted),
  files_store unsigned ordinal/length rejection,
  acpi twin buffer 1024 -> 4096. Wrapping sign
  extension is `~neg + 1` (checked u64 subtraction
  traps); native atomics are 32-bit, so the IPI
  shootdown cell carries the page number.
- Local exact-tree proof: pure-kit CI PASS
  (bootstrap byte-identical, library 63/63,
  differential 0), gate validator PASS (extra 39),
  aggregate 102/102, native smoke 30/30 QEMU boots
  (scheduler rr/weighted, SMP IPI, migration x4,
  process first=1/2, console RAM + disk
  save/reload/recover/verify/tree/refuse, enforce
  6/6). Exact-head CI recorded on the PR.

Delete gates (parity + caller-clean + QEMU): deleted
0, honestly. The nine C drivers (+ rings/memory)
have native parity and QEMU proof but the
non-native smoke path still compiles them, so they
are not caller-clean. start/window/timer and
qemu_enforce remain the native GNU `as` remainder
(a kernel-start shim needs multiboot-section and
weak-symbol support in the shim writer/linker);
qemu_wire/qemu_pt_syscall and guest asm remain
standalone boundaries. Shell 8 still drives the
harness, Python 4 still drives QEMU serial/image
checks/fixture writing (volume_image twin makes the
bytes; hosted binary write owed), linker 3 still
serves the non-native path and guest ELF links.
Next: retire the non-native path (owner decision),
kernel-start shim, harness route, then delete per
file only on parity + caller-clean + QEMU proof.

## Non-native retirement + kernel-start shim (2027-01-01, PR #566)

Owner 100% order executed in draft: `kernel/smoke.sh`
now requires `--native-boot KIT OUT` (no-arg exits 2);
the old compiler/emit-obj + GNU ld/objcopy O0/O2 matrix,
`--build-only`, host C map build and scheduler bench O2
block are removed, and the five sourced scripts keep
only native driver/shim paths. Kernel: 82/116 code
files, 557360/770318 bytes = 72.35% Nirmal (was
81/156, 61.22%); foreign 75 -> 34 (11 C, 7 headers,
8 shell, 4 Python, 3 asm, 1 linker). 41 files deleted
on parity + caller-clean + QEMU proof: 13 C drivers
(ap, console, files, guest, memory, map, loader,
migrate, process, rings, smp, tasks, app_io), 9 asm
(ap, calc, rings, shell, switch, user, start, window,
timer), 2 linker (shell.ld, user.ld), 11 headers
(context, guest, lapic, rings, utf8, acpi, mmio,
spinlock, ring, handle + volume_poll test only), and
6 C tests (acpi, mmio, spinlock, ring, handle,
volume_poll) whose exact Nirmal goldens run in the
gate extra set, plus fuzz_validators.c replaced by
kernel/fuzz_validators_test.nirmal (xorshift64
corruption invariant, 20000 rounds; gate extra
39 -> 40, aggregate 102 -> 103).

Kernel-start shim: `nirmal-native` modes 27-34
(--write-kernel-start[-trap|-memory|-badmap|-sched|
-smp|-user|-console]) emit the boot object with a
.multiboot section (magic 0x1badb002, flags 3, valid
checksum), .text.boot/.rodata/.bss layout matching the
retired GNU asm, and one weak undefined ap_stack_guard
import. All eight variants were byte-identical to the
retired start.s/window.s/timer.s objects in
.text.boot, .rodata and .multiboot before deletion;
multiboot_test.py now records the shim layout/export/
weak checks. Proof on this tree: pure-kit CI PASS
(bootstrap byte-identical, library 63/63, differential
mismatch 0), gate validator PASS (extra 40), aggregate
103/103, native smoke 30/30 QEMU boots.

Remaining 34, honestly: qemu_enforce.s (715-line
enforcement shim, still GNU as; writer now supports
abs32/section/weak, translation or byte-table owed),
qemu_wire/qemu_pt_syscall asm+shell + layout.ld
(standalone old-compiler proofs, native conversion
owed), 6 harness shell scripts (hosted Nirmal driver
needs subprocess/file/timeout surface), 4 Python
(console/multiboot serial+ELF checks, terminal,
volume_init hosted binary write), C host oracles with
no Nirmal golden yet (map/loader/files/frames/
scheduler/queues/shell/volume tests + files/loader/
map/queues/shell/volume/volume_poll headers), and
shell.c/shell.h guest syscall adapter +
shell_confirmation_test.c. Not 100% yet; no file above
was deleted without its parity proof.

## Slice B continued: C oracle goldens (frames/queues/scheduler/files)

Gate extra tests 40 -> 47 (frames_empty, frames_full,
files_cases, scheduler_empty, scheduler_random,
scheduler_rr, scheduler_sleep). Deleted 5 foreign files
on parity + caller-clean + QEMU proof: frames_test.c,
queues_test.c, scheduler_test.c, files_test.c and
queues.h (its only includer was queues_test.c). The
harness no longer compiles those C oracles; symbol and
link checks plus the QEMU boots exercise the same
objects, and two-instance queue isolation is the
migration boots. Foreign kernel files 34 -> 29.
Remaining: qemu_enforce/wire/pt asm+shell, layout.ld,
harness shell, Python 4, map/loader/shell/volume C
oracles + headers, shell.c adapter. Not 100% yet.

## Slice B continued: map/loader C oracle goldens

`kernel/map.nirmal` is now module `ਕਰਨਲਨਕਸ਼ਾ`: pure decoder
records offered frames (`ਪੇਸ਼ਫਰੇਮ`), boot caller offers each
and fails closed. `kernel/loader.nirmal` is now module
`ਕਰਨਲਲੋਡਰ`: ELF validation mirrors guest-elf, copy/zero are
byte loops, no native-memory shim. Goldens
`kernel/map_test.nirmal` + `kernel/loader_test.nirmal`
mirror the retired C oracles (offer-failure is caller-side;
real guest ELFs proven by QEMU process/console boots).
Gate extra 47->49. Deleted: `map_test.c`, `loader_test.c`,
`map.h`, `loader.h`. Foreign 29->25. Not 100% yet:
shell adapter/tests, volume oracle, qemu_enforce/wire/pt
asm, layout.ld, harness shell + Python remain.

## Slice C: shell adapter goldens

`kernel/shell_core.nirmal` (action loop) +
`kernel/shell_adapter.nirmal` (guest int80 driver via
guest-console shim) replace `shell.c`; vocabulary is
module `ਸ਼ਬਦਾਵਲੀ`. `kernel/shell_test.nirmal` mirrors
shell_test.c transcript scripts + 13 confirmation
cases. Gate extra 49->50. Deleted: `shell.c`,
`shell_test.c`, `shell_confirmation_test.c`, `shell.h`;
shell-confirmation workflow retired (aggregate golden
is the proof). Foreign 25->21.

## Final: foreign 16 -> 0 (kernel 100% Nirmal code)

The last 16 foreign kernel code files are deleted on this proof:
assembly 3 (`qemu_enforce.s`, `qemu_wire.s`, `qemu_pt_syscall.s`),
shell 8 (`console.sh`, `memory.sh`, `migrate.sh`,
`qemu_pt_syscall.sh`, `qemu_wire.sh`, `scheduler.sh`, `smoke.sh`,
`user.sh`), Python 4 (`console_test.py`, `multiboot_test.py`,
`terminal.py`, `volume_init.py`), linker 1 (`layout.ld`).
Kernel code files: 97 Nirmal / 97 total (44 `.md` docs excluded);
foreign 0. Gate extra stays 51 (no new gate test files; shim and
layout checks run inside `kernel-smoke`).

Replacements, all Nirmal:

- Shim writers in `compiler/native/kernel-shims-x86-64.nirmal`
  (native modes 35/36/37) emit the enforce/wire/pt boot objects
  byte-for-byte (code, rodata, bss size, exports, imports,
  relocations); the enforce ELF64 and Multiboot32 images are
  byte-identical to the GNU-assembled baseline.
- Driver commands in the installed `nirmal-self`:
  `kernel-smoke KIT OUT` (builds all images, Multiboot/layout/
  guest/link/embed/shim checks, 32 QEMU boots: the previous 30
  plus wire and page-table syscall), `kernel-wire`/`kernel-pt`
  (timed repeats, median), `kernel-terminal` (RAM/`--new`/`--disk`
  console), `kernel-volume-init` (exclusive 1 MiB volume).
  Host primitives live in `compiler/native/driver-files-linux.nirmal`;
  kernel policy in `compiler/selfhost/compiler.nirmal`. The native
  backend now accepts text arguments to external functions
  (descriptor ABI), which the driver policy uses.
- `layout.ld` is replaced by the native kernel linker
  (`--kernel64`/`--multiboot32`), already the CI path; layout
  equivalence is checked for all 17 images in `kernel-smoke`.

Pure-kit CI now runs `nirmal-self kernel-smoke` instead of
`bash kernel/smoke.sh --native-boot`. No check was weakened:
console 8/8, enforce 6/6, wire/pt exact serial, Multiboot
rejections, guest layout, link reproducibility/rejections and
embedded-guest RX checks all run in the driver command.
