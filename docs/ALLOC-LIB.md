# lib/alloc — slice 1 (Phase 4)

`lib/alloc/alloc.nirmal`, module `ਵੰਡਘਰ`. Allocator interface
over a fixed static heap (262144 ਪੂਰਨ੩੨ cells = 1 MiB):
`ਵੰਡਕਰੋ(cells) -> offset|-1`, `ਵੰਡਛੱਡੋ(offset) -> ਤਰਕ`
(double/unknown free is ਝੂਠ), `ਢੇਰਲਿਖੋ/ਢੇਰਪੜ੍ਹੋ`. First-fit
reuse of freed blocks; no splitting/coalescing in this slice.
Regions are heap offsets, not raw pointers, so the same code
is freestanding-safe and a kernel can supply the discipline.
Spellings PROPOSED.

- Arena: 8 instances, `ਅਰੀਨਾਬਣਾਓ/ਅਰੀਨਾਵੰਡੋ` bump allocation
  (all-or-nothing, -1 when it does not fit),
  `ਅਰੀਨਾਸਾਫ਼` reset, `ਅਰੀਨਾਛੱਡੋ` release.
- Vec: 16 instances, `ਵੈਕਬਣਾਓ/ਵੈਕਪਾਓ` doubling resize with
  copy, `ਵੈਕਲਓ/ਵੈਕਹੈ/ਵੈਕਰੱਖੋ/ਵੈਕਕੱਢੋ/ਵੈਕਸਾਫ਼/ਵੈਕਛੱਡੋ`;
  invalid handle/index explicit ਝੂਠ/-1.
- HashMap: 8 instances, open addressing, power-of-two
  capacity, resize+rehash at 70% load, tombstone delete,
  update-in-place; `ਨਕਸ਼ਾਪਾਓ/ਨਕਸ਼ਾਹੈ/ਨਕਸ਼ਾਲਓ/ਨਕਸ਼ਾਹਟਾਓ`.
  HashSet wrappers `ਸਮੂਹਪਾਓ/ਸਮੂਹਹੈ/ਸਮੂਹਹਟਾਓ` over a map
  handle. Deterministic hash; no HashDoS claim.

Element/key/value are ਪੂਰਨ੩੨ in this slice.

## Aggregate fields + ownership (Phase 5)

Struct fields may now be scalar, raw pointer (`*T`/`*ਬਦਲ T`,
copyable, may be ਖਾਲੀਪਤਾ, deref only in ਅਸੁਰੱਖਿਅਤ), text
(ਲਿਖਤ borrowed view: copying the aggregate copies the view,
no ownership transfer, the aggregate never frees it), or
another struct by value (nesting). Ownership rules, fail
closed in checker and selfhost emitter:

- Reference (`&T`), DMA, enum and unit fields are rejected;
  their lifetime/ownership rules are not defined for
  aggregates yet.
- A droppable (ਸਫਾਈ) struct cannot be nested by value, so
  destruction can never run twice through a copied outer
  value. An outer ਸਫਾਈ owner may hold raw/text fields; its
  destructor owns their cleanup, and the owner is move-only.
- Recursive nesting (direct or indirect) is rejected
  (infinite size); linked aggregates use a raw-pointer field.
- Nested struct field inside a ਸੀਬਣਤਰ is rejected until the
  inner C layout is defined there; raw (8/8) and text
  (16/8) C-layout field sizes are defined, but raw/text
  fields are never C-ABI export-classifiable (fail closed
  at any size, including >16B).
- These fields are the enabling step for generic-over-T
  containers; generic struct instantiation over text/struct
  in the selfhost emitter is a recorded differential gap
  (KNOWN_GAPS), not parity. Slice 2 below adds the bounded
  generic ਸੂਚੀ<T>; a resizing Vec<T>/HashMap<K,V> with
  destructor-correct elements is still not claimed.
  Destructor-correctness for ਪੂਰਨ੩੨ elements remains
  trivial; droppable elements are not claimed.

Evidence: `alloc_test.nirmal` exit 42 at -O0/-O2 in CI
(multi-instance isolation, vec resize to 1000, map resize/
rehash 500 entries incl. negative keys, tombstone reinsert,
set dedupe, invalid handle/free rejects).
`benchmarks/alloc_bench.py` in CI: vec 10000 + map 5000,
median/min seconds printed. No speed claim without numbers.
Differential parity: ordinary Nirmal source; stage0 build is
the CI evidence, selfhost emitter compilation of lib/alloc
is not yet claimed.

## Generic bounded Vec ਸੂਚੀ<T> (slice 2)

`ਬਣਤਰ ਸੂਚੀ<T>` in `lib/alloc/alloc.nirmal`: generic-over-T
container beyond ਪੂਰਨ੩੨, fixed capacity 16
(`ਸੂਚੀਸਮਰੱਥਾ()`), stored by value in the struct — no heap,
no allocation, freestanding-safe. Spellings PROPOSED.

- API (value semantics: mutating ops take the list by
  value and return the updated value; the argument is
  unchanged): `ਸੂਚੀਬਣਾਓ<T>(filler)` (filler fills unused
  slots; generic code cannot fabricate a T, and filler is
  never returned for index >= count), `ਸੂਚੀਪਾਓ<T>`,
  `ਸੂਚੀਲਓ<T>(s, i, fallback)`, `ਸੂਚੀਹੈ<T>`,
  `ਸੂਚੀਰੱਖੋ<T>`, `ਸੂਚੀਕੱਢੋ<T>`, `ਸੂਚੀਸਾਫ਼<T>`,
  `ਸੂਚੀਗਿਣਤੀ<T>` (-1 on corrupt count).
- Fail closed, never a trap: push when full, set/get/pop
  out of range, and any operation on a hand-written count
  outside 0..=16 return the value unchanged / the caller's
  fallback / ਝੂਠ. Fields are implementation detail;
  construct with `ਸੂਚੀਬਣਾਓ`.
- Element ownership: T may be any copyable scalar, ਲਿਖਤ
  (borrowed view: copying the list copies the view, the
  container never owns or frees it; a popped/cleared slot's
  stale view copy is unreachable through the API), a raw
  pointer, or a copyable nested struct. A droppable
  (ਸਫਾਈ) T is rejected by the checker (droppable
  aggregates cannot nest by value), so no element
  destructor is skipped or run twice;
  destructor-correct droppable elements are not claimed.
- Not a resizing heap Vec<T> for arbitrary T: that remains
  blocked, not guessed around — at this slice raw pointers
  existed only to scalar types (no `*T` for text/struct T;
  that half is lifted by v0.12-36, see slice 5), there is
  no pointer cast from `ਯਾਦਵੰਡ`'s `*ਬਦਲ ਕੁਦਰਤੀ੮`, no array
  fields, and no `&ਬਦਲ` struct reference for in-place
  mutation. Slice 3 below adds the resizing Vec for
  integer/ਅੱਖਰ scalar T once `ਆਕਾਰ(T)` landed (v0.12-24);
  a resizing generic HashMap<K,V> is likewise not
  claimed in this slice; slice 4 below adds the bounded
  form and slice 6 the resizing scalar form.

