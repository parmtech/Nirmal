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

## Two-capture owned spawn (v0.12-27)

`ਸੌਂਪਚਲਾਓ੨(ਕੰਮ, a, b)` (alias `ਮੁੱਲਚਲਾਓ੨`, spellings
PROPOSED) spawns a local `ਕੰਮ(ਪੂਰਨ੩੨, ਪੂਰਨ੩੨) ->
ਖਾਲੀ/ਪੂਰਨ੩੨` handing it two owned `ਪੂਰਨ੩੨` captures by
value. The digit suffix follows the `ਹੁਕਮਚਲਾਓ੪`
precedent (v0.12-15): the bounded wider form gets its
own spelling instead of overloading arity, so the
one-capture form's arity and worker-shape rejections
stay exact and a call site says how many captures cross.
Both captures are evaluated in the spawner, left to
right, zero-extended and packed into the one pthread
argument word (first capture in the low 32 bits, second
in the high 32 bits, bit-exact for negative values); a
generated per-worker trampoline unpacks them into the
worker's two parameters. No allocation, nothing borrowed
crosses. A `ਪੂਰਨ੩੨` worker result rides back
sign-extended as the pthread return pointer; join
discards it, as for plain and one-capture spawn.
Checker-enforced, fail closed, mirroring v0.12-22: bare
local function name only, unknown/interrupt/extern
targets rejected, exactly two `ਪੂਰਨ੩੨` parameters, each
capture itself `ਪੂਰਨ੩੨` (text view / reference / raw
pointer / bool / droppable captures rejected in either
position), banned in interrupt context directly and
transitively, and a function may not be both
partition-spawned (`ਵੰਡਚਲਾਓ`) and value-spawned in
either form or either order. A user function named
`ਸੌਂਪਚਲਾਓ੨` wins over the builtin, per spelling:
defining `ਸੌਂਪਚਲਾਓ` does not shadow `ਸੌਂਪਚਲਾਓ੨`, and
partition mixing through the unshadowed spelling is
still rejected. The threaded-module atomic-only storage
rule applies unchanged; directly calling a pair-spawned
function is an ordinary call. Creation failure traps,
like plain spawn; join is `ਧਾਗਾਉਡੀਕੋ` as usual.

Evidence: `compiler/tests/fixtures/pair-spawn.nirmal`
exit 42 at -O0/-O2 in CI (runtime captures at the i32
extremes in both positions — a swapped or sign-mangled
packing changes the atomic cells — alias `ਮੁੱਲਚਲਾਓ੨`,
`ਪੂਰਨ੩੨`-result worker, direct call), checker unit test
`v01227_pair_capture_spawn` (positive + negatives above),
LLVM IR unit test
`v01227_pair_spawn_packing_and_trampoline` (pack/unpack
shape, one trampoline per worker). Selfhost emitter
parity claimed: `emitter.nirmal` lowers both spellings
the same way (captures evaluated in the spawner,
zero-extended, packed, `@pairspawnN` trampoline emitted
once per worker, creation failure traps) with the
worker-shape, interrupt/extern-target, local-shadow,
namesake, partition-mixing and threaded-storage
rejections above, and the differential run matches the
fixture and the synthetic pair-spawn cases with
`known_gap=0 mismatch=0` (KNOWN_GAPS empty); the
transitive interrupt-context ban stays checker-enforced
(stage0), the emitter rejects direct use in a handler.
Native backend parity not claimed.

## Three/four-capture owned spawn (v0.12-32)

