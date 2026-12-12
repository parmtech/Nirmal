# Frame allocator — completely out of the box (2026-12-12)

Owner: put everything aside, think completely out of the box,
frame allocator included. Ideas that delete the allocator
instead of optimising it:

1. **No allocator: ownership by construction.** Frame number =
   deterministic function of (task, slot): `frame = base[task] +
   slot`. A task can only ever name its own frames; double-free
   and phantom frames become unrepresentable, not checked.
   Allocation is arithmetic, state is one base per task.
   Cost: static partitioning wastes memory when tasks are idle;
   needs repartitioning (migration) as the slow path.
2. **Page tables are the allocator state.** Free = not present
   in any page table. No separate bitmap to keep consistent;
   the truth already exists. Scan is slow, but a cached hint +
   hardware accessed bits make it a background reclaimer, and
   inconsistency bugs (bitmap vs mapping) disappear by design.
3. **Time-division frames.** Frames rotate owners by epoch;
   freeing is just epoch advance, garbage collected in bulk.
   No per-frame free at all. Cost: latency to reuse, needs
   quiescence proof per epoch.
4. **Colour = owner.** Cache colouring bits of the frame number
   encode owner class; allocation picks a colour, hardware
   enforces isolation through the address itself. Security by
   addressing, not by checks.
5. **Capability token is the frame.** Token carries frame +
   generation in one word; validation is one compare against a
   generation array only on transfer, not on every alloc/free.
   Hot path has no shared state at all.
6. **XOR buddy (entanglement literal).** Partner of frame f is
   f^1, f^2, f^4...; coalescing is XOR arithmetic, no lists.
   Already half-tested as entangled pairs.
7. **Demand-zero everything.** Never allocate eagerly; fault
   handler materialises frames from a bump pointer, free is
   unmap + epoch. Allocator exists only inside the fault path,
   which is already paying trap cost.

## Measured prototype

`bench_frames_outbox.c`: (1) partition bump alloc/free and
(5) token validation vs current 4 KiB bitmap+cache hot churn
0.811–0.817 ns/op. Numbers in the bench output; adopt only if
measured better at equal safety, document losers honestly.

Measured: partition churn 1.25–1.66 ns/op at 96 B metadata
(slower than bitmap+cache 0.81, per-task array indexing);
token churn 0.81–0.85 ns/op but 32 KiB generation state.
Verdict: out-of-box designs win on safety-by-construction
(unrepresentable double-free/phantom), not yet on speed or
memory. Partition ownership is the long-term direction if
repartitioning cost is proven; bitmap+cache stays today.
