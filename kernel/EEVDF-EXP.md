# EEVDF experiment — Linux scheduler vs weighted round-robin

Question: should the kernel scheduler move from weighted round-robin
(WRR, `scheduler.nirmal`) to EEVDF (Earliest Eligible Virtual
Deadline First, Linux 6.6+)?

## Method (`bench_eevdf.c`)

Hosted simulation, 8 tasks weights {1,2,3,4,1,2,3,4}, 200,000 ticks.
Metrics: max service lag vs ideal weighted share, wait for a task
after a join marker at tick 100,000, decision cost ns/tick.

## Results

| Policy | Max lag | Join wait | Decision cost |
| --- | --- | --- | --- |
| Weighted round-robin | 0.0 ticks | 14 ticks | **7.0–7.2 ns/tick** |
| EEVDF | 0.0 ticks | 15 ticks | 19.0–19.8 ns/tick |

## Honest reading

- On this workload both policies are perfectly fair over the long
  run (weights divide the period) and join latency is the same.
- EEVDF decision cost is ~3× WRR at 8 tasks: O(tasks) eligibility
  scan plus floating-point virtual runtime. The kernel has no FPU
  state saving in the tick path, so a kernel EEVDF must be integer
  fixed-point — unmeasured until prototyped.
- EEVDF's real advantage is latency-sensitive tasks with custom
  slices and sleep/wake behaviour, which this workload does not
  exercise. Claiming a win either way from this test alone would
  be false.
- Decision: keep WRR now. Revisit EEVDF only with (a) a sleeper /
  latency workload showing a measurable WRR failure, and (b) an
  integer-vruntime prototype whose decision cost is measured
  against the 4.49–4.72 ns/tick four-language benchmark bar.
