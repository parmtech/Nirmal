# NIR-CODE-04 — Android port cleanup applied to current main

Milestone: NIR-CODE-04 (Android first). Base: current main
`9a44763935b1b947eaa980d8c71ff7d71bfb4eba` (PR #530 merge).
Branch `muse/convert-android-port-zero-foreign`. Draft only,
owner review, no merge/release/publish. Frozen blueprint
untouched. Append-only; supersedes the foreign-implementation
claims of `20261231T063000Z-donna-android-port-8460df21.md`
(PR #527, merged as `3f4c8f7`) where they depended on new
C/Python/shell. The corrected branch commit `646ce1a`
(zero foreign diff vs pre-527 base `40c0adc`) is the source of
the `.nirmal` modules; this entry records applying the same
cleanup on top of main, which had moved since.

## Per-file history check (base 40c0adc..main 9a44763)

Eight of the ten foreign files changed only in `3f4c8f7`, so
they are reverted byte-for-byte to base with nothing lost:
`aarch64_codegen.py`, `build_mobile_payload.py`,
`nirmal_frontend.py`, `test_mobile_payload.py`, `apk_pack.py`,
`build_sample.sh`, `build_payload_apk.sh`, `test_apk_pack.py`.
`mobile.nirmal`/`mobile_test.nirmal` likewise only changed in
`3f4c8f7` and are back to base, so the unchanged tools build
the payload exactly as before (15 exports, 400-byte BSS).

Two files had later changes, handled explicitly:

- `compiler/cross/test_aarch64_codegen.py`: `58019ce` only
  converted two `open()` calls to `with` blocks. That cleanup
  is preserved on top of the base file; the PR diff for this
  file is only removal of the #527 16 KiB/verify hunks.
- `mobile/android/payload/payload_shell.c`: `8651a92` added
  typed C adapters for the relocated callback table that #527
  introduced. Reverting to base removes those adapters with
  the table they adapted; the base shell is self-consistent
  with the base payload build. The ABI correction itself
  (i32 callbacks are not native Android function pointers) is
  preserved as a comment in `mobile/shell.nirmal`. If the
  callback table returns via a Nirmal-native path, the adapter
  decision must be revisited then — it is not silently kept
  as new C here.

Later legit Nirmal fixes preserved: `3565cf8` (consume handled
events so input continues beyond 15 taps) is ported onto the
corrected `shell.nirmal` (empty-queue guard + consume-once in
lifecycle/touch/key, popping through the shell head mirror)
with its `tap_series` acceptance in `android_test.nirmal`.
`3a5e60d`'s AARCH64.md clarification (Python used for the
experimental payload build/tests) is kept on the base file.
`hello.nirmal` was identical on main and the corrected branch.

## What this branch contains

- Reverts/deletions of the #527 foreign changes above; no new
  C/Python/shell lines are added by this PR.
- Corrected `.nirmal` modules: `mobile/shell.nirmal` (FIFO
  field-c storage over the unchanged queue, timed monotonic
  sensor gate, key/Back/cleanup, mutation fingerprint),
  `mobile/packaging.nirmal` (16 KiB alignment/ELF/manifest/
  layout validation rules), `mobile/android_test.nirmal`,
  `mobile/packaging_test.nirmal`, plus README/progress updates.

## Tests (exact, this host)

- `python3 -m unittest discover -s compiler/cross -p 'test_*.py'`
  — 30 ran, OK (skipped=3).
- `python3 -m unittest mobile.android.test_apk_pack` — 5 OK.
- Unchanged frontend + reference interpreter executing the
  generated AArch64 words: `android_test` main = 42 (incl.
  64-tap series), `packaging_test` main = 42, `mobile_test`
  main = 42; hello colour mutation 37→38 returns 66, Back
  keycode mutation 4→5 returns 57 (fingerprint sensitivity,
  not APK proof).
- `python3 compiler/cross/build_mobile_payload.py` (unchanged
  tool): payload code 8296 bytes, BSS 400, 15 exports, no
  DT_NEEDED. Built only; not run on emulator/device.

## Blockers / not claimed

- Hello/shell/packaging are NOT in the APK. Putting them there
  needs a Nirmal-native frontend/codegen/packaging path or an
  owner-approved exception. The APK still depends on
  pre-existing main C/Python/shell (payload shell C glue,
  frontend/codegen/packaging Python, build shell scripts);
  those are main dependencies, not added by this branch.
- No 16 KiB-aligned APK, callback table or relocations are
  produced by the unchanged tools; validation rules exist in
  `packaging.nirmal` only.
- No qemu/emulator/device run; no "runs on Android" claim;
  NIR-CODE-04 not complete. Signing remains separate and
  owner-held.
