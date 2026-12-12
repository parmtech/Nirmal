# Best techniques from anywhere — replicated, measured, documented

Owner direction (2026-12-12): take the best techniques from
anywhere, even non-tech, replicate/simulate/test them in the
kernel, keep the best, document honestly.

## Tested (`bench_nature.c`, same 64-task instance as annealing)

| Technique | Source | Result | Verdict |
| --- | --- | --- | --- |
| Ant colony pheromone placement | ants finding shortest path; pheromone deposit + evaporation | cost 27 @0.29 ms, 10 @1.28 ms, 8 @9.8 ms | **Loses** to integer-table annealing (cost 1 @1.76–4.49 ms). Not adopted. Pheromone memory 64×2 ints also larger than annealing's 3-integer state. |
| Zipper merge | traffic: two lanes alternate 1:1 | max lag **1** over 200,000 ticks | Optimal fairness for two equal queues; this is exactly what weighted round-robin already guarantees at equal weights. Confirms current policy; useful as the fairness bound to quote. |
| Greedy LPT (baseline) | scheduling theory | cost 31 @11.5 µs (affinity-blind variant) | Fast, poor quality; background balancer must do better. |

## Catalogue queued for replication

- **Bee waggle dance**: advertise CPU load quality proportional to
  dance duration — probabilistic work stealing advertisement.
- **Immune system**: negative selection — generate random syscall
  patterns, delete those matching self, survivors detect anomalies.
- **Kitchen brigade / mise en place**: pre-stage next task state
  during current task (cache warming before switch).
- **Postal sorting**: radix/bucket by destination — frame allocator
  free lists per size class (already partially adopted).
- **Water flow / river delta**: load flows downhill; gradient
  descent placement (annealing already covers this family).
- **Jazz improvisation**: bounded deviation from a score — jittered
  timer ticks against lock-step contention.
- **Library Dewey decimal**: hierarchical namespace — file slots.
- **Evolution / genetic**: placement chromosomes with crossover;
  compare against annealing and ant colony on the same instance.
- **Traffic roundabout**: lock-free merging without signals —
  compare against ticket spinlock fairness numbers.
- **Mycelium network**: redundant paths, reroute around damage —
  IPI/shootdown retry topology at >2 CPUs.

Rule: a technique is adopted only if it beats the current measured
number on the same instance; otherwise it is documented as tested
and rejected, like ant colony above.

## Genetic/evolution placement (tested 2026-12-12)

`bench_genetic.c`, same instance: pop 64, cost 4 @50 gens
(0.45 ms), **cost 1 @200 gens (1.76–1.79 ms)**, cost 1 @1000
gens (8.9 ms). Ties integer-table annealing (cost 1 @1.76–4.49
ms) at its best, with a 64-chromosome population instead of
3-integer state. Verdict: annealing stays (smaller state,
deterministic); genetic is the documented equal alternative if
the placement space gains constraints crossover exploits.

## Bee waggle work-stealing (tested 2026-12-12)

`bench_bee.c`, 8 CPUs skewed queues, 200k steal attempts:
random victim success 49,299 (4.06 probes/success); poll-all
success 200,000 (8.00 probes/success); **waggle advertisement
refreshed every 64 attempts: success 190,483 (1.05
probes/success)**. Cached load advertisement, sampled weighted
by advertised quality, nearly matches polling at ~1/8 the
probes. Adopted as the work-stealing design for >2 CPUs:
advertise queue length in per-CPU state, refresh lazily, steal
weighted-random. Stale advertisement (refresh every 1024)
collapses to random (50,892) — freshness is the mechanism.
the placement space gains constraints crossover exploits.

## Immune negative selection (tested 2026-12-12)

`bench_immune.c`: self = 139 legitimate syscall 3-grams of 729
possible; detectors are random non-self 3-grams. Detection of
anomalous sequences vs false positives on held-out normal:
64 detectors 65.9%/1.44%, 256 detectors **97.0%/2.46%**,
1024 detectors 99.7%/2.30%, 4096 detectors 99.8%/4.01%.
False positives come from legitimate grams missing in training
— more self coverage, not more detectors, is the lever past
256. Candidate: anomaly flag on the syscall path (flag, never
block on detector alone; capability checks remain authority).

## Kitchen mise en place (tested 2026-12-12)

`bench_kitchen.c`: prefetch next task's 16 KiB working set
during current slice vs cold switch. Cold 700–1105 ns/switch,
mise-en-place 956–1305 ns/switch: **no clear win** on one core
— prefetch issue cost is paid by the same core that would pay
the miss, and the hardware prefetcher already covers sequential
lines. Verdict: not adopted for same-core switching; revisit
only with a helper core / DMA staging where someone else pays.
