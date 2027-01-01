# Progress event

- Blueprint: v1
- Milestone ID: NIR-PERF-01
- Event: TESTED
- UTC date/time: 2027-01-01T02:52:44Z
- Worker and role: Donna (Muse subagent), speed compiler slice
- Unique attempt/event ID: 9c41f7a2
- Scope: implement the PR #572 next slice — array bounds-hoist,
  divmod magic/guard, branch fused if-conversion, call guarded
  summary — keep measured best only. INCOMPLETE overall: array
  and divmod remain behind safety-matched peers on the PR #572 CI
  numbers, branch A regressed on the local VM, and CI rebench on
  this branch is still pending; no superiority claim.
- Base SHA: 4c1af18f2aaba651b67fc6b53372083e3b0a1e6c
  (PR #572 head, branch muse/perf-ab-ci-20270101). This work is
  stacked on #572 as a draft; no merge/publish/spend.

## Changes

Emitter (`compiler/selfhost/emitter.nirmal`):

- i32 constant add/sub/mul now emits the checked intrinsic
  (backend folds the constant into add/sub/imul imm and traps on
  JO) instead of a guard icmp + branch. The fused x*a+b range
  guard stays: one guard covers both operations, which
  if-conversion turns into a single conditional trap (two
  intrinsics measured slower there).
- Counted-loop bounds proof generalized to step k (1..1024) and
  index `counter+constant`: the largest counter value in the
  body (init plus whole steps below the exclusive bound) plus
  the constant must be inside the array. The proven index add
  emits proof-indented `add nsw`.
- Runtime-bound guarded remainder summary: a loop whose body is
  only `acc = acc +/- counter % d` (direct or through a pure add
  call) plus the unit increment, with constant-initialized
  counter/accumulator declared immediately before the loop and
  an unassigned runtime bound local, emits a straight-line i64
  closed form behind a fits-i32 guard (select into the locals;
  the final counter then fails the loop condition). Guard
  failure selects the initializers back and the original loop
  runs, traps included. Summary-local adjacency generalized from
  "first declarations in the function" to "immediately before
  the loop" (also applies to the constant-bound summary).

Backend (`compiler/native/x86-64.nirmal`):

- Correctness fix: LEA synthesis for plain mul by 2/3/5/9 sets
  no flags, so it now fires only for plain mul; checked/nsw mul
  keeps IMUL so the overflow trap reads real flags.
- Checked store-back with a constant right operand emits
  add/sub reg,imm + JO instead of mov+add.
- Loop-alignment padding uses multi-byte NOPs; a 27-byte
  single-byte sled executed per outer iteration had doubled the
  divmod-B outer loop.
- If-conversion accepts checked signed add/sub/mul arms: plain
  wrapping op + SETO guard boolean, trap conditional on the
  selected arm (speculation never traps).
- Gep displacement folding: a proof-indented add of a small
  constant to a promoted-local register, single-use into a
  proven gep, emits no instruction; the gep LEA carries
  base register + displacement.

Not done: true vectorized (SIMD) array reduction and two-target
branch if-conversion were not implemented; the scalar bounds
hoist + displacement folding is the measured array step, and
branch keeps single-target if-conversion with checked arms.

## Local numbers (this VM, 15 interleaved rounds, median ms)

Base = kit rebuilt from #572 head; v1 = this change. Local VM
is slower than CI and noisy; ratios only, CI rebench pending.

| workload | base A -> B | v1 A -> B |
|---|---:|---:|
| branch | 15.525 -> 18.019 | 17.543 -> 17.847 |
| array | 10.291 -> 14.629 | 10.453 -> 5.898 |
| divmod | 44.976 -> 34.870 | 44.472 -> 31.596 |
| call | 43.976 -> 25.434 | 0.512 -> 25.503 |

Keep-best vs PR #572 CI verdicts: array B now beats A locally
(5.898 vs 10.453; CI safety B/zig-safe was 1.787, still ahead —
vectorization still owed). Call A closed form 0.512 ms local
(process-start dominated) beats every #572 arm if CI confirms.
Divmod B improves locally but remains behind rust-checked A
11.657 CI. Branch A regressed locally (15.525 -> 17.543) while
B improved (18.019 -> 17.847); inner-loop code is near-identical
to base, so alignment/noise is suspected — CI decides, and the
branch piece gets reverted if CI confirms the regression.

## Correctness evidence

- Trap fixtures, base vs v1 exit codes identical: const
  add/sub/mul-by-3 overflow (SIGILL), if-conversion speculative
  mul overflow on the unselected arm does not trap while the
  selected arm does, array j+3 out-of-bounds at bound 1022
  still traps, array unroll oracle exit unchanged.
- Guarded summary: call-A exits identical for bounds
  0/1/88/89/90/20000000 (175 oracle), total-overflow bound
  100000000 traps in both, non-numeric bound exits 0 in both.
- Bootstrap: kit rebuilt from this source, then rebuilt again
  from that kit; nirmal-self/emitter/native/link byte-identical
  between the last two generations.
- Library gate: pure_kit_library_test PASS 84/84.

Owner/Codex review; draft only, no merge/publish/spend.
