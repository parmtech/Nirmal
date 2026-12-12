# Research apply — capable systems and quantum, honestly

Owner direction: apply researched capable systems and quantum ideas
where they can actually be implemented classically, test strategies
for best performance, and document plainly what does not apply.
No false claims.

## Quantum: what does not apply, and what does

- Quantum algorithms do not run on classical hardware. Simulating
  them is classical work and usually slower than the classical
  algorithm it imitates.
- Grover search simulation, counted not claimed (`bench_anneal.c`):
  for a 530-entry lexicon, amplitude amplification needs 18
  iterations × 530 amplitude updates = **9,540 classical updates**,
  vs 530 for linear scan and ~10 for binary search. Simulation is
  ~18× worse than scan and ~950× worse than binary search.
  **Not adopted.** Binary search remains the lexicon plan.
- Quantum annealing's classical analog, simulated annealing, *is*
  implementable and was tested for 2-CPU task placement
  (64 tasks, weights 1–16, affinity penalties; cost = imbalance +
  affinity penalty):

  | Strategy | Best cost | Time |
  | --- | --- | --- |
  | Greedy LPT | 10 | ~12 µs |
  | Anneal 1k steps | 15 | ~0.15–0.19 ms |
  | Anneal 10k steps | 7 | ~1.5 ms |
  | Anneal 100k steps | **1** | ~15 ms |

  Reading: annealing finds near-optimal placement but costs ~1000×
  greedy's time at the best quality. It belongs in a periodic
  background balancer (or offline planning), never in the tick path.
  An incremental delta-cost evaluation would cut each step from
  O(tasks) to O(1); that optimization is required before any kernel
  use and must be re-measured, not assumed.

## Capable researched systems: mapping to Nirmal

| System / idea | Status in Nirmal kernel |
| --- | --- |
| seL4-style capabilities | Adopted: typed MMIO capability (one device page, validated); extend to DMA buffers next |
| EEVDF scheduler (Linux) | Not yet: current weighted round-robin; EEVDF fairness/latency experiment queued |
| Buddy allocator | Not adopted: free-list measured 2.9 ns/op vs bitmap 55–82; buddy solves fragmentation we do not yet have |
| RCU | Not yet: single-writer shell/scheduler state; revisit when readers multiply |
| io_uring-style rings | Partially present in spirit: fixed request struct + ordinal listing; a real submission/completion ring is queued |
| Per-CPU data, IPI, TLB shootdown | Adopted and measured in SMP image (`ipi=32`) |
| W^X, NX, guard pages | Adopted: bootstrap W^X, user code RX / data RW+NX, absent guard slots |
| Simulated annealing balancer | Experiment done (above); background-only candidate |
| Grover / quantum search simulation | Rejected with numbers (above) |

## Rules going forward

1. Every researched idea gets an experiment with numbers before it
   enters the kernel, or a written rejection with numbers.
2. Quantum-inspired means classical simulation measured against the
   best classical baseline, never a speedup claim by analogy.
3. Best and worst results are both documented; a strategy that wins
   on quality but loses 1000× on time is recorded as exactly that.
