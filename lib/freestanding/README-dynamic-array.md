# Fixed-capacity dynamic array (NIR-LIB-01)

Vec-style length/capacity semantics over fixed storage in
`dynamic_array.nirmal` (module `ਗਤੀਸ਼ੀਲਸੂਚੀ`, spellings
PROPOSED): 4 independent instances x 256 `ਪੂਰਨ੬੪` cells
(8224 bytes static), no allocation, no hosted IO.

Capacity grows by doubling (4, 8, 16, ... 256) inside the
fixed ceiling. Growth or reserve past 256 is explicit
allocation failure: `ਝੂਠ`, array unchanged. Invalid handle,
index or size is `ਝੂਠ`/`-1`; nothing wraps or traps.
Caller synchronizes externally (plain cells, not atomics).

Why not an arena here: arena/bump already exists in
`lib/alloc` (`ਅਰੀਨਾਬਣਾਓ/ਅਰੀਨਾਵੰਡੋ`, see
`docs/ALLOC-LIB.md`) and blueprint NIR-LIB-02 owns the
allocator API/arenas slice (depends on NIR-LIB-01), so a
second arena would duplicate it. This array is distinct
from PR #441's fixed buffer (one fixed capacity, no
length/capacity split, no reserve/shrink) and from
`lib/alloc`'s hosted generic `ਸੂਚੀ<T>`.

| Function | Meaning |
|---|---|
| `ਸੂਚੀਮੁੜਸੈੱਟ(h)` | reset: length+capacity 0, cells zeroed |
| `ਸੂਚੀਸਾਫ਼(h)` | clear: length 0, capacity kept |
| `ਸੂਚੀਲੰਬਾਈ/ਸੂਚੀਸਮਰੱਥਾ(h)` | length / reserved capacity (`-1` invalid) |
| `ਸੂਚੀਥਾਂ/ਸੂਚੀਬਾਕੀ(h)` | spare capacity / room to 256 ceiling |
| `ਸੂਚੀਖਾਲੀ/ਸੂਚੀਭਰਿਆ(h)` | empty / at 256 ceiling |
| `ਸੂਚੀਰਾਖਵਾਂ(h, need)` | reserve, doubling; `ਝੂਠ` if need > 256 |
| `ਸੂਚੀਘਟਾਓ(h)` | shrink capacity to length |
| `ਸੂਚੀਪਾਓ(h, v)` | push, grows first; `ਝੂਠ` at ceiling |
| `ਸੂਚੀਕੱਢੋ(h)` | pop last (`0` when empty) |
| `ਸੂਚੀਲਓ/ਸੂਚੀਰੱਖੋ(h, i[, v])` | get / set existing index |
| `ਸੂਚੀਅਖੀਰ(h)` | peek last (`0` when empty) |
| `ਸੂਚੀਕੱਟੋ(h, n)` | truncate, capacity kept |
| `ਸੂਚੀਵਧਾਓ(h, n, v)` | resize, fill growth with `v`, all-or-nothing |

Example: first push grows capacity 0 -> 4, fifth push
4 -> 8; `ਸੂਚੀਰਾਖਵਾਂ(h, 257)` returns `ਝੂਠ` unchanged.

Test: `dynamic_array_test.nirmal` exits 42 only if growth,
reserve/shrink, ceiling failure and invalid cases are
exact. Compile with the repo compiler the same way as
`percpu_test.nirmal`. Not yet compiler-verified in the
authoring environment (see the NIR-LIB-01 progress entry);
no speed claim without numbers. Push is amortized O(1)
by construction; reset is O(256).
