# Progress event

- Blueprint: v1 (unchanged)
- Milestone ID: NIR-BOOT-02 (compiler optimization in Nirmal)
- Event: TESTED
- UTC date/time: 2026-12-30T22:05:50Z
- Worker and role: Donna optimizer slice C worker
- Unique attempt/event ID: donna-cmove-if-conversion-20261230
- Scope: branchless cmove/if-conversion where safe plus
  compare-fusion extensions in the native x86-64 backend, targeting
  the branch/Collatz gap. Draft only, do not merge. Blueprint
  unchanged, no spend.
- Base SHA: 91d1650a52803124068c0fd436015d90f343dfc8 (main)
- Branch / PR: opt/cmove-if-conversion, draft PR, do not merge
- Approval references: owner approved 2026-12-31; draft only

## Changes (compiler/native/x86-64.nirmal only, plus test cases)

1. If-conversion: a two-arm diamond whose arms are short
   straight-line integer computations storing to the same i32/i64
   local (or one arm empty, keeping the local's value) is emitted
   branchlessly. The condition is captured with SETCC into R8D,
   consuming any fused compare flags exactly as the branch would;
   both arms are computed speculatively; the true value is kept in
   R9 and CMOVNE selects over the false value before the single
   store. Every arm instruction is trap-free by construction
   (wrapping arithmetic, initialized-local loads, in-width constant
   shifts, division/remainder by a nonzero constant other than -1,
   compares, selects, width conversions). Explicit guard branches
   to the shared trap label are the one exception: their boolean is
   recorded and ANDed with the arm selection after both arms run,
   so the trap fires exactly when the selected arm's guard would
   have (an even Collatz value whose speculative 3n+1 would
   overflow returns normally; an odd overflowing value traps).
   Arm temporaries must be dead at the join (whole-function use
   count equals occurrences inside the diamond). Anything outside
   the bounded grammar keeps the branched region unchanged; the
   scan emits nothing, so declines are exact fallbacks.
   Single-use arm temporaries consumed by the immediately following
   arm instruction skip their stack slot store (register forwarding
   through the existing EAX cache).
2. Select generalization: select i64 and select i8 now emit CMOVNE
   (previously rejected by the backend although the emitter
   generates them); compare-to-cmove fusion captures a directly
   preceding compare's flags with SETCC into ECX, and a bare
   single-use icmp feeding a select skips its Boolean store/load.
3. Remainder-zero fusion: srem/urem by a power of two whose only
   use is an icmp eq/ne against zero on the next line is never
   computed; the icmp emits TEST dividend,mask, whose ZF is exactly
   "remainder is zero" for both signs. The compare then feeds the
   existing branch/select flag fusion.

## Proof

- Differential before (main 91d1650 kit) vs after: 25/25 identical
  exits including SIGILL traps (Collatz edge values even-large /
  odd-fit / odd-overflow / negatives, i64 diamond, empty arm,
  nested diamonds, guards in both arms, guard overflow selected
  vs unselected, sdiv-by--1 arm declined and still traps only when
  selected, select multi-use/const/fcmp-NaN, remainder-zero
  negative/multi-use/i64). Select i64/i8 are new: backend-rejected
  before, correct exits after.
- New regression cases added to compiler/selfhost/test_self_driver.py
  (select i64/i8/fusion shapes, Collatz diamond guard trap
  selected/unselected) in the existing raw-IR verify style.
- Pure rebuild with rebuild-native-driver.sh, no clang/cargo/rustc:
  gen1 from the main kit, gen2 from gen1, gen3 from gen2;
  gen2 == gen3 byte-identical for nirmal-self (54,807 B),
  nirmal-emitter (623,333 B), nirmal-native (426,073 B) and
  nirmal-link (74,195 B). The seed (main) backend compiles the new
  backend source, so the bootstrap subset is preserved.

## Benchmark (VM heavily contended, load ~8-10 on 4 cores)

Compile median of 5, run median/min of 21 interleaved reps, exits
identical in every run (workload 226, call 175, branch 94, divmod
154, array 8, float 107). C = clang -O2, Rust = rustc -O. Final
session run median/min ms, before -> after, C, Rust:

- workload: 3.22/2.97 -> 3.30/2.86, C 11.67/10.87, Rust 12.54/11.13 — AHEAD
- call: 176.52/99.69 -> 177.84/109.14, C 16.78/14.57, Rust 16.38/14.87 — BEHIND
- branch: 51.87/27.86 -> 24.86/22.72, C 10.45/10.02, Rust 10.68/10.17 — BEHIND, gap narrowed
- divmod: 111.31/59.96 -> 111.83/59.86, C 114.25/61.33, Rust 180.96/81.80 — TIED/AHEAD
- array: 76.99/23.93 -> 75.98/24.06, C 7.89/6.79, Rust 7.53/6.90 — BEHIND
- float: 304.92/217.49 -> 286.78/216.25, C 624.82/456.93, Rust 641.32/497.84 — AHEAD

Branch focus (61 interleaved reps): before median 34.96/min 27.69,
after median 27.83/min 22.69, C median 11.54/min 10.10, Rust
median 12.24/min 10.31. Branch gap vs C: median 3.03x -> 2.41x,
min 2.74x -> 2.25x. Branch binary 627 -> 615 B (C 15,936 B,
Rust 3,663,600 B); other workload sizes unchanged.
Honest summary: branch/Collatz is faster than main but still
~2.3-2.4x behind C/Rust; no faster-than-C claim for branch, call
or array. Remaining branch cost is temp stack traffic and the
checked-arithmetic guards C does not emit. Zig not measured
(not installed).

## Gate results

Gates: draft PR for owner review; not merged, no auto-merge.
Not verified: test_self_driver.py full hosted-kit run (kit layout
for that harness was not rebuilt in this slice; its new cases use
the same raw-IR shapes verified differentially above).
