# IPv4 address primitives (NIR-LIB-06 foundation slice)

Strict dotted-decimal IPv4 parsing, packing, formatting,
netmask/network/broadcast/contains, CIDR parsing and
classification in `ipv4.nirmal`. Addresses are packed in a
ਪੂਰਨ੬੪; invalid input returns -1. Leading zeros are
rejected (except "0" itself) to avoid octal ambiguity.
Stateless pure functions: no allocation, no storage, and
no socket or network claim.

Example: `ਆਈਪੀਪਾਰਸ("192.168.0.1")` is 3232235521, its
/24 network is 192.168.0.0 and broadcast 192.168.0.255.

Test: `ipv4_test.nirmal` exits 42 only if parse rejection,
format, mask, CIDR and classification cases are exact.
Compile with the repo compiler the same way as
`checksum16_test.nirmal`.
