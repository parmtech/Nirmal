# Progress event

- Blueprint: v1
- Milestone ID: NIR-CODE-04 (A-Z N09-N12 slice)
- Event: IN_PROGRESS
- UTC date/time: 2027-01-02T01:58:02Z
- Worker and role: Muse (Donna), integration worker
- Unique attempt/event ID: claude-az-n09-n12-20270102
- Scope / acceptance slice: host-logic layer only for N09-N12
- Base SHA: 5a559549a8806e504d64f299eaf77fd22ec45b0c
- Branch / PR: muse/nirmal-platform-readiness / PR #586 (draft, not merged)
- Test environment: x86-64 Linux host, pure-kit bootstrap driver; no device/emulator

## Changes and evidence

- N09 `mobile/app_spec.nirmal`: fail-closed app descriptor validator
  (version/SDK/permissions/assets/icon/entry/size budget vs apk_build
  caps), counter-vs-notebook fingerprint distinctness, data-preserving
  update rule. Does not pack/sign/install; assets/icons/permissions are
  not yet encoded into AXML/APK entries.
- N10 `mobile/layout_text.nirmal`: UTF-8 decode/length, grapheme
  cluster boundaries (combining, virama conjunct, ZWJ, variation
  selectors, emoji modifiers), wrap, dp->px, clip rect. No font
  shaping/bidi/raster claim.
- N11 `mobile/widgets_input.nirmal`: editable buffer, cursor/selection,
  IME composition commit/cancel, search, 100-row list window, dialog
  stack, empty/loading/error/ready states. No real IME/clipboard claim.
- N12 `mobile/device_iface.nirmal`: permission lifecycle incl. revoke
  while active, capability->permission map, battery/background policy,
  notification quota. Decision logic only; no device claim.
- `mobile/n09_n12_test.nirmal`: 80 numbered checks, exit 42 only exact.
  First run exit 25 (cluster count): virama conjunct consonant split
  the cluster; fixed with joins_previous (virama/ZWJ), re-run exit 42.

| Criterion | Test and expected outcome | Actual result / exit status | Evidence |
|---|---|---|---|
| N09-N12 host logic | build 5 files --single-core, run | build 0, run 42 | this commit |
| Regression | mobile/appkit/packaging/hello_core tests | each run 42 | host run 2027-01-02 |
| Static | lint + check --single-core on 5 files | lint 0, check 0 | host run 2027-01-02 |

## Gate results

Hardware/emulator/install/launch/rotation/Home/Back/update, real font
shaping, real IME/screen reader, camera/mic/Bluetooth/file-picker/QR/
biometric/secure-store/notification delivery, lock/sleep/force-stop/
reboot: BLOCKED (no authorized device in this slice; signing is owner
keystore). N09-N12 are IN PROGRESS, not VERIFIED. Overall A-Z INCOMPLETE.

## Review and next action

Next: encode permissions/assets/icon into APK entries, two-app APK
build proof, then authorized emulator/device run. Muse never merges.
