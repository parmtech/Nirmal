# Progress event

- Blueprint: v1
- Milestone ID: NIR-CODE-04
- Event: TESTED
- UTC date/time: 2026-12-31T12:45:01Z
- Worker and role: Donna (Muse subagent), implementation
- Unique attempt/event ID: 5c9bf3d4-5314-4df3-a9ed-4a893b0fa7c0
- Prior/superseded/reopened event paths: none; extends the
  apk_pack conversion ledger (mobile/android/APK_PACK_NIRMAL.md)
- Scope / acceptance slice: P1 general source-to-APK packaging
  step — parametric AXML manifest encoder and stored-ZIP APK
  assembler in Nirmal, replacing the Python packaging core
  only where parity is proven. Python/C/shell are NOT deleted.
- Dependencies and evidence paths:
  mobile/android/apk_build.nirmal,
  mobile/android_build_test.nirmal,
  mobile/android/APK_PACK_NIRMAL.md,
  .github/workflows/pure-kit.yml (new parity step),
  compiler/selfhost/pure-kit-gate-manifest.txt (extra_test)
- Base SHA: 4f477f34a0b9665df7d708000debbc3c9b5f50db
- Tested exact SHA: base plus this branch's changes (draft PR)
- Branch / PR: muse/nir-code-04-parametric-axml-apk (draft)
- Integrated main SHA (required for COMPLETE): not applicable
- Test environment: Linux x86-64 VM, pinned seed kit
  seed-20261231-48bd34b (sha256 verified), Python 3.12 for
  differential oracle only. No /dev/kvm, no adb, no
  qemu-aarch64 on this host.
- Approval references: owner task 2026-12-31 (P1 Android,
  draft PR only, no merge/publish/spend/device flash)

## Changes and evidence

Tests were written first and failed before the module existed
(`invalid declaration or module`, exit 1), then passed.

| Criterion | Test and expected outcome | Actual result / exit status | Evidence |
|---|---|---|---|
| Manifest byte parity vs Python build_manifest (4 inputs incl. Punjabi label, minimal a.b) | android_build_test FNV-1a-64 over every byte + length + header spot checks, exit 42 | PASS, exit 42 | mobile/android_build_test.nirmal |
| Pool deduplication parity | label==lib=="activity" manifest length 1456 (Python) | PASS | same test |
| Fail-closed validation, Python order | error codes -1..-8, -9 duplicate/invalid extra, -10/-11 bad ELF, long package -8, crafted e_phoff high byte -10 without trapping | PASS | same test |
| APK assembly layout vs Python build_apk | locals 0/16665/33049, lib data 16384-aligned, CRCs 3197827723/148422430/1857833927, total 67228, deterministic date | PASS | same test |
| External verify of Nirmal-built APK | hex-emit APK, Python verify_apk VERIFY_OK, manifest entry byte-identical to build_manifest, sha256 53511d1a737dbfa73708f92b86cc85dcba468c4916649c0428ce5e16be1cc5c6 | PASS locally; wired into CI | pure-kit.yml parity step |
| Mutation behaviour | one label char / one .so byte change output; mutated attr ID, pool string, ZIP date fail acceptance (exit 1/1/47) | PASS | local mutation runs |
| Regression | test_apk_pack.py 10 tests OK; android_pack_test.nirmal exit 42 | PASS | local runs |
| Emulator/device run | install + launch + tap/resume on emulator or device | BLOCKED: no /dev/kvm, adb or qemu-aarch64 on this host; no device flash attempted | honest gate, not claimed |

Stated divergence: AndroidManifest.xml is stored, not
DEFLATEd (no Nirmal DEFLATE yet), so APK bytes differ from
Python build_apk while verify_apk accepts them. Capacities
fail closed: manifest 8192 B, each lib 65536 B, APK
262144 B. The C NativeActivity shell and Python AArch64
frontend remain the source-to-.so path; signing remains SDK
apksigner + owner keystore. Nothing is deleted.

## Gate results

G1-G7: packaging parity PASS as scoped above; emulator/device
gate BLOCKED (host lacks /dev/kvm/adb/qemu-aarch64); signing,
store publish and merge NOT DONE by design (draft PR only,
owner review). CI result is recorded on the PR.

## Review and next action

Second review (self, pre-PR) found and fixed: string-array IR
unsupported by native backend (pool/entry storage rewritten as
bytes), FNV i64 overflow trap (16-bit limb wrapping multiply),
central-header field count, aggregate-runner argument handling,
crafted-ELF u64 overflow traps (capped reads), long-string
pool overflow. Independent reviewer: owner/CI on the draft PR.
Next: Nirmal DEFLATE for byte-identical APKs, Nirmal verify
path, hosted file-IO driver, emulator/device proof on a host
with /dev/kvm or a physical ARM64 device.
