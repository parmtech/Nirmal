# Progress event

- Blueprint: v1
- Milestone ID: NIR-CODE-04
- Event: TESTED
- UTC date/time: 2027-01-01T14:28:29Z
- Worker and role: Donna (Muse subagent), conversion worker
- Unique attempt/event ID: donna-hello-core-conversion-20270101
- Prior/superseded/reopened event paths: none
- Scope / acceptance slice: Nirmal equivalent of the pure app
  logic in `mobile/android/sample/hello_core.h` (production C
  header) as `mobile/hello_core.nirmal` + `mobile/hello_core_test.nirmal`,
  registered as a pure-kit extra test (extra 10 -> 12 with the
  kernel ring slice in the same PR). Old C kept.
- Dependencies and evidence paths: base main
  `4f477f34a0b9665df7d708000debbc3c9b5f50db`; C goldens from
  compiling `hello_core.h`/`hello_core_test.c` on the host.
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

Tests first: `hello_core_test.nirmal` failed to build before
the module existed (exit 1, invalid module), then passed
exit 42 after. Identical inputs to the C original: exhaustive
lifecycle transitions (current 0..5 x next -1..6, legal-edge
table from the C switch), the C test's tap sequence, and
colour/bars goldens from the compiled C header
(colour(0)=4280295456, colour(1)=4283792197,
colour(100000)=4282433728, sum colour(0..100000)=
428662146997552, bars wraps at 17, negative bars 0).

| Criterion | Test and expected outcome | Actual result / exit status | Evidence |
|---|---|---|---|
| C parity, identical inputs | hello_core_test.nirmal exit 42 | exit 42 | local build+run |
| C original unchanged | hello_core_test.c exit 42 | exit 42 | host cc run |
| Gate registration | pure-kit gate validator extra 12 | PASS extra 12, gate test exit 42 | local run |
| No deletion before parity | hello_core.h/hello_native.c untouched | untouched | PR diff |

Deliberate divergence: colour of a negative tap count is 0
(fail closed) where the C formula wraps a channel; a real tap
count is never negative. Colour channels are computed in
64-bit, matching C wherever C int arithmetic is defined.

## Gate results

G1-G7: local aggregate with a stale pre-seed kit was 64/70
(6 BUILDFAIL in untouched files: alloc, core, game_loop,
timer_wheel, quantum, android_test); both new tests exit 42.
Authoritative gate is pure-kit CI on the exact PR head with
the pinned seed. No Android device/emulator claim: the NDK
shell still uses the C header until the AArch64 payload path
carries this module.

## Review and next action

Independent review + owner merge decision. Next: carry
hello_core.nirmal in the AArch64 payload, then retire
hello_core.h/hello_native.c in a separate reviewed PR.
