# random — freestanding deterministic PRNG (NIR-LIB-01)

Module `ਬੇਤਰਤੀਬ`. xorshift64 (13/7/17), period 2^64-1 for
nonzero state. **Not cryptographic, not entropy**: seed from
a real entropy source for unpredictability; never use for
keys/tokens/security decisions.

- Seed (0 remapped to a fixed nonzero constant), state
  save/restore, next u64/u32-range/byte/bool.
- Uniform `[0, bound)` by rejection sampling (no modulo
  bias); bound 0 explicit 0 without advancing state.
- Uniform signed `[lo, hi]` inclusive incl. full i64 span;
  lo > hi explicit lo without advancing state.
- Single-instance state (hi/lo cells), plain cells not
  atomic: caller synchronizes. Unseeded first call is
  defined and deterministic (predictable) — seed explicitly.

Test `random_test.nirmal`: exact seed-1 vectors + bounds,
exit 42 only if exact. Spellings PROPOSED.
