# Quantum simulation on classical hardware — resource-efficient form

Owner direction: quantum behaviour simulated classically, hardware
fully used, fewer resources, more results, performance unmatched.
This is the measured form of that idea for task placement; it is a
classical algorithm (simulated annealing, the classical analog of
quantum annealing) and is claimed as exactly that, nothing more.

## Experiment (`bench_anneal_fast.c`)

Same problem as `bench_anneal.c`: 64 tasks, 2 CPUs, weights 1–16,
affinity penalties, 100,000 annealing steps, best cost over 9 seeded
runs. Three implementations, identical problem and seeds:

| Form | Work per step | Best cost | Time/run |
| --- | --- | --- | --- |
| Naive full-cost | O(tasks) recompute + libm `exp` | 3 | 14.7–37.5 ms |
| Incremental delta | O(1), 3 integers of state + `exp` | 3 | 2.39–8.60 ms |
| Integer table | O(1), 512-entry acceptance table, no libm in loop | **1** | **1.76–4.49 ms** |

Shared-CPU VM, so ranges are wide; within every run the ordering was
the same. Delta bookkeeping is verified exact against full cost.

## Why this is the hardware-best form

- State: three integers (two loads, one penalty) plus placement bits.
  No allocation, no table walks, cache-resident.
- Acceptance: one table load + integer compare replaces a libm
  transcendental call — the single most expensive operation removed.
- Quality improved, not traded: table form reached cost 1 where the
  naive form reached 3 at the same step count.
- Still background-only: even 1.76 ms is far above tick-path budget
  (~5 ns/tick scheduler). Use as periodic balancer or offline
  planner; greedy LPT (~12 µs, cost 10) remains the fast path.

## Hardware compatibility notes

- Integer-only inner loop: portable to any target with 32-bit ints,
  no FPU/libm dependency in the kernel path (table precomputed).
- Deterministic given a seed: same input, same placement — required
  for kernel reproducibility and testing.
- Next hardware experiments queued: rdtsc IPI round-trip in-guest,
  `popcnt`/`tzcnt` bitmap variant vs free-list, SIMD lexicon scan.
  Each measured before adoption, per RESEARCH-APPLY.md rules.
