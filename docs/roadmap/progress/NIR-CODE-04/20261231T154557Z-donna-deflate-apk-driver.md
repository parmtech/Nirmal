# Progress event

- Blueprint: v1
- Milestone ID: NIR-CODE-04
- Event: TESTED
- UTC date/time: 2026-12-31T15:45:57Z
- Worker and role: Donna (Muse subagent), implementation
- Unique attempt/event ID: deflate-apk-driver-20261231
- Prior/superseded/reopened event paths: none; stacked on
  PR #554 (apk_verify + host lifecycle, head b837c08,
  itself stacked on PR #547 head 08dfc816, base main
  4f477f34 re-verified fresh via Parmtech GitHub Remote)
- Scope / acceptance slice: DEFLATE in Nirmal with zlib
  parity tests, DEFLATEd-manifest APK builder + inflater
  verifier, general source-to-APK driver command with
  mutation behavior, manual-only CI emulator workflow.
  Python/C/shell are NOT deleted; signing and .so
  compilation remain separate steps.
- Dependencies and evidence paths:
  mobile/android/deflate.nirmal,
  mobile/android_deflate_test.nirmal,
  mobile/android/apk_build.nirmal,
  mobile/android/apk_verify.nirmal,
  mobile/android/apk_driver.nirmal,
  mobile/android_build_test.nirmal,
  mobile/android_verify_test.nirmal,
  mobile/android/apk_pack.py + test_apk_pack.py (v2
  signing reported, DEFLATEd manifest asserted),
  .github/workflows/pure-kit.yml,
  .github/workflows/android-emulator.yml (manual only),
  compiler/selfhost/pure-kit-gate-manifest.txt (extra 14),
  mobile/android/APK_PACK_NIRMAL.md
- Base SHA: b837c08cb2ac8d61c6e14831f35f6d5d65394f8d
  (PR #554 head; local tree identical, 1b7b0cf)
- Tested exact SHA: base plus this branch's changes
  (draft PR, stacked on PR #554's branch)
- Branch / PR: muse/nir-code-04-deflate-apk
  (draft, base muse/nir-code-04-apk-verify-lifecycle)
- Integrated main SHA (required for COMPLETE): not applicable
- Test environment: Linux x86-64 VM, pinned seed
  seed-20261231-48bd34b (sha256 verified), gen2 rebuilt
  locally (bootstrap byte-identical, library 58/58,
  differential 67 mismatch 0), aggregate 72/72 exit 42,
  gate manifest extra 14 PASS, Python 3.12 zlib oracle,
  test_apk_pack 15 tests OK. No /dev/kvm and no emulator
  image on this host; adb exists in a local SDK but no
  device/emulator was run.
- Evidence, separated by surface:
  - Host: deflate test exit 42 (zlib stored/dynamic
    vectors inflate byte-exact by FNV; compressor
    round-trips, text 1800 -> 61 bytes inflated by zlib);
    build/verify/lifecycle tests exit 42; sample APK
    66389 bytes sha256 1722c290dc7b7454e120197184bc1a21
    1b4d6caf7f1a1a639a0dd3e2f7954afc, manifest method 8
    1524 -> 685, Python verify_apk OK; driver-built real
    payload APK (shell + mobile libs) 101627 bytes
    unsigned, aapt2 badging + zipalign OK, label/lib
    mutations change hash and still verify.
  - CI emulator: workflow added, manual dispatch only,
    not yet run; arm64 library depends on the x86_64
    google_apis image's ARM translation, reported as-is.
  - Real phone: not run in this slice. A debug-signed
    (throwaway key, APK Signature Scheme v2) owner test
    package was prepared outside the repo with Punjabi
    steps and hash/signer fingerprints; install/launch/
    tap/Home/Back/restart evidence is still owed by the
    owner device run. No store publish, no release
    signing, no flashing.
- Approval references: owner direction to complete the
  work, draft PRs only, no merge/publish/spend.
- Remaining: emulator workflow first run, real-phone
  run, Armbian board, hosted binary file IO (driver uses
  hex text), .so compilation still Python frontend + NDK
  C shell, apksigner/owner-keystore signing for release.
