# iOS interface plan (plan only — no iOS code in this slice)

Nothing here is implemented, compiled or device-tested. This file
only fixes how iOS would map onto the shared mobile contract in
`../mobile.nirmal` / `../android/native_activity.c`, so the Android
foundation does not paint iOS into a corner. Blueprint order still
applies: macOS ARM64 (NIR-CODE-07) and AArch64 code generation
(NIR-CODE-04) come first; iOS is a separate owner-approved target.

## Shape

- Thin Swift shell app (UIKit lifecycle, no SwiftUI dependency for
  the core loop) embedding the Nirmal-compiled static library as an
  XCFramework (`ios-arm64` device + `ios-arm64_x86_64-simulator`).
- The shell owns only platform objects (window, view, motion
  manager); all app logic and the event queue stay in Nirmal behind
  the same numeric contract as Android.
- Rendering: Metal layer fed by the Nirmal UI bounds model; text via
  CoreText in the shell until a Nirmal text stack exists.
- No store publishing in scope; TestFlight/App Store need separate
  owner approval, an Apple Developer account and owner-held signing
  certificates (never in this repo).

## Contract mapping

| Shared contract | iOS source |
|---|---|
| Lifecycle 0 created → 1 started → 2 resumed | `application(_:didFinishLaunchingWithOptions:)` → `sceneWillEnterForeground` → `sceneDidBecomeActive` |
| 3 paused → 4 stopped | `sceneWillResignActive` → `sceneDidEnterBackground` |
| 5 destroyed | `applicationWillTerminate` (best-effort; iOS may kill without it — state must be saved at paused/stopped) |
| Touch down/move/up (2/3/4), px coords | `touchesBegan/Moved/Ended`, points × `UIScreen.scale`, rounded to integer px |
| Key (5) | `pressesBegan` / hardware keyboard `UIKey` |
| Sensors 0/1/2 accel/gyro/magnet | CoreMotion `CMMotionManager`, converted to milli-units, monotonic `CMLogItem.timestamp` |
| Sensor 3 light, 4 proximity | `UIScreen.brightness` (sampled), `UIDevice.proximityState` — no raw lux API; mark degraded, never fabricate |
| Sensor 5 pressure | CoreMotion `CMAltimeter` where hardware exists; absent hardware = explicit unavailable, not zero |
| Display metrics / dp | `UIScreen.bounds` × scale; dp-equivalent is points (160 dpi baseline in the shared formula) |
| Permissions | Motion usage description in Info.plist; denial surfaces as sensor-unavailable events, app keeps running |

## Blockers before any iOS code

1. No macOS/Xcode host in the current setup; iOS builds cannot be
   produced or verified on the Linux build host.
2. NIR-CODE-04 (AArch64) and NIR-CODE-07 (macOS ARM64 Mach-O)
   unlanded — no Nirmal object code to embed yet.
3. Apple Developer account, signing identity and provisioning are
   owner decisions; no spending or enrollment is implied.
4. Physical iPhone test required for sensor/touch/lifecycle proof;
   simulator results alone never count as device evidence.
