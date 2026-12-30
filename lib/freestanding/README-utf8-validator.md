# UTF-8 validator (NIR-LIB-01)

Allocation-free, O(1)-memory streaming UTF-8 validator in
`utf8_validator.nirmal`. Single instance, plain cells (not atomic):
synchronize externally or run single-threaded / IRQ-masked.

Streaming: `ਜਾਂਚਸ਼ੁਰੂ()`, feed each byte with `ਜਾਂਚਬਾਈਟ(b)`, then
`ਜਾਂਚਸਮਾਪਤ()`. Whole text with an explicit bound:
`ਲਿਖਤਜਾਂਚੋਸੀਮਾ(s, limit)` examines at most `limit` bytes.
Afterwards `ਜਾਂਚਗਲਤੀ()` (0 = valid), `ਜਾਂਚਗਲਤੀਥਾਂ()` (byte
position, -1 if none) and `ਜਾਂਚਅੱਖਰਗਿਣਤੀ()` (completed
codepoints) are queryable. The first error latches; later feeds
change nothing until reset.

Error codes: 1 invalid lead, 2 invalid continuation, 3 overlong,
4 surrogate U+D800..U+DFFF, 5 above U+10FFFF, 6 truncated at
finish, 7 byte outside 0..255, 8 feed after finish, 9 limit
exceeded. Semantic errors (3/4/5/6) report the sequence start.

Example: `ਲਿਖਤਜਾਂਚੋਸੀਮਾ("ਨਿਰਮਲ", 15)` is true, count 5.

Test: `utf8_validator_test.nirmal` exits 42 only if valid
1/2/3/4-byte boundaries and every error code/position above are
exact. Compile with the repo compiler the same way as
`percpu_test.nirmal`. Spellings PROPOSED.
