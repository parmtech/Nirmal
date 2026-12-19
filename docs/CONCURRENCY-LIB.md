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

## Owned-capture spawn (v0.12-22)

`ਸੌਂਪਚਲਾਓ(ਕੰਮ, value)` (alias `ਮੁੱਲਚਲਾਓ`, spellings
PROPOSED) spawns a local `ਕੰਮ(ਪੂਰਨ੩੨) -> ਖਾਲੀ/ਪੂਰਨ੩੨`
handing it one owned `ਪੂਰਨ੩੨` capture by value: the value
is evaluated in the spawner and rides the pthread argument
register (sign-extended), like a partition id but a runtime
value. No allocation, no trampoline, nothing borrowed
crosses, so no borrowed local can race. Checker-enforced,
fail closed: bare local function name only (never a value
or closure), unknown/interrupt/extern targets rejected,
exactly one `ਪੂਰਨ੩੨` parameter, capture itself must be
`ਪੂਰਨ੩੨` (text view / reference / raw pointer / bool /
droppable captures rejected), banned in interrupt context
directly and transitively, and a function may not be both
partition-spawned (`ਵੰਡਚਲਾਓ`) and value-spawned — the
masked-partition proof needs literal distinct ids. A user
function named `ਸੌਂਪਚਲਾਓ` wins over the builtin. The
threaded-module atomic-only storage rule applies unchanged;
directly calling a value-spawned function is an ordinary
call. Creation failure traps, like plain spawn; join is
`ਧਾਗਾਉਡੀਕੋ` as usual.

Evidence: `compiler/tests/fixtures/value-spawn.nirmal`
exit 42 at -O0/-O2 in CI (runtime captures 50 and -8,
atomic sum), checker unit test
`v01222_owned_capture_spawn` (positive + negatives above).
Selfhost emitter parity claimed: `emitter.nirmal` lowers
both spellings the same way (capture evaluated in the
spawner, sign-extended, `inttoptr` pthread argument,
creation failure traps) with the worker-shape,
interrupt/extern-target, local-shadow, namesake,
partition-mixing and threaded-storage rejections above,
and the differential run matches the fixture with
`known_gap=0 mismatch=0` (KNOWN_GAPS empty); the
transitive interrupt-context ban stays checker-enforced
(stage0), the emitter rejects direct use in a handler.
Native backend parity not claimed.

Not claimed: closures, multiple captures, text/ref/raw/
struct/droppable owned transfer to threads, guard objects
with automatic release, generic channel element types,
cancellation. Plain spawn still takes a no-parameter
function; channel values move by copy.

Evidence: `lib/concurrency/concurrency_test.nirmal`
exit 42 at -O0/-O2 in CI, including a threaded
producer/consumer handoff of 100 values through the
capacity-8 channel.
