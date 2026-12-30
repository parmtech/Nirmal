# x86-64 GDT descriptor builder/validator (NIR-OS-01 slice)

`gdt.nirmal` (module `ਜੀਡੀਟੀ`) is the pure, allocation-free Nirmal
builder for a 16-slot x86-64 Global Descriptor Table. Today the
kernel hardcodes the whole table in C (`kernel/rings.c`: null,
kernel code/data selectors `0x08`/`0x10`, user code/data
`0x1b`/`0x23`, TSS `0x28`) and hand-packs the 16-byte TSS
descriptor; this component produces bit-identical words from
checked inputs, with exact decode and structural validation. It
is the selector source the IDT gate builder (PR #451) assumes
(selector 8 = slot 1, kernel code).

Long mode only, by design: flat code/data (base 0, limit
`0xfffff`, G=1; code L=1/D=0, data D=1/L=0) at DPL 0 or 3 only
— DPL 1/2 are refused, this kernel has two rings — and the
available 64-bit TSS descriptor (type 9, two slots, limit at
least 103 covering the 104-byte TSS). No 32-bit, conforming,
call-gate or LDT descriptors. Slot 0 is the null descriptor and
can never be installed. Installing over a TSS high half, or a
TSS whose high half would overwrite a live slot, is refused;
replacing a TSS with code/data clears its high half. Invalid
input returns `ਝੂਠ`/`-1` and never partially writes or
overwrites a live slot. `ਜਾਂਚ` re-validates a stored slot
(exact flat form, DPL, canonical nonzero TSS base, reserved
bits zero); an empty non-null slot is not valid.

Not included, by design: `lgdt`, segment reload, `ltr`, TSS
contents. Build the table before `lgdt`, as `rings.c` does;
plain cells, not atomics, caller serializes. Wiring this
builder into `rings.c` (replacing the hardcoded array, QEMU
boot proof) is the next slice; no kernel image changes here.

Example: `ਵਰਣਨਲਗਾਓ(1, 1, 0)` installs kernel code
(`0x00af9a000000ffff`, selector `ਚੋਣਕਰਤਾ(1, 0)` = 8);
`ਟੀਐਸਐਸਲਗਾਓ(5, tss_base, 103)` installs the TSS at selector
`0x28`; `ਸਾਰਣੀਸੀਮਾ(7)` = 55 is the GDTR limit `rings.c` uses.

Test: `gdt_test.nirmal` exits 42 only if exact descriptor words
(bit-identical to `rings.c`, including the high-canonical TSS),
selectors, GDTR limit, decode round-trip, invalid-input
rejection without overwrite, TSS overlap rules and clear are
all exact:

```sh
nirmal build lib/freestanding/gdt.nirmal \
  lib/freestanding/gdt_test.nirmal --single-core -O0 -o /tmp/t
/tmp/t; echo $?   # 42; same at -O2
nirmal emit-obj lib/freestanding/gdt.nirmal --single-core -O2 \
  -o /tmp/gdt.o   # nm -u: 0 undefined symbols
```

Measured 2026-12-30 (stage0, main `169f4ed`, shared-CPU Linux
VM): exit 42 at -O0 and -O2; object text 1914 B, bss 128 B
(the 16-slot table), 0 undefined symbols. Benchmark
(`gdt_bench.nirmal` vs `gdt_bench.c`, same install+validate+
decode loop, 20M ops, checksum-matched exit 84, median of 5):
Nirmal 93.3 ms = 4.67 ns/op, C -O2 101.5 ms = 5.07 ns/op.
Shared/contended VM, so this is parity-class evidence with a
lower Nirmal median this run, not a fastest claim.
