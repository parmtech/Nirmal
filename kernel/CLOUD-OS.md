# Server/cloud OS infrastructure — truth and best pieces

Owner: can this become big global cloud infrastructure; what
is best at kernel level and in the language; tell truth and
implement.

## Truth first

Today Nirmal kernel is a single-machine prototype: 2 CPUs,
128 MiB frame cap, 8 tasks, no networking stack, no storage
driver beyond IDE PIO, no virtualisation, QEMU-only proof.
Global cloud needs years of: networking (virtio, TCP/IP),
storage (NVMe, filesystems), virtualisation or strong
isolation, live migration, observability, security audit,
hardware diversity. No honest shortcut exists. What can be
true is the foundation choices, made now, that cloud scale
requires later.

## Best kernel pieces for cloud (ranked)

1. **Capability isolation** (seL4 lesson): every resource via
   unforgeable capability; tenant cannot name another tenant's
   memory. Already: MMIO/DMA caps, per-process frames.
2. **Resource accounting + quotas**: CPU/memory/IO per tenant,
   enforced, billable. Implemented this round: per-task tick
   quota in scheduler island.
3. **Shared-memory rings, no boundary crossing** for data
   plane; syscall only for control. Already: ring 2.07–2.72
   ns/op.
4. **W^X + guard pages + typed MMIO** everywhere. Done.
5. **Deterministic scheduling with fairness proof**: WRR max
   lag bounded; quota stops noisy neighbours.
6. **Fast boot / snapshot**: 182–189 ms QEMU boot-to-prompt;
   cloud wants ms-scale instance start, snapshot/restore next.
7. **Observability built in**: per-task counters, predictor
   stats, immune anomaly flags — not bolted on.

## Best language pieces for cloud

1. Ownership/borrow checking (no GC pause, no use-after-free
   across tenants) — N1 queue.
2. Proof-based check elimination (safety without speed tax).
3. Dialect intent layer for operators: same command every
   boli, unsure = ask; ops mistakes are cloud outages.
4. Structured shortcut words for automation: 4-byte intent,
   generation-checked, 2.92–3.16 ns dispatch.

## Implemented this round

Per-task CPU quota in `kernel/scheduler.nirmal`: quota set per
task, usage counted, over-quota reported; hosted test in
scheduler_test.c; 48-boot gate.