Tests: `alloc_test.nirmal` exit-code cases 38–62 (Vec of
ਲਿਖਤ / struct / ਪੂਰਨ੬੪, fill-to-capacity, full-push and
out-of-range explicit, value semantics, corrupt-count
fail-closed), run by the existing
`lib_alloc_and_std_exit_42` native test at -O0/-O2;
checker test `alloc_generic_bounded_vec_ownership`
(text instantiation valid, droppable element rejected).
Slice-2 CI result pending; no pass claimed here.

## ਆਕਾਰ(T) + resizing generic Vec ਵਧਦੀਸੂਚੀ<T> (slice 3, v0.12-24)

`ਆਕਾਰ(ਕਿਸਮ)` (alias `ਮਾਪ`) now takes a type, not only a
ਸੀਬਣਤਰ name, and returns a compile-time ਕੁਦਰਤੀਆਕਾਰ:
scalars (ਤਰਕ 1, ਅੱਖਰ/ਦਸ਼ਮਲਵ੩੨ 4, widths 1/2/4/8,
ਪੂਰਨਆਕਾਰ/ਕੁਦਰਤੀਆਕਾਰ 8), ਲਿਖਤ 16 (the {ptr, i32} view),
references/raw pointers/function pointers/DMA tokens 8,
ਚੋਣ as {i8 tag, iN payload}, and structs — plain ਬਣਤਰ
layout is now **defined**: fields in declaration order at
natural alignment, tail padding to the struct alignment
(the layout the LLVM struct type already had; ਸੀਬਣਤਰ keeps
the same numbers plus the C-ABI promise, and only ਸੀਬਣਤਰ
may cross the C boundary). `ਸਥਿਤੀ(ਕਿਸਮ, ਖੇਤਰ)` (alias `ਥਾਂ`)
works for plain and generic structs too. A generic
parameter `ਆਕਾਰ(T)` resolves at monomorphization, so the
checker only sees the concrete type; `ਆਕਾਰ(ਮੋਡ::ਨਾਂ)` of an
imported struct resolves through the linker. ਖਾਲੀ,
unknown/bare-generic names, values instead of types, and
unresolved/recursive aggregates are rejected, never
guessed. Checker, LLVM lowering and the selfhost emitter
agree (emitter result kind is ਕੁਦਰਤੀਆਕਾਰ, ਅੱਖਰ size 4,
ਖਾਲੀ rejected); `sizeof.nirmal` fixture exit 42 runs in
the differential, so emitter parity is CI-checked, not
assumed. Spellings PROPOSED.

`ਵਧਦੀਸੂਚੀ<T>` in `lib/alloc/alloc.nirmal`: heap-backed
resizing Vec, 16 instances, handle = index (-1 failure),
doubling resize with copy over the same static heap.
API: `ਵਧਦੀਸੂਚੀਬਣਾਓ<T>()`, `ਵਧਦੀਸੂਚੀਪਾਓ<T>`,
`ਵਧਦੀਸੂਚੀਲਓ<T>(h, i, fallback)`, `ਵਧਦੀਸੂਚੀਹੈ<T>`,
`ਵਧਦੀਸੂਚੀਰੱਖੋ<T>`, `ਵਧਦੀਸੂਚੀਕੱਢੋ<T>`, `ਵਧਦੀਸੂਚੀਸਾਫ਼<T>`,
`ਵਧਦੀਸੂਚੀਗਿਣਤੀ<T>`, `ਵਧਦੀਸੂਚੀਸਮਰੱਥਾਗਿਣਤੀ<T>`,
`ਵਧਦੀਸੂਚੀਛੱਡੋ<T>`. Element stride in ਪੂਰਨ੩੨ heap cells is
`max(2, ceil(ਆਕਾਰ(T)/4))`; the 2-cell floor is the
sign-extension cell (a 4-byte signed and unsigned value
share a low cell). Supported T is the integer/ਅੱਖਰ scalars
that round-trip losslessly through ਪੂਰਨ੬੪ (ਪੂਰਨ੮/੧੬/੩੨/੬੪,
ਕੁਦਰਤੀ੮/੧੬/੩੨, ਪੂਰਨਆਕਾਰ, ਅੱਖਰ; ਕੁਦਰਤੀ੬੪/ਕੁਦਰਤੀਆਕਾਰ up to
ਪੂਰਨ੬੪ max, larger traps in the checked conversion, never
wraps). Push/set prove the round-trip first, so a value
that cannot store exactly (non-integral ਦਸ਼ਮਲਵ੬੪) is
explicit ਝੂਠ with the Vec unchanged; ਤਰਕ/ਲਿਖਤ/struct/enum
T does not type-check at instantiation, `ਆਕਾਰ(T) > 8`
makes ਬਣਾਓ return -1, and destructor-correct droppable
elements are not claimed. The stored stride is checked on
every operation, so a size-mismatched T fails closed; a
same-size different T is misuse (may trap in checked
decode, never out of bounds). Freed handles may be reused,
as with ਵੈਕ.

Tests: `alloc_test.nirmal` cases 63–114 (ਪੂਰਨ੬੪ resize to
1000, i64 extremes, ਕੁਦਰਤੀ੩੨ max, ਪੂਰਨ੮/ਅੱਖਰ, set/pop/
clear, wrong-T/invalid handle, float round-trip reject,
double-free/use-after-free), checker test
`v01224_sizeof_plain_generic`, module test
`v01224_cross_module_sizeof`, `sizeof.nirmal` fixture
exit 42. Slice-3 CI result pending; no pass claimed here.

## Generic bounded HashMap ਸੀਮਤਨਕਸ਼ਾ<K, V> (slice 4, v0.12-28)

`ਬਣਤਰ ਸੀਮਤਨਕਸ਼ਾ<K, V>` in `lib/alloc/alloc.nirmal`:
two-parameter generic container extending ਸੂਚੀ<T>, fixed
capacity 16 (`ਸੀਮਤਨਕਸ਼ਾਸਮਰੱਥਾ()`), stored by value in the
struct — no heap, no allocation, freestanding-safe. The
name is distinct from the resizing heap `ਨਕਸ਼ਾ*` handle
API (ਪੂਰਨ੩੨ key/value, slice 1); this bounded form is the
generic one. Spellings PROPOSED.

