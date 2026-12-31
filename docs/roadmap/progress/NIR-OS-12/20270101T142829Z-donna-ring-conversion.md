# Progress event

- Blueprint: v1
- Milestone ID: NIR-OS-12
- Event: TESTED
- UTC date/time: 2027-01-01T14:28:29Z
- Worker and role: Donna (Muse subagent), conversion worker
- Unique attempt/event ID: donna-ring-conversion-20270101
- Prior/superseded/reopened event paths: none
- Scope / acceptance slice: Nirmal equivalent of the ring
  decision logic in `kernel/ring.h` (production C header) as
  `kernel/ring.nirmal` + `kernel/ring_test.nirmal`, registered
  as a pure-kit extra test (extra 10 -> 12 with the Android
  hello_core slice in the same PR). Old C kept.
- Dependencies and evidence paths: base main
  `4f477f34a0b9665df7d708000debbc3c9b5f50db`; C goldens from
  compiling `ring.h` on the host with the ring_test.c inputs.
- Base SHA: 4f477f34a0b9665df7d708000debbc3c9b5f50db
- Tested exact SHA: branch head of this PR (see PR)
- Branch / PR: muse/convert-hello-ring-nirmal (draft, owner merges)
- Integrated main SHA (required for COMPLETE): not applicable
- Test environment: Linux x86-64 host, local pure kit
  (pre-seed local build; CI pinned seed is authoritative),
  host cc for C goldens only.
- Approval references (only when required): owner 100%-Nirmal
  direction; draft PR only, no merge/publish/spend.

## Changes and evidence

Tests first: `ring_test.nirmal` failed to build before the
module existed (exit 1, invalid module), then passed exit 42
after. Identical inputs to the C original: pop-empty refused,
fill 256, full push refused, drain in order (sum 261376),
u32/u64 extreme entry round-trip, 10000 interleaved wrap
cycles (sum 199980000, head=tail=10257), partial
fill/drain/refill across the index wrap (final drain 256,
sum 71040, head=tail=10663).

| Criterion | Test and expected outcome | Actual result / exit status | Evidence |
|---|---|---|---|
| C parity, identical inputs | ring_test.nirmal exit 42 | exit 42 | local build+run |
| Gate registration | pure-kit gate validator extra 12 | PASS extra 12, gate test exit 42 | local run |
| No deletion before parity | ring.h/ring_test.c untouched | untouched | PR diff |

Honest boundary: this is decision-logic parity on plain
single-instance cells, not the C header's atomic SPSC
shared-memory ring (release/acquire, cache-line-separated
head/tail). It is not safe for concurrent producer/consumer
or shared memory. Head/tail are 64-bit monotonic counters
where C wraps u32; queue behaviour is identical, counter
values diverge only after 2^32 operations. Storage follows
the pure-kit limits in lib/freestanding/random.nirmal
(hi/lo i64 cells, one i64-global assignment per body).

## Gate results

G1-G7: local aggregate with a stale pre-seed kit was 64/70
(6 BUILDFAIL in untouched files); both new tests exit 42.
Authoritative gate is pure-kit CI on the exact PR head with
the pinned seed. No kernel/QEMU/hardware claim.

## Review and next action

Independent review + owner merge decision. Next: atomic
shared cells in Nirmal, then retire kernel/ring.h with its
consumers in a separate reviewed PR. NIR-OS-12 dependencies
(NIR-OS-10/11, NIR-BOOT-04) are not claimed complete; this
is one test-equivalent port slice only.
