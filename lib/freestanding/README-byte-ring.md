# Bounded byte ring (NIR-LIB-01)

Allocation-free 256-byte FIFO in `byte_ring.nirmal` for serial/UART
streams. Single instance, plain cells (not atomic): synchronize
producer/consumer externally. Push on full returns false and counts
drops up to INT32_MAX, never overwrites. Pop/peek on empty return -1.

Example: `ਰਿੰਗਸਾਫ਼(); ਰਿੰਗਪਾਓ(65); ਰਿੰਗਕੱਢੋ()` returns 65.

Test: `byte_ring_test.nirmal` exits 42 only if FIFO, wraparound,
full/drop, empty and invalid-byte cases are exact. Compile with the
repo compiler the same way as `percpu_test.nirmal`.
