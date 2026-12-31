# Progress event

- Blueprint: v1
- Milestone ID: NIR-PERF-01
- Event: TESTED
- UTC date/time: 2026-12-31T16:20:35Z
- Worker and role: Donna (owner-delegated branch/array A/B, round 2)
- Unique attempt/event ID: c4d81e07
- Prior/superseded/reopened event paths: NIR-PERF-01/20261231T145900Z-donna-branch-array-b7c41d09.md (built on, not superseded)
- Scope / acceptance slice: x86-64 backend A/B algorithms for branch (Collatz) and array fixtures vs GCC/Clang/Rust/Zig; keep measured winners only
- Dependencies and evidence paths: stacked on PR #558 head a1e28bd plus cherry-picked #552 bootstrap fixed-point fix 62d9cea (local 908d5b0); raw samples retained in worker workspace bench-final-{1,2,3}.json and bench-peers-final.json (median/p95/raw, interleaved, exit checked every sample)
- Base SHA: main 4f477f34a0b9665df7d708000debbc3c9b5f50db; stacked on #558 a1e28bd
- Tested exact SHA: working tree on 908d5b0 (this commit)
- Branch / PR: perf/branch-array-ab2 (draft, stacked on perf/branch-array-ab)
- Integrated main SHA (required for COMPLETE): n/a
- Test environment: Linux x86_64, 4 vCPU visible, shared VM (CPU time via wait4, pinned core 2); gcc 13.3.0, clang 23.1.8, rustc, zig 0.14.1
- Approval references: owner instruction 2027-01-01 (try algorithms, measure, keep winner; draft only, no merge/publish/spend)

## Changes and evidence

Kept (each A/B measured against the previous kept set, interleaved
rounds, same fixtures/inputs/exits; all in compiler/native/x86-64.nirmal):

- sdiv-by-2 bias is the sign bit itself (shr ecx,31), no sar mask.
- If-conversion condition capture straight into R8 (setcc r8b +
  movzx r8d,r8b); arm guard test/cmp against R8 directly.
- Proven array index held as promoted-local alias indexes the LEA
  directly; gep result still in RAX loads through [rax].
- Checked add/sub store-back: exact emitter shape (overflow branch,
  value extract, store back to the left operand's promoted local)
  adds in place, overflow flag live for the JO branch, store no-op.
- Register right-operand store-back (total = total + cell).
- No JO for proof-indented nsw (emitter proved trap unreachable,
  same trust as the duplicate bounds-trap skip); unproven keeps JO.
- Loop-header alignment padding: outer 16-byte, inner 32-byte.
  Both-32 and inner-64 regressed array and were discarded.
- Single-use constant fold to a literal slot (kind 56): a proven
  single-use result cannot be redefined or read on another edge, so
  the branch total guard compares against an immediate directly.
- Guard trap jump does not spill aliases: the trap edge reads
  nothing and the fallthrough continues in the same block, so the
  total load stays a register alias and store-back fires.
- Bug fix: LEA mul-by-9 SIB indexed RAX instead of RCX (masked
  while EAX usually held a copy of the left operand).
- Bug fix found by self-hosting: ifc guard test encoding carried an
  extra REX.B (test r9d,r8d instead of test ecx,r8d); the gen2
  backend trapped in count_token_uses. Regression trap test added
  in the worker harness (28/28).

Final A/B, base (#558 + bootstrap fix) vs this change, 3 sessions x
40 interleaved rounds, CPU ms median (p95 in raw JSON):

| workload | base median range | final median range | size base->final |
|---|---:|---:|---:|
| branch | 24.07-24.60 | 18.63-18.93 | 525->508 |
| array | 13.10-13.47 | 10.46-10.93 | 551->544 |
| workload | 3.97-4.24 | 3.98-4.19 | 615->608 |
| call | 44.81-45.00 | 42.25-42.60 | 403->409 |
| divmod | 55.64-56.80 | 49.59-50.79 | 514->486 |
| float | 162.38-163.66 | 162.75-164.36 | 4152->4152 |

Branch about -23%, array about -20%, divmod about -11%, call about
-5%, workload/float flat. RSS unchanged (about 9.6 MiB accounting
floor for every binary). Compile time about 3.5 ms per fixture.

Peers, same fixtures/exits, 40 rounds, CPU ms median/p95:
branch gcc 15.43/19.58, gcc-trapv 33.67/34.25, clang 11.14/12.22,
clang-trapv 17.08/18.72, rust 11.45/11.89, rust-checked
17.35/18.39, zig-fast 10.22/10.61, zig-safe 17.19/18.56.
array gcc 8.58/9.42, gcc-trapv 30.25/33.95, clang 7.77/8.97,
clang-trapv 8.28/8.80, rust 7.93/8.69, rust-checked 8.57/9.76,
zig-fast 6.98/7.57, zig-safe 7.03/7.61.
Nirmal final branch 18.6-18.9 / array 10.5-10.9 is still behind
every peer except gcc-trapv; no faster-than-peer claim. Binary
size remains far smaller (508/544 B vs C about 15.8 KB, Rust about
3.66 MB, Zig-fast about 0.88 MB).

## Tests

- Trap/differential harness 28/28 (overflow, bounds, div0,
  INT_MIN/-1, sdiv/srem negatives, ifc guard trap/skip, checked-add
  overflow, array/branch guards, Collatz loop overflow).
- Pure-kit CI locally: PASS bootstrap byte-identical, library
  58/58, differential corpus 67 mismatch 0.
- Blueprint unchanged; new implementation in Nirmal only.

## Status

INCOMPLETE for NIR-PERF-01 overall: branch/array improved about
23%/20% over #558 but remain behind checked peers. Next candidates:
fuse total guard cmp+add into add+JO, mul3 range-guard strength
reduction, array dead-guard layout/loop rotation, storage-base
register hoist. Draft PR only; owner review; no merge.