- API (value semantics: mutating ops take the map by
  value and return the updated value; the argument is
  unchanged): `ਸੀਮਤਨਕਸ਼ਾਬਣਾਓ<K, V>(fillerK, fillerV)`
  (fillers fill unused slots; generic code cannot
  fabricate a K or V, and fillers are never returned),
  `ਸੀਮਤਨਕਸ਼ਾਪਾਓ<K, V>` (insert or update),
  `ਸੀਮਤਨਕਸ਼ਾਲਓ<K, V>(m, key, fallback)`,
  `ਸੀਮਤਨਕਸ਼ਾਹੈ<K, V>`, `ਸੀਮਤਨਕਸ਼ਾਹਟਾਓ<K, V>`,
  `ਸੀਮਤਨਕਸ਼ਾਸਾਫ਼<K, V>`, `ਸੀਮਤਨਕਸ਼ਾਗਿਣਤੀ<K, V>`
  (-1 on corrupt value).
- Open addressing: probe sequence starts at hash(key),
  steps +1 mod 16; lookup probes all 16 slots in that
  order (no early empty-stop), so a hand-assembled
  state-consistent value cannot hide a duplicate key
  behind an empty slot. Per-slot state 0 empty / 1 full
  / 2 tombstone; a removed slot's stale key/value copy
  is unreachable through the API and the slot is reused
  by a later insert. Deterministic shift/xor hash (no
  multiplication, so ਪੂਰਨ੬੪ min/max keys cannot
  overflow); no HashDoS, resizing or iteration-order
  claim.
- Key restriction: K is an integer scalar or ਅੱਖਰ — the
  types that round-trip losslessly through ਪੂਰਨ੬੪, as in
  ਵਧਦੀਸੂਚੀ<T>. Hash and the round-trip proof both go
  through `ਜਾਂਚਬਦਲੀ` to ਪੂਰਨ੬੪, so ਲਿਖਤ/struct/enum/ਤਰਕ K
  does not type-check at instantiation, a key that
  cannot round-trip exactly (non-integral ਦਸ਼ਮਲਵ੬੪)
  fails closed (map unchanged / ਝੂਠ / fallback), and
  ਕੁਦਰਤੀ੬੪/ਕੁਦਰਤੀਆਕਾਰ keys above ਪੂਰਨ੬੪ max trap in the
  checked conversion, never wrap. Text/struct keys are
  not claimed in this slice (no text hash/equality rule
  for aggregates yet); slice 6 below adds bounded
  ਲਿਖਤ keys with byte equality/hash.
- Value ownership: V may be any copyable scalar, ਲਿਖਤ
  (borrowed view: copying the map copies the view, the
  container never owns or frees it), a raw pointer, or a
  copyable nested struct, exactly as ਸੂਚੀ<T> elements. A
  droppable (ਸਫਾਈ) K or V is rejected by the checker
  (droppable aggregates cannot nest by value), so no
  destructor is skipped or run twice;
  destructor-correct droppable entries are not claimed.
  Enum K/V is likewise rejected by the aggregate-field
  rules.
- Fail closed, never a trap: put of a new key when full
  (count == 16; updating an existing key still works),
  get/contains/remove of a missing key, and any
  operation on a corrupt value return the map unchanged
  / the caller's fallback / ਝੂਠ / -1. Corrupt means a
  stored count outside 0..=16, a slot state outside
  0..=2, or a full-slot count differing from the stored
  count; every operation validates all three. Fields are
  implementation detail; construct with
  `ਸੀਮਤਨਕਸ਼ਾਬਣਾਓ`.
- Not a resizing generic HashMap<K, V> in this slice:
  that remains blocked for text/struct/droppable entries
  for the same reasons as the resizing Vec (slice 2/3
  notes above); slice 6 below lands the resizing form
  for integer/ਅੱਖਰ scalar key/value over heap cells.

Tests: `alloc_test.nirmal` exit-code cases 115–166 (text
values, update-in-place, value semantics, remove/
tombstone reinsert, zero/negative/ਅੱਖਰ/ਪੂਰਨ੬੪-extreme
keys, struct value, fill-to-capacity, full new-key
reject with update still working, remove-from-full
tombstone reuse, clear, corrupt count/state/mismatch
fail-closed, non-integral float key reject), checker
test `alloc_generic_bounded_map_ownership` (integer key
+ text value valid, droppable key and droppable value
rejected). Slice-4 CI result pending; no pass claimed
here.

## Text/struct Vec extension (slice 5, v0.12-30)

Extending the resizing `ਵਧਦੀਸੂਚੀ<T>` (slice 3) to ਲਿਖਤ or
plain-struct T by raw storage copy was **not sound at this
slice and is not claimed**. Precise blocker as recorded
then, from the compiler sources: raw pointers and
references took scalar inner types only, so there was no
`*T`, `&T` or `&ਬਦਲ T` for text/struct T and no
address-of for a T value; `ਯਾਦਵੰਡ` returns
`ਚੋਣਵਾਂ<*ਬਦਲ ਕੁਦਰਤੀ੮>` with no pointer cast to `*ਬਦਲ T`;
module storage elements must be scalar
(integer/float/ਤਰਕ/ਅੱਖਰ/ਲਿਖਤ), so no `[T; N]` or
`[struct; N]` heap exists; `ਜਾਂਚਬਦਲੀ` converts only
numeric/ਅੱਖਰ pairs, so a ਲਿਖਤ {ptr, i32} view or a struct
cannot be decomposed into heap cells or rebuilt from them;
and `ਆਕਾਰ(T)` gives a byte size, not a way to read or
write those bytes. Update (v0.12-36, CI pending): the
pointer half of that blocker is lifted — `*ਬਦਲ ਲਿਖਤ` /
`*ਬਦਲ ਬਿੰਦੂ` spellings, unsafe address-of of a text/plain-
struct local, whole-value dereference and pointer
arithmetic now exist with emitter parity — but there is
still no cast from `ਯਾਦਵੰਡ`'s `*ਬਦਲ ਕੁਦਰਤੀ੮` to `*ਬਦਲ T`,
no `[struct; N]` storage and no safe `&ਬਦਲ T` reference,
so a resizing generic struct/text Vec was still not
claimed and needed its own slice. Update (v0.12-38, CI
pending): that slice landed — the `ਜਾਂਚਬਦਲੀ` pointer
cast plus allocation-backed `ਪਤਾਵਧਦੀਸੂਚੀ<T>` (slice 7
below); `[struct; N]` storage and safe `&ਬਦਲ T` remain
absent and unclaimed. Checker test
`alloc_chunked_vec_and_text_resize_blocker` now pins the
remaining negatives (`[ਬਿੰਦੂ; 4]` storage rejected;
`[ਲਿਖਤ; 4]` storage valid; the pointer spellings valid).

What is sound today is by-value copy, implemented as two
containers. Spellings PROPOSED.

