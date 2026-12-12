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
