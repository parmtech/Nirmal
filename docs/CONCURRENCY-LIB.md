# lib/concurrency (Phase B slice 1)

Module `ਸਮਕਾਲੀ` (spellings PROPOSED), `lib/concurrency/`.

- Bounded channels: 4 instances, capacity 8 `ਪੂਰਨ੩੨`
  values each. `ਨਹਿਰਭੇਜੋ(ch, v)` → 0 ok / 1 full /
  -1 invalid-or-closed. `ਨਹਿਰਲਓ(ch)` → oldest value,
  0 when empty/invalid (check `ਨਹਿਰਖਾਲੀ` first when 0 is
  a real payload). `ਨਹਿਰਗਿਣਤੀ`, `ਨਹਿਰਬੰਦਕਰੋ` (sends
  fail afterwards, queued values drain), `ਨਹਿਰਬੰਦਹੈ`.
- Mutexes: 8 spinlock cells, `ਤਾਲਾਬੰਦੋਸਮਕਾਲੀ` /
  `ਤਾਲਾਕੋਸ਼ਿਸ਼ਸਮਕਾਲੀ` / `ਤਾਲਾਖੋਲ੍ਹੋਸਮਕਾਲੀ`, invalid id
  fails closed.
- All shared state is touched only through atomic ops or
  under the channel spinlock, inside the atomic-only
  threaded-storage rule. Interrupt-context restrictions
  (v0.7-12) unchanged: blocking acquire is banned there.

Not claimed: captures/closures, owned-data transfer to
threads, guard objects with automatic release, generic
channel element types, cancellation. Spawn still takes a
plain function; values move by copy.

Evidence: `lib/concurrency/concurrency_test.nirmal`
exit 42 at -O0/-O2 in CI, including a threaded
producer/consumer handoff of 100 values through the
capacity-8 channel.