- `ਬਣਤਰ ਵੱਡੀਸੂਚੀ<T>`: chunked bounded generic Vec,
  capacity 256 (`ਵੱਡੀਸੂਚੀਸਮਰੱਥਾ()`), 16 `ਸੂਚੀ<T>` chunks
  stored by value — no heap, no allocation,
  freestanding-safe. API mirrors ਸੂਚੀ<T> with the
  `ਵੱਡੀਸੂਚੀ` prefix (`ਵੱਡੀਸੂਚੀਬਣਾਓ<T>(filler)`,
  `ਵੱਡੀਸੂਚੀਪਾਓ/ਲਓ/ਹੈ/ਰੱਖੋ/ਕੱਢੋ/ਸਾਫ਼/ਗਿਣਤੀ<T>`), same
  value semantics (argument unchanged) and fail-closed
  rules: push when full (count == 256), out-of-range
  set/get/pop, and any operation on a corrupt value
  return the value unchanged / fallback / ਝੂਠ / -1.
  Corrupt means an outer count outside 0..=256 or any
  chunk count differing from that chunk's exact share of
  the outer count; every operation validates all 16
  chunks. T may be any copyable scalar, ਲਿਖਤ (borrowed
  view, copied, never owned or freed by the container; a
  popped/cleared slot's stale view copy is unreachable
  through the API), a raw pointer, or a copyable plain
  struct. A droppable (ਸਫਾਈ) T is rejected by the
  checker transitively through the chunk (droppable
  aggregates cannot nest by value), so no element
  destructor is skipped or run twice;
  destructor-correct droppable elements are not claimed.
  This is bounded, not resizing: capacity 256 is fixed.
- `ਲਿਖਤਵਧਦੀਸੂਚੀ`: concrete (not generic) resizing Vec of
  ਲਿਖਤ over dedicated `[ਲਿਖਤ; 8192]` module storage —
  ਲਿਖਤ is the one non-numeric scalar storage element the
  language allows, which is exactly why text can resize
  and a generic struct cannot. 8 instances, handle =
  index (-1 on failure), initial capacity 4, doubling
  resize with copy of the borrowed views, first-fit
  region reuse over its own block table. API mirrors
  ਵਧਦੀਸੂਚੀ<T> without the type argument
  (`ਲਿਖਤਵਧਦੀਸੂਚੀਬਣਾਓ/ਪਾਓ/ਲਓ/ਹੈ/ਰੱਖੋ/ਕੱਢੋ/ਸਾਫ਼/ਗਿਣਤੀ/
  ਸਮਰੱਥਾਗਿਣਤੀ/ਛੱਡੋ`). Invalid handle/index, double free,
  use-after-free, text-heap or block-table exhaustion are
  explicit ਝੂਠ/-1/fallback with the Vec unchanged on a
  failed push. The container copies views only; it never
  owns, frees or writes the text bytes. Freed regions may
  be reused by a later Vec (same discipline as ਵੈਕ), so a
  stale handle can alias a later Vec and a freed region's
  stale views may be overwritten. The generic
  `ਵਧਦੀਸੂਚੀ<ਲਿਖਤ>` form still fails closed (ਬਣਾਓ -1);
  this concrete form is the text resizing Vec.

Tests: `alloc_test.nirmal` cases 167–232 (ਵੱਡੀਸੂਚੀ<ਲਿਖਤ>
200 across chunk boundaries, set/value-semantics/pop/
clear; ਵੱਡੀਸੂਚੀ<ਬਿੰਦੂ> fill to 256, full-push explicit,
set/pop/repush; corrupt outer count and outer/chunk
mismatch fail-closed; ਲਿਖਤਵਧਦੀਸੂਚੀ resize to 1000
alternating texts, instance isolation, set/pop/clear,
invalid handle, double-free/use-after-free, region
reuse), checker test
`alloc_chunked_vec_and_text_resize_blocker` (chunked
text/struct miniature valid, droppable element rejected,
struct-storage negative, text storage valid; raw-pointer
spellings valid since v0.12-36). Slice-5 CI result
pending; no pass claimed here.

## Resizing generic HashMap + bounded text-key HashMap (slice 6, v0.12-34)

Both forms are implemented; the choice was not either/or.
What is sound today splits by storage: integer/ਅੱਖਰ
scalar key/value pairs encode into heap cells exactly as
`ਵਧਦੀਸੂਚੀ<T>` elements do (slice 3), so they can resize;
ਲਿਖਤ keys cannot encode into heap cells (slice-5
blocker), but they copy by value into a bounded struct
exactly as `ਸੀਮਤਨਕਸ਼ਾ<K, V>` entries do (slice 4), with
byte equality and a byte hash. Spellings PROPOSED.

- `ਵਧਦੀਨਕਸ਼ਾ<K, V>`: heap-backed resizing generic
  HashMap, 8 instances, handle = index (-1 on failure),
  initial capacity 16 slots, open addressing (+1
  probing), resize+rehash (doubling) at 70% load
  counting tombstones, per-slot state 0 empty / 1 full
  / 2 tombstone. API: `ਵਧਦੀਨਕਸ਼ਾਬਣਾਓ<K, V>()`,
  `ਵਧਦੀਨਕਸ਼ਾਪਾਓ<K, V>` (insert or update),
  `ਵਧਦੀਨਕਸ਼ਾਲਓ<K, V>(h, key, fallback)`,
  `ਵਧਦੀਨਕਸ਼ਾਹੈ<K, V>`, `ਵਧਦੀਨਕਸ਼ਾਹਟਾਓ<K, V>`,
  `ਵਧਦੀਨਕਸ਼ਾਸਾਫ਼<K, V>` (capacity kept),
  `ਵਧਦੀਨਕਸ਼ਾਗਿਣਤੀ<K, V>`,
  `ਵਧਦੀਨਕਸ਼ਾਸਮਰੱਥਾਗਿਣਤੀ<K, V>`, `ਵਧਦੀਨਕਸ਼ਾਛੱਡੋ<K, V>`.
  A slot is 5 ਪੂਰਨ੩੨ heap cells (state, key low/high,
  value low/high); key and value are each the ਪੂਰਨ੬੪
  encoding split into two cells, the high cell being
  the sign-extension cell as in `ਵਧਦੀਸੂਚੀ<T>`. Supported
  K and V are the integer/ਅੱਖਰ scalars that round-trip
  losslessly through ਪੂਰਨ੬੪ (ਪੂਰਨ੮/੧੬/੩੨/੬੪,
  ਕੁਦਰਤੀ੮/੧੬/੩੨, ਪੂਰਨਆਕਾਰ, ਅੱਖਰ; ਕੁਦਰਤੀ੬੪/ਕੁਦਰਤੀਆਕਾਰ
  up to ਪੂਰਨ੬੪ max, larger traps in the checked
  conversion, never wraps), and key identity is
  equality of the encoding, which for those types is
  key equality. Every put proves the round-trip of both
  key and value first, so a key/value that cannot store
  exactly (non-integral ਦਸ਼ਮਲਵ੬੪) is explicit ਝੂਠ with
  the map unchanged; float keys/values are not a
  supported type, that is the fail-closed behaviour.
  ਤਰਕ/ਲਿਖਤ/struct/enum K or V does not type-check at
  instantiation of ਪਾਓ/ਹੈ/ਲਓ/ਹਟਾਓ (`ਜਾਂਚਬਦਲੀ` converts
  numeric/ਅੱਖਰ pairs only), `ਆਕਾਰ(K)` or `ਆਕਾਰ(V)` above
  8 (ਲਿਖਤ is 16) makes ਬਣਾਓ return -1, and a struct K/V
  of size <= 8 can create a handle but cannot put/get.
  Destructor-correct droppable entries are not claimed
  (no droppable type round-trips through ਪੂਰਨ੬੪).
  Resizing text/struct values are not claimed: their
  bits are unreachable in heap cells for the slice-5
  reasons; text/struct values live in the bounded maps,
  and a resizing text-value or text-key form over a
  `[ਲਿਖਤ; N]` side region (coordinated second region per
  resize, with rollback) is future work, not claimed
  here. The stored `ਆਕਾਰ(K)`/`ਆਕਾਰ(V)` are checked on
  every operation, so a size-mismatched K or V fails
  closed; a same-size different K/V is misuse (may trap
  in the checked decode, never out of bounds). Handle
  metadata is validated on every operation (capacity a
  power of two in 16..=32768, count/tombstones within
  capacity, region inside the heap), a slot state
  outside 0..=2 on a probe path fails the operation
  closed, and resize/clear first audit the whole table
  (states in range, full/tombstone counts exact) and
  fail closed on a corrupt table with the map
  unchanged. The heap cells remain writable through the
  public `ਢੇਰਲਿਖੋ`, a trusted-module boundary, so a
  per-operation full-table audit or
  duplicate-key-behind-an-empty-slot detection is not
  claimed (lookup stops at the first empty slot, as in
  the slice-1 `ਨਕਸ਼ਾ`). Missing-key get/contains/remove,
  a resize the heap cannot serve, and any operation on
  an invalid handle are explicit ਝੂਠ/-1/fallback, never
  a trap; a failed resize leaves the map unchanged and
  usable, and ਛੱਡੋ on a corrupt handle is ਝੂਠ (the
  region leaks rather than freeing on corrupt
  metadata). Freed handles may be reused, as with
  `ਵੈਕ`, so a stale handle can alias a later map.
  Deterministic shift/xor hash (no multiplication, so
  ਪੂਰਨ੬੪ min/max keys cannot overflow); no HashDoS or
  iteration-order claim.
