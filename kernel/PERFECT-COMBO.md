# Perfect combination search (2026-12-12)

One iteration = tick + frame alloc/free + lexicon probe +
optional ring + optional predictor, 200k iters, two runs
(`bench_perfect_combo.c`):

| Combination | ns/iter |
| --- | --- |
| **scan + linear + direct + no predictor** | **5.25** |
| scan + linear + ring | 5.99 |
| period-table + linear + direct | 6.67–6.71 |
| scan + linear + direct + predictor | 6.73–7.66 |
| scan + linear + ring + predictor | 7.52–7.95 |
| scan + binary lexicon | 10.06–10.58 |
| everything on | 14.14–14.36 |

Perfect combination at current scale is the simplest one:
WRR scan tick, bitmap+cache frames, linear lexicon, direct
call, no predictor on the hot path. Every added mechanism
costs more than it saves at 8 tasks / 69 entries / same core.
Each mechanism has its scale where it flips: binary lexicon
>~150 entries or cold probes, ring across cores/boundary,
predictor where preparation is expensive, period table never
(measured twice). Combination rule: add a part only when its
scale condition is met and re-measure the whole iteration,
not the part alone.
