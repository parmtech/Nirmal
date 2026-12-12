# Scheduler algorithm variants — experiment

Owner direction: keep changing/testing until Nirmal is much better
than the best languages, then go past the benchmark. This experiment
tests whether a different scheduler algorithm is the lever.

## Method (`bench_sched_variants.c`)

Hosted C models, weights {1,2,3,4,1,2,3,4}, 200,000 ticks, best of
9, trace checksum outside the timed loop, sequences must be identical.

| Variant | ns/tick | Idea |
| --- | --- | --- |
| WRR scan (current algorithm) | **0.94–1.10** | budget counter + next-runnable scan |
| Period table | 1.57–1.63 | precomputed 20-entry static schedule, one load + wrap |
| Packed state | 0.97–1.46 | all scalars in one cache line |

## Honest reading

- The period table (static schedule synthesis) is *slower*: a memory
  load and wrap branch lose to a register budget counter. Rejected
  for the tick path; it also needs regeneration on any sleep/exit.
- Packed state does not beat the current layout measurably.
- The real gap is elsewhere: the C model of the same algorithm runs
  0.94–1.10 ns/tick while the compiled Nirmal step measures
  4.467–4.512 ns/tick in the four-language bench. That difference is
  guards, bounds discipline and `[i32; 1]` scalar-global addressing
  in generated code — a compiler lever (scalar globals, bounds-check
  elimination where provable), not an algorithm lever.
- Next experiments queued: (1) compiler scalar-global prototype
  measured against BENCH-ALL.md, (2) bounds-check hoisting in the
  tick path, (3) re-run four-language bench after each. Target
  remains: clearly below Zig's 4.465–4.565, with numbers.
