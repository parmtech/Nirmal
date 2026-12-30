# Progress event

- Blueprint: v1
- Milestone ID: NIR-OS-04
- Event: IN_PROGRESS
- UTC date/time: 2026-12-30T13:59:53Z
- Worker and role: Donna, Nirmal worker H (owner resumed
  2026-12-30; draft only, no merge, no blueprint edit)
- Unique attempt/event ID: donna-ipc-endpoint-h
- Prior/superseded/reopened event paths: none (new slice;
  open PRs #437-#454 checked first: no IPC/endpoint/mailbox
  component in main or any open PR; distinct from PR #449
  task-ready queue, PR #450 handle table, PR #451 IDT gate,
  and `kernel/queues.nirmal` task-ID queues)
- Scope / acceptance slice: typed IPC endpoint queue,
  `kernel/ipc_endpoint.nirmal` (module `ਸੁਨੇਹਾਕਤਾਰ`):
  4 endpoints x 16 messages (sender, tag, payload A/B),
  owner-only receive/close, close discards + generation
  bump, full/drop and closed/reject counting, head peek,
  explicit invalid endpoint/owner/sender/tag rejects.
  No blocking/wakeup, capability, syscall or scheduler
  integration claimed.
- Dependencies and evidence paths: NIR-OS-04 depends on
  NIR-OS-03 (blueprint); this slice is dependency-ready
  logic only and does not claim NIR-OS-03/04 complete.
- Base SHA: 169f4ed6048ad1fd3a8e3bcf21f69768e57df573
- Tested exact SHA: working tree on base above (branch head
  recorded in the draft PR); source sha256
  ipc_endpoint.nirmal
  0a0438e663e22efb06265c2469b3421cca53aee603f61faec83d08dc9af195a7,
  ipc_endpoint_test.nirmal
  f039e21c50ba664315a3ef1fce71b89c91fb5217c19197fae602b784fcc46fbc
- Branch / PR: donna/nir-os-04-ipc-endpoint, draft PR
  (number in PR body; created after this entry)
- Integrated main SHA (required for COMPLETE): not applicable
  (IN_PROGRESS, not COMPLETE)
- Test environment: Linux x86-64 shared VM, stage0 compiler
  (release build from base), clang linker, `nm` binutils;
  TMPDIR redirected to workspace (tmpfs full)
- Approval references (only when required): owner resume
  2026-12-30 evening (draft PR, never merge into main)

## Changes and evidence

Files: `kernel/ipc_endpoint.nirmal` (154 lines),
`kernel/ipc_endpoint_test.nirmal` (83 lines),
`kernel/ipc_endpoint_bench.nirmal`,
`kernel/bench_ipc_endpoint.c` (C baseline, benchmark only),
`kernel/README-ipc-endpoint.md`, this entry. No compiler,
blueprint, STATUS or CONFORMANCE change.

| Criterion | Test and expected outcome | Actual result / exit status | Evidence |
|---|---|---|---|
| Open/owner rules, FIFO typed messages, peek, owner-only receive, full/drop no-overwrite, closed reject counting, close discard + generation + reopen, wraparound, isolation, invalid rejects | `nirmal build kernel/ipc_endpoint.nirmal kernel/ipc_endpoint_test.nirmal --single-core -O0`, run, exit 42 | PASS, exit 42 | local run 2026-12-30 |
| Same at optimized level | same with `-O2`, exit 42 | PASS, exit 42 | local run 2026-12-30 |
| No allocator/host symbols | `nirmal emit-obj kernel/ipc_endpoint.nirmal --single-core -O2`, `nm -u` | PASS, zero undefined symbols | local run 2026-12-30 |
| Benchmark vs C, same logic/checksum | 20M send+receive pairs, median of 11 interleaved, exit 204 both | Nirmal 44.5 ms (2.23 ns/pair), C clang -O2 33.0 ms (1.65 ns/pair); behind C 1.35x on this micro-loop | local run 2026-12-30, README table |

## Gate results

G1-G7: NOT APPLICABLE beyond the compiler/object/benchmark
evidence above for this bounded logic slice; no hardware,
syscall, wakeup or OS-latency claim. Plain cells, not
atomic, never blocking: caller serializes per endpoint.
TESTED is not COMPLETE; NIR-OS-04 remains open.

## Review and next action

Owner review of the draft PR; do not merge without explicit
owner approval. Next: wire endpoints to handle-table rights
(PR #450) and scheduler wakeup once those land, or a
boot-info parser slice under NIR-OS-01.
