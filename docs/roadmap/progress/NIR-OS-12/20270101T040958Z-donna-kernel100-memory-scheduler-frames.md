# Kernel 100 slice B continued: memory driver + scheduler/frames

Base: PR #566 head e90a8ae (kernel 52.54% Nirmal code
bytes, foreign 75, deleted 0, QEMU native smoke
30/30, aggregate 98). Draft only; no merge, publish,
spend or flash. Blueprint frozen; append-only.

## Done

- Second C driver behind its twin using physmem:
  `kernel/memory_driver.nirmal` decisions +
  `kernel/memory_boot.nirmal` probe (seed, drain
  uniqueness, window acquire/protect/release with
  generations, stale rejection, timer, exact serial
  result). Exact CPU boundary is the new
  `nirmal-native --write-memory-surface` shim
  (mode 21: COM1 serial, invlpg, window_pt address).
  Native memory.sh links driver + shim instead of
  compiling memory.c; every K2+ native image boots
  through it. memory.c stays non-native, deleted 0.
- Scheduler/frames module route: modules + public
  functions, qualified boot exports, Nirmal goldens
  mirroring the C oracles for one instance. C tests
  stay for forked modes. map/loader hosted
  extern-stub route still owed, named.

## Counts and proof

Kernel code 144 files / 731,590 B, Nirmal 69 /
397,692 B = 54.36% (was 52.54%), foreign 75,
deleted 0, gate extra 38, aggregate 101.
Local exact tree: pure-kit PASS (gen2=gen3,
library 63/63, differential 0), aggregate 101/101,
native smoke images all link. QEMU proof is
pure-kit CI on the exact PR head (30 boots).

## Remaining, named

start/window/timer + qemu_enforce native `as`
remainder, qemu_wire/qemu_pt_syscall standalone
shims, other C drivers behind twins using physmem,
shell 8, Python 4, linker 3, map/loader hosted
extern-stub route, then deletion per file only on
parity + caller-clean + QEMU proof.
