# Kernel 100 slice B continued: nine C drivers behind twins

Base: PR #566 head 23813cd (kernel 54.36% Nirmal code
bytes, foreign 75, deleted 0, QEMU native smoke
30/30, aggregate 101, gate extra 38). Draft only;
no merge, publish, spend or flash. Blueprint frozen;
append-only.

## Done

- All nine named C drivers converted in the native
  path behind their twins using physmem:
  ap/console/files/guest/migrate/process/smp/tasks/
  volume (`kernel/*_boot.nirmal`), plus shared
  `kernel/cpu_surface.nirmal` (ports, flags, IDT,
  CR2/CR3, CPUID, MSR, fxsave, invlpg, pause, rdtsc,
  GS per-CPU, QEMU exit, four 64 KiB storage slots,
  serial, window PTE, gate install, task stacks) and
  pure layout module `kernel/driver_boot.nirmal` with
  hosted golden `kernel/driver_boot_test.nirmal`.
  Exact CPU boundary is five new shim objects:
  `--write-cpu-surface` (mode 22, 32 exports),
  `--write-embed-user` (23), `--write-embed-apps`
  (24), `--write-task-surface` (25) and
  `--write-ap-symbols` (26, owns the `ap_online` BSS
  cell the AP trampoline publishes). Native shell
  paths link the Nirmal driver objects (pub symbols
  objcopy-renamed to the C ABI, rest localized)
  instead of compiling the C drivers; variant
  wrappers replace compile-time variants
  (process first=1/2, console ram/disk, tasks
  rr/weighted, migrate first-cpu 0/1).
- Hosted oracles now link Nirmal objects where the
  boundary allows: files_test + shell_test link the
  native files object (PASS). volume_test stays the
  C oracle (scripted test I/O); not claimed.
- Twin corrections proven by QEMU/host oracles:
  driver_guest fault error table (5/7/4, was shifted),
  files_store unsigned ordinal/length rejection,
  acpi twin buffer 1024 -> 4096 for full RSDT/MADT
  table copies. Wrapping sign extension uses
  `~neg + 1` (checked u64 subtraction traps).

## Counts and proof

Kernel code 144 -> 156 files, 731,590 -> 902,869 B;
Nirmal 69 -> 81 files, 397,692 -> 552,728 B =
61.22% (was 54.36%). Foreign kernel files still 75
(31 C, 17 headers, 12 asm, 8 shell, 4 Python,
3 linker), deleted 0. Gate extra 38 -> 39,
aggregate 101 -> 102.
Local exact tree: pure-kit CI PASS (bootstrap
byte-identical, library 63/63, differential 0),
gate validator PASS (extra 39), aggregate 102/102,
native smoke 30/30 QEMU boots (memory, badmap,
rr/weighted scheduler, SMP IPI shootdown, migration
x4, process first=1/2, console RAM + disk
save/reload/recover/verify/tree/refuse, boot, trap,
isolation, enforce 6/6). Exact-head CI proof is
recorded on the PR after push.

## Remaining, named (delete gates)

Deleted 0 is the honest result: every foreign file
still has a live caller. Per-group gate state
(parity / caller-clean / QEMU):

- C drivers ap/console/files/guest/migrate/process/
  smp/tasks/volume (+ rings/memory earlier): native
  parity + QEMU proven; caller NOT clean — the
  non-native smoke path still compiles the C files.
  Delete only when the non-native path retires.
- Other C + headers (fuzz, loader/map/frames/queues/
  scheduler host tests, etc.): hosted oracles and
  non-native callers remain.
- start/window/timer + qemu_enforce: still assembled
  with GNU `as` in native images (Multiboot entry,
  W^X identity map, window IDT, timer gate). A
  `--write-kernel-start` shim needs multiboot-section
  and weak-symbol support in the shim writer/linker;
  not claimed. qemu_wire/qemu_pt_syscall + ap/rings/
  switch/user/shell/calc asm: standalone/guest
  boundaries remain.
- Shell 8: harness itself; native path already
  avoids GNU ld via nirmal-link, but the scripts
  still drive builds/boots. Python 4: console_test
  drives QEMU serial, multiboot_test checks images,
  volume_init writes the fixture image (volume_image
  twin produces the bytes; hosted binary file write
  still owed), terminal.py interactive. Linker 3:
  layout/shell/user scripts still used by the
  non-native path and guest ELF links.
- Next: retire non-native path (owner decision),
  kernel-start shim, shell/Python harness route,
  then per-file deletion on parity + caller-clean +
  QEMU proof.
