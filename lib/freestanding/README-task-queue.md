# Fixed-capacity task-ready queue (NIR-LIB-01)

Allocation-free FIFO queues in `task_queue.nirmal` (module
`ਕੰਮਕਤਾਰ`): 8 independent instances (handles 0..7, e.g. one
ready queue per CPU or priority band), each holding 32
`ਪੂਰਨ੩੨` values (task IDs or any i32, including 0 and
negatives) in fixed storage. This is Phase 2/3 prep for the
NIR-LIB-04 bounded queues and the NIR-OS-03 scheduler; it is
not a thread/channel implementation and claims neither
milestone.

Distinct from the neighbouring components: `byte_ring`
(PR #439) is a single byte stream, `fixed_buffer` (PR #441)
is a random-access list, and `kernel/queues.nirmal` is the
QEMU kernel's two task-ID 1..8 queues with work sharing.
This component adds multi-instance i32 FIFO semantics with
scheduler operations: urgent push-front, peek-at-offset,
contains/count (duplicate-enqueue guard), remove-first-value
(task cancellation, remaining order preserved) and rotate
(round-robin head-to-tail, including while full).

## API

All functions take the handle `h` first. Invalid handle or
index returns explicit `ਝੂਠ`/`-1`, never a guessed queue.

- Shape: `ਕਤਾਰਇੰਸਟੈਂਸਗਿਣਤੀ()` = 8, `ਕਤਾਰਸਮਰੱਥਾ()` = 32,
  `ਕਤਾਰਵੈਧ(h)`, `ਕਤਾਰਸਾਫ਼(h)` (also resets the drop count)
- State: `ਕਤਾਰਲੰਬਾਈ(h)`, `ਕਤਾਰਬਾਕੀ(h)`, `ਕਤਾਰਖਾਲੀ(h)`,
  `ਕਤਾਰਭਰਿਆ(h)`, `ਕਤਾਰਡਿੱਗੇਗਿਣਤੀ(h)`
- Enqueue: `ਕਤਾਰਪਾਓ(h, v)` (back), `ਕਤਾਰਅੱਗੇਪਾਓ(h, v)`
  (front, urgent wakeup). On full both return `ਝੂਠ`, count
  the drop and never overwrite a queued value.
- Dequeue: `ਕਤਾਰਅਗਲਾ(h)` peeks the head,
  `ਕਤਾਰਸਿਰਹਟਾਓ(h)` drops it — use this pair when 0 or
  negative values are stored. `ਕਤਾਰਕੱਢੋ(h)` pops and returns
  the head, or 0 on empty/invalid (positive-ID convenience).
- Inspect/cancel: `ਕਤਾਰਹੈ(h, i)`, `ਕਤਾਰਵੇਖੋ(h, i)`,
  `ਕਤਾਰਗਿਣੋ(h, v)`, `ਕਤਾਰਵਿੱਚਹੈ(h, v)`,
  `ਕਤਾਰਹਟਾਓ(h, v)` (first match only)
- Round-robin: `ਕਤਾਰਘੁਮਾਓ(h)` moves the head to the tail;
  length unchanged, `ਝੂਠ` on empty/invalid.

Example: `ਕਤਾਰਸਾਫ਼(0); ਕਤਾਰਪਾਓ(0, 7); ਕਤਾਰਅੱਗੇਪਾਓ(0, 3);
ਕਤਾਰਕੱਢੋ(0)` returns 3, then 7.

## Test

`task_queue_test.nirmal` exits 42 only if FIFO order,
push-front, peek-at, contains/count, remove-first-match
order, rotate (including while full), wraparound refill,
full/drop without overwrite, instance isolation,
0/negative values and invalid handle/index rejects are
exact:

```sh
nirmal build lib/freestanding/task_queue.nirmal \
  lib/freestanding/task_queue_test.nirmal --single-core -O0 -o /tmp/tq
/tmp/tq; echo $?   # 42 (also at -O2)
nirmal emit-obj lib/freestanding/task_queue.nirmal \
  --single-core -O2 -o /tmp/tq.o
nm -u /tmp/tq.o    # no undefined symbols: no allocator/host IO
```

## Limits

Plain cells, not atomic and never blocking: the caller must
serialize calls per instance (single-threaded, IRQ-masked or
externally locked). No timeout, wakeup, priority ordering
beyond push-front, or cross-instance migration — those belong
to NIR-LIB-04 / NIR-OS-03 with their concurrency contracts.
Spellings PROPOSED.
