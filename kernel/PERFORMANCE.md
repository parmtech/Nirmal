# Kernel performance — experiments, numbers, decisions

Owner focus: fast, memory-efficient, powerful, reliable, hardware-level.
Rule: no speed claim without a number, a method, and its limits.
Numbers below are from a shared-CPU Linux VM (QEMU TCG for boots,
hosted clang -O2 for micro-benchmarks); treat them as comparisons
between strategies on one machine, not absolute hardware truth.

## Measured

| Experiment | Result | Limits |
| --- | --- | --- |
| Scheduler tick policy, Nirmal vs C (`kernel/bench.c`, 9 × 200k ticks, median) | Nirmal **4.26–4.31 ns/tick**, C **4.53–4.54 ns/tick**, identical checksum | Hosted policy only; context switch and IRQ delivery excluded |
| Kernel image text size | memory image 5.8 KB, full console kernel 33.9 KB (O2) | ELF text only; bss includes page tables and stacks |
| Reliability gate | 48 QEMU boots PASS at O0 and O2 after every kernel change | TCG emulation, fixed QEMU PC topology |

## Experiment: shell lexicon lookup strategy (2026-12-12)

Question: as dialect spellings grow the command lexicon, which lookup
strategy wins — current linear scan, sorted binary search, or hash?

Method: hosted C model of the exact lexicon (53 entries, 1048 bytes),
mixed workload (first/middle/last hit, miss, two common commands),
2M lookups × 9 reps, best ns/lookup; repeated twice. Growth scenario
synthesizes 530 entries (×10 dialect forms).

| Entries | Linear (current) | Binary search | Hash (4096 slots) |
| --- | --- | --- | --- |
| 53 | 116–155 ns | **19 ns** | 33–49 ns |
| 530 | 1779–2433 ns | 89–99 ns | **57–58 ns** |

Findings, best and worst:

- Worst: linear scan degrades linearly; at 530 entries it is ~30×
  slower than hash and dominates shell latency. It is only acceptable
  while the lexicon stays near today's size.
- Best at current size: binary search (19 ns, ~6–8× linear) with zero
  extra memory beyond a sorted table plus offset index.
- Best at growth size: hash (57 ns at 530) but costs a 4096-slot table
  (~32 KB pointers) — memory the kernel should not spend yet.
- Decision: keep linear scan now (53 entries, simple, exact-match
  safety), switch to sorted binary search with an offset index when
  the lexicon passes ~150 entries, revisit hash only past ~1000.
  The two-page user image gives the lexicon room to reach that point.
- Caveat: the hosted model uses `strcmp`; the in-kernel Nirmal scan is
  byte-by-byte over a packed string, so absolute in-kernel numbers will
  differ. The strategy ranking is the result, not the nanoseconds.

## Cost notes without claims

- W^X bootstrap map: 512 PTE writes once at boot; no runtime cost
  measured, none claimed.
- IPI TLB shootdown: lock-free, zero allocation, bounded ack spin;
  latency not yet measured in-guest (needs rdtsc in the SMP image).
- Per-CPU GS block: one cache line per CPU; handler counts via `%gs`
  with no lock and no atomic RMW on shared memory.

## Next experiments (queue)

1. In-guest rdtsc: IPI shootdown round-trip and context-switch cost.
2. Frame allocator alloc/free throughput vs a bitmap baseline.
3. Lexicon binary search prototype in Nirmal once entries pass ~150.
4. Boot time to first shell prompt, O0 vs O2, cold QEMU.
