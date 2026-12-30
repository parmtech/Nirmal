# CRC-32 / FNV-1a hashes (NIR-LIB-01)

Incremental CRC-32/IEEE and FNV-1a 32/64 in `hash32.nirmal`.
Stateless pure functions over caller-supplied bytes: no
allocation, no storage, reentrant. CRC-32/FNV-32 state is a
value 0..4294967295 in a ਪੂਰਨ੬੪; FNV-64 state is two such
halves. Invalid state/byte returns -1. Corruption detection
and hash-table keys only — not a security hash or MAC.

Example: feed ASCII "123456789" from `ਸੀਆਰਸੀ੩੨ਸ਼ੁਰੂ()`
through `ਸੀਆਰਸੀ੩੨ਵਧਾਓ`, then `ਸੀਆਰਸੀ੩੨ਮੁਕਾਓ` gives
3421780262 (0xCBF43926, the published check value).

Test: `hash32_test.nirmal` exits 42 only if check values,
empty input, a 1000-byte run and invalid cases are exact.
Compile with the repo compiler the same way as
`checksum16_test.nirmal`.