- `ਬਣਤਰ ਲਿਖਤਸੀਮਤਨਕਸ਼ਾ<V>`: bounded text-key HashMap,
  fixed capacity 16 (`ਲਿਖਤਸੀਮਤਨਕਸ਼ਾਸਮਰੱਥਾ()`), stored
  by value in the struct — no heap, no allocation,
  freestanding-safe. API mirrors `ਸੀਮਤਨਕਸ਼ਾ` with the
  `ਲਿਖਤਸੀਮਤਨਕਸ਼ਾ` prefix
  (`ਲਿਖਤਸੀਮਤਨਕਸ਼ਾਬਣਾਓ<V>(fillerV)`,
  `ਲਿਖਤਸੀਮਤਨਕਸ਼ਾਪਾਓ/ਲਓ/ਹੈ/ਹਟਾਓ/ਸਾਫ਼/ਗਿਣਤੀ<V>`), same
  value semantics (argument unchanged) and fail-closed
  rules. Keys are ਲਿਖਤ borrowed views copied by value:
  the container never owns, frees or writes the key
  bytes and the caller keeps them alive, exactly as for
  ਲਿਖਤ values in `ਸੂਚੀ<T>`. Key identity is byte
  equality — equal bytes under different views are the
  same key, a prefix is a different key, and the empty
  key `""` is valid. Hash is the lib/core `ਕੋਰਹੈਸ਼`
  djb2-style byte hash (same constants, folded to the
  16 slots), recomputed in this module because it does
  not import lib/core; deterministic, no HashDoS claim.
  Open addressing probes all 16 slots (no early
  empty-stop), per-slot state 0 empty / 1 full /
  2 tombstone, a removed slot's stale key/value copy is
  unreachable through the API and the slot is reused by
  a later insert. V may be any copyable scalar, ਲਿਖਤ
  (borrowed view), a raw pointer, or a copyable plain
  struct; a droppable (ਸਫਾਈ) V is rejected by the
  checker (droppable aggregates cannot nest by value),
  so no destructor is skipped or run twice, and enum V
  is likewise rejected by the aggregate-field rules.
  Fail closed, never a trap: put of a new key when full
  (count == 16; updating an existing key still works),
  get/contains/remove of a missing key, a key with
  negative length, and any operation on a corrupt value
  (count outside 0..=16, slot state outside 0..=2, or
  full-slot count differing from the stored count;
  every operation validates all three) return the map
  unchanged / fallback / ਝੂਠ / -1. This is bounded, not
  resizing: a resizing text-key map was not claimed in
  this slice (see above); slice 8 below
  (v0.12-41) adds it.

Tests: `alloc_test.nirmal` cases 233–340 (resizing
ਪੂਰਨ੬੪ map 500 entries across rehashes, update/remove/
tombstone reinsert, ਅੱਖਰ keys, ਪੂਰਨ੬੪-extreme keys with
ਕੁਦਰਤੀ੩੨-max value, wrong-size K/V and ਲਿਖਤ K/V
fail-closed, invalid handles, non-integral float
key/value reject, tombstone-heavy churn 100 fill / 90
remove / 200 refill, clear/reuse, double-free/
use-after-free, handle reuse; bounded text-key map
byte-equality update, empty/prefix/long keys, value
semantics, remove/tombstone reinsert, text and struct
values, fill to 16, full new-key reject with update
still working, remove-from-full tombstone reuse,
clear, corrupt count/state/mismatch fail-closed),
checker test `alloc_resizing_map_and_text_key_map_ownership`
(integer/ਅੱਖਰ key + scalar value valid; droppable key,
droppable value, ਲਿਖਤ key and ਲਿਖਤ value rejected for
the resizing form; text keys with struct/text value
valid and droppable value rejected for the bounded
form). Slice-6 CI result pending; no pass claimed here.

## Pointer cast + resizing struct/text Vec ਪਤਾਵਧਦੀਸੂਚੀ<T> (slice 7, v0.12-38)

