# Progress event — Android priority B: NativeActivity sample + signed test build

- Blueprint: v1
- Milestone ID: NIR-CODE-04 (AArch64; this slice feeds it, does not
  satisfy it — mobile is separate-approval exploration per
  GLOBAL-PROFILES-v1, owner-authorized for this slice 2026-12-31)
- Event: TESTED
- UTC date/time: 2026-12-30T21:58:45Z
- Worker and role: Donna, Android priority B worker
- Unique attempt/event ID: android-nativeactivity-sample-215845Z
- Prior/superseded/reopened event paths:
  `docs/roadmap/progress/NIR-CODE-04/20261230T144306Z-donna-mobile-47eef92c.md`
  (PR #470 foundation, merged; its blockers 1–2 are partly retired
  below, blocker 3 stands). No overlap with open PR #483
  (mobile app-kit) or #491 (AArch64 codegen) file sets, checked
  2026-12-30.
- Scope / acceptance slice: real NativeActivity sample app
  (no Java/Kotlin), APK signed TEST build with real SDK tools,
  signed release plan, honest device/SDK blockers. No store
  publish, no merge, new files only.
- Dependencies and evidence paths: NIR-CODE-04 (AArch64 backend,
  unlanded, PR #491 in flight); evidence in
  `mobile/android/sample/README.md` and this entry.
- Base SHA: 91d1650a52803124068c0fd436015d90f343dfc8
- Tested exact SHA: base SHA + this branch's new files only (no
  existing file modified)
- Branch / PR: donna/android-nativeactivity-sample (draft PR,
  owner review)
- Integrated main SHA (required for COMPLETE): not applicable
- Test environment: Linux x86_64 host, host clang 23.1.8,
  OpenJDK 17.0.21.1; Android SDK build-tools 34.0.0 + platform
  android-34 + platform-tools 37.0.4 and NDK r26d (clang 17.0.2)
  installed from free direct dl.google.com zips (sdkmanager could
  not use the host egress proxy, which needs auth; same packages).
  No attached device (`adb devices` empty), no /dev/kvm.
- Approval references: owner task authorization 2026-12-31
  (Android priority B); no spending, no merge, no blueprint edit,
  no store publish. Owner direction recorded: repo to become
  100% Nirmal including Android — this C shell is the interim
  proof harness mirroring `hello_mobile.nirmal`, replaced by the
  NIR-CODE-04 Nirmal-compiled object.

## Changes and evidence

New files only: `mobile/android/sample/AndroidManifest.xml`
(35 lines), `hello_core.h` (96), `hello_core_test.c` (56),
`hello_native.c` (186), `build_signed_test.sh` (101),
`README.md` (140), this entry.

| Criterion | Test and expected outcome | Actual result / exit status | Evidence |
|---|---|---|---|
| Sample logic (lifecycle edges, tap gating, exact colour/bars) | `hello_core_test.c` host build `-Wall -Wextra -Werror`, exit 42 | exit 42, "hello core: all checks pass", both script runs | build_signed_test.sh step 1 |
| NativeActivity app compiles with real NDK | NDK clang 17.0.2 `--target=aarch64-linux-android26`, real `<android/native_activity.h>` etc., `-Werror` | ELF64 DYN, Machine AArch64, `ANativeActivity_onCreate` exported; DT_NEEDED exactly libandroid/liblog/libdl/libc; `.so` 10,472 B sha256 22bdcd0fcbf6fa93e0c568ed04cbda020e1599fa61fe9ca73d73487746346ac3, byte-identical across two builds | build_signed_test.sh step 2, readelf |
| PR #470 shim layout vs real NDK header | compare callback field order + ANativeActivity fields | 16/16 callbacks identical order; 10/10 struct fields identical | grep of NDK r26d native_activity.h vs mobile/android/native_activity.c |
| PR #470 hand-encoded AXML vs real aapt2 | `aapt2 dump badging` + `dump xmltree` on the unsigned sample APK (rebuilt deterministically, sha256 3714bcf71c069217366c8371825fd399011f2cf5ffa011e34f7eef6a446dd0c2, 15,023 B, packaging tests 5/5) | badging: au.parmtech.nirmal.hello v1/0.1.0, sdk 26/34, launchable NativeActivity, native-code arm64-v8a; xmltree attribute IDs match aapt2 output (versionCode 0x0101021b etc.); apksigner correctly reports it unsigned | aapt2/apksigner 34.0.0 output 2026-12-30 |
| Signed TEST APK (this sample) | aapt2 link → stored `.so` → `zipalign -p -f 4` → debug `apksigner sign` → `apksigner verify --verbose --print-certs` + badging | Verifies, v2+v3 true, 1 signer RSA-2048 debug cert; `.so` at offset 4096, `zipalign -c -p -v` successful; badging launchable NativeActivity, native-code arm64-v8a; signed APK 20,928 B (sha varies with throwaway debug key; unsigned bytes vary with zip timestamps, `.so` does not) | build_signed_test.sh steps 3–7, two full runs exit 0 |
| PR #470 APK signing-readiness | zipalign + debug-sign + verify the hand-packaged APK | Verifies v2+v3, 24,878 B | apksigner output 2026-12-30 |
| Device run | adb install/launch/logcat on hardware | NOT RUN — blocker 1 below; exact commands in sample README | `adb devices` empty, no /dev/kvm |

## Gate results

G1–G7: NOT APPLICABLE as milestone completion (exploration slice,
TESTED not COMPLETE). Blockers recorded, none hidden:
1. No device/emulator run: no attached device, no /dev/kvm for an
   accelerated emulator, ARM64 image on x86_64 host not viable.
   First run must be a physical ARM64 device; until its logcat
   sequence is captured, "runs on Android" is not claimed.
2. No AArch64 Nirmal backend yet (NIR-CODE-04): `.so` logic is the
   C mirror of `hello_mobile.nirmal`, not Nirmal-compiled.
3. Release signing not done by design: debug key only (throwaway,
   generated in the output dir, never committed). Owner-held
   release keystore + Play/AAB plan in sample README; store only
   on separate explicit owner approval.

Retired from the PR #470 entry: SDK/NDK absence (real tools now
proven on this host), AXML attribute-ID doubt (aapt2-verified),
callback-layout doubt (NDK-header-verified).

## Review and next action

Independent reviewer: owner (draft PR, do not merge). Not verified:
any on-device behaviour, Nirmal-compiled `.so`, release signing,
store anything. Next action: physical ARM64 device run with the
README logcat proof, then NIR-CODE-04 object swap, then owner
release keystore — in that order.