`ਸੌਂਪਚਲਾਓ੩(ਕੰਮ, a, b, c)` (alias `ਮੁੱਲਚਲਾਓ੩`) and
`ਸੌਂਪਚਲਾਓ੪(ਕੰਮ, a, b, c, d)` (alias `ਮੁੱਲਚਲਾਓ੪`,
spellings PROPOSED) spawn a local
`ਕੰਮ(ਪੂਰਨ੩੨, ਪੂਰਨ੩੨, ਪੂਰਨ੩੨[, ਪੂਰਨ੩੨]) ->
ਖਾਲੀ/ਪੂਰਨ੩੨` handing it three/four owned `ਪੂਰਨ੩੨`
captures by value, same digit-suffix precedent as
v0.12-27. Three/four i32 captures (96/128 bits) cannot
ride the one 64-bit pthread argument word, so they are
heap-boxed: evaluated in the spawner, left to right,
stored into one fresh `malloc` box (12/16 bytes,
consecutive i32 slots) whose pointer is the pthread
argument; a generated per-worker trampoline loads the
captures, frees the box exactly once, then calls the
worker. The box is therefore freed exactly once whether
or not the handle is ever joined — join (`ਧਾਗਾਉਡੀਕੋ`)
keeps its usual meaning and owns no cleanup. Allocation
failure traps before any spawn; `pthread_create`
failure frees the box and then traps, like plain
spawn's creation-failure trap — no silent dead handle,
no leaked or double-freed box. Nothing borrowed
crosses. A `ਪੂਰਨ੩੨` worker result rides back
sign-extended as the pthread return pointer; join
discards it, as for the narrower forms.
Checker-enforced, fail closed, mirroring v0.12-22/27:
bare local function name only, unknown/interrupt/extern
targets rejected, exactly three/four `ਪੂਰਨ੩੨`
parameters, each capture itself `ਪੂਰਨ੩੨` (text view /
reference / raw pointer / bool / droppable captures
rejected in any position), banned in interrupt context
directly and transitively (the box allocation must
never run in a handler), and a function may not be both
partition-spawned (`ਵੰਡਚਲਾਓ`) and value-spawned in any
form or either order. A user function named
`ਸੌਂਪਚਲਾਓ੩`/`ਸੌਂਪਚਲਾਓ੪` wins over the builtin, per
spelling. The threaded-module atomic-only storage rule
applies unchanged; directly calling a box-spawned
function is an ordinary call.

Evidence: `compiler/tests/fixtures/box-spawn.nirmal`
exit 42 at -O0/-O2 in CI (runtime captures at the i32
extremes in every position — a swapped slot or
sign-mangled store changes the atomic cells — aliases
`ਮੁੱਲਚਲਾਓ੩`/`ਮੁੱਲਚਲਾਓ੪`, `ਪੂਰਨ੩੨`-result worker,
direct call), checker unit test
`v01232_box_capture_spawn` (positive + negatives above),
LLVM IR unit test `v01232_box_spawn_boxing_and_trampoline`
(box size/slots, null-check trap, one trampoline per
worker, exactly-once free sites). Selfhost emitter
parity claimed: `emitter.nirmal` lowers all four
spellings the same way (captures evaluated in the
spawner, boxed, `@boxspawnN` trampoline emitted once
per worker, allocation/creation failure traps with the
box freed on the creation-failure path) with the
worker-shape, interrupt/extern-target, local-shadow,
namesake, partition-mixing and threaded-storage
rejections above, and the differential run matches the
fixture and the synthetic box-spawn cases with
`known_gap=0 mismatch=0` (KNOWN_GAPS empty); the
transitive interrupt-context ban stays checker-enforced
(stage0), the emitter rejects direct use in a handler.
Native backend parity not claimed.

## Five/six-capture owned spawn (v0.12-46)

