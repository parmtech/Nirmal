# Bitwise + integer/math primitives (NIR-LIB-01)

`bits.nirmal`, module `ਬਿੱਟ`: allocation-free freestanding
primitives. No globals, no hosted IO, no allocator; every
function is pure and O(1) (loops bounded by 64), so it is
usable from kernel/interrupt-adjacent code that supplies its
own synchronization for any shared state it touches. Width is
in every name (`੬੪`); spellings PROPOSED. This complements
`lib/core` math (`ਕੋਰਨਿਰਪੇਖ/ਕੋਰਘਾਤ/ਕੋਰਜੜ੍ਹ/ਕੋਰਭਾਗਸ਼ੇਸ਼`, ਪੂਰਨ੩੨),
it does not replace it.

Every function is total: invalid input gives the documented
explicit result, never a trap, wrap or guessed value.

## Bitwise (`ਕੁਦਰਤੀ੬੪`)

- `ਬਿੱਟਗਿਣਤੀ੬੪(x)` population count 0..64 (SWAR).
- `ਮੋਹਰੀਸਿਫ਼ਰ੬੪(x)` / `ਪਿਛਲੇਸਿਫ਼ਰ੬੪(x)` leading/trailing zero
  count 0..64; both give 64 for 0.
- `ਖੱਬੇਘੁਮਾਓ੬੪(x, r)` / `ਸੱਜੇਘੁਮਾਓ੬੪(x, r)` rotate; `r` is
  taken modulo 64, so negative/large counts are defined.
- `ਬਿੱਟਉਲਟਾਓ੬੪(x)` bit reversal, `ਬਾਈਟਉਲਟਾਓ੬੪(x)` byte-order
  (endian) reversal; both are their own inverse.
- `ਇੱਕਘਾਤਹੈ੬੪(x)` power-of-two test (false for 0).
- `ਅਗਲੀਇੱਕਘਾਤ੬੪(x)` smallest power of two >= x; 0/1 give 1,
  above 2^63 gives explicit failure 0.
- `ਹੇਠਲਾਮਾਸਕ੬੪(bits)` low-bits mask, saturating: <=0 gives
  0, >=64 gives all ones.
- `ਖੇਤਰਕੱਢੋ੬੪(x, shift, width)` extract a bit field;
  `ਖੇਤਰਰੱਖੋ੬੪(x, shift, width, value)` replace a bit field
  (low `width` bits of `value`, other bits preserved). A
  field that does not fit in 64 bits extracts as 0 and
  inserts as "x unchanged".

## Integer math (`ਪੂਰਨ੬੪` unless noted)

- `ਛੋਟਾ੬੪/ਵੱਡਾ੬੪`, `ਕੁਦਰਤੀਛੋਟਾ੬੪/ਕੁਦਰਤੀਵੱਡਾ੬੪` min/max.
- `ਸੀਮਾਬੰਨ੍ਹੋ੬੪(x, lo, hi)` clamp; bounds in either order.
- `ਚਿੰਨ੍ਹ੬੪(x)` -1/0/1.
- `ਨਿਰਪੇਖਸੰਤ੍ਰਿਪਤ੬੪(x)` absolute value; minimum saturates to
  maximum.
- `ਜੋੜਸੰਤ੍ਰਿਪਤ੬੪/ਘਟਾਓਸੰਤ੍ਰਿਪਤ੬੪/ਗੁਣਾਸੰਤ੍ਰਿਪਤ੬੪` saturating
  add/sub/mul: overflow clamps to the nearest bound instead
  of trapping or wrapping (a chosen policy for sizes,
  counters, timeouts — not a silent wrap).
- `ਕੁਦਰਤੀਜੋੜਸੰਤ੍ਰਿਪਤ੬੪/ਕੁਦਰਤੀਘਟਾਓਸੰਤ੍ਰਿਪਤ੬੪` unsigned forms.
- `ਉੱਪਰਭਾਗ੬੪(a, b)` ceiling division, `ਹੇਠਾਂਭਾਗ੬੪(a, b)`
  floor division, all sign combinations; `b = 0` gives 0,
  minimum / -1 saturates to maximum.

Example: `ਬਿੱਟ::ਅਗਲੀਇੱਕਘਾਤ੬੪(5)` is 8,
`ਬਿੱਟ::ਖੇਤਰਕੱਢੋ੬੪(0x…CD…, 8, 8)` extracts a byte field,
`ਬਿੱਟ::ਜੋੜਸੰਤ੍ਰਿਪਤ੬੪(max, 1)` stays `max`.

## Memory / performance

Zero heap, zero static storage, no tables: stack scalars
only. Counting/scanning/rotate/mask/field/saturating ops are
branch-light straight-line code; reversal loops are fixed
64/8 iterations. No speed claim is made without a measured
benchmark (docs/PERFORMANCE.md); correctness evidence below.

## Test

`bits_test.nirmal` exits 42 only if boundary and
invalid-input cases are exact (0, all-ones, 2^63, signed
min/max, saturating overflow, field overflow, zero divisor).
Compile with the repo compiler the same way as
`percpu_test.nirmal`:

```sh
nirmal build lib/freestanding/bits_test.nirmal \
  lib/freestanding/bits.nirmal --single-core -O2 -o bits_test
./bits_test   # exit 42
nirmal emit-obj lib/freestanding/bits.nirmal \
  --single-core -O2 -o bits.o
nm -u bits.o  # no undefined (allocator/host) symbols
```

Not claimed: other widths as separate APIs (callers mask to
8/16/32 bits), floating-point math, checked-arithmetic
result types, constant-time/security use, or completion of
NIR-LIB-01 as a whole (slices/UTF-8/align/option-result are
separate components).
