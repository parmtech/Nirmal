# Nirmal — Global Cloud Server OS roadmap (owner, 2026-12-12)

Language vich best cloud cheezaan, priority naal. Jo baneya hai oh
number naal, baki roadmap — daava sirf proven da.

## Baneya / proven hun

| Cheez | State | Proof |
|---|---|---|
| Multi-tenant isolation | partition ownership ਵੰਡਚਲਾਓ, disjoint masked form | E35, fixture exit 42 |
| Deterministic resource limit | ਹੱਦਵੰਡ(size, limit) quota alloc, over-limit ਕੁਝਨਹੀਂ | quota.nirmal exit 42 |
| Capability-style tokens | DMA token, borrow/move, partition id | v0.4/v0.6 fixtures |
| Fast cold start, small binary | 15,880 B, quota-bin min 0.0006s | E36 |
| Fault isolation | trap on proven-unsafe, explicit failure variants | safety suite |
| Async/event-driven base | native threads + atomics + fence | thread/sync fixtures |

## Roadmap priority

1. **Capability security:** capability token type (sirf token holder
   hi resource vart sake), tenant-scoped storage declaration.
2. **Zero-copy networking:** io_uring-style ring buffer intrinsic,
   registered buffers, completion queue — kernel N3 naal.
3. **Async/event-driven:** event loop intrinsic, sparse dataflow
   (brain approach) server request path te.
4. **Live update/hot reload:** module swap bina downtime, state
   handover token, versioned interface (v0.5-20 separate compilation
   adhaar hai).
5. **CPU quota:** deterministic step/time budget per tenant,
   preemption point compiler-inserted, proof naal ghatt cost.
6. **Observability built-in:** counter/trace intrinsic, zero-cost
   jado off, structured Punjabi/English log canonical form.
7. **Fault recovery:** supervisor restart, partition state rebuild,
   deterministic replay log.
8. **Consensus-friendly:** monotonic clock, epoch/fencing token,
   compare-and-swap record primitive — consensus library, language
   sirf primitive deve, algorithm guess na kare.

Har slice: implement + test + number (time/binary/RSS/safety),
UNIQUE-DESIGN scorecard naal measure.
