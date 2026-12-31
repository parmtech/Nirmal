# NIR-CODE-07 — macOS ARM64 Mach-O + iOS target (TESTED, not COMPLETE)

- Event: TESTED
- Base: main `40c0adc` (40c0adcd44360455f6c453a722b7f4b775ae3fa7)
- Branch: `muse/nir-code-07-apple-targets` (draft PR, owner review;
  no merge, no release)
- Scope: Apple targets only. No Windows, Android, blueprint,
  STATUS/CONFORMANCE or milestone-completion changes.

## What was built

- `compiler/native/mach-o-arm64.nirmal` (module `ਮੈਕਓ`, pure
  Nirmal): signed ARM64 MH_EXECUTE Mach-O 64 writer over the
  AArch64 emit buffer. Platforms: macOS 1, iOS 2, iOS Simulator 7
  via LC_BUILD_VERSION; fail-closed validation (macOS min-OS
  floor 11, iOS/Simulator floor 12, SDK >= min-OS, entry aligned
  and in range, code non-empty and <= 8192 words).
  __PAGEZERO / __TEXT (r-x, __text at 16384) / __LINKEDIT (r--),
  LC_MAIN at the Nirmal main (i32 return = exit status, no raw
  BSD syscalls), LC_LOAD_DYLINKER, LC_LOAD_DYLIB libSystem,
  deterministic LC_UUID, LC_FUNCTION_STARTS, LC_DATA_IN_CODE,
  ad-hoc SHA-256 LC_CODE_SIGNATURE (CodeDirectory v0x20400,
  exec-segment fields, 16 KiB hash pages). SHA-256 is implemented
  in Nirmal in the same file.
- `compiler/native/mach_o_arm64_test.nirmal`: validation checks
  with distinct exit codes, then hex-transports the image
  (no argument = macOS min 11.0/SDK 14.0; one argument = iOS
  min 14.0/SDK 17.0), mirroring aarch64_elf_test.
- `compiler/cross/test_mach_o_arm64.py`: structural checker
  (headers, commands, permissions, entry, function-starts,
  signature page hashes, tamper detection); skips without
  Nirmal-built images in MACH_O_MACOS/MACH_O_IOS.
- `.github/workflows/pure-kit.yml`: new step builds the test with
  the gen2 kit, pins both image hashes, runs the checker.
- Docs: `docs/CROSS-PLATFORM-TARGETS.md` update section;
  `mobile/ios/README.md` blocker list corrected.

## Evidence (Linux host, pure kit nirmal-self)

- Sample: build_sample() = 98 words, main_at = 300, entry file
  offset 16684, image 33,004 bytes for both targets.
- macOS image sha256
  f71f5d9757c730580122612b3062c9b0072f453ab04be9ce20245a4d2e9d04af
- iOS image sha256
  515e9073e09a8b861a4cf6299373109de3d08aa8f17662c8beaa8a9a232b5f6a
- Rebuild byte-identical (deterministic, including UUID).
- `file`: "Mach-O 64-bit arm64 executable,
  flags:<NOUNDEFS|DYLDLINK|TWOLEVEL|PIE>" for both.
- Structural tests: 3/3 OK (macOS, iOS, tamper breaks page hash).
- Signature: 3 SHA-256 page slots over codeLimit 32784, all
  verified against the image bytes.

## Not proven / blockers (milestone stays open)

- No execution on a real Mac, iOS Simulator or iPhone (no Apple
  host in this environment); that run is the exit gate.
- No dyld bind/rebase or chained fixups: generated code is
  self-contained and cannot call libSystem/UIKit yet.
- No MH_OBJECT/static-archive output for embedding; no iOS app
  bundle, Info.plist, entitlements or owner-held signing
  identity (ad-hoc does not install on iOS devices).
- No Developer ID signing/notarization, no dSYM.
