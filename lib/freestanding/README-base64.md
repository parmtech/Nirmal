# Base64 codec (NIR-LIB-08 foundation slice)

RFC 4648 standard-alphabet Base64 with padding in
`base64.nirmal`. Stateless chunk functions: encode 1..3
bytes to 4 characters packed in a ਪੂਰਨ੬੪, decode 4
characters back to a packed count plus bytes. No
allocation, no storage, reentrant. Decode is strict:
padding only at the end, zero pad bits, no whitespace, no
URL-safe alphabet; anything invalid returns -1.

Example: bytes of "foo" encode to the packed characters
"Zm9v"; "f" encodes to "Zg==".

Test: `base64_test.nirmal` exits 42 only if the RFC 4648
vectors, strict-rejection cases, length helpers and an
all-byte-values roundtrip are exact. Compile with the repo
compiler the same way as `checksum16_test.nirmal`.
