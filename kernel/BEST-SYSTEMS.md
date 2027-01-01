# World's best systems — lessons implemented (2026-12-12)

| System | Lesson | Nirmal implementation |
| --- | --- | --- |
| seL4 | capability, formal proof, fastpath | MMIO/DMA caps, ISW, fuzz bad-accept 0 |
| Zircon/Fuchsia | handle table, rights per handle | **handle table this round** |
| Linux | io_uring batch, eBPF verify-then-run | rings, batch frames, immune flag |
| Plan 9 | everything is a file, per-process namespace | shell file ops, private frames |
| FreeBSD | jails, capsicum rights | quota + capability |
| Redox | Rust safety, schemes | ownership queue, dialect schemes |
| DPDK | poll-mode, bulk mempool | batch alloc 0.011 ns/frame |
| QNX | message passing, priority inheritance | ring + quota; PI queued |

Implemented: `kernel/handle.h` — Zircon-style handle table:
64 handles, each {object, rights, generation}; rights checked
on every use, generation kills stale handles, close revokes.
Hosted misuse tests run in the pure-kit aggregate gate.
Kernel code is 100% Nirmal (foreign 0); see KERNEL-100-BOUNDARY.md.
