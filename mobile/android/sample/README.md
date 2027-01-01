# Nirmal Android sample — NativeActivity app, signed test build

Status: **build-proven, debug-signed, not device-run, not
store-published, no Android support claimed.** This builds on the
PR #470 foundation now on main (`mobile/`): the packaging core's
hand-encoded manifest is re-verified against real `aapt2`, and a
real NativeActivity app (no Java/Kotlin, `android:hasCode="false"`)
is compiled with the Android NDK, packaged, zipaligned and
debug-signed with the real SDK tools. The one thing still missing
is a run on hardware — exact blocker below, not hidden.

Owner direction note: the repo is to become 100% Nirmal including
Android. Update (PR #574 cont. 3): the C sample
(`hello_core.h`, `hello_core_test.c`, `hello_native.c`) and
`build_signed_test.sh` are deleted; the Nirmal twins
(`mobile/hello_core.nirmal` + test exit 42,
`mobile/android/arm64_activity.nirmal` shell .so,
`mobile/android/build_driver.nirmal` plan/check-env/run-tool)
and the `android-emulator.yml` signed-APK route replace
them. The text below is the historical sample record.

## Files

| File | What it is |
|---|---|
| `AndroidManifest.xml` | Text manifest for `aapt2`: `au.parmtech.nirmal.hello`, minSdk 26 / targetSdk 34, `android.app.NativeActivity`, `android.app.lib_name=nirmal_hello`, MAIN/LAUNCHER. |
| `hello_core.h` | Pure app logic, no platform headers: lifecycle state machine + tap counter + deterministic colour/bars, same numeric contract as `mobile/mobile.nirmal`. |
| `hello_core_test.c` | Host acceptance, exit 42 only if exact. |
| `hello_native.c` | Platform shell with real NDK headers: lifecycle callbacks, software rendering into the `ANativeWindow` buffer (tap-count colour + white bar per tap), touch via `AInputQueue`/`ALooper`, every state change logged as `NirmalHello`. |
| `build_signed_test.sh` | Full pipeline: host test → NDK `.so` → `aapt2` link → stored `.so` → `zipalign -p` → debug `apksigner` → verify + badging. |

## Build (signed test APK)

Needs a local Android SDK (build-tools 34.0.0, platform android-34)
and NDK (r26d used for the recorded proof). No account, no store,
no spending: the SDK/NDK zips are free direct downloads from
dl.google.com; `sdkmanager` is optional (the proof host installed
the same packages from the direct zips because its egress proxy
needs auth that `sdkmanager` cannot present).

```sh
export ANDROID_SDK_ROOT=/path/to/sdk
export ANDROID_NDK_ROOT=/path/to/android-ndk-r26d
# historical: sh mobile/android/sample/build_signed_test.sh (deleted cont. 3; use android-emulator.yml)
# -> /tmp/nirmal-android-sample/nirmal-hello-debug.apk
```

Signing in this script is a **debug key only**: a throwaway
keystore generated in the output directory (`debug.keystore`,
standard `android` password), never committed. It proves the
signing pipeline and makes the APK installable for testing; it is
not a release identity and must never ship.

## Run proof (device step, exact commands)

```sh
adb install -r /tmp/nirmal-android-sample/nirmal-hello-debug.apk
adb shell am start -n au.parmtech.nirmal.hello/android.app.NativeActivity
adb logcat -s NirmalHello
# expected: onCreate -> started -> resumed -> window created -> drew
# tap the screen: "tap down ... taps=N" and the colour/bars change
# Home / reopen: paused -> stopped -> started -> resumed, taps kept
```

## Proven on the build host (exact numbers in the progress entry)

- Host logic test exit 42 (lifecycle edges, tap gating, exact
  colour/bars integers).
- NDK clang `aarch64-linux-android26` build with real NDK headers:
  ELF64 AArch64 `.so`, `ANativeActivity_onCreate` exported,
  `DT_NEEDED` exactly `libandroid.so`, `liblog.so`, `libdl.so`,
  `libc.so` (system libraries, nothing bundled), 10,472 bytes,
  sha256 `22bdcd0fcbf6fa93e0c568ed04cbda020e1599fa61fe9ca73d73487746346ac3`,
  byte-identical across two builds. This
  also compile-verifies the callback-table field names/order that
  `mobile/android/native_activity.c` wrote without headers.
- `aapt2 dump badging` on the PR #470 hand-packaged unsigned APK
  reads it correctly (package, sdk 26/34, launchable
  NativeActivity, `native-code: 'arm64-v8a'`), and
  `aapt2 dump xmltree` shows the same attribute resource IDs
  (e.g. versionCode `0x0101021b`, lib_name value) as the `aapt2`
  output for this sample — the hand-encoded AXML was correct.
  `apksigner verify` on that APK correctly reports unsigned.
- This sample: `aapt2` link, stored page-aligned `.so` at offset
  4096 (`zipalign -c -p -v` passes), debug `apksigner sign`, then
  `apksigner verify --verbose` passes (v2+v3 schemes, 1 signer,
  RSA 2048 debug cert) and `aapt2 dump badging` shows launchable
  NativeActivity + `native-code: 'arm64-v8a'`. Signed APK
  20,928 bytes (sha256 varies with the throwaway debug key;
  unsigned APK bytes vary with zip timestamps, the `.so` does
  not). The signed APK is installable in principle; install
  itself is the device step below. The PR #470 hand-packaged APK
  also zipaligns + debug-signs + verifies v2/v3 (24,878 bytes),
  so the packaging core output is signing-ready too.

## Exact blockers (not worked around, not hidden)

1. **No device run yet.** The build host has no attached device
   (`adb devices` empty) and no `/dev/kvm`, so no accelerated
   emulator; an ARM64 system image on an x86_64 host without
   virtualization is not a viable run proof. First run must be a
   physical ARM64 Android device (owner's phone over USB/wireless
   debugging) or an ARM64 host/emulator. Until the logcat sequence
   above is captured from hardware, "runs on Android" is NOT
   claimed — only "builds, packages, signs and verifies".
2. **No AArch64 Nirmal backend yet** (NIR-CODE-04): the `.so`
   logic is the C mirror of `hello_mobile.nirmal`, not yet
   Nirmal-compiled. Replacing it is the backend milestone, and
   matches the owner's 100%-Nirmal direction.
3. **Release signing not done, by design.** See plan below; no
   release keystore exists in or near this repo.

## Signed release build plan (owner steps, separate approval)

1. Owner generates the release keystore on the owner's machine
   (keys stay with the owner, never chat/GitHub/CI secrets unless
   the owner explicitly chooses a CI secret store):
   `keytool -genkeypair -keystore nirmal-release.keystore -alias nirmal -keyalg RSA -keysize 4096 -validity 10000`
   Back it up offline; losing it means losing the app identity
   for direct distribution.
2. Release build = same pipeline with `-O2`, stripped `.so`,
   `android:debuggable` absent/false (already the default),
   versionCode bumped, then `zipalign -p -f 4` and
   `apksigner sign --ks <owner keystore>` (v2+v3), then
   `apksigner verify --verbose --print-certs` and record the
   certificate SHA-256 fingerprint in the progress entry.
3. Device-verify the exact release-signed APK (install over the
   debug build will fail on signature mismatch — uninstall first;
   that failure itself proves the identities differ).
4. Play Store only on separate explicit owner approval: AAB
   packaging (`bundletool`), Play App Signing enrolment (Google
   holds the app signing key, owner holds the upload key),
   targetSdk policy check at submission time. Nothing in this
   slice publishes or prepares a store listing.

## Next steps in dependency order

1. Physical ARM64 device run with the logcat proof above
   (lifecycle, tap, suspend/resume, rotation, offline restart).
2. NIR-CODE-04 AArch64 backend → compile `hello_mobile.nirmal`
   into the `.so`, retire the C logic mirror.
3. Owner release keystore + release-signed build per plan.
4. Only then discuss store packaging — separate owner approval.