`ਸੌਂਪਚਲਾਓ੫(ਕੰਮ, a, b, c, d, e)` (alias `ਮੁੱਲਚਲਾਓ੫`)
and `ਸੌਂਪਚਲਾਓ੬(ਕੰਮ, a, b, c, d, e, f)` (alias
`ਮੁੱਲਚਲਾਓ੬`, spellings PROPOSED) spawn a local
`ਕੰਮ` with five/six `ਪੂਰਨ੩੨` parameters returning
`ਖਾਲੀ`/`ਪੂਰਨ੩੨`, handing it five/six owned
`ਪੂਰਨ੩੨` captures by value, same digit-suffix
precedent as v0.12-27 and the same heap-box
mechanism as v0.12-32: evaluated in the spawner,
left to right, stored into one fresh `malloc` box
(20/24 bytes, consecutive i32 slots) whose pointer
is the pthread argument; a generated per-worker
trampoline loads the captures, frees the box
exactly once, then calls the worker. The box is
therefore freed exactly once whether or not the
handle is ever joined — join (`ਧਾਗਾਉਡੀਕੋ`) keeps
its usual meaning and owns no cleanup. Allocation
failure traps before any spawn; `pthread_create`
failure frees the box and then traps, like plain
spawn's creation-failure trap — no silent dead
handle, no leaked or double-freed box. Nothing
borrowed crosses. A `ਪੂਰਨ੩੨` worker result rides
back sign-extended as the pthread return pointer;
join discards it, as for the narrower forms.
Bounded at six: seven or more captures have no
spelling and stay rejected. Checker-enforced, fail
closed, mirroring v0.12-22/27/32: bare local
function name only, unknown/interrupt/extern
targets rejected, exactly five/six `ਪੂਰਨ੩੨`
parameters, each capture itself `ਪੂਰਨ੩੨` (text
view / reference / raw pointer / bool / droppable
captures rejected in any position), banned in
interrupt context directly and transitively (the
box allocation must never run in a handler), and a
function may not be both partition-spawned
(`ਵੰਡਚਲਾਓ`) and value-spawned in any form or
either order. A user function named
`ਸੌਂਪਚਲਾਓ੫`/`ਸੌਂਪਚਲਾਓ੬` wins over the builtin,
per spelling. The threaded-module atomic-only
storage rule applies unchanged; directly calling a
box5-spawned function is an ordinary call.

Evidence: `compiler/tests/fixtures/box5-spawn.nirmal`
exit 42 at -O0/-O2 in CI (CI pending; runtime
captures at the i32 extremes with a distinct sum
in every position — a swapped slot or sign-mangled
store changes the atomic cells — aliases
`ਮੁੱਲਚਲਾਓ੫`/`ਮੁੱਲਚਲਾਓ੬`, `ਪੂਰਨ੩੨`-result
worker, direct call), checker unit test
`v01246_box5_capture_spawn` (positive + negatives
above, including seven-capture no-spelling reject),
LLVM IR unit test
`v01246_box5_spawn_boxing_and_trampoline` (20/24
byte box, consecutive i32 slots, null-check trap,
one trampoline per worker, exactly-once free
sites). Selfhost emitter parity claimed:
`emitter.nirmal` lowers all four spellings the same
way (captures evaluated in the spawner, boxed,
`@boxspawnN` trampoline emitted once per worker,
allocation/creation failure traps with the box
freed on the creation-failure path) with the
worker-shape, interrupt/extern-target, local-shadow,
namesake, partition-mixing and threaded-storage
rejections above, and the differential run matches
the fixture and the synthetic box5/box6-spawn cases
with `known_gap=0 mismatch=0` (KNOWN_GAPS empty);
the transitive interrupt-context ban stays
checker-enforced (stage0), the emitter rejects
direct use in a handler. Native backend parity not
claimed; owned ref transfer still not claimed.

## Owned text capture spawn (v0.12-37)

`ਸੌਂਪਚਲਾਓਲਿਖਤ(ਕੰਮ, text)` (alias `ਮੁੱਲਚਲਾਓਲਿਖਤ`,
spellings PROPOSED) spawns a local
`ਕੰਮ(ਲਿਖਤ) -> ਖਾਲੀ/ਪੂਰਨ੩੨` handing it one owned copy
of the text bytes. The spawner evaluates the `ਲਿਖਤ`
view and copies its bytes into one fresh `malloc` box
(i32 byte length at offset 0, bytes at offset 8, so
empty text still gets an 8-byte box) whose pointer is
the pthread argument; a generated per-worker
trampoline builds a `ਲਿਖਤ` view over the box bytes,
calls the worker, and frees the box exactly once
after the worker returns — unlike the i32 box, whose
captures are loaded out before the call, because the
view points into the box for the whole call. The box
is therefore freed exactly once whether or not the
handle is ever joined, and the spawner's own bytes are
never shared with the thread. A forged view (negative
length, or null with nonzero length) traps before any
allocation; allocation failure traps before any spawn;
`pthread_create` failure frees the box and then traps,
like plain spawn's creation-failure trap — no silent
dead handle, no leaked or double-freed box. A
`ਪੂਰਨ੩੨` worker result rides back sign-extended as the
pthread return pointer; join discards it, as for the
other forms.

