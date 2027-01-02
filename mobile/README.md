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
| `mobile.nirmal` | Platform-neutral abstraction in Nirmal: lifecycle state machine, bounded four-field (kind/a/b/c) touch/key/sensor event queue (32-slot FIFO, wraparound, drop-counted, never overwrites), timed sensor entry (milli-unit bounds, monotonic timestamp recorded only on enqueue), display metrics + dp conversion, UI bounds check. Allocation-free fixed storage, invalid input is explicit `ਝੂਠ`. |
| `hello.nirmal` | Hello-app logic (formerly `android/sample/hello_core.h`, deleted cont. 3): lifecycle, RESUMED-only taps with rejected count, deterministic RGBA colour + 0..16 bars. |
| `shell.nirmal` | Reusable NativeActivity shell decisions ported from the C shells + `android/native/platform.nirmal`: create-once, lifecycle, window/input presence, redraw pending/posted, frame validity (RGBA8888/stride/bits), motion/key handling, Back (keycode 4) finish, cleanup counting, callback wrappers for the relocated table. |
| `android_test.nirmal` | Acceptance for the three modules above (FIFO wrap, sensor monotonic/bounds, hello, shell Back/cleanup/redraw), exit 42 only if exact. |
| `mobile_test.nirmal` | Acceptance test, exit 42 only if exact (repo style). |
| `examples/hello_mobile.nirmal` | Sample app logic: tap counter over lifecycle + touch + accelerometer events. |
| `android/apk_pack_cli.nirmal` | Binary-file APK build/verify CLI in Nirmal (defaults/parity vs the retired `apk_pack.py`, deleted PR #574 cont.): deterministic zip, 16384-aligned stored libs, ELF/manifest verify. Signing is separate and never done here. |
| `android/deflate.nirmal` | Raw DEFLATE (RFC 1951) in Nirmal: fixed-Huffman LZ77 compressor + stored/fixed/dynamic inflater, zlib parity acceptance in `android_deflate_test.nirmal`. |
| `android/apk_build.nirmal` | Parametric APK builder in Nirmal: byte-identical AXML manifest vs `apk_pack.build_manifest`, unsigned APK assembly (16384-aligned stored libs, DEFLATEd manifest via `deflate.nirmal`); acceptance in `android_build_test.nirmal`. See `android/APK_PACK_NIRMAL.md`. |
| `android/apk_driver.nirmal` | Hosted source-to-APK driver command over `apk_build.nirmal`: package/label/lib/version/SDK args + library hex files in, unsigned APK hex out. Signing stays separate. |
| `android/apk_verify.nirmal` | APK verifier in Nirmal: `verify_apk` parity for stored and DEFLATEd entries (CRC recomputed over inflated bytes, local/central agreement, pool/attr-ID structure, ELF/alignment/onCreate, v1/v2 signing reported); other methods return unsupported bit 1024. Acceptance in `android_verify_test.nirmal`; host lifecycle (64 taps/Home/Back/restart/persist, NOT emulator) in `android_lifecycle_test.nirmal`. |
| `ios/README.md` | iOS interface plan only. No iOS code. |
| `app_spec.nirmal` | N09 fail-closed app descriptor validator (version/SDK/permissions/assets/icon/entry/size budget, update rule). `apk_build.nirmal` encodes it: `set_permissions` → `<uses-permission>` AXML, `asset_begin`/`asset_put` → stored `assets/` entries (max 4, traversal rejected), `icon_set_px`/`icon_put` → PNG IHDR-validated (dimensions, bit-depth/colour-type pairing, compression/filter/interlace) `res/drawable-nodpi/nirmal_icon.png` entry. Descriptor caps mirror the builder exactly (max 4 assets x 16384 B, version_code ceiling 2100000000), so a validated descriptor is never refused by the builder for count/size reasons. The `android:icon` resource reference needs `resources.arsc` (not emitted yet), so launcher-icon wiring is not claimed. Mask-0/no-asset output stays byte-identical to the golden builder. |
| `layout_text.nirmal` | N10 text logic: strict UTF-8 decode (overlong/surrogate/out-of-range rejected), grapheme clusters (virama conjunct/ZWJ/combining/keycap, CRLF, regional-indicator flag pairs), wrap, dp→px, clip, strong-direction runs (LTR/RTL), cluster cursor movement, ellipsize length, 48dp touch-target floor, font-scale px, animation progress/ease-out. No shaping/bidi-reordering/raster claim. |
| `widgets_input.nirmal` | N11 widget logic: editable buffer (typing/backspace/forward-delete honour the selection), IME composition, single-codepoint and substring search with match counting, 100-row list window, dialogs, view states, clipboard copy/cut/paste, draft snapshot save/restore (checksum, atomic reject), focus-order registry skipping disabled controls with accessible-name requirement. No real IME/OS-clipboard/screen-reader claim. |
| `device_iface.nirmal` | N12 device decision logic: permission lifecycle incl. revoke-while-active, capability sessions that stop on revoke/force-stop, capability map, battery/background policy, notification quota, auth attempt lockout, secure-store quota model, file-picker contract (256 MiB pick ceiling), app lifecycle edges (force-stop clears auth/picker), QR version planning (ISO/IEC 18004 byte capacities V1–V10). OS adapters/hardware remain device-BLOCKED. |
| `n09_n12_test.nirmal` | N09–N12 acceptance, 282 numbered checks, exit 42 only exact. The two-app (counter vs notebook) unsigned APK build + verify proof, update rebuild and fail-closed descriptor cases are in `android_verify_test.nirmal` (checks 55-118). Host proof only, not device proof. |

## App-kit layer (priority C, host-proven)

| File | What it is |
|---|---|
| `ui.nirmal` | 32-node widget table: kinds, topmost hit test, disabled fall-through, focus cycling over buttons/inputs. |
| `input.nirmal` | Gesture recognizer (tap / long-press / swipe + direction, Manhattan px, monotonic time) + Android keycode -> app action mapping. |
| `storage.nirmal` | Bounded 16-entry key/value preferences with quota, delete, torn-write checksum. Shell persists the snapshot. |
| `network.nirmal` | Connectivity state (offline/wifi/cellular) + 16-deep offline request queue, head-only completion, 3 attempts then counted failed, backoff 1s doubling capped 30s. Shell owns sockets/TLS. |
| `sensors.nirmal` | Per-kind last sample, monotonic timestamps, low-pass filter, accelerometer tilt classification (milli-units). |
| `appkit_test.nirmal` | Acceptance for all five, exit 42 only if exact. |
| `examples/notes_app.nirmal` | Sample app: tap-to-save notes counter integrating lifecycle + UI + gesture + storage + offline sync queue + sensor tilt, exit 42. |

Proven on Linux host (base `91d1650`): stage0 `-O0` and `-O2` and the
pure self-hosted kit (`nirmal-self build --single-core`) all run
`appkit_test` and `notes_app` to exit 42; existing `mobile_test`
regression also exit 42. Still **not** device-proven: no AArch64
backend (NIR-CODE-04), no SDK/NDK signing, no emulator/device run, no
store publishing — blockers above unchanged. Rendering, sockets/TLS,
file persistence and sensor hardware remain platform-shell duties
behind these contracts.

## Numeric contract (shared by Nirmal, C shim, iOS plan)

- Lifecycle: 0 created, 1 started, 2 resumed, 3 paused, 4 stopped,
  5 destroyed. Legal edges only; destroyed is final.
- Events: 1 lifecycle, 2 touch-down, 3 touch-move, 4 touch-up,
  5 key, 6 sensor.
- Sensors: 0 accelerometer, 1 gyroscope, 2 magnetometer, 3 light,
  4 proximity, 5 pressure; values are milli-units (×1000), each axis
  bounded to ±2,000,000, timestamps never go backwards.
- Queue: capacity 32, four fields (kind/a/b/c); full drops the new
  event and counts the drop (saturating), never overwrites.
- Sensor timed entry: timestamp monotonic (equal allowed), recorded
  only when the event is queued.

## Proven (host side, see progress entry for exact numbers)

- Shim logic on host CPU: exit 42 (lifecycle edges, FIFO wrap,
  full-queue drop counting, touch/sensor rejects).
- `native_activity.c` cross-compiles to an ELF64 AArch64 shared
  object (`e_machine=183`), `ANativeActivity_onCreate` exported,
  zero `DT_NEEDED` (freestanding).
- Packaging core builds a deterministic unsigned APK (same bytes
  twice), `.so` entries 16384-aligned, binary manifest carries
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
3. **AArch64 payload exists, device proof does not**: the real
   mobile sources compile into `libnirmal_mobile.so` (see
   `android/payload/README.md`), but the Android callbacks still
   require emulator/device validation before any run claim.
4. **No store publishing** in this slice, by instruction.

## Next steps in dependency order

1. Run `python3 compiler/tests/systems_slices.py compiler/target/release/nirmal`
   on Linux for the host tests at O0 and O2.
2. NIR-CODE-04 AArch64 backend → compile `mobile.nirmal` into the
   `.so`, retire the C queue duplicate.
3. Install Android SDK/NDK on an approved host, re-verify manifest
   with `aapt2`, sign with owner keystore, emulator then physical
   ARM64 device test (lifecycle, touch, sensors, suspend/resume,
   offline restart).
4. Only then discuss Play Store packaging (AAB) — separate owner
   approval, never implied by this slice.
