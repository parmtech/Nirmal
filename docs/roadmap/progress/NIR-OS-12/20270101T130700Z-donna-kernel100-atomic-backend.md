# NIR-OS-12 kernel 100% slice B continued: backend atomics

Draft only, stacked on PR #566 head 748f52e. No merge,
publish, spend or flash. Overall INCOMPLETE.

- Native backend i32 atomicrmw (add/sub/xchg/and/or/
  xor/nand/min/max/umin/umax), variable strong/weak
  CAS, all emitter orderings; lock xadd / xchg / lock
  cmpxchg loop encodings.
- Spinlock lock-free fetch-add/CAS (guard removed);
  ring head/tail atomic i32 with C ordering.
- physmem decision surface; asm encoder byte-identical
  for calc.s/shell.s entry stubs.
- Gate extra 27 -> 30; differential new-capability
  transition named for the five atomic fixtures.
- Foreign kernel files 75, deleted 0 (callers remain).
- Proof: pure-kit CI on exact head (bootstrap fixed
  point, library, extra, differential, QEMU native
  boot). No local repo execution claimed.
