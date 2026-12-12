
## Scattered pattern + combination (2026-12-12)

Random alloc/free at ~50% occupancy, 2M ops
(`bench_frames_scattered.c`): i32 free-list 31.2–45.3 ns/op
(128 KiB), bitmap+hint alone 65.0–164.1 ns/op (4 KiB) — the
hint collapses under scatter. **Combination F: bitmap+hint +
64-entry per-CPU cache stack: 39.7–44.1 ns/op at 4 KiB + 256 B**
— free-list-class speed at 1/32 the state memory. That is the
allocator to build in Nirmal: cache stack hot path, bitmap
cold path, double-free rejected at bitmap drain and by cache
membership discipline. Combination beats each part alone on
the resources×speed product, which is the owner's bar.
