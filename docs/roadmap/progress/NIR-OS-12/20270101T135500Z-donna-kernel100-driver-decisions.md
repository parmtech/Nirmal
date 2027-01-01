# NIR-OS-12 kernel 100% slice B continued: driver decisions

Draft PR #566 only; no merge, publish, spend or flash.
Gate extra 30 -> 33. Kernel Nirmal 47.32% -> 50.27%
of kernel code bytes (60/135 files, 331,496/659,445 B).
Foreign kernel files 75, deleted 0: C drivers still own
CPU/port/MMIO surfaces and callers; deletion gate
(parity + caller clean + QEMU boot-image replacement)
not met for any file.

- driver_guest: guest/process/rings decisions.
- driver_volume: volume transfer/header/CRC/mount.
- driver_system: tasks/migrate/smp/ap/console/memory.
- asm_encode: rings.s trap stubs + kernel_fault exact
  bytes; user_enter/from_user and 9 other .s remain.

Proof: pure-kit CI on the exact PR head only. No local
repo execution; GitHub read/push via Parmtech Remote.
