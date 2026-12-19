# Freestanding mode (Phase 3)

Status: supported subset, spellings PROPOSED. Sach: `STATUS.md`.

## Rules

- No libc/hosted IO is required by freestanding code: fixed
  storage, volatile MMIO (`ਅਸਥਿਰਪੜ੍ਹੋ/ਲਿਖੋ`), atomics with named
  orders, fences, register read, DMA ownership token, spinlock
  (`ਤਾਲਾਬੰਦੋ/ਤਾਲਾਕੋਸ਼ਿਸ਼/ਤਾਲਾਖੋਲ੍ਹੋ`, docs/LOCK-INTERRUPT.md) and
  constrained inline assembly below are the hardware surface.
  Hosted builtins (`ਪੜ੍ਹੋ/ਲਿਖੋ/ਫਾਈਲ*/ਦਲੀਲ*`) are hosted-runtime
  services; interrupt context rejects them statically.
- Explicit entry point: the caller names the entry
  (`--entry`); interrupt handlers (`ਰੁਕਾਵਟ ਕੰਮ`, alias `ਵਿਘਨ`)
  use the distinct x86-64 `x86_intrcc` ABI, take no arguments,
  return ਖਾਲੀ, and cannot be called through the ordinary ABI.
- Allocation is explicit (`ਯਾਦਵੰਡ`/`ਯਾਦਛੱਡੋ`, failure is the
  explicit ਕੁਝਨਹੀਂ variant); freestanding library code in
  `lib/core` and `lib/freestanding` allocates nothing.
- Panic/trap: checked arithmetic, bounds and conversion
  failures trap (no unwinding); a kernel supplies its own trap
  entry. A user panic-handler hook is not yet a language
  feature and is not claimed.

## Constrained inline assembly

`ਅਸੈਂਬਲੀ("template")` (alias `ਅਸੈਂਬਲੀਕਰੋ`), ਅਸੁਰੱਖਿਅਤ only.
The template is a static text literal from an allowlist with a
fixed typed signature per template; arbitrary templates,
constraints, operands or registers are rejected statically,
never guessed:

| template | result | notes |
|---|---|---|
| `pause` | ਖਾਲੀ | spin hint, no memory clobber |
| `mfence`/`lfence`/`sfence` | ਖਾਲੀ | memory clobber |
| `cli`/`sti`/`hlt` | ਖਾਲੀ | privileged (ring 0), memory clobber |
| `rdtsc` | ਕੁਦਰਤੀ੬੪ | edx:eax combined, typed output |

All forms lower to LLVM `asm sideeffect`. Inline assembly is
rejected in interrupt context in this subset (use
`ਘੁੰਮਸੰਕੇਤ`, atomics and try-lock there). New templates are
added only by a compiler change with checker, stage0,
selfhost-emitter parity and tests together. Naked functions
are not yet supported and are not claimed; interrupt entry is
the `ਰੁਕਾਵਟ` ABI above.

Evidence: `compiler/tests/fixtures/inline-asm.nirmal` exit 42
at -O0/-O2 (pause/fences/rdtsc, differential parity);
`lib/freestanding/privileged.nirmal` IR/object evidence for
cli/sti/hlt + `x86_intrcc` (never run hosted); checker
negative tests (unknown template, non-literal, outside
ਅਸੁਰੱਖਿਅਤ, interrupt context).

## Per-CPU data

`lib/freestanding/percpu.nirmal` (module `ਪ੍ਰਤੀਸੀਪੀਯੂ`): 64 CPUs
x 8 ਪੂਰਨ੩੨ slots in fixed storage. Each CPU owns its row; the
kernel entry/interrupt rules must ensure only the owning CPU
touches its row (or synchronize externally) — cells are plain,
not atomics. Invalid cpu/slot returns explicit ਝੂਠ, never a
guessed row. The QEMU kernel's GS-based per-CPU blocks
(`kernel/ap.c`) remain the platform mechanism; this library is
the portable slot discipline above it.
Evidence: `percpu_test.nirmal` exit 42 at -O0/-O2 (row
isolation, invalid cpu/slot rejects).

## QEMU acceptance

CI runs the kernel acceptance suite on every compiler change:
48 QEMU boots (shell, storage, isolation, scheduling, IPI/TLB
shootdown, per-CPU GS) in the `test` job, plus the
debug-compiler O0/O2 rerun and native-compiled payload boot in
`differential`. Timer interrupt, scheduler tick, MMIO probe,
allocator and panic/trap paths are exercised by those boots
and the hosted fixtures; a named per-item acceptance tally
beyond the 48-boot count is not claimed.
