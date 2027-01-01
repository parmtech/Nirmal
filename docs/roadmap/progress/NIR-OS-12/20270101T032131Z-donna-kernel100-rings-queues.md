# Kernel 100 slice B continued: rings driver + queues export

Base: PR #566 head 44e7a27 (kernel 51.25% Nirmal code
bytes, foreign 75, deleted 0, QEMU native smoke
30/30, aggregate 96). Draft only; no merge, publish,
spend or flash. Blueprint frozen; append-only.

## Done

- First C driver behind its twin using physmem:
  `kernel/rings_driver.nirmal` (GDT/IDT-gate/TSS/
  user-frame words behind the driver_guest twin) +
  `kernel/rings_boot.nirmal` (`rings_init`/`user_init`
  writing through the physmem volatile surface, C
  refusals kept). Exact CPU boundary is the new
  `nirmal-native --write-rings-tables` shim (mode 20:
  table storage, entry addresses, pushfq,
  lgdt/lidt/ltr/str). Native `kernel/user.sh` links
  driver + shim instead of compiling `kernel/rings.c`;
  rings.c stays for the non-native path, deleted 0.
- C-test export blocker fixed: module twins need
  qualified `--export module::name=alias`, and the
  native backend read_export now accepts the
  `@pub<hash>m<module-hash>` wrapper callee, not
  only internal `@f<id>`.
  `kernel/queues.nirmal` declares its module with
  public functions, `kernel/migrate.sh` exports
  qualified names, `kernel/queues_test.nirmal`
  mirrors the C oracle for one instance (boundaries,
  share, wraparound, 16x8192 randomized steps).
  queues_test.c stays for two-instance isolation.

## Counts and proof

Kernel code 139 files / 695,622 B, Nirmal 64 /
365,960 B = 52.61% (was 51.25%), foreign 75,
deleted 0, gate extra 35, aggregate 98.
Proof route is pure-kit CI on the exact PR head
(bootstrap fixed point, library 63/63, aggregate,
QEMU native smoke 30 boots incl. the two process
boots through the Nirmal rings driver). No local
repo execution; read/push via Parmtech GitHub Remote.

## Remaining, named

start/window/timer + qemu_enforce native `as`
remainder, qemu_wire/qemu_pt_syscall standalone
shims, other C drivers behind twins using physmem,
shell 8, Python 4, linker 3, scheduler/map/frames/
loader module+qualified-export route, then deletion
per file only on parity + caller-clean + QEMU proof.
