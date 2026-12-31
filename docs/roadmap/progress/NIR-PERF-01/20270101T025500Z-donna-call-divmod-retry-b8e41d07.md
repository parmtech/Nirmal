# Progress event

- Blueprint: v1
- Milestone ID: NIR-PERF-01
- Event: TESTED
- UTC date/time: 2027-01-01T02:55:00Z
- Worker and role: Donna (Muse subagent), CALL+DIVMOD retry
- Unique attempt/event ID: b8e41d07
- Prior/superseded/reopened event paths: none; builds on PR #552
  (62d9cea), PR #556 magic32 (81df714/6cae19e) and cherry-picks
  PR #557 fusion (458a602) so call+divmod stack in one branch.
- Scope / acceptance slice: emitter remainder loop-summary through
  a pure add call; exact 10-digit decimal literal constant table;
  #557 dead-seto/fcmp fusion. INCOMPLETE: runtime-bound call and
  divmod still behind best competitor; no superiority claim.
- Base SHA: 4f477f34a0b9665df7d708000debbc3c9b5f50db (main);
  stacked on #552+#556, draft PR only, no merge/publish/spend.

## Changes (Nirmal only)
1. Emitter: a function whose body is exactly `ਵਾਪਸ ਅ + ਬ;`
   (either parameter order, two i32 params, i32 return, no
   module/external/cleanup/barrier) is recorded after its body is
   emitted. The remainder loop summary then also recognizes
   `acc = f(acc, counter % d);` / `acc = f(counter % d, acc);`
   (17-token body; direct form stays 14) when no local/parameter
   shadows f. Trap-preserving: the existing summary guard fires
   only when the proven total fits i32 (upper bound
   start + n*(d-1)), so no intermediate checked add can trap;
   otherwise the loop runs unchanged and traps as before.
   Callee defined after caller is not yet recorded and does not
   summarize (fail closed).
2. Emitter: decimal literals whose value is exact in the parser
   accumulator (10 digits up to 1000000009, e.g. 1000000000) use
   the constant table instead of materializing `add i32 0,N`, so
   the divmod guard compare folds to `cmp imm` in the backend.
3. Backend: cherry-pick of PR #557 458a602 (bare fcmp fusion,
   dead seto drop on fused overflow) onto #556.

## Tests (tests first, base oracle recorded before the change)
- call_summary (fixture shape): exit 175 base and new, summary
  fires (`br i1 false`, final stores 20000001 / 879999649);
  Python oracle sum(i%89, i=1..20M) % 251 = 175.
- call_summary_swap (increment first, swapped args/params):
  exit 3 base and new, summary fires; oracle matches.
- call_summary_overflow (start 2000000000): exit 132 (ud2 trap)
  base and new, summary does NOT fire.
- call_nonsummary (callee returns a+b+1): exit 175, no summary.
- big_literal (1000000000 guard + 2147483647): exit 25 base/new;
  IR now `icmp sgt i32 %tp,1000000000`.
- All six fixtures exit 226/175/94/154/8/107; sizes call 401 B
  (dead loop body retained), divmod 499 -> 484 B.
- Bootstrap: gen2 = gen3 byte-identical. Pure-kit gate with
  pre-change seed: PASS, library 58/58, differential corpus 67
  mismatch 0.

## Numbers (60 samples/cell = 20 rounds x 3 sessions, interleaved
rotated, pinned core 2, exit checked; shared VM heavily loaded by
other workers, medians inflated ~2x, mins/paired ratios are the
comparable figures; raw retained by worker bench.json)
Median/min ms, constant fixtures:
- call: base 97.0/43.8, new 0.63/0.46, gcc-native 3.46/3.12,
  clang-native 3.16/2.68, rust 3.23/3.02, zig-fast 2.44/2.17,
  gcc-trapv 98.0/48.1, rust-checked 70.0/21.7, zig-safe
  70.3/20.9. New is ahead of every competitor on this fixture
  because the summary is O(1); competitors vectorize/closed-form
  to ~2-3 ms process time.
- divmod: base 171.7/73.3, new 108.7/51.1 (-30% min), gcc-native
  59.3/23.3, rust-checked 72.4/21.9, zig-safe 27.0/20.9,
  clang-native 168.1/97.1, gcc-trapv 173.6/76.0. Still BEHIND
  zig-safe/gcc/rust-checked; not closed.
Runtime-bound variants (bound from argv, same exits):
- call_rt: new 108.9/50.4 ~ base 104.9/51.1 ~ gcc-trapv
  101.6/44.4 (checked scalar parity); gcc/clang/rust/zig-fast
  2.5-4.1 median closed-form the runtime bound too. Runtime
  guarded closed-form summary is NOT implemented; honest gap.
- divmod_rt: base 112.1/60.4, new 101.1/54.9, gcc 28.2/23.3,
  zig-safe 44.1/30.7, rust-checked 37.9/27.2. Behind.

## Remaining
Runtime-bound guarded loop-summary (emit i64 closed form with
overflow trap guard) for call; divmod guard/add instruction
count vs zig-safe; pending-arg slot-elimination invariant from
PR #556 discarded variants. Merge order: #552 -> #556 -> this
(#557 fusion is cherry-picked here; if #557 merges first, drop
that commit). Owner/Codex review; draft only.
