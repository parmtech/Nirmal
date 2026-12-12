# Fastest kernel comparison — target and technology

Owner direction (2026-12-12): compare against the world's
fastest kernels, result above them by a large margin, find the
technology that achieves it.

## The bar (published, real hardware)

- **seL4** (world's fastest microkernel): IPC call 744 cycles,
  reply 599 cycles on Skylake 3.4 GHz; round-trip cross-address
  IPC 986 cycles of which 790 cycles is mandatory hardware cost
  (SYSCALL+SWAPGS+SYSRET ×2), leaving only 196 cycles overhead
  (25%). Fiasco.OC round-trip 2,717 cycles, Zircon 8,157 cycles
  on the same measure.
- **Linux**: cheapest syscall ~134–265 ns depending on host and
  mitigations; context switch ~1.9 µs round-trip, far more with
  cache-cold working sets.
- Sources: seL4 performance page and Heiser IWSEC'23 slides
  (SkyBridge EuroSys'19 numbers); Linux syscall cost studies.

## Where Nirmal stands today (honest)

- Scheduler policy: 4.467–4.512 ns/tick hosted (tied Zig).
- Frame alloc/free: 2.90–3.28 ns/op hosted.
- Boot to prompt incl. firmware under QEMU: 182–189 ms median.
- Syscall/IPC path: `int 0x80` gate, **not yet measured on real
  hardware** — QEMU TCG numbers (IPI 25k–38k cycles) are
  emulation artifacts and are never quoted as latency.
- No claim of beating seL4 is made today. The gap to close is
  measured first on hardware, then closed.

## Technology to win by a large margin

The mandatory hardware cost dominates seL4's round trip (790 of
986 cycles). Beating it by a little means shaving overhead;
beating it by a lot means **not crossing the boundary**:

1. **Shared-memory rings** (io_uring pattern): batch requests in
   a user/kernel shared ring; one crossing amortizes over many
   operations. Effective per-op cost approaches the ~4 ns policy
   cost, not the ~200+ ns crossing cost.
2. **vDSO-style user page**: clock, CPU id, scheduler hints read
   in ring 3 with no crossing at all (Linux clock_gettime 17 ns
   vDSO vs ~590 ns raw syscall shows the shape of the win).
3. **Capability fastpath**: typed caps (already in kernel) with
   register-only short messages, seL4-style, for the crossings
   that remain.
4. **SYSCALL/SYSRET instead of int 0x80** when the fastpath is
   built; int gate stays as the simple, audited slow path.
5. **Paired/group state** (entanglement experiment): placement
   decided once, read locally, no IPI agreement on hot path.

Target, stated as a target not a claim: effective per-operation
cost at least 10× below a boundary crossing for batched work,
IPC overhead below seL4's 196 cycles for unbatched, both proven
on real hardware before any public claim.
