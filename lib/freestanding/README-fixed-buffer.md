# Fixed-capacity buffer (NIR-LIB-01)

Allocation-free, bounded, ordered buffer in `fixed_buffer.nirmal`
(module `ਸੀਮਤਬਫਰ`, spellings PROPOSED): 8 independent instances ×
64 `ਪੂਰਨ੩੨` cells in fixed storage — 8×64×4 + 8×4 = **2080 bytes**,
no allocation, no hosted IO, no growth, no wraparound.

Distinct from the byte ring (FIFO byte stream, PR #439), from
lib/core's single-instance list (sort/search) and from lib/alloc's
generic by-value `ਸੂਚੀ<T>`: this is a multi-instance random-access
buffer with insert/remove/swap-remove/resize/reverse for kernel and
freestanding record keeping (e.g. pending timers, device slots).

Plain cells, not atomics: the caller synchronizes externally or
runs single-threaded / IRQ-masked. Every invalid handle (outside
0..7), index or size is an explicit `ਝੂਠ`/`-1` and leaves the
buffer unchanged (all-or-nothing); nothing traps or guesses.

## API

| Function | Meaning | Cost |
|---|---|---|
| `ਬਫਰਇੰਸਟੈਂਸਗਿਣਤੀ()` / `ਬਫਰਸਮਰੱਥਾ()` | 8 / 64 | O(1) |
| `ਬਫਰਸਾਫ਼(h)` | length 0, all cells zeroed | O(64) |
| `ਬਫਰਲੰਬਾਈ(h)` / `ਬਫਰਬਾਕੀ(h)` | length / free cells, `-1` invalid | O(1) |
| `ਬਫਰਖਾਲੀ(h)` / `ਬਫਰਭਰਿਆ(h)` / `ਬਫਰਹੈ(h,i)` | predicates (`ਝੂਠ` invalid) | O(1) |
| `ਬਫਰਪਾਓ(h,v)` | append, `ਝੂਠ` when full | O(1) |
| `ਬਫਰਪਾਓਦੁਹਰਾਓ(h,v,count)` | append count copies, all-or-nothing | O(count) |
| `ਬਫਰਲਓ(h,i)` / `ਬਫਰਰੱਖੋ(h,i,v)` | read (0 absent) / overwrite existing only | O(1) |
| `ਬਫਰਵਿਚਪਾਓ(h,i,v)` | insert at 0..length, shift right | O(length) ≤ 64 |
| `ਬਫਰਹਟਾਓ(h,i)` | remove, shift left, order kept | O(length) ≤ 64 |
| `ਬਫਰਬਦਲਕੱਢੋ(h,i)` | swap-remove, order not kept | O(1) |
| `ਬਫਰਛੋਟਾਕਰੋ(h,newlen)` | truncate only, dropped cells zeroed | O(dropped) |
| `ਬਫਰਆਕਾਰਬਦਲੋ(h,newlen,fill)` | resize 0..64, grow fills, shrink zeroes | O(\|Δ\|) |
| `ਬਫਰਉਲਟਾਓ(h)` | reverse in place | O(length/2) ≤ 32 swaps |
| `ਬਫਰਲੱਭੋ(h,v)` / `ਬਫਰਗਿਣੋ(h,v)` | first index / occurrences, `-1` absent/invalid (count: `-1` invalid only) | O(length) |

Example: `ਬਫਰਸਾਫ਼(0); ਬਫਰਪਾਓ(0, 10); ਬਫਰਵਿਚਪਾਓ(0, 0, 5);
ਬਫਰਲਓ(0, 1)` returns 10.

## Test

`fixed_buffer_test.nirmal` exits 42 only if instance isolation,
exact-capacity (64) fill and full rejection, insert/remove/
swap-remove order, resize/truncate, all-or-nothing repeat append,
reverse/find/count, stored-0 vs absent, and invalid handle/index
rejection with the buffer unchanged are all exact. Compile with
the repo compiler the same way as `percpu_test.nirmal`
(module + test together).

## Limits

- `ਪੂਰਨ੩੨` elements only; no generic/text/struct element claim.
- Fixed 8×64 shape; no const-generic capacity claim.
- Not thread/IRQ safe by itself; no atomic or lock claim.
- No benchmark number is claimed; costs above are operation
  counts bounded by the fixed capacity, not measured timings.
