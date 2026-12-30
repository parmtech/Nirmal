# Typed handle table (NIR-OS-04)

`handle_table.nirmal` is the freestanding Nirmal version of the
typed handle table that previously existed only as the C
prototype `handle.h`. It is the capability layer NIR-OS-04
(process loader, user/kernel ABI, credentials, typed
IPC/handles) needs before IPC endpoints can be handed to tasks:
a task never holds a raw object pointer, only a handle whose
rights the kernel checks on every use.

## Design

- One process table, 64 slots, fixed storage (4 × 64 `ਪੂਰਨ੩੨`
  cells + counter = 1,028 bytes BSS), no allocation, no hosted
  symbols. Callers serialize every call (single CPU /
  interrupts masked / caller-held lock); cells are not atomics.
- Handle = `generation * 64 + slot`. Generation starts at 1
  and increases per slot on reuse, so a stale handle copied
  before close never matches the slot's next occupant.
  Generation caps at 33,554,431 so a handle always fits
  `ਪੂਰਨ੩੨`; a slot past the cap retires permanently (fail
  closed) instead of wrapping into a stale value. The C
  prototype's global generation overflows its `gen << 8`
  encoding after ~8.4M creates (observed: the C benchmark
  fails at 10M create/close cycles); per-slot generations here
  allow 33.5M reuses of every slot.
- Rights mask: 1 read, 2 write, 4 execute, 8 transfer.
  Creation requires object id > 0 and a nonzero subset of 15.
  Use requires every needed right present; an invalid needed
  mask resolves to 0, never a guess.
- `ਹੈਂਡਲਘਟਾਓ` (attenuate) mints a second handle to the same
  object with a subset of the rights and requires the transfer
  right on the source, so delegation can only shrink power.
  The C prototype has no attenuation.
- Close revokes immediately; double close and stale use are
  explicit `ਝੂਠ`/0. Full table is explicit -1.
- Spellings PROPOSED.

## API

| Function | Meaning |
|---|---|
| `ਹੈਂਡਲਬਣਾਓ(object, rights)` | New handle or -1 |
| `ਹੈਂਡਲਵਰਤੋ(handle, needed)` | Object id if live and rights cover `needed`, else 0 |
| `ਹੈਂਡਲਹੱਕ(handle)` | Rights mask or 0 |
| `ਹੈਂਡਲਘਟਾਓ(handle, rights)` | Reduced-rights handle or -1 |
| `ਹੈਂਡਲਬੰਦ(handle)` | Close; `ਸੱਚ` only if it was live |
| `ਹੈਂਡਲਗਿਣਤੀ()` / `ਹੈਂਡਲਸਲਾਟ()` | Live count / capacity (64) |

## Evidence (base 169f4ed, x86_64, stage0 rustc 1.88, clang 23.1.8)

- `handle_table_test.nirmal` (30 checks: invalid create,
  rights deny, attenuation superset/no-transfer deny, garbage
  handles, close/double-close, stale-after-reuse, full table,
  free-one-slot): exit 42 at -O0 and -O2.
- `emit-obj` freestanding object: 0 undefined symbols at -O0
  (4,544 B) and -O2 (5,136 B).
- Pure-kit diagnostic (labelled): the Nirmal-written emitter
  accepts both modules cross-module (exit 42 = its success
  convention) and the emitted IR, linked with clang for this
  diagnostic only, runs to exit 42. `nirmal-native
  --emit-object` rejects the hosted-shape IR (exit 2, with and
  without `--kernel-entry`), so a pure-kit native object for
  this module shape is **not** claimed.
- Benchmark, 5M create+use+close cycles, 11 interleaved runs,
  same machine: Nirmal -O2 min 34.0 / median 36.3 ns/cycle;
  C `handle.h` clang -O2 min 4.7 / median 5.0 ns/cycle.
  Nirmal is ~7× slower on this cycle today — bounds and
  overflow trap checks on every cell access plus no
  cross-module inlining, against unchecked inlined C. No
  speed claim is made; closing this gap (packed single-word
  slot, trap elision where the slot is already proven) is the
  named next optimization, to be measured the same way.

## Not claimed

- Not wired into the QEMU kernel image or syscall path yet;
  this is the tested component, integration is NIR-OS-04
  follow-up work.
- No multi-process tables, no atomic/SMP safety, no object
  lifetime/refcounting — the caller owns object lifetime.
- Pure-kit native object (above) and physical hardware.
