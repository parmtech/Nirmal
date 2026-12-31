# UDP datagram foundation (NIR-LIB-06 slice)

RFC 768 UDP header build/parse/validate with IPv4
pseudo-header checksum in `udp_datagram.nirmal`, over a
bounded single-instance 65535-byte buffer, so a
maximum-size datagram (8-byte header + 65527 payload
bytes) fits exactly. Allocation-free; no socket, NIC or
network claim — a platform layer sends and receives the
bytes, and NIR-LIB-06 dependencies are not yet met, so
this is a foundation slice, not the milestone.

Build: `ਯੂਡੀਪੀਬਣਾਓ(src_port, dst_port, payload_len)`
writes the header, `ਯੂਡੀਪੀਪੇਲੋਡਪਾਓ` appends exactly
`payload_len` bytes, and `ਯੂਡੀਪੀਮੋਹਰ(src_ip, dst_ip)`
writes the checksum. Parse: load received bytes with
`ਯੂਡੀਪੀਪਾਓ`, then read fields and verify with
`ਯੂਡੀਪੀਚੈੱਕਸਮਵੈਧ`. IPv4 addresses are packed as
`(a << 24) | (b << 16) | (c << 8) | d`, matching
`lib/freestanding/ipv4.nirmal`.

Rules: source port 0..65535 (0 = no reply expected),
destination port 1..65535 (0 is reserved), declared
length 8..65535 and exactly the buffered length — trim
link padding before loading a received datagram. A
computed checksum of 0 is transmitted as 65535; a
received checksum field of 0 means the sender generated
none (IPv4 only) and verification returns 0 for it,
distinct from 1 (present and correct) and -1 (malformed,
bad address, or mismatch). Invalid input never partially
writes a header or checksum; a failed seal leaves the
build retryable. Plain cells, not atomic: the caller
serializes. Spellings PROPOSED.

Example: 192.168.0.1:12345 → 192.168.0.2:53 with payload
`hello` is 13 bytes with checksum 2624.

Test: `udp_datagram_test.nirmal` exits 42 only if exact
header bytes, checksum vectors (odd/even/empty payload,
computed-zero, absent checksum, 65535-byte maximum),
port/length bounds and truncated/malformed refusal are
all exact. It is auto-discovered by
`compiler/selfhost/pure_kit_library_test.py`; the
pure-kit library gate count rises deliberately from 56
to 57 with this slice (gate manifest and validator
updated in the same change).