The slice-5 blocker is lifted by two compiler pieces.
First, `*ਬਦਲ T` for plain-struct/ਲਿਖਤ T (v0.12-36).
Second, the `ਜਾਂਚਬਦਲੀ` (alias `ਪਰਖਬਦਲੀ`) pointer cast
(v0.12-38): exclusive raw pointer <-> exclusive raw
pointer and exclusive raw pointer <-> `ਕੁਦਰਤੀਆਕਾਰ`,
**unsafe-only**, target type from context and never
guessed — the smallest form that turns `ਯਾਦਵੰਡ`'s
`ਚੋਣਵਾਂ<*ਬਦਲ ਕੁਦਰਤੀ੮>` into `*ਬਦਲ T`, casts back for
`ਯਾਦਛੱਡੋ` (which still takes only `*ਬਦਲ ਕੁਦਰਤੀ੮`; the
cast back is explicit, never implicit), and stores
address bits in scalar handle-table storage (no
`[raw pointer; N]` storage exists). Fail closed:
outside `ਅਸੁਰੱਖਿਅਤ { }` every pointer pair rejects;
shared `*T` neither casts nor is produced, so no
shared-to-exclusive upgrade hides in a cast; no other
integer width (`ਪੂਰਨ੬੪`, `ਪੂਰਨ੩੨`, …) forges or
receives an address; a droppable (ਸਫਾਈ) or ਸੀਬਣਤਰ
inner on either side rejects exactly as at a
raw-pointer declaration (v0.12-36). The cast proves
nothing about liveness/alignment/bounds — those stay
the unsafe caller's obligations. Checker, LLVM
lowering (raw->raw is a plain-`ptr` retag no-op,
address forms are `ptrtoint`/`inttoptr` at native
width) and the self-hosted emitter agree; differential
`ptr-cast-struct`/`ptr-cast-text`/`ptr-cast-usize`
match and `ptr-cast-outside-unsafe`/`shared-source`/
`shared-target`/`i64-forge`/`ptr-to-i32`/`drop-inner`/
`no-context` are dono-reject (known_gap=0; emitter
parity is claimed for the cast cases, lib/alloc module
compilation by the emitter is not, as before).

`ਪਤਾਵਧਦੀਸੂਚੀ<T>` in `lib/alloc/alloc.nirmal`: resizing
generic Vec for plain-ਬਣਤਰ / ਲਿਖਤ T. Handle API
mirrors the scalar `ਵਧਦੀਸੂਚੀ<T>` (slice 3, unchanged):
16 instances, handle = index (-1 on failure), initial
capacity 4, doubling resize with whole-value copy.
API: `ਪਤਾਵਧਦੀਸੂਚੀਬਣਾਓ<T>()`, `ਪਤਾਵਧਦੀਸੂਚੀਪਾਓ<T>`,
`ਪਤਾਵਧਦੀਸੂਚੀਲਓ<T>(h, i, fallback)`,
`ਪਤਾਵਧਦੀਸੂਚੀਹੈ<T>`, `ਪਤਾਵਧਦੀਸੂਚੀਰੱਖੋ<T>`,
`ਪਤਾਵਧਦੀਸੂਚੀਕੱਢੋ<T>`, `ਪਤਾਵਧਦੀਸੂਚੀਸਾਫ਼<T>`,
`ਪਤਾਵਧਦੀਸੂਚੀਗਿਣਤੀ<T>`,
`ਪਤਾਵਧਦੀਸੂਚੀਸਮਰੱਥਾਗਿਣਤੀ<T>`, `ਪਤਾਵਧਦੀਸੂਚੀਛੱਡੋ<T>`.
Spellings PROPOSED. Backing store is
`ਯਾਦਵੰਡ`/`ਯਾਦਛੱਡੋ` allocation (hosted `malloc`
lowering), not the static heap, so this form is **not
freestanding-safe** and makes no kernel claim; the
scalar/bounded forms above keep that property. The
byte size `capacity * ਆਕਾਰ(T)` is checked against
`PTRDIFF_MAX` before multiplying, so it can neither
overflow nor wrap.

- Element T: a plain (non-droppable, non-ਸੀਬਣਤਰ)
  ਬਣਤਰ or ਲਿਖਤ. Scalar T also type-checks through the
  same `*ਬਦਲ T` shape, but scalar `ਵਧਦੀਸੂਚੀ<T>` is the
  claimed scalar form. A droppable or ਸੀਬਣਤਰ T is
  rejected by the checker at instantiation (the
  `*ਬਦਲ T` helper parameter/result types validate the
  inner), and ਚੋਣ/reference/ਖਾਲੀ/ਕੰਮਪਤਾ/ਡੀਐਮਏ T has
  no raw-pointer form at all, so no element destructor
  is ever skipped or run twice; destructor-correct
  droppable elements are not claimed.
- Elements are copied whole by value on
  push/set/resize/get. A ਲਿਖਤ element, or a ਲਿਖਤ /
  raw-pointer struct field, is a borrowed view /
  address copy: the container never owns, frees or
  writes through it, and the caller keeps the referent
  alive. A popped/cleared/freed slot's stale copy is
  unreachable through this API.
- Fail closed, never a trap or a guessed handle: every
  operation validates the handle (range, active, stored
  address non-null, stored element size == `ਆਕਾਰ(T)`,
  capacity a power of two >= 4 whose byte size fits
  `PTRDIFF_MAX`, `0 <= length <= capacity`), so an
  invalid, freed, size-mismatched-T or corrupt handle
  is explicit ਝੂਠ/-1/fallback; out-of-range get/set,
  pop on empty, allocation failure, the capacity
  ceiling and a full 16-instance handle table are
  likewise explicit, with the Vec unchanged and usable
  on a failed push. Free is exact (slot deactivated and
  address cleared before release): double free and
  use-after-free are ਝੂਠ. A same-size different T is
  misuse, as in slice 3: it reinterprets whole values
  but can never read/write out of bounds. Freed handles
  may be reused (same discipline as ਵੈਕ), so a stale
  handle can alias a later Vec.
- Not claimed in this slice: resizing text/struct
  HashMap (slice 6 forms unchanged; the resizing
  text-key form lands in slice 8 below, v0.12-41),
  `[struct; N]` storage, safe
  `&ਬਦਲ T` references, C ABI for the cast/Vec, native
  parity, and any speed claim.

Tests: `alloc_test.nirmal` cases 341–405 (ਬਿੰਦੂ resize
to 1000 with set/pop/clear/repush and instance
isolation, ਲਿਖਤ resize to 1000 alternating texts,
nested struct-with-text-field past capacity 4,
wrong-size-T/invalid-handle fail-closed with the Vec
unchanged, double-free/use-after-free, freed-slot
reuse, full 16-instance table with the 17th create
explicit -1), checker test
`v01238_pointer_cast_and_resizing_vec_shape` (allocation
cast to struct/text and the generic `*ਬਦਲ T` miniature
valid; outside-unsafe, shared source/target, i64
forge, pointer-to-i32, text-value, droppable/ਸੀਬਣਤਰ
inner, no-context, arity and free-of-struct-pointer
rejects), LLVM test `v01238_pointer_cast_lowering`,
differential `ptr-cast-*` cases above. Slice-7 CI
result pending; no pass claimed here.

## Resizing text-key HashMap ਲਿਖਤਵਧਦੀਨਕਸ਼ਾ<V> (slice 8, v0.12-41)

