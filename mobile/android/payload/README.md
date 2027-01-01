# Nirmal Android payload — actual mobile sources in the APK

Status: **payload built and packaged (unsigned aligned APK
verified; debug signing is a separate step needing Java/apksigner
plus a throwaway key, release signing owner-held); not run on an
emulator or device, nothing store-published, NIR-CODE-04 not
complete.** The logic in the APK is machine code compiled from
the real mobile sources — `mobile.nirmal` (four-field 32-slot
FIFO, lifecycle, monotonic bounded sensors), `hello.nirmal`
(tap/colour/bars; C original deleted cont. 3) and `shell.nirmal`
(window/input/redraw/Back/cleanup decisions ported from the C
shells) — not the fixed `android/native/` generator, which
remains a separate small sample.

## What is in the APK

| Library | What it is |
|---|---|
| `lib/arm64-v8a/libnirmal_mobile.so` | **The payload.** Real mobile sources compiled by `compiler/cross/frontend_aarch64.nirmal` via `compiler/cross/payload_driver.nirmal` (byte-identical to the retired Python builder; sha256 goldens in CI). ELF64 `ET_DYN`, `e_machine=183`, 16 KiB `PT_LOAD` alignment, 53 exported `nirmal_mobile_*`/`nirmal_hello_*`/`nirmal_shell_*` functions plus the relocated `nirmal_mobile_callback_table` (11 `R_AARCH64_RELATIVE` entries, `DT_RELA`/`DT_RELACOUNT`), zero `DT_NEEDED`, globals in a separate RW page after the table (W^X), `DT_SONAME` set. |
| `lib/arm64-v8a/libnirmal_shell.so` | Platform glue only: NativeActivity registration (start/pause/stop/destroy/resize/redraw use typed adapters for the relocated callback-table entries; resume/window/input wrapped for platform work), looper/input forwarding incl. key events (Back decision from `shell.nirmal`, glue calls `ANativeActivity_finish`), software rendering of the payload's tap state, logcat tag `NirmalPayload`. Holds no app logic. Interim C under the 100%-Nirmal direction — replacing it needs external-symbol (libandroid/liblog) + pointer/float ABI support in the backend. |

Package `au.parmtech.nirmal.mobile`, minSdk 26 / targetSdk 34,
`hasCode=false`, no Java/Kotlin. Distinct from the #495 sample
package so both install side by side.

The app-kit layer (#483: `ui/input/storage/network/sensors.nirmal`)
is not in this APK yet; the same frontend compiles those modules
and `appkit_test.nirmal` unchanged when they are present, which
is the next payload step after #483 lands.

## Build

```sh
export NIRMAL_SELF=...        # pure-kit nirmal-self driver
# Signed debug APK route: android-emulator.yml workflow
# (Nirmal shell .so + apk driver + zipalign/apksigner).
# Local orchestration plan/env check: build_driver.nirmal
# plan payload / check-env / run-tool (pure-kit gated).
# build_payload_apk.sh deleted in PR #574 cont. 3.
# payload only, no SDK needed (from repo root):
"$NIRMAL_SELF" build compiler/cross/payload_driver.nirmal \
    compiler/native/aarch64_so.nirmal \
    compiler/cross/frontend_aarch64.nirmal \
    compiler/native/aarch64.nirmal --single-core -o /tmp/payload-driver
/tmp/payload-driver so | xxd -r -p > libnirmal_mobile.so
```

## Gates — separate, honest

| Gate | State |
|---|---|
| Frontend compiles actual mobile sources (fail-closed subset, source-mutation tests) | **PASS** — 53 exports, unmapped public function is an error; mutating hello colour or shell Back changes interpreter results and packaged APK bytes |
| Generated machine code semantics (reference interpreter executing the real instruction words) | **PASS** — `mobile_test`/`hello_mobile`/`android_test` mains = 42, four-field FIFO wraparound + drop, sensor monotonic/bounds, shell Back/cleanup/redraw, export contract + i32 boundaries; app-kit test main = 42 when #483 files present. Interpreter ≠ emulator/device. |
| New encoders vs clang assembler (adrp, ldr/str reg-offset) | **PASS** byte-for-byte |
| Payload `.so` structure | **PASS** — ET_DYN/AArch64, 53 exports + callback table, 11 RELATIVE relocations, no `DT_NEEDED`, 16 KiB PT_LOAD alignment, RX code + RW table/BSS (580 B) separate pages, deterministic bytes; invalid ELF/layout inputs rejected with exact errors |
| APK build/package/verify (real SDK 34 + NDK r26d) | **PASS (unsigned aligned)** — aapt2 manifest, both `.so` stored at 16384-aligned offsets (`zipalign -c -v 16384` OK; `-p` alone only 4 KiB-aligns in build-tools 34), `apk_pack verify` OK, shell `DT_NEEDED` includes `libnirmal_mobile.so`. Debug-sign step needs Java/keytool+apksigner on the host (absent in the recorded run) and is reported, not faked. |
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
# expect: onCreate shell=1 capacity=32, lifecycle resumed
# applied=1, touch phase=2 decision=2 with taps counting up,
# colour/bars changing per tap on screen, Back key decision=3.
```

## Known limits of this slice

- Frontend subset only (see `frontend_aarch64.nirmal`): i32/bool,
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
