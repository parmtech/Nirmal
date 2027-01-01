# Progress event

- Blueprint: v1
- Milestone ID: NIR-PERF-01
- Event: TESTED
- UTC date/time: 2027-01-01T04:00:05Z
- Worker and role: Donna (Muse subagent), speed compiler slice
- Unique attempt/event ID: 9c41f7a4
- Scope: SIMD vectorized reduction, two-target branch
  if-conversion, and lean divmod/checked codegen on draft
  PR #573 (head 6cce094 before this commit). Backend only
  (compiler/native/x86-64.nirmal); emitter unchanged.
  INCOMPLETE overall: array/divmod/branch remain behind
  safety-matched peers until CI rebench proves otherwise;
  no superiority claim.
- Base SHA: 6cce094940062d469d43fc21fc3f7474a0effc14
  (PR #573 head, stacked on PR #572). Draft only; no
  merge/publish/spend.

## Changes

1. SIMD vectorized reduction (SSE2, x86-64 baseline): an inner
   counted loop whose body is exactly four checked i32
   accumulator adds from consecutive elements of one i32
   storage array (acc[g] += array[counter+g], counter += 4,
   every index proof-indented by the emitter) is emitted as
   one vector loop. The four promoted accumulator registers
   pack into XMM2 lanes; each iteration MOVDQU-loads 16
   bytes, PADDDs, and traps on any lane's signed overflow
   via the sign identity ((acc^result)&(data^result)) sign
   bits (PMOVMSKB + AND 0x88888888 + JNE trap), exactly
   where a scalar checked add would trap. Accumulators and
   counter keep their promoted registers, so post-loop state
   is identical to the scalar form. Anything outside the
   exact shape keeps the scalar inner loop.
2. Two-target branch if-conversion: the existing single-target
   if-conversion now accepts diamonds whose arms each store
   to up to two locals (the Collatz branch-B shape: value and
   total). Both arms compute speculatively; checked-arm
   overflow guards become SETO booleans and trap only when
   that arm is selected, so speculation never traps. A
   mid-arm store is allowed only when no later arm definition
   loads that target (the store is deferred to selection);
   an arm omitting a target keeps its current value.
3. Lean checked/divmod codegen (strength reduction of the
   emitted code, no algorithm change): checked-overflow JO
   and guard branches preserve the pending EAX result instead
   of spilling/reloading it; overflow flags materialize into
   EDX, not EAX; ECX-only sequences preserve EAX; compares
   against a pending/cached EAX emit CMP EAX,imm directly;
   signed checked/nsw multiply-by-constant folds to
   IMUL reg,reg,imm (never unsigned checked multiply, whose
   overflow reads the high half); remainder-zero tests drop
   a single-use dividend alias instead of push/pop spilling;
   a pending value is dropped without a spill store only
   when the consuming operand temp itself is single-use;
   outer loop heads align to 32 bytes like inner loops.

## Local evidence (noisy shared VM; CI rebench decides)

21 interleaved rotated rounds, runtime bounds, oracle exits
asserted, median ms, PR #573 head kit -> this kit:

| workload | A base -> new | B base -> new |
|---|---:|---:|
| branch | 18.494 -> 15.815 | 18.785 -> 17.177 |
| array | 11.006 -> 12.347 | 6.199 -> 4.896 |
| divmod | 41.050 -> 36.223 | 32.429 -> 29.998 |
| call | 0.699 -> 0.742 | 28.951 -> 29.968 |

Keep-best arms improve locally: array B (SIMD) -21%,
divmod B -7.5%, branch A -14% / B -8.6% (A currently beats
B locally; CI decides the keep). Call A stays ~0.4-0.7 ms
noise floor, best. Non-keep arms array A and call B
regressed locally (alignment/lean-codegen lottery on this
VM); recorded honestly, CI numbers govern keep/drop.

Correctness, all against the PR #573 head kit with identical
exit codes: existing trap fixtures (add/sub/mul3/ifc/
array_ok/array_oob); new fixtures for SIMD lane overflow
(positive and negative, SIGILL both kits), SIMD exact
result, two-target speculative overflow (unselected arm
does not trap, selected arm traps), divmod checked-add
overflow, and checked multiply-by-immediate overflow.
Bootstrap fixed point: kit rebuilt from this source with
itself is byte-identical across generations
(nirmal-self/emitter/native/link). Library gate PASS 84/84
with the self-built kit. One unsafe optimization was caught
by self-compilation and reverted before this commit: a
checked-pair value pending-single hint dropped a spill store
while the value extract temp still had later uses; the
shipped form drops only on a single-use consuming operand.

Owner/Codex review; draft only, no merge/publish/spend.
CI perf-ab + pure-kit rebench on this head decides keep-best
verdicts against zig-safe/rust-checked.
