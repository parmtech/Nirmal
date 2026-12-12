# Hardware targets used differently (2026-12-12)

Owner: use hardware targets in different ways in the kernel,
speed up. Measured first (`bench_hardware.c`), adopt only
winners:

| Mechanism | Measured | Verdict |
| --- | --- | --- |
| Prefetch next working set, same core | 489–495 vs 424–450 ns/switch | loses same-core (kitchen result again); use only cross-core |
| NT-store page clear | 435–444 ns/page | loses for 4 KiB (memset path, cache-resident); NT only for streaming >L2 |
| rdtscp timer read | 37.6–38.1 ns | **wins vs clock_gettime 73–78 ns**; kernel timing stays rdtsc-family |
| AVX2 lexicon scan | 296–407 vs scalar 87–153 ns/scan | loses: compiler already vectorises scalar; hand SIMD adds movemask cost |
| SIMD memchr (PRINCIPLES) | 117–126 vs 18,288–21,008 ns | wins at 64 KiB scale; scale decides |

Rules adopted:
1. Hardware feature ≠ speedup; measure at kernel scale
   (4 KiB pages, 8 KiB shell, 64-entry cache) before use.
2. Prefetch/NT/SIMD are scale tools: cross-core, streaming,
   large buffers. Small hot paths stay scalar + cache-resident.
3. rdtsc-family for kernel timing; never syscall-clock in
   measurement paths.
4. SIMD in kernel still needs FPU/SIMD state saving design
   before interrupt-context use (queued, PRINCIPLES.md).
5. Cache-line separation (per-CPU, ring head/tail) already
   adopted and measured; keep for every shared structure.
