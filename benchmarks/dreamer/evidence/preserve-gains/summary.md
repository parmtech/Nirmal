# Dreamer comparison

**HOLD.** 6 workloads have a repeatable regression flag.

Executable size 15,976 → 14,968 bytes. Smallest stock peer 14,448 bytes.
Ordinary 8,000-model maxima 4.148 ms and 84 KiB.
Strict ceilings (<10,000 bytes, <1.5 ms, <150 KiB): pending.

| Workload | Baseline median ms | Candidate median ms | Best stock median ms | Candidate max ms | Candidate peak KiB | Repeat check |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| single-ordinary | 0.312 | 0.284 | Zig 0.322 | 1.647 | 44 | maximum runtime regressed in every repeat |
| single-sealed | 0.347 | 0.338 | Zig 0.365 | 4.245 | 44 | No repeatable regression flagged |
| forward-60-ordinary | 0.456 | 0.460 | Zig 0.544 | 2.746 | 96 | No repeatable regression flagged |
| forward-60-sealed | 0.469 | 0.510 | Zig 0.529 | 1.921 | 88 | median runtime regressed in every repeat · maximum runtime regressed in every repeat |
| forward-450-ordinary | 1.727 | 1.172 | Zig 2.152 | 4.048 | 128 | No repeatable regression flagged |
| forward-450-sealed | 1.391 | 1.129 | Zig 2.051 | 23.527 | 96 | No repeatable regression flagged |
| reverse-60-ordinary | 0.463 | 0.446 | Zig 0.559 | 1.011 | 92 | No repeatable regression flagged |
| reverse-60-sealed | 0.474 | 0.441 | Zig 0.575 | 1.653 | 92 | No repeatable regression flagged |
| reverse-450-ordinary | 1.559 | 1.171 | Zig 1.981 | 3.853 | 128 | maximum runtime regressed in every repeat |
| reverse-450-sealed | 1.309 | 1.061 | Zig 2.135 | 1.539 | 128 | No repeatable regression flagged |
| shuffled-60-ordinary | 0.507 | 0.417 | Zig 0.635 | 1.352 | 92 | No repeatable regression flagged |
| shuffled-60-sealed | 0.413 | 0.357 | Zig 0.545 | 0.803 | 96 | No repeatable regression flagged |
| shuffled-450-ordinary | 1.505 | 1.302 | Zig 2.065 | 5.852 | 84 | No repeatable regression flagged |
| shuffled-450-sealed | 1.388 | 0.977 | Zig 2.166 | 3.390 | 96 | No repeatable regression flagged |
| repeated-60-ordinary | 0.674 | 0.616 | Zig 0.786 | 8.165 | 100 | No repeatable regression flagged |
| repeated-60-sealed | 0.702 | 0.517 | Zig 0.765 | 2.311 | 128 | peak RSS regressed in every repeat |
| repeated-450-ordinary | 3.250 | 2.527 | Zig 3.119 | 6.375 | 132 | No repeatable regression flagged |
| repeated-450-sealed | 2.329 | 1.705 | Zig 3.212 | 7.835 | 128 | No repeatable regression flagged |
| choices-450-ordinary | 1.558 | 1.515 | Zig 2.362 | 7.342 | 96 | No repeatable regression flagged |
| choices-450-sealed | 1.531 | 1.206 | Zig 2.603 | 2.252 | 128 | peak RSS regressed in every repeat |
| steady-8000-ordinary | 3.246 | 2.845 | Zig 3.818 | 4.148 | 84 | No repeatable regression flagged |
| steady-8000-sealed | 3.249 | 2.449 | Zig 4.567 | 9.565 | 92 | No repeatable regression flagged |
| packed-24000-ordinary | 0.556 | 0.548 | Zig 0.865 | 2.342 | 76 | No repeatable regression flagged |
| packed-24000-sealed | 0.545 | 0.564 | Zig 0.722 | 3.005 | 76 | maximum runtime regressed in every repeat |
| packed-120000-ordinary | 1.959 | 1.939 | Zig 2.824 | 7.632 | 76 | No repeatable regression flagged |
| packed-120000-sealed | 1.484 | 1.638 | Zig 2.333 | 9.819 | 72 | No repeatable regression flagged |

Runtime regressions above 5% must repeat in all run orders to be flagged. RSS and stock-lead checks use the same repeat rule. Raw measurements include one-off outliers. This report does not merge a candidate.
