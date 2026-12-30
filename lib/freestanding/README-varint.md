# Varint / zigzag integers (NIR-LIB-08 foundation slice)

Unsigned LEB128 for ਕੁਦਰਤੀ੬੪ plus zigzag mapping for
ਪੂਰਨ੩੨ in `varint.nirmal`. Stateless pure functions:
encoding is queried byte by byte (`ਵੈਰਇੰਟਲੰਬਾਈ੬੪`,
`ਵੈਰਇੰਟਬਾਈਟ੬੪`); decoding takes up to 10 bytes packed
little-endian into two ਕੁਦਰਤੀ੬੪ words. Decode is strict:
truncated, non-canonical (overlong) and overflowing
encodings are rejected by `ਵੈਰਇੰਟਖੁੱਲ੍ਹੀਲੰਬਾਈ`.

Example: 300 encodes as bytes [172, 2]; the maximum
ਕੁਦਰਤੀ੬੪ encodes as nine 255 bytes then 1.

Test: `varint_test.nirmal` exits 42 only if boundary
vectors, strict-rejection cases, zigzag edges and a
1000-value roundtrip are exact. Compile with the repo
compiler the same way as `checksum16_test.nirmal`.
