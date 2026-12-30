# Freestanding text/byte search (NIR-LIB-01)

`text_search.nirmal`, module `ਲਿਖਤਖੋਜ`: allocation-free
search over `ਲਿਖਤ`. No globals, no hosted IO, no allocator;
every function is pure. Indices are **UTF-8 byte offsets**
(not code points), matching `ਲੰਬਾਈ`/`ਬਾਈਟ`. Spellings
PROPOSED.

Why this slice: saturating add/sub/mul, min/max/clamp and
guarded ceil/floor division already exist in open PR #445
(`bits.nirmal`), and single-byte find in a fixed buffer in
PR #440 (`byte_slice.nirmal`); substring search over text
itself was missing from `lib/` and open PRs #439–#445.
This complements those, it does not replace them.

Every function is total: absent gives `-1`/`ਝੂਠ`/`0`,
invalid input gives explicit `-2`, never a trap, wrap or
guessed match.

## API

- `ਲਿਖਤਲੱਭੋ(hay, needle)` first occurrence byte index,
  else `-1`; empty needle gives `0`.
- `ਲਿਖਤਲੱਭੋਤੋਂ(hay, needle, start)` first occurrence at or
  after `start`; `start < 0` gives `-2`, `start` past the
  end gives `-1`, empty needle gives `start` itself.
- `ਲਿਖਤਆਖਰੀਲੱਭੋ(hay, needle)` last occurrence, else `-1`;
  empty needle gives the length.
- `ਲਿਖਤਵਿੱਚਹੈ(hay, needle)` contains; empty needle `ਸੱਚ`.
- `ਅਗੇਤਰਹੈ(hay, prefix)` / `ਪਿਛੇਤਰਹੈ(hay, suffix)`
  prefix/suffix tests; empty is `ਸੱਚ`, longer is `ਝੂਠ`.
- `ਲਿਖਤਗਿਣਤੀ(hay, needle)` non-overlapping occurrence
  count, left to right; empty needle gives `0` explicitly.
- `ਬਾਈਟਲੱਭੋ(hay, b)` / `ਬਾਈਟਆਖਰੀਲੱਭੋ(hay, b)` first/last
  index of byte `b` (0..255), else `-1`; `b` outside
  0..255 gives `-2`, never masked.

Example: `ਲਿਖਤਖੋਜ::ਲਿਖਤਲੱਭੋ("hello world", "world")` is
`6`; `ਲਿਖਤਖੋਜ::ਲਿਖਤਲੱਭੋ("ਸਤਿ ਸ੍ਰੀ ਅਕਾਲ", "ਅਕਾਲ")` is
`23` (byte offset).

## Memory / performance

Zero heap, zero static storage, no tables: stack scalars
only. Naive scan, O(n·m) worst case bounded by the input
lengths — simple and predictable for freestanding use; a
KMP/Boyer-Moore variant is future work if a measured need
appears. No speed claim without a benchmark
(docs/PERFORMANCE.md).

## Test

`text_search_test.nirmal` exits 42 only if exact byte
indices, overlapping candidates, empty needle/haystack,
absent and longer needle, invalid start/byte, prefix/
suffix, non-overlapping counts and Gurmukhi UTF-8 byte
offsets are all exact.

```sh
nirmal build lib/freestanding/text_search_test.nirmal \
  lib/freestanding/text_search.nirmal --single-core -O2 \
  -o text_search_test
./text_search_test   # exit 42
nirmal emit-obj lib/freestanding/text_search.nirmal \
  --single-core -O2 -o text_search.o
nm -u text_search.o  # no undefined (allocator/host) symbols
```

Not claimed: code-point/grapheme indices, case folding,
locale/dialect-aware matching, regex, or completion of
NIR-LIB-01 as a whole.
