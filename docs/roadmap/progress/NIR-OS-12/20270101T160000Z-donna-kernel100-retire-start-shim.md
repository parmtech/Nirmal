# NIR-OS-12 kernel 100%: non-native retirement + kernel-start shim

Draft PR #566 continuation (owner 100% order). Retired
the non-native boot path (smoke.sh native-only), added
nirmal-native kernel-start shim modes 27-34 with
Multiboot section + weak ap_stack_guard (8 variants
byte-identical to retired start/window/timer asm),
converted fuzz_validators.c to a Nirmal golden (gate
extra 39 -> 40), and deleted 41 foreign kernel files
on parity + caller-clean + QEMU proof.

Kernel: 82/116 code files, 557360/770318 bytes =
72.35% Nirmal (was 61.22%); foreign 75 -> 34.
Proof: pure-kit CI PASS (library 63/63, differential
0, bootstrap byte-identical), gate validator PASS
(extra 40), aggregate 103/103, QEMU native smoke
30/30. Remaining: qemu_enforce/wire/pt asm, layout.ld,
harness shell 6, Python 4, C host oracles + shell.c
adapter (see kernel/KERNEL-100-BOUNDARY.md). Draft
only, not merged, not 100% yet.
