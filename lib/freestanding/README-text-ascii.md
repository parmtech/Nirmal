# text_ascii — freestanding ASCII text (NIR-LIB-01)

Module `ਲਿਖਤਅਸਕੀ`. Allocation-free, no hosted IO. Complements
PR #446 `text_search` (search/prefix/suffix/count) and PR #444
`utf8_validator`; this module classifies/compares/trims and
parses/formats numbers. Bytes >= 128 are not ASCII classes.

- Classify: digit/upper/lower/alpha/alnum/space/hex-digit,
  case map, hex value (-1 invalid).
- Compare: lexicographic -1/0/1, ASCII-fold compare, equal.
- Trim bounds: first/last non-whitespace byte offsets (no copy).
- Parse whole text only: i64 (optional `-`), u64, hex u64
  (optional `0x`). Error cell: 0 ok, 1 empty, 2 invalid byte,
  3 overflow; value 0 on error, so valid `"0"` is distinct.
- Format i64/u64 decimal and hex (width 0..16, case) into a
  single-instance 64-byte buffer; read via length/byte getters.
  Plain cells, not atomic: caller synchronizes.

Test: `text_ascii_test.nirmal`, exit 42 only if exact.
Spellings PROPOSED.
