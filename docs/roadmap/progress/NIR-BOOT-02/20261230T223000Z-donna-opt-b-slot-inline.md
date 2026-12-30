# Progress event

- Blueprint: v1 (unchanged)
- Milestone ID: NIR-BOOT-02 (optimizer slice B)
- Event: TESTED
- UTC date/time: 2026-12-30T22:30:00Z
- Worker and role: Donna optimizer slice B worker
- Unique attempt/event ID: donna-opt-b-slot-inline-20261230
- Scope: call/array loop slot-traffic elimination plus small-function
  inlining extension in `compiler/native/x86-64.nirmal` only, on main
  91d1650. Draft only, do not merge. Blueprint unchanged, no spend.
- Branch / PR: donna/nir-opt-b-slot-inline, draft PR, do not merge
- Base SHA: 91d1650a52803124068c0fd436015d90f343dfc8

## Changes

1. Deferred EAX/RAX pending store: scalar i32/i64 results, GEP
   pointers, shifts, extensions and checked-arithmetic pair values
   stay in EAX/RAX; `emit()` spills before any non-preserving emit;
   proven single-use results drop the store at consumption; unused
   results store nothing.
2. Register alias for loads from promoted locals: the load emits no
   code, uses move the callee-saved register directly (pair-left
   moves straight to ECX). Aliases spill before register rewrite,
   structured jumps, loop headers and merges. Alias/pending are
   disabled inside inlined bodies (caller token counts do not
   describe callee names; materialized like baseline there).
3. Commutative swap when the right operand is pending in EAX;
   immediate folding for checked/nsw add/sub/and/or/xor/cmp (mul
   only when constant folding is on); cmp-imm restores EAX from ECX
   so guard-index forwarding stays valid.
4. Inlining extension: bodies up to 64 lines, up to 8 parameters,
   i32/i64/i1 parameters (`%t` or `%p`), void results and discarded
   void calls. Pending arguments are materialized before binding
   (callee may use a parameter many times).
5. Self-hosting fixes found by gen3 rebuild: pending/cache
   sentinels initialized before every backend mode (zero-initialized
   offset 0 is a real slot; runtime/system writers emitted a stray
   store); pending sentinel -1 no longer matches a -1 slot offset;
   merge/conditional-region fallthrough spills pending and aliases;
   redefined slots clear stale aliases.

## Evidence

- Pure rebuild: gen2 from gen1 seed, gen3 from gen2, gen4 from
  gen3; gen3 and gen4 kit files byte-identical:
  nirmal-self 50711B sha256 7f2bfe6e6ec2c0f9...,
  nirmal-emitter 545509B 257b543821dabc55...,
  nirmal-native 381046B a0c338b02358b41a...,
  nirmal-link 70099B d73f6357b0b97fda....
- Differential old backend vs new backend: 71 fixture/benchmark/
  example files, 15 match, 56 both-reject, 0 mismatch. Synthetic
  edge cases (loop-invariant alias, multi-use, branch arms, nested
  loops, i64/i1/void inline, 8 params, array store/load, overflow/
  div-zero/OOB traps, call clobber, shift/select): 15/15 match.
  i64+i1+void inline fixture exit 42 both backends.
- Benchmark, compile median of 7, run median of 15 interleaved,
  exits identical (workload 226, call 175, branch 94, divmod 154,
  array 8, float 107). Same-session base kit vs new kit vs
  clang -O2 vs rustc -O run medians (ms, contended machine, float
  especially noisy):

| workload | base run | new run | C run | Rust run | new size | base size |
|---|---|---|---|---|---|---|
| workload | 3.27 | 3.35 | 11.62 | 12.18 | 621B | 686B |
| call | 106.26 | 79.51 | 18.03 | 16.24 | 413B | 453B |
| branch | 28.55 | 27.02 | 10.91 | 11.50 | 539B | 627B |
| divmod | 62.94 | 75.38 | 63.53 | 88.65 | 525B | 597B |
| array | 25.74 | 17.94 | 7.20 | 7.23 | 606B | 749B |
| float | 207.97 | 400.10 | 854.27 | 884.47 | 4152B | 4152B |

  Honest read: call about 25% faster than base and array about 30%
  faster in this session, still behind C/Rust on call (about
  4.4x C), array (about 2.5x C) and branch (about 2.5x C);
  workload and float ahead of C/Rust; divmod around C. Float and
  divmod session numbers are load-noisy and not claimed as
  regressions or wins. Compile medians about 3.2-8.1ms.

## Gate results

Draft PR for owner review only; no merge, no blueprint change.
Not run: full differential.py stage0 suite and library suite in
this slice; old-vs-new backend differential and pure rebuild above
are the recorded proof.
