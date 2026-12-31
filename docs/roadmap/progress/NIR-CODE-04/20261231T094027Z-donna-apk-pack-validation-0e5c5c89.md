# NIR-CODE-04 — apk_pack validation/alignment core in Nirmal

Event: TESTED (not COMPLETE; owner review pending, draft PR)
Base: main 9a44763935b1b947eaa980d8c71ff7d71bfb4eba
Open-PR check before work: #525/#526 (compiler/native PE,
Mach-O, RISC-V, ARM64 console), #461-466, #453, #437, #438 —
none touch mobile/android/apk_pack.py. No overlap with
#488/#512-514/#518-528 scopes as merged/open at check time.

## What changed

- `mobile/android/apk_pack.nirmal` (new, module ਏਪੀਕੇਪੈਕ):
  Nirmal conversion of `apk_pack.py`'s stateless core —
  package/lib regex validation, manifest-input validation,
  `_aligned_extra` padding length, and `validate_so`
  ELF/PT_LOAD checks as a documented error bitmask.
- `mobile/android_pack_test.nirmal` (new): differential
  acceptance, exit 42 only if exact. Placed at mobile/ top
  level because pure_kit_library_test.py discovers
  `mobile/*_test.nirmal` and resolves the module from
  `mobile/**/*.nirmal`.
- `mobile/android/APK_PACK_NIRMAL.md` (new): conversion
  ledger — converted table, exact remaining Python/C/shell
  in mobile/android with sizes, blockers, next slices.
- `apk_pack.py` NOT deleted: AXML encoding, ZIP/DEFLATE
  writing, verify reporting and CLI are not yet converted,
  so the Python fallback stays (master rule).

## Evidence

Expected values were produced by running the Python
functions (`_validate_manifest_inputs`, `validate_so`,
`_aligned_extra`) on the same inputs, then encoded in the
Nirmal test (58 checks: regex accept/reject table, manifest
input errors, alignment lengths incl. pad<4 wrap, ELF header
and PT_LOAD error bits incl. combined errors).

- `nirmal-self check mobile/android_pack_test.nirmal mobile/android/apk_pack.nirmal` — exit 0
- `nirmal-self build ... --single-core -o <new>` — exit 0; run — exit 42
- Mutation checks (each must break the test, all did):
  pad<4 -> pad<0 exits 34; p_align 16384 -> 4096 exits 51;
  e_machine 183 -> 62 exits 39; dots>=1 -> dots>=0 exits 2
- Python fallback unchanged: `python3 -m unittest
  test_apk_pack` — 10 tests OK
- Kit used: local pure kit (2026-12-30 build; no `fmt`
  subcommand in that kit, so fmt --check not run — CI kit
  should confirm). Backend limit found: >8 parameters is
  unsupported IR, hence so_ident/so_machine/so_ph split.

## Remaining / blockers

See APK_PACK_NIRMAL.md. Headline: parametric AXML + ZIP
writer + verify + CLI still Python; C sample/payload and
shell build/signing glue untouched. Known divergence:
text length counts bytes in Nirmal vs characters in Python
(non-ASCII labels rejected sooner; ASCII identical).
