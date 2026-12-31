# NIR-CODE-04 — Android port correction: zero new C/Python/shell

Milestone: NIR-CODE-04 (Android first). Base
`40c0adcd44360455f6c453a722b7f4b775ae3fa7`. Branch
`muse/nir-code-04-android-port`. Draft only, owner review, no
merge/release/publish. Frozen blueprint untouched. This entry
is append-only and supersedes the implementation claims of
`20261231T063000Z-donna-android-port-8460df21.md` where they
depended on new foreign code; that entry is not rewritten.

## What was wrong

The earlier revision changed ten pre-existing C/Python/shell
files (`aarch64_codegen.py`, `build_mobile_payload.py`,
`nirmal_frontend.py`, their tests, `apk_pack.py`,
`build_sample.sh`, `build_payload_apk.sh`, `payload_shell.c`,
`test_apk_pack.py`) to compile hello/shell into the payload
with a relocated callback table and 16 KiB packaging. That is
new implementation in foreign languages, against the
all-new-implementation-in-Nirmal rule.

## Correction

- All ten files reverted byte-for-byte to base. `mobile.nirmal`
  and `mobile_test.nirmal` also back to base, so the unchanged
  main tools still build the payload exactly as before
  (15 exports, 400-byte BSS) and their tests pass unedited.
- New behaviour lives only in `.nirmal` modules:
  `mobile/hello.nirmal` (tap logic), `mobile/shell.nirmal`
  (NativeActivity decisions, four-field FIFO field-c storage
  over the unchanged queue, timed monotonic sensor gate, key
  entry, Back finish, cleanup, callback wrappers, mutation
  fingerprint), `mobile/packaging.nirmal` (16 KiB alignment
  pad, ELF/PT_LOAD validation, manifest bounds, package/lib
  character rules, page/data/export/relocation/callback-table
  layout validation).
- `.nirmal` acceptance: `mobile/android_test.nirmal` (FIFO
  wraparound/drop, sensor bounds/monotonic, hello, shell
  Back/cleanup/redraw, exact mutation fingerprint) and
  `mobile/packaging_test.nirmal`, mains = 42 through the
  existing unchanged frontend + reference interpreter.
- Mutation proof is now Nirmal-level: mutating the hello
  colour constant (37→38) makes `android_test` return 66 and
  mutating the Back keycode (4→5) returns 57, via the exact
  fingerprint assertion. The previous mutation-to-APK-bytes
  proof depended on new Python packaging code and is
  withdrawn; fingerprint sensitivity is not APK proof.

## Tests (exact, this host)

- `python3 -m unittest discover -s compiler/cross -p 'test_*.py'`
  — 27 OK (unchanged main tests).
- `python3 -m unittest mobile.android.test_apk_pack` — 5 OK
  (unchanged main tests, 4096-alignment base behaviour).
- Existing frontend + reference interpreter executing the
  generated AArch64 words: `android_test` main = 42,
  `packaging_test` main = 42, `mobile_test` main = 42;
  colour mutation = 66, Back mutation = 57.
- `python3 compiler/cross/build_mobile_payload.py` (unchanged
  tool): payload 8296 code bytes, BSS 400, 15 exports, no
  DT_NEEDED. Built only; not run on emulator/device.

## Blockers / not claimed

- Hello/shell/packaging are not in the APK: putting them
  there needs a Nirmal-native frontend/codegen/packaging path
  or an owner-approved exception. The APK still depends on
  pre-existing main C/Python/shell (payload shell C glue,
  frontend/codegen/packaging Python, build shell scripts) —
  those are main dependencies, not added by this branch.
- No 16 KiB-aligned APK, callback table or relocations are
  produced by the unchanged tools; the validation rules exist
  in `packaging.nirmal` only.
- No qemu/emulator/device run; no "runs on Android" claim;
  NIR-CODE-04 not complete. Signing remains separate and
  owner-held.
