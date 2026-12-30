# Progress event

- Blueprint: v1
- Milestone ID: NIR-LIB-01
- Event: IN_PROGRESS
- UTC date/time: 2026-12-30T13:13:49Z
- Worker and role: Donna, Nirmal worker 5/5 (owner resumed
  2026-12-30; draft only, no merge, no compiler/blueprint edit)
- Unique attempt/event ID: donna-taskqueue-3aebe006
- Prior/superseded/reopened event paths: none (new slice;
  open PRs #439-#448 checked first (re-checked immediately
  before push), no queue component among byte ring / byte
  slice / fixed buffer / memory-align / checksum16 / UTF-8
  validator / bits / text search / result code / dynamic
  array)
- Scope / acceptance slice: allocation-free fixed-capacity
  task-ready queue, `lib/freestanding/task_queue.nirmal`
  (module `ਕੰਮਕਤਾਰ`): 8 instances x 32 `ਪੂਰਨ੩੨` FIFO values,
  push-back/push-front, peek/peek-at, contains/count,
  remove-first-value, rotate, drop counting, explicit
  invalid handle/index rejects. Phase 2/3 prep for NIR-LIB-04
  bounded queues and NIR-OS-03 scheduler; neither milestone
  claimed (no threads, atomics, blocking or wakeup).
- Dependencies and evidence paths: NIR-CORE-05 (blueprint
  dependency of NIR-LIB-01; not claimed complete here);
  distinct from `kernel/queues.nirmal` (two task-ID 1..8
  queues with work sharing) and PR #439/#441 components.
- Base SHA: 169f4ed6048ad1fd3a8e3bcf21f69768e57df573
- Tested exact SHA: working tree on base above (branch head
  recorded in the draft PR); source sha256
  task_queue.nirmal
  7f583a3f99b2dc00f8eea5c35116065df5e9f01ea12bcbd04fdbd470e89eb72d,
  task_queue_test.nirmal
  1be94aa762e9a00178a962fd26afc6726a4e645cc942fc928a9ac6f1b4875402
- Branch / PR: donna/nir-lib-01-task-queue, draft PR (number
  in PR body; created after this entry)
- Integrated main SHA (required for COMPLETE): not applicable
  (IN_PROGRESS, not COMPLETE)
- Test environment: Linux x86-64 VM, repo compiler binary
  (local release build), clang linker, `nm` from binutils;
  percpu_test control also exit 42 with the same invocation
  shape before this component was written
- Approval references (only when required): owner resume
  2026-12-30 evening (NIR-LIB-01 first assignment incl.
  NIR-CORE-05; draft PR, never merge into main)

## Changes and evidence

Files: `lib/freestanding/task_queue.nirmal` (153 lines),
`lib/freestanding/task_queue_test.nirmal` (76 lines),
`lib/freestanding/README-task-queue.md`, this entry. No
compiler, blueprint, STATUS or CONFORMANCE change: no
verified-status fact changes until owner review/integration.

| Criterion | Test and expected outcome | Actual result / exit status | Evidence |
|---|---|---|---|
| FIFO, push-front, peek-at, contains/count, remove-first-match order, rotate incl. while full, wraparound refill, full/drop without overwrite, instance isolation, 0/negative values, invalid handle/index | `nirmal build lib/freestanding/task_queue.nirmal lib/freestanding/task_queue_test.nirmal --single-core -O0`, run, exit 42 | PASS, exit 42 | local run 2026-12-30 |
| Same at optimized level | same with `-O2`, exit 42 | PASS, exit 42 | local run 2026-12-30 |
| No allocator/host symbols in freestanding object (NIR-LIB-01) | `nirmal emit-obj lib/freestanding/task_queue.nirmal --single-core -O2`, `nm -u` | PASS, zero undefined symbols; only T functions + b state storage | local run 2026-12-30 |
| Control: existing component same method | percpu.nirmal + percpu_test.nirmal `--single-core -O0`, exit 42 | PASS, exit 42 | local run 2026-12-30 |

Parser notes found while writing (not fixed here; compiler
out of scope): a call result cannot be used directly as an
array index (`ਡਾਟਾ[ਥਾਂ(h, i)]` is E109) and `ਥਾਂ` cannot name a
function; the component uses simple index variables and
internal `ਮੁੱਲਲਓ`/`ਮੁੱਲਰੱਖੋ` helpers instead.

## Gate results

G1-G7: NOT APPLICABLE beyond the compiler/object evidence
above for this bounded library slice; no hardware, hosted,
performance or dialect claim. Plain cells, not atomic, never
blocking: caller serializes per instance. TESTED is not
COMPLETE; NIR-LIB-01 remains open.

## Review and next action

Owner review of the draft PR; do not merge without explicit
owner approval. Next eligible slices remain the other
NIR-LIB-01 primitives and, after NIR-LIB-01/NIR-CORE-08, the
NIR-LIB-04 concurrency contract (blocking bounded queues)
that this queue prepares for.