`ਲਿਖਤਵਧਦੀਨਕਸ਼ਾ<V>` in `lib/alloc/alloc.nirmal`: the
resizing counterpart of the bounded
`ਲਿਖਤਸੀਮਤਨਕਸ਼ਾ<V>` (slice 6), built on the slice-7
allocation pattern. Handle API mirrors
`ਵਧਦੀਨਕਸ਼ਾ<K, V>`: 8 instances, handle = index (-1 on
failure), initial capacity 16 slots, open addressing
(+1 probing), doubling resize+rehash at 70% load
counting tombstones, per-slot state 0 empty / 1 full /
2 tombstone, capacity ceiling 32768 slots. API:
`ਲਿਖਤਵਧਦੀਨਕਸ਼ਾਬਣਾਓ<V>()`,
`ਲਿਖਤਵਧਦੀਨਕਸ਼ਾਪਾਓ<V>` (insert or update),
`ਲਿਖਤਵਧਦੀਨਕਸ਼ਾਲਓ<V>(h, key, fallback)`,
`ਲਿਖਤਵਧਦੀਨਕਸ਼ਾਹੈ<V>`, `ਲਿਖਤਵਧਦੀਨਕਸ਼ਾਹਟਾਓ<V>`,
`ਲਿਖਤਵਧਦੀਨਕਸ਼ਾਸਾਫ਼<V>` (capacity kept),
`ਲਿਖਤਵਧਦੀਨਕਸ਼ਾਗਿਣਤੀ<V>`,
`ਲਿਖਤਵਧਦੀਨਕਸ਼ਾਸਮਰੱਥਾਗਿਣਤੀ<V>`,
`ਲਿਖਤਵਧਦੀਨਕਸ਼ਾਛੱਡੋ<V>`. Spellings PROPOSED. Storage
is three parallel `ਯਾਦਵੰਡ` allocations per map (slot
states, key views, values), coordinated on resize
with rollback — if any of the three new allocations
fails, the ones already made are freed and the map is
unchanged and usable. Backing is hosted allocation,
not the static heap, so this form is **not
freestanding-safe** and makes no kernel claim; the
bounded form keeps that property. No filler V is
needed (contrast the bounded form): uninitialized
key/value slots are never read, because only full
slots are read and a slot's key and value are written
before its state becomes full.

- Keys are ਲਿਖਤ, identity by byte equality — equal
  bytes under different views are the same key, a
  prefix is a different key, `""` is valid. Hash is
  the same djb2-style byte hash as the bounded form
  (lib/core `ਕੋਰਹੈਸ਼` constants), folded by the
  power-of-two capacity mask; deterministic, no
  HashDoS or iteration-order claim.
