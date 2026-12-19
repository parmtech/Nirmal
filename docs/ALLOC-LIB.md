# lib/alloc — slice 1 (Phase 4)

`lib/alloc/alloc.nirmal`, module `ਵੰਡਘਰ`. Allocator interface
over a fixed static heap (262144 ਪੂਰਨ੩੨ cells = 1 MiB):
`ਵੰਡਕਰੋ(cells) -> offset|-1`, `ਵੰਡਛੱਡੋ(offset) -> ਤਰਕ`
(double/unknown free is ਝੂਠ), `ਢੇਰਲਿਖੋ/ਢੇਰਪੜ੍ਹੋ`. First-fit
reuse of freed blocks; no splitting/coalescing in this slice.
Regions are heap offsets, not raw pointers, so the same code
is freestanding-safe and a kernel can supply the discipline.
Spellings PROPOSED.

- Arena: 8 instances, `ਅਰੀਨਾਬਣਾਓ/ਅਰੀਨਾਵੰਡੋ` bump allocation
  (all-or-nothing, -1 when it does not fit),
  `ਅਰੀਨਾਸਾਫ਼` reset, `ਅਰੀਨਾਛੱਡੋ` release.
- Vec: 16 instances, `ਵੈਕਬਣਾਓ/ਵੈਕਪਾਓ` doubling resize with
  copy, `ਵੈਕਲਓ/ਵੈਕਹੈ/ਵੈਕਰੱਖੋ/ਵੈਕਕੱਢੋ/ਵੈਕਸਾਫ਼/ਵੈਕਛੱਡੋ`;
  invalid handle/index explicit ਝੂਠ/-1.
- HashMap: 8 instances, open addressing, power-of-two
  capacity, resize+rehash at 70% load, tombstone delete,
  update-in-place; `ਨਕਸ਼ਾਪਾਓ/ਨਕਸ਼ਾਹੈ/ਨਕਸ਼ਾਲਓ/ਨਕਸ਼ਾਹਟਾਓ`.
  HashSet wrappers `ਸਮੂਹਪਾਓ/ਸਮੂਹਹੈ/ਸਮੂਹਹਟਾਓ` over a map
  handle. Deterministic hash; no HashDoS claim.

Element/key/value are ਪੂਰਨ੩੨ in this slice. Generic-over-T
containers need raw-pointer struct fields and text/aggregate
ownership, which do not exist yet — recorded future work,
not silently assumed. Destructor-correctness is trivial for
ਪੂਰਨ੩੨ elements; droppable elements are not claimed.

Evidence: `alloc_test.nirmal` exit 42 at -O0/-O2 in CI
(multi-instance isolation, vec resize to 1000, map resize/
rehash 500 entries incl. negative keys, tombstone reinsert,
set dedupe, invalid handle/free rejects).
`benchmarks/alloc_bench.py` in CI: vec 10000 + map 5000,
median/min seconds printed. No speed claim without numbers.
Differential parity: ordinary Nirmal source; stage0 build is
the CI evidence, selfhost emitter compilation of lib/alloc
is not yet claimed.
