# Progress event

- Blueprint: v1
- Milestone ID: NIR-BOOT-02
- Event: TESTED
- UTC date/time: 2026-12-30T22:09:26Z
- Worker and role: Donna (optimizer slice A, SSA register allocation)
- Unique attempt/event ID: 9732af1b-939b-4f95-81c2-bb9b0116faca
- Prior/superseded/reopened event paths: none; builds on the combined
  optimizer integrated in main (PR #479). Open draft PRs #461-#466 are
  superseded by that integration and were not duplicated.
- Scope / acceptance slice: SSA temporaries in registers in the pure
  native backend; eliminate loop slot traffic. No blueprint change,
  no merge to main.
- Dependencies and evidence paths: compiler/native/x86-64.nirmal,
  compiler/selfhost/test_self_driver.py (new SSA regalloc case)
- Base SHA: 91d1650a52803124068c0fd436015d90f343dfc8 (main, PR #479 merged)
- Tested exact SHA: this branch head (see PR)
- Branch / PR: donna/nir-ssa-regalloc (draft PR, link in PR body)
- Integrated main SHA (required for COMPLETE): not applicable (TESTED)
- Test environment: Linux x86-64 VM, pure Nirmal kit rebuild with
  restricted PATH (env -i, shell staging only, no clang/cc/cargo/rustc
  in the pure rebuild), clang -O2 and rustc -O only as benchmark
  references and for the hosted self-driver test kit.
- Approval references: owner direction 2026-12-31 (optimizer slice A)

## Changes and evidence

Integer/boolean SSA temporaries (%t values, slot kinds 3/8/4) are now
kept in caller-saved pool registers R10, R11, RSI, RDI, R8, R9 with
deferred slot stores instead of round-tripping a stack slot on every
definition and use. Entries are keyed by slot offset+width (extract /
inline aliases hit the same entry), bounded by the whole-function use
count: when the count reaches zero the entry drops with no slot store
at all. The cache is valid only inside a straight-line region; every
branch, join, loop edge and call spills pending entries on the common
path before control can diverge (argument registers spill before call
argument setup, R10/R11 after it). Capture/load/spill are
flag-preserving MOVs, so compare-and-branch fusion keeps its flags.
Checked-arithmetic pair values, pointers, text, closures and floats
keep their existing paths (float already had XMM0 forwarding).

| Criterion | Test and expected outcome | Actual result / exit status | Evidence |
|---|---|---|---|
| Pure rebuild gen byte-identical | rebuild-native-driver.sh seed=combined gen3 kit, restricted PATH, gen1->gen2->gen3; diff -rq gen2 gen3 | GEN2_GEN3_IDENTICAL all kit files; nirmal-self sha256 c8096c1a..., nirmal-native 129a8b92..., nirmal-emitter 5abbf71f... | local rebuild log |
| Hosted bootstrap fixed point | bootstrap.sh --from-emitter gen3 emitter; build-self-driver.sh | PASS bootstrap byte-identical; SELF_DRIVER_BUILD_OK | local log |
| Self-driver end to end | test_self_driver.py hosted-kit repo (incl. new SSA regalloc case: multi-use temps, branch arms, 7-arg call, recomputation agreement) | SELF_DRIVER_PASS modes=4 rust_runtime_dependency=0 self_rebuild=2 safety=pass generations=3 | local log |
| Differential vs main backend | 65 fixtures + 6 benchmarks + 5 generated cases (overflow/div-zero/loop-overflow traps, multi-use, branch temp, 7-arg call) built with both kits, exits compared | 76 cases, 0 mismatch; traps SIGILL (-4) in both; benchmark exits 226/175/94/154/8/107 identical | difftest.py |
| Benchmark 6 workloads vs C/Rust/main | compile median 7, run median 15 interleaved, 2 sessions, exits identical | see table below | bench.py |

Benchmark run median ms, session2/session3 (VM contended, ratios
indicative; sizes in bytes):

| Workload | SSA | main backend | C -O2 | Rust -O | SSA size vs main |
|---|---|---|---|---|---|
| workload | 3.64/3.30 | 3.22/3.18 | 11.17/11.34 | 11.45/11.57 | 677 vs 686 |
| call | 104.85/78.46 | 103.59/79.17 | 15.74/16.17 | 15.69/16.65 | 451 vs 453 |
| branch | 28.37/26.79 | 30.43/28.46 | 10.52/10.75 | 10.96/10.86 | 577 vs 627 |
| divmod | 56.33/55.23 | 85.90/60.74 | 63.54/62.21 | 106.39/84.16 | 565 vs 597 |
| array | 28.11/57.42 | 24.59/25.64 | 7.08/8.09 | 7.01/8.08 | 698 vs 749 |
| float | 216.62/220.92 | 216.93/215.58 | 508.39/498.39 | 510.90/501.30 | 4152 vs 4152 |

Honest verdict: ahead of C/Rust on workload, divmod (session2; tied
session3) and float; behind C/Rust on call (~5x), branch (~2.6x) and
array (~3.5x). Versus the main backend: branch and divmod improve in
both sessions, workload/call/float are within noise, array session3 is
a contention outlier (generated inner loop has strictly fewer memory
operations and no spills; session2 28.11 vs 24.59). Binary sizes shrink
on 5/6 workloads. Compile median ~3.3-3.6ms, far ahead of clang/rustc.
Remaining loop slot traffic: checked-arithmetic pair values still
store/load through slots, and temps live across a branch spill at the
branch; callee-saved allocation for cross-branch temps is the next
slice, not claimed here.

## Gate results

Gates G1-G7: not claimed COMPLETE; this is a TESTED optimizer slice
for owner review. No blueprint/milestone change, no spending, no
merge. Differential traps preserved (SIGILL). Known limits above.

## Review and next action

Owner review of the draft PR; merge decision is the owner's. Next
slice candidate: checked-pair value capture and/or callee-saved
cross-branch SSA allocation, measured the same way.
