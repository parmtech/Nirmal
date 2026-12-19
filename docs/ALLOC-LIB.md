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
- Not a resizing heap Vec<T>: that remains blocked, not
  guessed around — raw pointers exist only to scalar
  types (no `*T` for text/struct T), there is no pointer
  cast from `ਯਾਦਵੰਡ`'s `*ਬਦਲ ਕੁਦਰਤੀ੮`, no `ਆਕਾਰ(T)` for
  plain/generic types (ਸੀਬਣਤਰ only), no array fields, and
  no `&ਬਦਲ` struct reference for in-place mutation. The
  heap Vec/HashMap above therefore stay ਪੂਰਨ੩੨; generic
  HashMap<K,V> is likewise not claimed.

Tests: `alloc_test.nirmal` exit-code cases 38–62 (Vec of
ਲਿਖਤ / struct / ਪੂਰਨ੬੪, fill-to-capacity, full-push and
out-of-range explicit, value semantics, corrupt-count
fail-closed), run by the existing
`lib_alloc_and_std_exit_42` native test at -O0/-O2;
checker test `alloc_generic_bounded_vec_ownership`
(text instantiation valid, droppable element rejected).
Slice-2 CI result pending; no pass claimed here.