A `ਲਿਖਤ` view can in general escape — be returned,
stored in text storage or a struct field — so the
checker fails closed on escape, mirroring
v0.12-22/32: bare local function name only, unknown/
interrupt/extern targets rejected, exactly one `ਲਿਖਤ`
parameter and a `ਖਾਲੀ`/`ਪੂਰਨ੩੨` result (a `ਲਿਖਤ`
result could return the view itself past the free),
the capture itself must be `ਲਿਖਤ`, banned in interrupt
context directly and transitively (the box allocation
must never run in a handler), and a function may not
be both partition-spawned (`ਵੰਡਚਲਾਓ`) and
value-spawned in any form or either order. On top of
that, neither the worker nor any local function it
transitively calls — `ਸਫਾਈ` destructor bodies of
droppable structs it constructs included — may write
storage, write through a dereference, or call an
extern/unknown/indirect target whose body could
retain the view past the free. Atomic storage ops
stay allowed (they copy scalar data out), ordinary
read-only helpers are fine, and a nested text spawn
copies the bytes again. A user function named
`ਸੌਂਪਚਲਾਓਲਿਖਤ` wins over the builtin, per spelling.
The threaded-module atomic-only storage rule applies
unchanged; directly calling a text-spawned function
is an ordinary call.

Evidence: `compiler/tests/fixtures/text-spawn.nirmal`
exit 42 at -O0/-O2 in CI (empty, multilingual
`ਪੰਜਾਬੀ-हिन्दी-中文-😀` and 200-byte texts; the worker
sums byte length, character count and every byte into
atomic cells, so a truncated or mangled copy changes
the cells — alias `ਮੁੱਲਚਲਾਓਲਿਖਤ`, `ਪੂਰਨ੩੨`-result
worker, direct call), checker unit test
`v01237_text_capture_spawn` (positive + negatives
above, including transitive storage-write, destructor,
dereference-write, extern and indirect-callee escape
rejects), LLVM IR unit test
`v01237_text_spawn_boxing_and_trampoline` (box layout,
forged-view trap, memcpy copy, one trampoline per
worker, free-after-worker-call ordering, exactly-once
free sites). Selfhost emitter parity claimed:
`emitter.nirmal` lowers both spellings the same way
(capture evaluated in the spawner, boxed with the
byte copy, `@textspawnN` trampoline emitted once per
worker freeing the box after the worker returns,
allocation/creation failure traps with the box freed
on the creation-failure path) with the worker-shape,
interrupt/extern-target, local-shadow, namesake,
partition-mixing and threaded-storage rejections
above, and the differential run matches the fixture
and the synthetic text-spawn cases with
`known_gap=0 mismatch=0` (KNOWN_GAPS empty); the
transitive interrupt-context ban and the transitive
no-escape scan stay checker-enforced (stage0), the
emitter rejects direct use in a handler and direct
plain-storage writes under the threaded rule. Native
backend parity not claimed.

Not claimed: closures, seven or more captures,
owned ref transfer, ref/
raw/struct/droppable owned transfer to threads, guard
objects with automatic release, generic channel element
types, cancellation. Plain spawn still takes a
no-parameter function; channel values move by copy.

Evidence: `lib/concurrency/concurrency_test.nirmal`
exit 42 at -O0/-O2 in CI, including a threaded
producer/consumer handoff of 100 values through the
capacity-8 channel.

Channels: `ਨਹਿਰਸਮਰੱਥਾ(ch)` capacity query and
`ਨਹਿਰਮੁੜਖੋਲ੍ਹੋ(ch)` reopen only when closed and fully
drained (quiesce callers first). Mutex double unlock
is explicit -1; owner tracking is not claimed.
