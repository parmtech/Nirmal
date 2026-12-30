# 16-bit checksums (NIR-LIB-01)

Incremental CRC-16/CCITT-FALSE and Fletcher-16 in
`checksum16.nirmal`. Stateless pure functions over
caller-supplied bytes: no allocation, no storage, reentrant.
State is a value 0..65535, bytes are 0..255; invalid state or
byte returns -1. Corruption detection only — not a security
hash or MAC.

Example: feed ASCII "123456789" byte by byte from
`ਸੀਆਰਸੀਸ਼ੁਰੂ()` through `ਸੀਆਰਸੀਵਧਾਓ` and the final state is
10673 (0x29B1, the published check value). Fletcher-16 over
"abcde" from `ਫਲੈਚਰਸ਼ੁਰੂ()` gives 51440 (0xC8F0).

Test: `checksum16_test.nirmal` exits 42 only if check values,
empty input, a 1000-byte run and invalid cases are exact.
Compile with the repo compiler the same way as
`percpu_test.nirmal`.
