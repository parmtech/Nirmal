# lib/core — slice 1 (Phase 3/4 start)

`lib/core/core.nirmal`, module `ਕੋਰ`, freestanding: no
allocation, no hosted IO, fixed storage only. Spellings
PROPOSED. Sach: `STATUS.md`.

## Owned text + concat

Single owned buffer (4096 bytes, like C13 collections'
single-instance limit): `ਲਿਖਤਸਾਫ਼`, `ਲਿਖਤਜੋੜੋ(s) -> ਤਰਕ`
(append/concat, all-or-nothing — overflow returns `ਝੂਠ` and
leaves the buffer unchanged), `ਲਿਖਤਲੰਬਾਈ`, `ਲਿਖਤਬਾਈਟ(i)`
(-1 out of range), `ਲਿਖਤਬਰਾਬਰ(s)`.
Multi-instance heap owned text needs the text/aggregate
ownership design (a text view cannot yet be built from an
allocated raw pointer in safe code); that is recorded future
work, not silently assumed.

## Number format / parse

`ਸੰਖਿਆਲਿਖਤ(n) -> ਤਰਕ` formats decimal into the owned buffer
(including `ਪੂਰਨ੩੨` minimum). `ਸੰਖਿਆਠੀਕ(s) -> ਤਰਕ` +
`ਸੰਖਿਆਮੁੱਲ(s) -> ਪੂਰਨ੩੨` parse optional `-` then ASCII or
Gurmukhi digits (੦-੯) only; empty, sign-only, spaces, `+`,
trailing junk and overflow are invalid — never wrapped,
never a guessed sentinel.

## Sort / search

Bounded list (1024): `ਕੋਰਸੂਚੀਸਾਫ਼/ਕੋਰਸੂਚੀਪਾਓ/ਕੋਰਸੂਚੀਗਿਣਤੀ/
ਕੋਰਸੂਚੀਲਓ`, `ਕ੍ਰਮਬੱਧਕਰੋ` stable insertion sort ascending,
`ਦੋਹਰਾਲੱਭੋ` binary search (sorted list required, -1 absent),
`ਰੇਖਾਲੱਭੋ` linear search.

## Math / hash

`ਕੋਰਨਿਰਪੇਖ` (minimum returns -1 explicitly), `ਕੋਰਘਾਤ`
(negative exponent returns 0; overflow traps like all checked
arithmetic), `ਕੋਰਜੜ੍ਹ` floor sqrt (negative -> -1),
`ਕੋਰਭਾਗਸ਼ੇਸ਼` gcd, `ਕੋਰਹੈਸ਼` djb2-style folded non-negative
(deterministic, unseeded — not a security hash, no HashDoS
claim).

## Evidence

- `lib/core/core_test.nirmal` acceptance incl. invalid-input
  negative cases, exit 42 at -O0/-O2 in CI (native.rs
  `lib_core_slice1_exit_42`).
- `benchmarks/core_bench.py` run in CI: sort-1024 ×200 +
  binary search, median/min seconds printed in the log.
  No speed claim without those numbers.
- Differential parity: lib/core is ordinary Nirmal source;
  stage0 build is the CI evidence in this slice. Selfhost
  emitter compilation of lib/core is not yet claimed.
