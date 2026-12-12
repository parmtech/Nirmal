# Brain-speed approaches, tested (2026-12-12)

Owner: which mind/brain approach is best for speed, test it.
Next-service prediction workload, learnable pattern + 20%
noise, 2M steps (`bench_brain.c`), two runs:

| Approach | ns/step | Accuracy |
| --- | --- | --- |
| A reactive (no prediction) | **6.58** | — |
| B predictive 2-bit saturating | 10.29–10.34 | **82.1%** |
| C sparse event-driven | 7.06–7.13 | events 1,955,586/2M |
| D associative pair-context | 7.32–7.34 | 68.1% |

Verdict, honest: prediction is accurate (82.1%, near the 80%
pattern ceiling) but **slower per step here** because preparing
a 64 B state line is cheap — prediction overhead exceeds the
saving. Brain-style prediction wins only when preparation is
expensive: cache-miss working sets, CPU wakeup, device spin-up,
page-in. Sparse event-driven also loses here because almost
every step is a change (98% events); it wins when repeats
dominate. Associative wider context overfits noise (68.1%).

Best approach for Nirmal: **predictive where preparation is
expensive** (next-task working-set prefetch across cores,
wake prediction), **reactive/sparse on cheap hot paths**.
That is the brain's actual lesson: predict to hide latency,
not to add work where there is no latency to hide.
