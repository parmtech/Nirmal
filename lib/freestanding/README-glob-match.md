# Glob pattern matching (NIR-LIB-01)

Byte-wise glob matching in `glob_match.nirmal`: `*` any
byte run, `?` any single byte, `[...]` character classes
with `!`/`^` negation and `a-z` ranges, `\` escapes.
Indices are UTF-8 byte offsets, so `?` matches one byte,
not one code point. Stateless, no allocation, iterative
star-backtracking. `ਗਲੋਬਮੇਲ` returns 1 match, 0 no match,
-1 invalid pattern (unterminated/empty class, reversed
range, trailing escape).

Example: pattern `lib/*_test.nirmal` matches
`lib/hash32_test.nirmal`.

Test: `glob_match_test.nirmal` exits 42 only if literal,
star, question, class, escape, invalid-pattern and
backtracking cases are exact. Compile with the repo
compiler the same way as `checksum16_test.nirmal`.
