# Progress event

- Blueprint: v1
- Milestone ID: NIR-CODE-04 (A-Z N09-N12 slice)
- Event: IN_PROGRESS
- UTC date/time: 2027-01-02T05:48:13Z
- Worker and role: Muse (Donna), N09-N12 worker
- Unique attempt/event ID: claude-az-n09-n12-apk-encode-20270102
- Scope / acceptance slice: encode the N09 descriptor into real
  unsigned-APK entries; N10-N12 host-logic completion
- Base SHA: ce42361326a29f9ffda5199fb9f0f15db7c0fe0a
  (muse/nirmal-platform-readiness, draft PR #586)
- Branch / PR: muse/nirmal-n09-n12 (sub-branch for the
  integrator; PR #586 branch not pushed directly, no merge)
- Test environment: x86-64 Linux host, pure-kit gen2 driver
  bootstrapped from the pinned published seed (hash-verified);
  no device/emulator

## Changes and evidence

- N09 `mobile/android/apk_build.nirmal`: `set_permissions`
  encodes `<uses-permission>` AXML elements (app_spec bits
  1/2/4/8/16/32/64 -> CAMERA/RECORD_AUDIO/
  ACCESS_FINE_LOCATION/BLUETOOTH_CONNECT/POST_NOTIFICATIONS/
  READ_EXTERNAL_STORAGE/USE_BIOMETRIC); `asset_begin`/
  `asset_put` pack up to 4 stored `assets/<name>` entries
  (name charset, no traversal/duplicate/5th, 16384 B each);
  `icon_set_px`/`icon_put` pack one PNG icon entry after
  signature + IHDR dimension validation (error -13 on empty
  asset or bad icon). Entry table 3 -> 8. Mask 0 with no
  assets/icon is byte-identical to the previous builder
  (android_build_test goldens unchanged, exit 42).
  `android:icon` resource reference still needs
  resources.arsc, which is not emitted: the icon entry is
  packed and validated, launcher wiring is NOT claimed.
- N09 `mobile/android/apk_verify.nirmal`:
  `manifest_permissions()` reads the declared mask back from
  the walked manifest pool; `asset_entry_count()` and
  `icon_entry_present()` report packed entries.
- N10 `mobile/layout_text.nirmal`: strong-direction table
  (LTR/RTL/neutral), first-strong direction, direction runs,
  cluster cursor next/prev, ellipsize length, 48dp
  touch-target floor, font-scale px, animation
  progress/ease-out. No shaping/bidi-reordering/raster claim.
- N11 `mobile/widgets_input.nirmal`: clipboard
  copy/cut/paste (atomic overflow reject), draft snapshot
  save/restore with checksum (corrupt draft rejected without
  mutating the live buffer), focus-order registry skipping
  disabled controls, accessible-name length required.
- N12 `mobile/device_iface.nirmal`: auth attempt lockout
  (3 failures -> 30 s, monotonic clock, permission-gated),
  secure-store quota model (16 keys / 4096 B, wipe),
  file-picker begin/resolve contract (cancel/error keep
  prior selection), app lifecycle edges (force-stop clears
  auth + pending picker), QR minimum-version planning from
  ISO/IEC 18004 byte-mode capacities V1-V10 L/M/Q/H.
- Tests: `mobile/n09_n12_test.nirmal` 207 numbered checks
  (was 80); two-app proof in `mobile/android_verify_test.nirmal`
  checks 55-105: counter APK (notifications, 2 entries) vs
  notebook APK (notifications+files, 2 assets, icon,
  5 entries), both verify bits 0 with exact permission
  readback, data-preserving update rebuild (version 3 -> 4)
  verifies clean, traversal/duplicate/5th-asset/bad-mask/
  empty-asset/wrong-icon-size all fail closed. First run of
  the extended n09 test failed check 116 (paste replaced a
  still-active selection; test fixed to collapse selection
  first, module behaviour unchanged). Combined-program
  function limit forced the APK proof into
  android_verify_test instead of n09_n12_test (documented
  in that file's header).

| Criterion | Test and expected outcome | Actual result / exit status | Evidence |
|---|---|---|---|
| N09-N12 host logic | build 5 files --single-core, run | build 0, run 42 | this commit |
| Two-app APK proof | android_verify_test build + run | build 0, run 42 | this commit |
| Golden unchanged | android_build_test build + run | build 0, run 42 | this commit |
| Independent zip check | notebook APK via temp driver, Python zipfile | testzip None; entries lib/manifest/assets/icon; manifest pool has uses-permission + POST_NOTIFICATIONS + READ_EXTERNAL_STORAGE, no CAMERA; asset bytes exact; APK 34284 B sha256 af3953cb... | host run 2027-01-02 |
| Regression gate | `nirmal-self library-test results/gen2` | PASS 134/134 (82 library + 52 extra) | host run 2027-01-02 |
| Bootstrap baseline | seed hash verify + `nirmal-self ci` | ci exit 0, library 82/82, differential mismatch=0 | host run 2027-01-02 |
| Static | lint on 8 changed .nirmal files | lint 0 (clean) | host run 2027-01-02 |

`fmt --check` fails on the changed files and equally on
unmodified mobile files (pre-existing style); no wholesale
reformat was done.

## Gate results

BLOCKED, not VERIFIED: install/launch/input/rotation/Home/
Back/restart/data-preserving update on a real device or
emulator, signing (owner keystore), resources.arsc +
android:icon launcher wiring, real font shaping/bidi/
raster, real IME/OS clipboard/screen reader, camera/mic/
Bluetooth/file-picker/QR/biometric/secure-store/notification
delivery, lock/sleep/force-stop/reboot on hardware.
N09-N12 remain IN PROGRESS. Overall A-Z INCOMPLETE,
VERIFIED 0/22.

## Review and next action

Next: resources.arsc generation for android:icon, then
authorized emulator/device run (install, launch, input,
rotation, Home, Back, update) with owner signing. Muse
never merges; integrator merges this sub-branch into
muse/nirmal-platform-readiness.
