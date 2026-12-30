# IPC endpoint queue — `kernel/ipc_endpoint.nirmal`

NIR-OS-04 slice (typed IPC/handles): the message-queue half of
typed IPC, in pure Nirmal. No allocation, no blocking, no
hosted IO. Spellings PROPOSED.

## Shape

- 4 endpoints × 16 messages, fixed storage
  (4 × 16 × 4 i32 message words + per-endpoint state).
- Message = sender id (1..9999), tag ≥ 0 (message type),
  payload A, payload B (any i32, incl. 0/negatives).
- `ਅੰਤਖੋਲ੍ਹੋ(ep, owner)` opens a closed endpoint for one owner;
  only that owner may `ਸੁਨੇਹਾਲਓ` (receive) or `ਅੰਤਬੰਦਕਰੋ`
  (close). Close discards queued messages (returns the count)
  and bumps `ਅੰਤਪੀੜ੍ਹੀ` (generation), so a reopened endpoint is
  distinguishable from its previous incarnation.
- `ਸੁਨੇਹਾਭੇਜੋ` returns 1 queued / 0 full (drop counted in
  `ਅੰਤਡਿੱਗੇ`, never overwrites) / −1 rejected (closed endpoint
  counted in `ਅੰਤਰੱਦ`; invalid endpoint/sender/tag explicit −1).
- Receive is FIFO; `ਸਿਰ*` peeks the head without popping;
  received fields land in `ਮਿਲਿਆਕੌਣ/ਮਿਲਿਆਕੀ/ਮਿਲਿਆਅ/ਮਿਲਿਆਬ`.
- Plain cells, not atomic: the caller serializes calls per
  endpoint (single-core, IRQ-masked or externally locked).
  No wakeup/blocking, no capability check beyond owner id,
  no payload copying beyond the two words — those are later
  NIR-OS-04 slices, not claimed here.

## Verify

```sh
nirmal build kernel/ipc_endpoint.nirmal \
  kernel/ipc_endpoint_test.nirmal --single-core -O0 -o /tmp/t && /tmp/t
# exit 42 (same at -O2)
nirmal emit-obj kernel/ipc_endpoint.nirmal --single-core -O2 -o /tmp/ipc.o
nm -u /tmp/ipc.o   # zero undefined symbols
```

## Benchmark vs C (same logic, same checksum)

20,000,000 send+receive pairs on one endpoint
(`kernel/ipc_endpoint_bench.nirmal` vs
`kernel/bench_ipc_endpoint.c`, clang −O2; Nirmal stage0 −O2;
shared Linux x86-64 VM, 2026-12-30, median of 11 interleaved
runs, exit 204 both):

| | median | per pair |
|---|---:|---:|
| Nirmal | 44.5 ms | 2.23 ns |
| C | 33.0 ms | 1.65 ns |

Honest label: **behind C by 1.35×** on this micro-loop
(process start included in both; one contended VM, so the
ratio is indicative, not a hardware claim). No OS-level
IPC latency claim: no syscall, context switch or wakeup
is measured here.
