# Entanglement-inspired paired state — classical simulation

Owner direction (2026-12-12): quantum entanglement inspired
test in the kernel, shared/paired state model, with numbers.
Honest framing: this is a classical simulation of the *pattern*,
not quantum mechanics. No faster-than-light anything: correlation
is established at pair creation and read locally afterwards,
exactly like a shared variable — the inspiration is the design
shape (one state value determines both partners, no message at
use time), which is also how real co-scheduling should work.

## Model (`bench_entanglement.c`)

32 task pairs share a 4 KiB working set each, 200,000 ticks.
Independent: each task lands on a random CPU. Entangled: one
`pair_cpu` value per pair determines both partners' placement.

| Model | Migrations | ns/tick |
| --- | --- | --- |
| Independent | 99,814 | 6.60–7.19 |
| **Entangled pair state** | **36** | **5.56–6.17** |

Pair-state correlation violations: **0 / 200,000**.

## Reading

- Migrations collapse ~2,800× because placement is a property of
  the pair, not re-decided per task. Time improves ~14–16% in
  this model even before real cache-miss costs (which would
  widen the gap on hardware).
- Kernel adoption candidate: task groups that share memory
  (shell+child, producer+consumer) get a group placement state;
  scheduler reads group state, never messages between CPUs to
  agree. Setup cost paid once at group creation.
- Same pattern as per-CPU GS state and capability descriptors:
  decide once, read locally, no coordination on the hot path.
