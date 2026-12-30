# x86-64 IDT gate builder/validator (NIR-OS-01 slice)

`idt_gate.nirmal` (module `ਆਈਡੀਟੀਦਰਵਾਜ਼ਾ`) is the pure, allocation-free
Nirmal builder for 256 x86-64 interrupt/trap gate descriptors
(16 bytes each, two `ਪੂਰਨ੬੪` words). Today the kernel hardcodes the
attr halfword `0x8e00` in C/asm (`kernel/context.h`, `kernel/rings.c`,
`kernel/start.s`, `kernel/ap.c`); this component encodes the same
gate from checked inputs and adds what the hardcoded form cannot
express: IST index (0–7), DPL (0–3), trap gates (type 15) as well as
interrupt gates (type 14), exact decode, and structural validation.

Fail-closed rules: vector 0–255; handler nonzero and canonical
(bits 63:47 all equal); selector a nonzero GDT selector (RPL=0,
TI=0, e.g. kernel code `8`); IST/DPL/kind in range. Invalid input
returns `ਝੂਠ`/`-1` and never partially writes or overwrites a gate.
`ਦਰਵਾਜ਼ਾਜਾਂਚ` re-validates a stored gate (present, type, reserved/zero
bits, selector, canonical handler); a cleared gate is not valid.

Not included, by design: `lidt`, IRQ masking, handler stubs. Install
is not an atomic live-gate swap — build the table before `lidt` or
mask interrupts, as the existing kernel entry code does. Wiring this
builder into `rings.c`/`tasks.c`/`migrate.c` is the next slice
(NIR-OS-03 interrupt entry); no kernel image changes in this PR.

Example: `ਦਰਵਾਜ਼ਾਲਗਾਓ(32, handler, 8, 0, 0, 14)` installs the kernel
default interrupt gate (attr `0x8e`, the byte in today's `0x8e00`).

Test: `idt_gate_test.nirmal` exits 42 only if exact descriptor words
(kernel-default and high-canonical trap/DPL3/IST2), decode
round-trip, invalid-input rejection without overwrite, and clear are
all exact:

```sh
nirmal build lib/freestanding/idt_gate.nirmal \
  lib/freestanding/idt_gate_test.nirmal --single-core -O0 -o /tmp/t
/tmp/t; echo $?   # 42; same at -O2
nirmal emit-obj lib/freestanding/idt_gate.nirmal --single-core -O2 \
  -o /tmp/idt_gate.o   # nm -u: 0 undefined symbols
```

Measured 2026-12-30 (stage0, main `169f4ed`): exit 42 at -O0 and
-O2; object text 875 B, bss 4096 B (the 256-gate table), 0 undefined
symbols. Pure native kit diagnostic: `nirmal-self build --native`
rejects this program ("native backend does not support this IR") —
recorded, not claimed; stage0 is the evidence path for this slice.
