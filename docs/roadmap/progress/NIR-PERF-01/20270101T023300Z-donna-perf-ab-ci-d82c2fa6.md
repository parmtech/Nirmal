# Progress event

- Blueprint: v1
- Milestone ID: NIR-PERF-01
- Event: TESTED
- UTC date/time: 2027-01-01T02:33:00Z
- Worker and role: Donna (Muse subagent), speed A/B slice
- Unique attempt/event ID: d82c2fa6
- Scope: runtime-bound A/B algorithms for branch/array/divmod/call
  vs C/Rust/Zig, fair safety-labelled arms, keep measured best.
  INCOMPLETE overall: Nirmal still behind safety-matched peers on
  array/divmod/call-B and behind unchecked peers everywhere except
  compile time/binary size; no superiority claim.
- Base SHA: main 6e4d6dab1fa8f948e468c42e502a56cb57a0451c
  (PR #565 merged). Draft PR #572, branch muse/perf-ab-ci-20270101.
  Local execution was blocked by a security notice, so CI is the
  execution route (Parmtech GitHub Remote primary); no merge/publish.

## Method (fairness)

`benchmarks/bench.py --ab`: bound via argv (branch 50000, array
10000 passes, divmod 10M, call 20M), identical for every arm, so no
arm wins by constant closed-form/loop-summary. A = canonical
algorithm; B = variant written identically in Nirmal/C/Rust/Zig
(branch fused odd-halving; array 4-accumulator unroll, guard per
pass; divmod incremental quotient/remainder counters; call inlined
add + remainder counter). Python oracle exits 94/8/154/175 checked
on every sample. Arms: nirmal (i32 traps always on), gcc/clang
-O2 -march=native, gcc-trapv, rust -O target-cpu=native,
rust-checked (overflow-checks=on), zig ReleaseFast/ReleaseSafe
-mcpu=native. Safety-matched verdict = nirmal/gcc-trapv/
rust-checked/zig-safe only. 15 interleaved rotated rounds + 2
warmups, median ms below (min/p95/compile/size in PR #572 CI
evidence comment 8271206816, run 53076237312, head 09457b9,
conclusion success). Nirmal driver rebuilt in CI from PR source
with the pinned seed (digests verified); pure driver takes no -O2.

## Numbers (median ms, A -> B)

| workload | nirmal | gcc | gcc-trapv | clang | rust | rust-checked | zig-fast | zig-safe |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| branch | 10.031 -> 10.231 | 7.324 -> 6.180 | 15.790 -> 13.048 | 5.599 -> 4.688 | 5.492 -> 4.893 | 10.293 -> 7.703 | 5.240 -> 4.405 | 10.980 -> 7.508 |
| array | 4.829 -> 9.195 | 3.200 -> 0.760 | 5.937 -> 9.371 | 3.050 -> 1.160 | 3.214 -> 0.598 | 3.630 -> 2.183 | 2.855 -> 0.313 | 3.636 -> 1.787 |
| divmod | 28.745 -> 26.634 | 11.366 -> 14.746 | 21.935 -> 61.181 | 42.659 -> 20.462 | 11.880 -> 20.654 | 11.657 -> 20.962 | 42.408 -> 20.146 | 15.255 -> 20.613 |
| call | 26.426 -> 15.449 | 10.935 -> 8.671 | 31.817 -> 33.220 | 2.796 -> 6.278 | 3.610 -> 16.669 | 14.384 -> 12.990 | 2.540 -> 8.396 | 13.733 -> 13.188 |

Compile ms: nirmal 2.49-4.60 (fastest by far); gcc 29-33,
clang 49-70, rust 78-86, zig-fast 139-154, zig-safe 6689-6860
(first-build cache effects in some A rows). Binary size B:
nirmal 8193, C 15960-16176, zig-fast ~863k, zig-safe ~2.46M,
rust ~4.49M.

## Keep-best decisions (measured)

- branch: keep A for Nirmal (B -2.0%); every peer keeps B
  (+10.9% to +31.6%). Best overall B/zig-fast 4.405; best
  safety-matched B/zig-safe 7.508. On A safety arms Nirmal 10.031
  already beats rust-checked 10.293, zig-safe 10.980, gcc-trapv
  15.790. Gap: backend does not exploit the fused odd step.
- array: keep A for Nirmal (B -90.4%, bounds checks on j+1..j+3,
  no vectorization); peers keep B except gcc-trapv. Best overall
  B/zig-fast 0.313; best safety B/zig-safe 1.787 vs Nirmal A 4.829.
  Gap: unroll/vectorize + hoist bounds proof for j+1..j+3.
- divmod: keep B for Nirmal (+7.3%, 26.634); best overall A/gcc
  11.366, best safety A/rust-checked 11.657, A/zig-safe 15.255.
  Nirmal is 2.47x behind rust-checked A. Gap: magic-division /
  guard instruction count in the canonical loop.
- call: keep B for Nirmal (+41.5%, 15.449); best overall A/zig-fast
  2.540 (closed-form), best safety B/rust-checked 12.990,
  B/zig-safe 13.188. Nirmal B is 19% behind rust-checked B.
  Gap: runtime-bound guarded loop-summary still not implemented.

## Next compiler slice (from these numbers)

1. Array: bounds-proof hoist for unrolled indices + vectorized
   reduction when guard is per-pass (biggest measured gap, 15x).
2. Divmod: canonical-loop magic/guard strength reduction (2.47x).
3. Branch: fused odd-step if-conversion (peers gain 11-32%).
4. Call: runtime-bound guarded summary (19% safety gap).

Owner/Codex review; draft only, no merge/publish/spend.
