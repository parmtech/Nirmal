# Progress event

- Blueprint: v1
- Milestone ID: NIR-PERF-01
- Event: TESTED
- UTC date/time: 2026-12-31T14:59:00Z
- Worker and role: Donna (owner-delegated branch/array A/B)
- Unique attempt/event ID: b7c41d09
- Prior/superseded/reopened event paths: NIR-PERF-01/20261231T134500Z-donna-ab-winners-7f3a91c2.md (built on, not superseded)
- Scope / acceptance slice: x86-64 backend A/B algorithms for branch (Collatz) and array fixtures vs GCC/Clang/Rust/Zig; keep measured winners only
- Dependencies and evidence paths: PR #552 head 8e2f603 (stacked); raw samples retained in worker workspace bench-*.json (median/p95/raw, 40-60 interleaved rounds)
- Base SHA: main 4f477f34a0b9665df7d708000debbc3c9b5f50db; stacked on #552 8e2f603
- Tested exact SHA: working tree on 8e2f603 (this commit)
- Branch / PR: perf/branch-array-ab (draft, stacked on perf/ab-algorithm-winners)
- Integrated main SHA (required for COMPLETE): n/a
- Test environment: Linux x86_64, AMD EPYC 9D25, 4 vCPU visible, shared VM (CPU time via wait4, pinned core 2); gcc 13.3.0, clang 23.1.8, rustc 1.88.0, zig 0.14.1
- Approval references: owner instruction 2027-01-01 (try algorithms, measure, keep winner; draft only, no merge/publish/spend)

## Changes and evidence

Kept (each A/B measured against the previous kept set, interleaved,
exit checked every sample, same fixtures/inputs):

- Proof-indent preservation: instruction_range and emit_region_arm
  stripped the emitter's leading-space proof indent, defeating the
  intended duplicate bounds-trap skip for proven array indices.
  Array 19.07 -> 17.02 ms median, branch neutral.
- Compare promoted register vs immediate directly (cmp reg,imm)
  instead of mov to ECX + cmp + mov back to EAX, with guard
  in-EAX tracking corrected. Array -7%, branch noise.
- LEA synthesis for plain mul by 2/3/5/9 (checked/nsw mul never
  reaches the immediate path, so no flags are lost). Branch -2%.
- If-conversion dead-alias drop: arm temporaries are proven dead
  at the join, so their register aliases are dropped instead of
  spill push/pop before the target rewrite. Branch -1%, size -9.
- Store-back add/sub of a constant to a register-promoted local
  (load/add/store same local, result single-use): one add/sub on
  the callee-saved register plus the same nsw JO trap, following
  store is a no-op. Array -12%, workload -2%, branch neutral.

Discarded with numbers (not in this change): single-use const-fold
literal slot (branch +2%, divmod +9% alignment loss), rem-TEST
alias drop (branch +3%), 16-byte loop-header alignment (branch
win, array +20%), checked-add store-back (no fixture win),
gep-address-in-RDX (no fixture win).

Final vs #552 base, CPU ms median/p95, 40 interleaved rounds:
branch 24.51/26.73 vs base 24.51/27.99 (flat), array 13.45/14.86
vs base 18.36/20.03 (-27%), workload 4.14 vs 4.18, call 45.23 vs
46.09, divmod 56.49 vs 56.41, float 162.22 vs 162.21.
Peers same session: branch zig-fast 10.40, clang 11.36, rust
11.63, gcc 15.94, zig-safe 17.84; array zig-fast 6.94, zig-safe
7.03, clang 7.69, gcc 8.23, rust 7.94. Nirmal remains behind the
best peer on branch (2.4x) and array (1.9x): INCOMPLETE against
faster-than-every-peer. Fixture inputs are compile-time constants;
safety rows differ (Nirmal overflow/bounds traps always on, Zig
ReleaseFast checks off, ReleaseSafe on).

| Criterion | Test and expected outcome | Actual result / exit status | Evidence |
|---|---|---|---|
| Fixture correctness | six fixtures exit 226/175/94/154/8/107 every sample | PASS | bench harness asserts |
| Traps preserved | 15 cases: Collatz overflow/even-large/neg, mul overflow, bounds neg/high/neg-start, total inc overflow, div0, INT_MIN/-1 | PASS 15/15 | worker tests/traps.py |
| Library gate | pure_kit_library_test.py on rebuilt kit | PASS 68/68 | worker log |
| Differential | seed vs final kit, 67-fixture corpus | mismatch 0 (15 both-run, 52 both-reject) | worker log |
| Bootstrap | rebuild from rebuilt kit twice | fixed point byte-identical (all 4 tools) | cmp |
| Pure-kit CI | seed gen1=gen2 | FAIL expected: backend codegen changed on #552 + this change; seed republish required (owner) | PR #552 CI |

## Gate results

Performance gate PARTIAL (array win, branch flat, still behind
peers). Bootstrap gate BLOCKED on owner seed republish, as #552.
No merge, publish, spend or device use.

## Review and next action

Independent review: owner/Codex. Next: seed republish, then
branch hot-loop instruction count (both-arm cmov + guard
materialization + total check) is the remaining gap; array
needs pointer induction / checked-add store-back that fires in
the nested-region shape.
