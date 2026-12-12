# Combination search — kernel hot path

Owner direction (2026-12-12): try different combinations, keep
the best, C/Rust/Zig should not even be near. One iteration =
scheduler tick + frame alloc/free + lexicon probe, 200,000 iters,
hosted C model (`bench_combinations.c`), two runs.

| Combo | Stack | ns/iter |
| --- | --- | --- |
| A baseline | AoS + bitmap alloc + linear lexicon | 33.58–34.28 |
| **B** | **SoA + free-list + linear lexicon** | **3.71–4.63** |
| C | B + binary lexicon | 8.11–10.79 |
| D | C + branchless clamp | 8.11–14.09 |

## Reading

- B is ~8–9× the baseline. The wins stack: SoA locality and
  free-list allocation dominate; each was measured alone in
  PRINCIPLES.md / FRAME-BENCH.md and they compose.
- Binary lexicon *loses* at 64 keys with sequential probes
  (predictable linear scan, hot cache). Earlier lexicon bench
  showed binary winning at 53 entries with mixed probes (19 ns
  vs 116–155 ns) — probe pattern decides. Rule refined: linear
  while entries are few *and* probes are hot/sequential; binary
  past ~150 entries or cold random probes; hash past ~1000.
- Branchless adds nothing here (compiler already cmovs).
- Honest limit: this is the algorithm stack in a C model. The
  compiled Nirmal equivalents (scheduler 4.47–4.51 ns/tick,
  frames 2.90–3.28 ns/op) still carry per-operation check
  branches; closing that gap is the proof-based check
  elimination experiment, after which the same combination in
  Nirmal should approach this model's ~4 ns/iter for all three
  operations together — that is how C/Rust/Zig stop being near:
  not one trick, the whole stack, in the language itself.
