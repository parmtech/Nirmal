# NIR-CODE-07 — Mach-O structural test in pure Nirmal (CORRECTION)

- Event: CORRECTION
- Supersedes, in part:
  `20261231T062613Z-donna-apple-targets-cadac173.md` — only its
  structural-checker item. That record is unchanged; the writer,
  image hashes and not-proven list there still stand.
- Branch: `muse/nir-code-07-apple-targets` only. No merge, no
  push to main by this worker. Note: PR #522 was already merged
  by the owner at 2026-12-31T09:33:49Z before this fix was made,
  so this branch commit still needs owner integration (for
  example a fresh draft PR) before main loses the Python file.

## What changed

- Deleted `compiler/cross/test_mach_o_arm64.py` (165 lines).
- Added `compiler/native/mach_o_arm64_structural_test.nirmal`:
  the same 3 structural cases (macOS arm64, iOS arm64, tamper
  breaks page hash) asserted in pure Nirmal, in-process over
  `ਮੈਕਓ::byte_at`. Same invariants as the Python checker:
  header magic/CPU/filetype/flags, load-command walk, segment
  names/layout/permissions, LC_BUILD_VERSION platform/min-OS/
  SDK, LC_MAIN entry, dyld and libSystem load commands,
  LC_FUNCTION_STARTS ULEB128, SuperBlob/CodeDirectory fields,
  ident, and every SHA-256 page hash (independent SHA-256
  implementation in the test). Exit 0 = 3/3; any other exit
  code names the failed check (page-hash mismatch = 40, which
  the tamper case must produce exactly).
- `.github/workflows/pure-kit.yml`: the Mach-O step now builds
  and runs the Nirmal structural test instead of Python. The
  hex-transport build and both pinned image hashes are
  unchanged: macOS
  `f71f5d9757c730580122612b3062c9b0072f453ab04be9ce20245a4d2e9d04af`,
  iOS
  `515e9073e09a8b861a4cf6299373109de3d08aa8f17662c8beaa8a9a232b5f6a`,
  image 33,004 bytes both targets.
- `docs/CROSS-PLATFORM-TARGETS.md`: checker reference updated;
  count unchanged at 3/3 structural tests.

## Not proven / blockers (unchanged)

- No execution on a real Mac, iOS Simulator or iPhone; that
  remains the NIR-CODE-07 exit gate. TESTED, not COMPLETE.
- Main still contains the deleted Python file until the owner
  integrates this branch commit; this worker did not touch main.
