# Freestanding arena + block allocator (NIR-LIB-02 slice)

Two single-instance, freestanding allocators over fixed static
regions of `ਪੂਰਨ੩੨` cells (4 bytes each). Handles are cell
offsets, never raw pointers, so a kernel can audit or replace
the backing store without changing callers. No hosted
allocation, no hosted symbols. Plain cells (not atomic):
callers must synchronize or run single-threaded / IRQ-masked
(`--single-core` promise). Spellings PROPOSED.

This complements `lib/alloc` (global heap + multi-instance
containers): here alignment, mark/rewind, splitting,
coalescing and realloc are explicit, and both modules build
and run on the pure Nirmal kit (see progress entry).

## Arena — `arena.nirmal`, module `ਅਰੀਨਾ`, 16384 cells

| Function | Meaning |
|---|---|
| `ਅਰੀਨਾਵੰਡੋ(cells, align)` | Bump-allocate; `align` power of two, 1..1024 cells. Offset or `-1` (invalid / does not fit, arena unchanged) |
| `ਅਰੀਨਾਸਿਫ਼ਰਵੰਡੋ(cells, align)` | As above, zeroed |
| `ਅਰੀਨਾਨਿਸ਼ਾਨ()` / `ਅਰੀਨਾਵਾਪਸ(mark)` | Checkpoint / rewind to it (LIFO); rewinding above current use is `ਝੂਠ` |
| `ਅਰੀਨਾਸਾਫ਼()` | O(1) reset; all old offsets invalid |
| `ਅਰੀਨਾਵਰਤਿਆਗਿਣਤੀ()` / `ਅਰੀਨਾਬਾਕੀ()` / `ਅਰੀਨਾਸਮਰੱਥਾ()` | Used / remaining / capacity cells |
| `ਅਰੀਨਾਲਿਖੋ(off, i, v)` / `ਅਰੀਨਾਪੜ੍ਹੋ(off, i)` | Bounds-checked cell access against current use; stale (rewound) offsets cannot be touched |

No per-object free: lifetimes are checkpoint/reset scoped.

## Block allocator — `block_allocator.nirmal`, module `ਵੰਡਢੇਰ`, 16384 cells

First-fit free list, in-band 2-cell headers, minimum block
4 cells.

| Function | Meaning |
|---|---|
| `ਵੰਡਕਰੋ(cells)` / `ਵੰਡਸਿਫ਼ਰਕਰੋ(cells)` | Allocate payload cells (splitting the block); offset or `-1`, heap unchanged on failure |
| `ਵੰਡਛੱਡੋ(offset)` | Free exactly that block, coalescing neighbours; unknown / interior / double free is `ਝੂਠ` |
| `ਵੰਡਬਦਲੋ(offset, cells)` | Realloc: shrink splits, grow absorbs a free neighbour, else alloc-copy-free; failure returns `-1` with the original untouched |
| `ਵੰਡਆਕਾਰ(offset)` | Payload capacity of a live block, `-1` otherwise |
| `ਵੰਡਲਿਖੋ` / `ਵੰਡਪੜ੍ਹੋ` | Cell access validated against the live block's payload |
| `ਵੰਡਜੀਵੰਤਬਲਾਕ()` / `ਵੰਡਖਾਲੀਸੈੱਲ()` / `ਵੰਡਵੱਡਾਖਾਲੀ()` | Live blocks / free payload cells / largest free payload (fragmentation) |
| `ਵੰਡਸਾਫ਼()` | Reset to one free block (boot/test; invalidates all offsets) |

## Tests

`arena_test.nirmal` and `block_allocator_test.nirmal` exit 42
only if every check is exact (alignment, mark/rewind,
exhaustion, split/coalesce, realloc shrink/grow-in-place/move,
double-free rejection, fragmentation statistics).

## Not yet

Multi-instance arenas/heaps, alignment for block allocations
(cell alignment only), thread safety, drop/ownership
integration, sanitizer/fault-injection harness — NIR-LIB-02
acceptance items beyond this slice.
