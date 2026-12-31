# Nirmal Android payload — actual `mobile.nirmal` in the APK

Status: **payload built, packaged and debug-signed; not run on an
emulator or device, nothing store-published, NIR-CODE-04 not
complete.** This slice closes the gap the AArch64 codegen slice
(#491) and the NativeActivity sample (#495) both listed:
`mobile.nirmal` could not yet be compiled into the `.so`, so the
sample's logic was a C mirror. Here the logic in the APK is
machine code compiled from the actual `mobile/mobile.nirmal`
source.

## What is in the APK

| Library | What it is |
|---|---|
| `lib/arm64-v8a/libnirmal_mobile.so` | **The payload.** `mobile.nirmal` compiled by `compiler/cross/nirmal_frontend.py` → `compiler/cross/aarch64_codegen.py` (#491 backend + globals/BSS extension). ELF64 `ET_DYN`, `e_machine=183`, 15 exported `nirmal_mobile_*` symbols (lifecycle, event queue, touch, sensor, screen/dp/bounds), zero `DT_NEEDED`, globals in a separate RW BSS page (W^X), `DT_SONAME` set. |
| `lib/arm64-v8a/libnirmal_shell.so` | Platform glue only: NativeActivity callbacks, touch input, software rendering of the payload's reported state, logcat tag `NirmalPayload`. Holds no app logic; every decision is a `nirmal_mobile_*` call. Interim C under the 100%-Nirmal direction — replacing it needs external-symbol (libandroid/liblog) support in the backend. |

Package `au.parmtech.nirmal.mobile`, minSdk 26 / targetSdk 34,
`hasCode=false`, no Java/Kotlin. Distinct from the #495 sample
package so both install side by side.

The app-kit layer (#483: `ui/input/storage/network/sensors.nirmal`)
is not in this APK yet; the same frontend compiles those modules
and `appkit_test.nirmal` unchanged when they are present
(`test_mobile_payload.AppKitCompiles`, skipped when absent), which
is the next payload step after #483 lands.

## Build

```sh
export ANDROID_SDK_ROOT=...   # build-tools/34.0.0 + platforms/android-34
export ANDROID_NDK_ROOT=...   # r26d used for the recorded proof
sh mobile/android/payload/build_payload_apk.sh
# payload only, no SDK needed:
python3 compiler/cross/build_mobile_payload.py /tmp/nirmal-mobile-payload
python3 -m unittest discover -s compiler/cross -p 'test_*.py' -v
```

## Gates — separate, honest

| Gate | State |
|---|---|
| Frontend compiles actual `mobile.nirmal` (fail-closed subset, source-mutation test) | **PASS** — 15 functions, 7 globals, unmapped public function is an error |
| Generated machine code semantics (reference interpreter executing the real instruction words) | **PASS** — `mobile_test` main = 42, `hello_mobile` main = 42, export contract + i32 boundaries, queue-full drop counting; app-kit test main = 42 when #483 files present. Interpreter ≠ emulator/device. |
| New encoders vs clang assembler (adrp, ldr/str reg-offset) | **PASS** byte-for-byte |
| Payload `.so` structure | **PASS** — ET_DYN/AArch64, 15 exports, no `DT_NEEDED`, RX code + RW BSS (400 B) separate pages, deterministic bytes |
| APK build/package/debug-sign/verify (real SDK 34 + NDK r26d) | **PASS** — aapt2, both `.so` stored, zipalign, apksigner v2/v3 verify, badging `native-code: 'arm64-v8a'`; shell `DT_NEEDED` includes `libnirmal_mobile.so` |
| qemu-aarch64 run of `mobile_test_aarch64` (static ET_EXEC, exit 42 expected) | **BLOCKED** — `qemu-aarch64` not installed on the build host; binary is built and ready |
| Android emulator run | **BLOCKED** — no `/dev/kvm` on the build host; ARM64 image on x86_64 not viable |
| Physical ARM64 device run | **BLOCKED** — `adb devices` empty; commands below are the first-run proof |
| Release signing / store | **NOT DONE by design** — debug key only (throwaway, never committed); owner-held keystore + separate owner approval |

"Runs on Android" is **not** claimed until the device/emulator
gate passes with logcat evidence.

## First device run (owner / physical ARM64)

```sh
adb install -r /tmp/nirmal-android-payload/nirmal-mobile-debug.apk
adb shell am start -n au.parmtech.nirmal.mobile/android.app.NativeActivity
adb logcat -s NirmalPayload
# expect: onCreate reset=1 capacity=32, lifecycle started/resumed
# applied=1, touch phase=2 accepted=1 with events counting up,
# colour/bars changing per event on screen.
```

## Known limits of this slice

- Frontend subset only (see `nirmal_frontend.py`): i32/bool,
  fixed i32-array globals, if/while/return, calls, short-circuit
  logic. Anything else is a compile error, never a guess.
- i32 arithmetic wraps in the payload; host Nirmal traps on
  overflow. `mobile.nirmal`'s guards make overflow unreachable and
  the boundary cases are tested, but a trapping mode is future work.
- Global index bounds are the source program's contract; no bounds
  trap is inserted yet.
- Code is unoptimized (frame slot per value, like the x86-64
  backend model): payload code is ~8.3 KB for 15 small functions.
- Shell density is not read yet, so `screen_valid`/`dp` are
  exercised by tests, not by the shell; no sensor hardware input
  is wired (payload sensor API is exported and tested).

## Correction (NIR-CODE-04, zero-new-foreign-code fix)

An earlier revision of this branch also changed the Python
frontend/codegen/packaging tools and the C shell to compile
`hello.nirmal`/`shell.nirmal` into the payload with a relocated
callback table and 16 KiB packaging. That violated the
all-new-implementation-in-Nirmal rule, so those files are
reverted to base unchanged. Consequences, stated plainly:

- The payload `.so` built by the unchanged main tools contains
  `mobile.nirmal` only: 15 exports, 400-byte BSS, 4 KiB page
  layout, no callback table or relocations.
- `hello.nirmal`, `shell.nirmal` and `packaging.nirmal` carry
  the ported decisions (four-field FIFO, timed sensors, Back,
  16 KiB alignment/ELF/manifest/layout validation) and are
  proven by `android_test.nirmal`/`packaging_test.nirmal`
  mains = 42 through the existing frontend + reference
  interpreter. They are not yet in the APK.
- The source-mutation-to-APK-bytes proof depended on the new
  Python packaging code and is replaced by a Nirmal-level
  mutation fingerprint (`shell.nirmal`): mutating the hello
  colour constant or the Back keycode changes the fingerprint
  and fails `android_test.nirmal`. That proves source
  sensitivity, not APK bytes.
- Remaining blockers: a Nirmal-native frontend/codegen/
  packaging path (or an owner-approved exception) to put
  hello/shell/packaging into the APK, external-symbol and
  pointer/float ABI for a pure-Nirmal shell, and the
  emulator/device gates above. No "runs on Android" claim.
