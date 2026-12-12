# Four-language scheduler benchmark — Nirmal vs C vs Rust vs Zig

Owner benchmark bar: C, Rust and Zig are the comparison; the target is
to meet or beat them, with numbers, not claims.

## Method

Same tick policy, same guards (bounds, checked overflow, sleeper
sweep), same workload as `kernel/bench.c`: 8 weighted tasks, 200,000
ticks per batch, 2 warmups + 9 samples, rotating order, median
ns/tick, identical trace checksum required from all four.
Ports: `bench_rust.rs` (rustc 1.88, -O, overflow-checks on),
`bench_zig.zig` (zig 0.13, ReleaseSafe), C baseline in `bench.c`
(clang -O2), Nirmal scheduler object at -O2. Harness: `bench_all.c`,
runner: `kernel/bench_all.sh` (skips cleanly without rustc/zig).
Hosted policy only: context switch and IRQ delivery excluded.
Shared-CPU VM; ranges over three full runs.

## Results (median ns/tick, three runs)

| Language | Range | Rank |
| --- | --- | --- |
| Zig | 4.49–4.57 | 1 |
| Nirmal | 4.49–4.72 | 2 (tied best in run 1) |
| Rust | 4.70–5.22 | 3 |
| C | 5.12–5.46 | 4 |

Re-run 2026-12-12 on merged main (same method, three runs):
Nirmal **4.467–4.512**, Zig **4.465–4.565**, Rust 4.685–4.776,
C 5.029–5.058 ns/tick. Nirmal and Zig are tied within noise;
Nirmal had the best median in one of the three runs.

Checksum identical in every batch (`15266547179020965312`).

## Honest reading

- Nirmal beats C and Rust in this harness and ties Zig's best run,
  but Zig's median is consistently at or below Nirmal's: the
  "above Zig" target is **not yet met**. Gap is small (~0–5%).
- The C number here (5.12–5.46) is worse than in the two-language
  `bench.c` run (4.53–4.54): four-way rotation disturbs cache state.
  Cross-harness comparisons are invalid; only within-run ranks count.
- Next optimization candidates for the Nirmal step: scalar globals
  are `[i32; 1]` arrays (address arithmetic per access), and every
  array access carries the language's bounds discipline. A compiler
  improvement there, not a policy change, is the honest lever.
- Re-run after any scheduler/compiler change; update this file with
  the new range, never a single best run.
