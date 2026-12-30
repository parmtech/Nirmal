# Byte slice (NIR-LIB-01)

`byte_slice.nirmal`: allocation-free fixed 512-byte single-instance
buffer, set/get/copy (overlap-safe, all-or-nothing)/fill/compare/find.
Invalid index/length/byte: explicit ਝੂਠ/-1/-2, never partial copy.
No allocation, no hosted IO, plain cells not atomic.
Test: build byte_slice_test.nirmal + byte_slice.nirmal --single-core
-O0/-O2, exit 42. Spellings PROPOSED.
