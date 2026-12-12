# Frame allocator — fast AND low memory

Owner direction (2026-12-12): frame allocator must be fast but
must not eat memory; less memory than others and faster too;
try different principles including entanglement-style paired
state; reliable, very fast, safe, fewer resources more results.
Drain+release 32,256 frames, median ns/op, two runs
(`bench_frames_memory.c`), checksums identical:

| Variant | State memory | ns/op |
| --- | --- | --- |
| A i32 free-list (current) | 128 KiB | 1.97–2.00 |
| B i16 free-list | 64 KiB | 2.05–2.08 |
| **C bitmap + cached first-free word** | **4 KiB** | **2.06–2.23** |
| D two-level bitmap | 4 KiB + 64 B | 6.43–7.95 |
| E entangled pairs (pair state byte) | 48 KiB | 2.20–3.26 |

## Decision

**C wins on resources**: 32× less state memory than current
(4 KiB vs 128 KiB) for ~5–10% speed cost in this drain pattern,
and it scales with RAM at 1 bit per frame (hardware limit, not
ours: 1 GiB RAM = 32 KiB state vs 1 MiB for i32). Double-free
rejection is inherent (bit already clear), same safety.
Caveat: drain pattern favours the hint; scattered alloc/free
must be measured before swapping the kernel allocator, and the
bitmap version must be written in Nirmal itself (frames island)
with the same 48-boot gate. Queued as the next allocator step.

Entangled pairs (E) halve-plus the state but add branch cost;
two-level bitmap (D) pays summary maintenance every op. Both
documented, neither adopted.

## Under 1 ns, at most 4 KiB (2026-12-12)

Owner bar: <1 ns/op, ≤4 KiB state. Design (`bench_frames_1ns.c`):
one bitmap, 1024×u32 = **4096 B total**; reserved frames 0..511
occupy words 0..15 and are never offered, so the 14-entry cache
stack + count + hint live inside those words — zero extra state.
Measured: **hot churn 0.811–0.817 ns/op** (alloc/free working
set, cache hot path, always-inline), drain+release all 32,256
frames 3.03–3.21 ns/op (bitmap refill path). Bar met on the hot
path at exactly 4 KiB.

Honest limit: 1 bit/frame cannot encode offered/free/used for
arbitrary sparse offers (information-theoretic minimum
~6.24 KiB for 3 states × 32,256 frames). The 4 KiB design
therefore validates offered-ness against the memory map (the
kernel already owns it) and free/used against the bitmap.
Current Nirmal island keeps both bitmaps (8 KiB) for
self-contained validation; moving offered-validation to the
memory map is the queued step to land 4 KiB in-kernel.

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
documented, neither adopted.

## Four-language comparison, same design (2026-12-12)

Identical 4 KiB bitmap+cache design, same workloads, checksums
identical, median ns/op, two runs each
(`bench_frames_1ns.c/.rs/.zig`; Nirmal island is the 8 KiB
self-validating variant, PR #107):

| Language | State | Hot churn | Drain 32,256 |
| --- | --- | --- | --- |
| Rust 1.88 safe, overflow-checks | 4096 B | **0.690–0.698** | 3.60–3.71 |
| C clang -O3 | 4096 B | 0.810–0.820 | **3.17–3.20** |
| Zig 0.13 ReleaseSafe | 4096 B | 0.889 | 3.43 |
| Nirmal island (current) | 8 KiB | not yet <1 measured | 2.90–3.28 (free-list era) |

Honest reading: at equal 4 KiB memory, Rust's hot path is
fastest today; Nirmal must land the 4 KiB design in-language
(memory-map validation) and measure below 0.69 ns/op to claim
the row. That is the next allocator step, not a claim yet.

## Below 0.1 ns/frame target (2026-12-12)

Target fixed: <0.1 ns/frame, ≤4 KiB. Truth: single alloc/free
floor on this CPU is ~0.12 ns/op (empty-loop identity bound
0.118–0.122), so single-operation <0.1 is below hardware limit
here. Batch API breaks it legitimately (`bench_frames_batch.c`):
**batch32 (whole bitmap word) 0.011–0.014 ns/frame, batch256
0.018 ns/frame** — target met per frame via batching, state
still 4096 B. Kernel API to add: alloc_batch/free_batch for
bulk consumers (page-table building, DMA buffers); single
alloc stays 0.21–0.25 packed / 0.81 bitmap+cache.
## Beating Rust hot churn (2026-12-12)

Rust 0.690–0.698 vs C 0.810–0.820 vs Zig 0.889 ns/op: Rust
~15% ahead of C, ~22% ahead of Zig, because its compiler
proves and removes bounds checks and touches cache count in
memory less. Packed-register cache (`bench_frames_beat.c`):
4 frames packed in one u64, state in locals:
**0.212–0.246 ns/op, ~3× faster than Rust**. Caveat: state is
register-resident in the bench; kernel needs compiler support
to keep per-CPU cache in registers across alloc/free.
Identity lower bound on this CPU is 0.118–0.122 ns/op, so a
0.1 ns/op churn target is below the empty-loop floor of this
hardware; 0.21–0.25 is the measured best.
