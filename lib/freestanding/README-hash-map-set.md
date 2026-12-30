# Freestanding hash map + hash set (NIR-LIB-03 slice)

Fixed-capacity, allocation-free `ਪੂਰਨ੩੨ -> ਪੂਰਨ੩੨` map and
`ਪੂਰਨ੩੨` set in `hash_map_set.nirmal` (module `ਹੈਸ਼ਨਕਸ਼ਾ`).
Storage is static, so no operation has an OOM path and no
hosted symbol is needed. The full i32 range is a valid key
(slot state is stored separately). Plain cells (not atomic):
callers must synchronize or run single-threaded / IRQ-masked
(`--single-core` promise). Spellings PROPOSED.

## Discipline

- 512 slots each, open addressing, linear probing.
- Deletion leaves a tombstone; insert reuses the first
  tombstone on its probe chain.
- New keys are refused past 384 live entries (75% load),
  bounding worst-case probing. Updating an existing key
  always succeeds.
- When tombstones alone push load to the bound, insert first
  compacts in place (rehash dropping tombstones, O(512), no
  allocation), so delete+refill cycles never fail spuriously.
- Hash is a bounded integer mix: no multiply can overflow
  i32, so checked arithmetic never traps. Deterministic and
  **not cryptographic** — do not expose to attacker-chosen
  keys without a keyed hash.

## Map

| Function | Meaning |
|---|---|
| `ਨਕਸ਼ਾਰੱਖੋ(key, value)` | `1` new key, `0` update, `-1` load bound (map unchanged) |
| `ਨਕਸ਼ਾਲਓ(key, fallback)` | Value or fallback; use `ਨਕਸ਼ਾਹੈ(key)` to distinguish a stored fallback |
| `ਨਕਸ਼ਾਹਟਾਓ(key)` | Remove (tombstone); `ਝੂਠ` when absent |
| `ਨਕਸ਼ਾਲੰਬਾਈ()` / `ਨਕਸ਼ਾਮੁਰਦਾਗਿਣਤੀ()` / `ਨਕਸ਼ਾਸਮਰੱਥਾ()` | Live / tombstones / 512 |
| `ਨਕਸ਼ਾਸਾਫ਼()` | Empty the map, tombstones included |

## Set

`ਸੈੱਟਪਾਓ(key)` (`1` added, `0` already present, `-1` load
bound), `ਸੈੱਟਹੈ(key)`, `ਸੈੱਟਹਟਾਓ(key)`, `ਸੈੱਟਲੰਬਾਈ()`,
`ਸੈੱਟਮੁਰਦਾਗਿਣਤੀ()`, `ਸੈੱਟਸਮਰੱਥਾ()`, `ਸੈੱਟਸਾਫ਼()` — same
probing, tombstone and compaction discipline.

## Tests

`hash_map_set_test.nirmal` exits 42 only if exact: extreme
keys, update vs insert codes, tombstone chains, a 300-key
differential against `value = index*3+1`, delete-every-third,
load bound at exactly 384 live, compaction recovery, set
delete-half + refill.

## Not yet

Generic key/value types, owned text keys, iterators, entry
API, resizing onto the NIR-LIB-02 allocator, randomized
reference differential — NIR-LIB-03 acceptance items beyond
this slice. `lib/alloc` already carries generic/text-key
containers on its global heap; this slice is the freestanding,
pure-kit-proven, fixed-capacity core.
