# Progress event

- Blueprint: v1
- Milestone ID: NIR-LIB-01
- Event: TESTED
- UTC date/time: 2026-12-30T21:43:45Z
- Worker and role: Donna, stdlib completeness gaps worker (owner-resumed 2026-12-30)
- Unique attempt/event ID: stdlib-gaps-hash32-91d1650
- Prior/superseded/reopened event paths: none; audit of lib/ + open PRs at base found no duplicate (full audit in the hash32 entry of this batch)
- Scope / acceptance slice: lib/freestanding/hash32.nirmal + hash32_test.nirmal + README-hash32.md; stateless incremental CRC-32/IEEE and FNV-1a 32/64, explicit -1 on invalid state/byte
- Dependencies and evidence paths: lib/freestanding/hash32.nirmal, hash32_test.nirmal; checksum16_test route as pattern
- Base SHA: 91d1650 (main, as assigned; full SHA verified at push)
- Tested exact SHA: branch head at push (files byte-identical to tested local copies)
- Branch / PR: donna/nir-lib-01-hash32 / draft PR (owner review)
- Integrated main SHA (required for COMPLETE): n/a, not COMPLETE, no merge
- Test environment (OS, hardware or emulator, compiler/toolchain versions): Linux x86_64; pure Nirmal kit driver (nirmal-self) and stage0 repo compiler built from main 91d1650
- Approval references (only when required): owner MANJINDER resumed Nirmal 2026-12-30; draft branch only, never merge main, no blueprint/compiler change, no spend

## Stdlib completeness audit (base main 91d1650)

Present in lib/ at base: core (text buffer, sort, binary/linear
search, int parse/format via text_ascii), alloc, concurrency,
compress (RLE/LZ), json + builder, net (dns/http parse), path
norm, platform, quantum, std (args/file/env/time/random/process),
storage (kv/page), freestanding (~30 modules: arena, bits,
byte ring/slice, checksum16, crypto_chain SHA-256/HMAC, dynamic
array, fixed buffer, framebuffer/audio/game, gdt/idt/pagetable/
percpu/syscall, gpio/i2c/spi/uart, hash map/set, math_ext,
memory_align, random, result_code, task_queue, tensor,
text_ascii, text_search, time_date, utf8_validator).
Open PRs at audit time (#437, #438, #453, #461-#466) are
optimizer/governance/dynamic-array-fix only: no library
duplication with this batch.

Top dependency-ready gaps filled by this batch (stateless,
allocation-free, no hosted IO, no new compiler feature):
CRC-32/FNV-1a (only CRC-16/Fletcher existed), Base64 (absent),
LEB128 varint + zigzag (absent), glob matching (text_search has
substring find only), IPv4 parse/CIDR/classify (dns/http parse
existed, no address type).

Remaining gaps, ranked, not in this batch: UTF-8 codepoint
encode/decode (validator only), percent-encoding/URL, CSV,
INI/config parse, semver compare, UUID format/parse, bitset,
binary heap/priority queue (task_queue is FIFO), deque
(NIR-LIB-03), CBOR (NIR-LIB-08), IPv6 (NIR-LIB-06),
fixed-point math, statistics. Each needs its own slice/PR.

## Changes and evidence

| Criterion | Test and expected outcome | Actual result / exit status | Evidence |
|---|---|---|---|
| Pure kit acceptance | `nirmal-self build lib/freestanding/hash32_test.nirmal lib/freestanding/hash32.nirmal --single-core -o prog`, exit 42 only if exact | build exit 0, program exit 42, binary 6698 bytes | hash32_test.nirmal |
| Stage0 acceptance | stage0 `nirmal build ... --single-core -O0/-O2`, exit 42 | build exit 0, program exit 42 at -O0 and -O2 | hash32_test.nirmal |
| Freestanding object, zero undefined | stage0 `nirmal emit-obj lib/freestanding/hash32.nirmal --single-core -O0/-O2`, then `nm -u` empty | emit-obj exit 0, 0 undefined symbols at -O0 and -O2 | stateless pure functions, no globals |
| Negative cases | invalid inputs in test file return explicit -1/sentinel, never trap/wrap | covered in exit-42 test | hash32_test.nirmal |

## Gate results

Compiler evidence gate for this slice: PASS (pure + stage0
exit 42, zero undefined symbols). TESTED for this component
slice only — not milestone COMPLETE, no STATUS/CONFORMANCE
tick, spellings remain PROPOSED, draft PR for owner review.
No secret, PII, spend or hardware claim.

## Review and next action

Owner review of the draft PR. Remaining stdlib gaps are
listed in the audit (hash32 entry); integration is an owner
decision; do not merge without owner review.