- **Key lifetime contract — borrowed views, stated
  plainly.** Key views are copied by value into the
  key array; the container never owns, frees or
  writes the key bytes, and it cannot copy them:
  there is no library-level way to build a ਲਿਖਤ view
  over owned bytes (no pointer-to-ਲਿਖਤ construction;
  the `ਜਾਂਚਬਦਲੀ` pointer cast is raw↔raw / raw↔usize
  only), so owned-key copying is impossible in this
  slice and is not claimed. The caller must keep
  every inserted key's bytes alive and unmodified
  while the entry is in the map (until remove/clear/
  free, or an update of that key, which replaces the
  stored view with the update call's view). Literals
  and views into longer-lived text satisfy this; a
  view into a buffer the caller then frees or
  overwrites dangles, the checker cannot see it
  (ਲਿਖਤ has no lifetime tracking), and lookups then
  compare against whatever bytes the view now points
  at — caller misuse in the same class as a stale
  handle, never a silent container copy. Same
  contract as bounded-map keys/values, stated here
  because a resizing map typically outlives a bounded
  by-value one.
- Value V: any scalar (including ਤਰਕ), ਲਿਖਤ
  (borrowed view, same lifetime contract), or a plain
  (non-droppable, non-ਸੀਬਣਤਰ) ਬਣਤਰ, copied whole by
  value on insert/update/resize/get; a ਲਿਖਤ or
  raw-pointer struct field is a view/address copy,
  never owned or written through. A droppable
  (ਸਫਾਈ) or ਸੀਬਣਤਰ V is rejected by the checker at
  instantiation (the `*ਬਦਲ V` helper types validate
  the inner), so no value destructor is skipped or
  run twice; destructor-correct droppable values are
  not claimed. ਚੋਣ/reference/raw-pointer V has no
  `*ਬਦਲ V` spelling and is not claimed.
- Fail closed, never a trap: every operation
  validates the handle (range, active, all three
  array addresses non-null, stored `ਆਕਾਰ(V)` matches,
  capacity a power of two in 16..=32768,
  count/tombstones within capacity), a slot state
  outside 0..=2 on a probe path fails the operation
  closed, and resize/clear first audit the whole
  table (states in range, full/tombstone counts
  exact) and fail closed on a corrupt table with the
  map unchanged. There is no public writable access
  to the arrays, so corrupt state is reachable only
  through unsafe misuse or a stale handle;
  duplicate-key-behind-an-empty-slot detection is not
  claimed (lookup stops at the first empty slot, as
  in `ਵਧਦੀਨਕਸ਼ਾ`). Missing-key get/contains/remove, a
  negative-length key, a resize the allocator cannot
  serve or that would pass the 32768 ceiling (a put
  of a new key then fails with the map unchanged;
  updating an existing key still works), a full
  8-instance handle table, and any operation on an
  invalid handle are explicit ਝੂਠ/-1/fallback. Free
  is exact (deactivated and addresses cleared before
  release): double free, use-after-free and
  wrong-size-V free are ਝੂਠ (the arrays leak rather
  than freeing on a corrupt handle). A same-size
  different V is misuse (reinterprets whole values,
  never out of bounds), and freed handles may be
  reused, so a stale handle can alias a later map —
  both as in the earlier resizing forms.
- Not claimed: owned/copied key bytes, droppable or
  ਚੋਣ values, resizing struct-key HashMap,
  freestanding/kernel backing, iteration, C ABI,
  native parity, emitter compilation of lib/alloc,
  and any speed claim.

Tests: `alloc_test.nirmal` cases 406–550 (empty/
prefix/byte-equal-different-view keys, update in
place, missing-key explicit, same-hash collision
chain k11–k66 with remove-from-middle past the
tombstone and reinsert, multilingual keys, long key
with prefix/last-byte negatives, instance isolation,
500 distinct window-view keys across rehashes to
capacity 1024 with update/remove-half/reinsert
verification, clear-keeps-capacity and reuse,
tombstone-heavy churn 100 fill / 90 remove / 200
refill, text/struct/nested-struct/ਪੂਰਨ੬੪/ਤਰਕ values,
invalid handles on every operation, wrong-size V
fail-closed with the map unchanged,
double-free/use-after-free, freed-handle reuse, full
8-instance table with the 9th create explicit -1),
checker test `alloc_resizing_text_key_map_ownership`
(scalar/text/struct/ਤਰਕ value miniature valid;
droppable and ਸੀਬਣਤਰ value rejected). Slice-8 CI
result pending; no pass claimed here.

## Droppable-element container ਸਫਾਈਸੂਚੀ (slice 8, v0.12-45)

A generic droppable-element container is not claimed,
because it is not expressible soundly in this subset:
the checker rejects a droppable (ਸਫਾਈ) element on every
storage route — nested by value in a container struct
(`ਸੂਚੀ<T>` / `ਸੀਮਤਨਕਸ਼ਾ<K, V>` / `ਵੱਡੀਸੂਚੀ<T>`
instantiation), as a storage element (`[ਸਾਧਨ; N]`:
storage elements must be scalar), as an enum payload,
and as a raw-pointer inner (`*ਬਦਲ T`, v0.12-36, which
is what rejects `ਪਤਾਵਧਦੀਸੂਚੀ<T>` with droppable T).
Generic lib code also cannot extract a `T`'s fields,
fabricate a `T`, or name `T`'s destructor, so there is
no sound generic drop glue to write. That needs compiler
support (nested droppable fields or a droppable
raw-pointer inner with defined cleanup), not lib code.

What slice 8 lands instead is the largest sound subset:
a concrete droppable element type plus a resizing
container for it, both in `lib/alloc/alloc.nirmal`,
spellings PROPOSED.

- `ਮਾਲਕਬਲਾਕ { ਥਾਂ, ਮੁੱਲ }`: move-only owner of one
  static-heap block (`ਥਾਂ` = `ਵੰਡਕਰੋ` offset, `ਮੁੱਲ` =
  caller tag), constructed with
  `ਮਾਲਕਬਲਾਕਬਣਾਓ(cells, value)`. Invalid size,
  allocation failure, or a full live-owner registry
  returns a disarmed owner (`ਥਾਂ = -1`) whose destructor
  is a counted no-op. The `ਸਫਾਈ` destructor frees the
  block exactly once: a module registry of live owner
  offsets (cap 1024, stored offset+1) is consulted and
  cleared before the free, so a disarmed owner, a
  duplicate/forged owner for an already-freed offset,
  and any second drop of the same offset are explicit
  no-ops, never a double free. `ਮਾਲਕਸਫਾਈਗਿਣਤੀ()` /
  `ਮਾਲਕਆਖਰਾਸਫਾਈਮੁੱਲ()` expose the count and tag of
  successful destructor frees, so exactly-once is
  observable in tests rather than asserted.
- `ਸਫਾਈਸੂਚੀ`: resizing handle Vec of `ਮਾਲਕਬਲਾਕ`, 16
  instances, initial capacity 4 doubling, over the
  static heap (freestanding-safe like `ਵੈਕ`, unlike
  slice 7). A slot stores only the plain `(ਥਾਂ, ਮੁੱਲ)`
  pair; no droppable value is nested, copied, or stored.
  API: `ਸਫਾਈਸੂਚੀਬਣਾਓ`, `ਸਫਾਈਸੂਚੀਪਾਓ`,
  `ਸਫਾਈਸੂਚੀਰੱਖੋ`, `ਸਫਾਈਸੂਚੀਹਟਾਓ`,
  `ਸਫਾਈਸੂਚੀਕੱਢੋ` (pop-drop),
  `ਸਫਾਈਸੂਚੀਮਾਲਕਕੱਢੋ` (take last owner out),
  `ਸਫਾਈਸੂਚੀਸਾਫ਼`, `ਸਫਾਈਸੂਚੀਛੱਡੋ`,
  `ਸਫਾਈਸੂਚੀਗਿਣਤੀ`, `ਸਫਾਈਸੂਚੀਸਮਰੱਥਾਗਿਣਤੀ`,
  `ਸਫਾਈਸੂਚੀਹੈ`, and scalar peeks
  `ਸਫਾਈਸੂਚੀਮੁੱਲਲਓ` / `ਸਫਾਈਸੂਚੀਥਾਂਲਓ`. There is
  deliberately no by-value get, which would duplicate a
  move-only owner.
- Exactly-once discipline: `ਪਾਓ`/`ਰੱਖੋ` take the element
  by value and consume it either way. On success the
  pair is written to the slot first and the moved-in
  owner is disarmed (`ਥਾਂ = -1`), so ownership lives in
  the slot and the scope-exit destructor is a no-op. On
  failure (invalid handle, out of range, resize
  allocation failure, capacity ceiling) the element is
  not disarmed and drops exactly once as the call
  returns ਝੂਠ, with the Vec unchanged. Overwrite drops
  the old element exactly once after the slot holds the
  new pair. Remove/pop shrink/shift before reconstructing
  the owner to drop it. Clear sets length 0 before
  dropping every element in reverse order (capacity
  kept; clearing empty is ਸੱਚ, drops nothing). Free
  deactivates the handle before dropping every element
  in reverse order and freeing the region, so double
  clear/free and use-after-free drop nothing. Take
  clears the slot before returning a live owner;
  empty/invalid returns a disarmed owner. Resize copies
  plain pairs only — no element destructor runs.
- Fail closed, never a trap: invalid/freed/corrupt
  handle (range, active, region, power-of-two capacity
  >= 4, `0 <= length <= capacity`) is ਝੂਠ/-1/fallback
  with no drop performed on stored elements (a corrupt
  handle leaks rather than guessing which pairs are
  live). Full 16-instance table is explicit -1. Freed
  handles may be reused (same discipline as `ਵੈਕ`), so a
  stale handle can alias a later Vec.
- Misuse not claimed: constructing `ਮਾਲਕਬਲਾਕ` by
  literal (fields are implementation detail), freeing an
  element's `ਥਾਂ` directly with `ਵੰਡਛੱਡੋ`, writing the
  fields, or using the heap block after drop. The
  registry makes a duplicate owner harmless, but a direct
  `ਵੰਡਛੱਡੋ` followed by offset reuse cannot be detected.
- Not claimed: generic droppable-element Vec/HashMap,
  droppable keys, a droppable-element HashMap, C ABI,
  native parity, and any speed claim.

Tests: `alloc_test.nirmal` cases 551–638 (standalone
owner drop and move, disarmed no-op, push/resize with no
drop, heap use through the peeked offset, overwrite and
failed-overwrite, remove/shift, pop-drop, take-out,
invalid-handle push consuming its element, clear reverse
order, empty clear/pop/take, disarmed element stored,
repush after clear, free reverse order, double free /
use-after-free, 40-owner resize and free, full
16-instance table), checker test
`v01245_droppable_container_concrete` (concrete
move/disarm/reconstruct miniature valid; generic and
concrete nested, storage-element, enum-payload, and
raw-pointer-inner droppable forms rejected). Slice-8 CI
result pending; no pass claimed here.

Heap cells are addressable only inside a live block:
`ਵੰਡਵੈਧ(offset, i)` queries it and `ਢੇਰਲਿਖੋ/ਢੇਰਪੜ੍ਹੋ`
fail closed past-the-block, unallocated, or freed.
