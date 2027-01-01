# Kernel 100 slice B continued: user boot object + volatile surface

Base: PR #566 head e589b39 (kernel 50.27% Nirmal code
bytes, foreign 75, deleted 0, aggregate 96, CI success).
Draft only; no merge, publish, spend or flash.
Blueprint frozen; append-only progress.

## Done

- `nirmal-native --write-user-start` emits the ring-3
  user entry byte-identical to `kernel/user.s` (917 B,
  probes 0x300..0x390, PLT32 to nirmal_export_user_byte);
  native `kernel/user.sh` uses it in the boot image.
  `kernel/user.s` stays for the non-native path, so
  foreign stays 75 and deleted stays 0, named honestly.
- Native backend: volatile load/store i8/i32/i64,
  fence acquire/release/acq_rel/seq_cst as mfence,
  address-of i64/i8/i1/ptr locals. hardware and
  mmio-mock fixtures flip seed-reject to exit 42,
  named in the pure-kit differential transition list.
- `kernel/physmem.nirmal`: raw volatile deref 8/32/64,
  checked fail-closed wrappers, PTE write + fence,
  device register read/write + fence. Goldens in
  physmem_test (raw touch on live cells, all checked
  rejections); positive checked touch is owed QEMU
  driver-conversion proof, not claimed hosted.
- `kernel/asm_encode.nirmal`: user fault-probe
  encoders with exact goldens.

## Counts and proof

Kernel code 135 files / 673,241 B, Nirmal 60 /
345,039 B = 51.25% (was 50.27%), foreign 75,
deleted 0, gate extra 33, aggregate 96/96.
Local on exact tree: pure-kit CI PASS (gen2=gen3
byte-identical, library 63/63, differential
mismatch 0), aggregate 96/96, QEMU native smoke
30/30 boots, user object cmp-identical to user.s.
CI on the PR head is the route proof.

## Remaining, named

8 .s boot objects (start/window/timer/qemu_enforce
are the native `as` remainder; qemu_wire/pt standalone;
switch/ap/rings shimmed already), C drivers behind
decision twins using the physmem surface, shell 8,
Python 4, linker 3, C tests (module/export naming
blocker probed for queues-class twins), then deletion
per file only on parity + caller-clean + QEMU proof.
