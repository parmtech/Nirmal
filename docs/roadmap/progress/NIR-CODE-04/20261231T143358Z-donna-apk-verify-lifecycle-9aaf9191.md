# Progress event

- Blueprint: v1
- Milestone ID: NIR-CODE-04
- Event: TESTED
- UTC date/time: 2026-12-31T14:33:58Z
- Worker and role: Donna (Muse subagent), implementation
- Unique attempt/event ID: 9aaf9191-4a26-4974-a233-5f865b1cdd29
- Prior/superseded/reopened event paths: none; stacked on
  PR #547 (parametric AXML + stored-ZIP builder, head
  08dfc816, base main 4f477f34), extends its ledger
  (mobile/android/APK_PACK_NIRMAL.md)
- Scope / acceptance slice: Nirmal-only verify_apk parity
  vs Python apk_pack.py (valid passes; mutated CRC, attr
  resource ID, pool length and ZIP date fail) plus host
  lifecycle acceptance (64 taps, Home, Back, restart,
  persist) explicitly labelled NOT emulator. Python/C/
  shell are NOT deleted.
- Dependencies and evidence paths:
  mobile/android/apk_verify.nirmal,
  mobile/android_verify_test.nirmal,
  mobile/android_lifecycle_test.nirmal,
  mobile/android/apk_pack.py + test_apk_pack.py,
  .github/workflows/pure-kit.yml (parity step extended),
  compiler/selfhost/pure-kit-gate-manifest.txt (extra 13)
- Base SHA: 08dfc816a83e3b8b6543704ba2723d582bd0f7d1
  (PR #547 head; its base main
  4f477f34a0b9665df7d708000debbc3c9b5f50db, re-verified
  fresh via Parmtech GitHub Remote before work)
- Tested exact SHA: base plus this branch's changes
  (draft PR, stacked on PR #547's branch)
- Branch / PR: muse/nir-code-04-apk-verify-lifecycle
  (draft, base muse/nir-code-04-parametric-axml-apk)
- Integrated main SHA (required for COMPLETE): not applicable
- Test environment: Linux x86-64 VM, pinned seed kit
  seed-20261231-48bd34b (sha256 verified) rebuilt to gen2
  driver from this tree, Python 3.12 differential oracle.
  No /dev/kvm, no adb, no qemu-aarch64 on this host.
- Approval references: owner explicit approval
  "Poora kro Sara kamm" + "kam jaari rakho, security
  notice aave taan vi continue, kam nahi rokna"
  (2027-01-01 AEDT); draft PR only, no
  merge/publish/spend/device flash.

## Changes and evidence

Tests were written first and failed before the fix:
Python mutation tests 4 failures (local CRC, ZIP date,
attr ID, pool length all passed verify_apk silently or
without the structural reason); Nirmal verify test failed
to build (no module). Then:

| Criterion | Test and expected outcome | Actual result / exit status | Evidence |
|---|---|---|---|
| Python verify hardening | test_apk_pack.py 14 tests: valid stored+deflated pass; mutated data CRC, local CRC, local date, attr ID, pool length fail with reason | PASS, 14 OK | mobile/android/test_apk_pack.py |
| Nirmal verify parity | android_verify_test.nirmal exit 42: valid 2-lib + single-lib bits 0 unsigned; mutated data CRC bit 8, local CRC/date (local+central) bit 4, attr ID bit 512, pool length bit 256, DEFLATE method bit 1024, wrong ELF machine bit 32, truncated/junk fail | PASS, exit 42 | mobile/android_verify_test.nirmal |
| Host lifecycle (NOT emulator) | android_lifecycle_test.nirmal exit 42 + HOST_LIFECYCLE_NOT_EMULATOR: launch, 64 taps, Home pause/stop + background tap rejected + return redraw, Back finish, destroy, restart x2 with persisted count 65 + checksum stable | PASS, exit 42 | mobile/android_lifecycle_test.nirmal |
| Regression | pure-kit aggregate 71/71 (58 library + 13 extra), extra manifest diff clean, gate validator PASS extra 13, gate test 42, cross payload 22 OK, Nirmal-built APK sha256 53511d1a...c6 still Python VERIFY_OK | PASS | local runs; CI wired |
| Emulator/device run | install + launch + tap/resume on emulator or device | BLOCKED: no /dev/kvm, adb or qemu-aarch64; host lifecycle is logic proof only, no device claim | honest gate, not claimed |

Stated divergences: DEFLATEd entries (Python build_apk
and aapt2 deflate the manifest) return Nirmal bit 1024
unsupported -- no Nirmal INFLATE yet -- so apk_pack.py
stays the fallback for DEFLATE packaging/verify/CLI;
no sha256 report line in Nirmal; capacities fail closed
(APK 262144 B, 16 entries, 128-byte names, 256 pool
strings). Signing remains SDK apksigner + owner
keystore. Nothing is deleted.

## Gate results

Packaging verify parity + host lifecycle PASS as scoped
above; emulator/device gate BLOCKED (host lacks
/dev/kvm/adb/qemu-aarch64); signing, store publish and
merge NOT DONE by design (draft PR only, owner review).
CI result is recorded on the PR at its exact head.

## Review and next action

Second review (self, pre-PR): cast-comparison parser
limit worked around with typed locals, cross-module
private/global name collisions prefixed, aggregate-arg
handling inherited from existing tests, local/central
check skips data-descriptor fields so streaming/zipalign
APKs still pass. Independent reviewer: owner/CI on the
draft PR. Next: Nirmal INFLATE/DEFLATE, hosted file-IO
driver, emulator/device proof on a host with /dev/kvm
or a physical ARM64 device.
