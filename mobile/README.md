# Nirmal mobile — Android ARM64 foundation (exploration slice)

Status: **foundation only. No Android support is claimed, nothing is
store-published, and no blueprint milestone is complete.** The frozen
blueprint puts AArch64 code generation in NIR-CODE-04 and macOS ARM64
in NIR-CODE-07 ("no implied iOS/Android support"); GLOBAL-PROFILES
tracks mobile as separate-approval exploration. This slice is that
exploration: the platform-neutral contract plus an Android packaging
core, so the eventual AArch64 backend has a target shape to land in.

## What is here

| File | What it is |
|---|---|
| `mobile.nirmal` | Platform-neutral abstraction in Nirmal: lifecycle state machine, bounded touch/key/sensor event queue (32, drop-counted, never overwrites), sensor validation in integer milli-units, display metrics + dp conversion, UI bounds check. Allocation-free fixed storage, invalid input is explicit `ਝੂਠ`. |
| `mobile_test.nirmal` | Acceptance test, exit 42 only if exact (repo style). |
| `examples/hello_mobile.nirmal` | Sample app logic: tap counter over lifecycle + touch + accelerometer events. |
| `android/native_activity.c` | Freestanding NativeActivity shim, same numeric contract, no libc/allocation. Exports `ANativeActivity_onCreate` + `nirmal_mobile_*`. |
| `android/native_activity_test.c` | Host acceptance for the shim logic, exit 42. |
| `android/apk_pack.py` | Stdlib-only APK packaging core: binary `AndroidManifest.xml` (AXML) encoder, deterministic zip, `lib/arm64-v8a/*.so` stored 4096-aligned, structural verify. |
| `android/test_apk_pack.py` | Packaging acceptance tests (5). |
| `android/build_sample.sh` | Reproducible sample proof: host test → AArch64 `.so` → unsigned APK → verify. |
| `ios/README.md` | iOS interface plan only. No iOS code. |

## Numeric contract (shared by Nirmal, C shim, iOS plan)

- Lifecycle: 0 created, 1 started, 2 resumed, 3 paused, 4 stopped,
  5 destroyed. Legal edges only; destroyed is final.
- Events: 1 lifecycle, 2 touch-down, 3 touch-move, 4 touch-up,
  5 key, 6 sensor.
- Sensors: 0 accelerometer, 1 gyroscope, 2 magnetometer, 3 light,
  4 proximity, 5 pressure; values are milli-units (×1000), each axis
  bounded to ±2,000,000, timestamps never go backwards.
- Queue: capacity 32; full drops the new event and counts the drop.

## Proven (host side, see progress entry for exact numbers)

- Shim logic on host CPU: exit 42 (lifecycle edges, FIFO wrap,
  full-queue drop counting, touch/sensor rejects).
- `native_activity.c` cross-compiles to an ELF64 AArch64 shared
  object (`e_machine=183`), `ANativeActivity_onCreate` exported,
  zero `DT_NEEDED` (freestanding).
- Packaging core builds a deterministic unsigned APK (same bytes
  twice), `.so` entry 4096-aligned, binary manifest carries
  NativeActivity + `android.app.lib_name` + MAIN/LAUNCHER; an
  x86-64 `.so` is rejected by verify. 5/5 unit tests.

## Exact blockers (not worked around, not hidden)

1. **No Android SDK/NDK on the build host** (`aapt2`, `zipalign`,
   `apksigner`, `adb`, emulator all absent): the APK is **unsigned**
   and not installable. Signing also needs an owner-held keystore —
   signing keys stay with the owner, never in this repo.
2. **No device/emulator run**: NativeActivity callback-table layout
   and AXML attribute resource IDs are written from the public
   contracts and must be re-verified against the real NDK headers /
   `aapt2` output, then on a physical ARM64 device, before any
   "runs on Android" claim.
3. **No AArch64 Nirmal backend yet** (NIR-CODE-04 dependency): the
   `.so` is the C shim only; `mobile.nirmal` is not yet compiled
   into it, and the Nirmal files in this slice are not yet
   compile-verified with the repo compiler. First step when access
   is restored:
   `nirmal build mobile/mobile.nirmal mobile/mobile_test.nirmal --single-core -O0`
   (and `-O2`, plus the hello sample), exit 42 required.
4. **No store publishing** in this slice, by instruction.

## Next steps in dependency order

1. Compile-verify the Nirmal files (blocker 3 command), fix any
   spelling/syntax drift against the real compiler.
2. NIR-CODE-04 AArch64 backend → compile `mobile.nirmal` into the
   `.so`, retire the C queue duplicate.
3. Install Android SDK/NDK on an approved host, re-verify manifest
   with `aapt2`, sign with owner keystore, emulator then physical
   ARM64 device test (lifecycle, touch, sensors, suspend/resume,
   offline restart).
4. Only then discuss Play Store packaging (AAB) — separate owner
   approval, never implied by this slice.
