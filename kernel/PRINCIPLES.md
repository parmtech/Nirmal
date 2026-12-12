# Kernel principles — measured to the hardware limit

Owner direction (2026-12-12): cache locality, lock-free,
work-stealing, zero-copy, arena, branchless, SIMD — push to the
hardware's capacity, never our own limitation. Hosted models
(`bench_principles.c`, clang -O3 -march=native, AVX2/AVX-512 host),
two runs, checksums identical within each pair.

| Principle | Slow form | Fast form | Ratio |
| --- | --- | --- | --- |
| Cache locality | AoS field sum 4.53–5.06 ns/op | **SoA 0.08–0.09 ns/op** | ~55× |
| Arena allocation | malloc/free 95–163 ns/op | **arena bump 0.07 ns/op** | ~1,400–2,300× |
| Zero-copy | 4-layer page copy 550–866 ns/op | **descriptor pass 0.35–0.40 ns/op** | ~1,500–2,100× |
| SIMD scan | scalar byte scan 18,288–21,008 ns/op | **memchr (SIMD) 117–126 ns/op** | ~145–179× |
| Branchless | branchy clamp 0.09–0.13 ns/op | branchless 0.09–0.10 ns/op | ~equal (compiler emits cmov either way) |

Already measured elsewhere: lock-free IPI handler (no lock, no
allocation; shootdown ack atomic), ticket spinlock fairness cost
21–36 vs 10.7 ns/pair (use only where starvation matters),
work placement by annealing cost 1 (background balancer;
work-stealing proper needs >2 CPUs to measure honestly).

## Design rules adopted

1. **SoA for hot arrays**: scheduler state is already separate
   arrays per field — keep it that way; never merge into structs
   on the tick path.
2. **Arena/frame discipline**: kernel allocation is frame bump +
   free-list (2.90–3.01 ns/op measured); no general malloc in
   kernel paths, ever.
3. **Zero-copy descriptors**: typed MMIO/DMA capabilities already
   pass descriptors, not bytes; syscall file ops copy only at the
   validated boundary, once.
4. **SIMD where the hardware offers it**: lexicon scan and buffer
   transforms should use wide compares when entries/buffers grow;
   scalar is the fallback, not the design point. (Kernel must save
   FPU/SIMD state before use in interrupt context — queued.)
5. **Branchless is free**: write the clear form; the compiler
   cmovs. Spend effort on data layout instead.
6. Hardware limit framing: every future bench states the host
   capability used (AVX2/AVX-512 here) so numbers are ceilings to
   chase on real hardware, not excuses.
