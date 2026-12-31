# Progress event

- Blueprint: v1
- Milestone ID: NIR-CODE-04 (AArch64/Android payload slice; milestone not complete)
- Event: TESTED
- UTC date/time: 2026-12-30T22:28:37Z
- Worker and role: Donna subagent, Nirmal P0 ARM64/Android payload
- Unique attempt/event ID: donna-android-nirmal-payload-20261230
- Prior/superseded/reopened event paths: PR #491 AArch64 codegen progress entry (extended, not superseded); PR #495 NativeActivity sample (C-mirror logic superseded by this payload for app logic, packaging path reused); PR #483 app-kit (compiled by the same frontend when present, not yet in the APK)
- Scope / acceptance slice: compile actual `mobile/mobile.nirmal` into an AArch64 `.so` via the #491 backend, package a NativeActivity APK whose shell holds no app logic, keep emulator/device gates separate
- Dependencies and evidence paths: #491 `compiler/cross/aarch64_codegen.py` (stacked base), #495 sample packaging/signing path, #483 app-kit modules, `mobile/android/payload/README.md` gate table
- Base SHA: eb01e15 (PR #491 head, on main 91d1650); stacked draft PR, merge order #491 first
- Tested exact SHA: working tree on eb01e15 (files in PR; artifact sha256 below)
- Branch / PR: donna/nir-code-04-android-payload (draft PR stacked on donna/nir-code-04-aarch64-codegen, no merge)
- Integrated main SHA (required for COMPLETE): n/a — not COMPLETE
- Test environment (OS, hardware or emulator, compiler/toolchain versions): Linux x86-64 host, Python 3.12.3, clang 23.1.8, Android SDK build-tools 34.0.0 + platform 34, NDK r26d; no qemu-aarch64, no /dev/kvm, adb devices empty, no physical device
- Approval references (only when required): owner P0 instruction 2026-12-31 AEDT (build on #491/#495/#483, draft PR, no merge/store/spend)

## Changes and evidence

New `compiler/cross/nirmal_frontend.py` (fail-closed i32/bool
subset: fixed i32-array globals, if/else/while/return, calls,
short-circuit logic, explicit ASCII export map; unmapped public
function is an error) lowers actual `.nirmal` source to the #491
IR. `aarch64_codegen.py` gains adrp + ldr/str register-offset
encoders, `gload`/`gstore`/`sxtw` IR ops, globals in a separate
RW BSS page (W^X, PC-relative, no relocations), `DT_SONAME`, and
BSS in both ELF writers. `build_mobile_payload.py` compiles
`mobile.nirmal` (15 functions, 7 globals) to
`libnirmal_mobile.so` and builds static acceptance execs.
`mobile/android/payload/` is NativeActivity glue only (callbacks,
touch, rendering of payload-reported state, `NirmalPayload`
logcat), linking the payload `.so`; no C mirror of app logic.

| Criterion | Test and expected outcome | Actual result / exit status | Evidence |
|---|---|---|---|
| Frontend fail-closed + source-driven | unsupported construct / unknown call / unmapped public / missing return / bad type rejected; mutating `ਵਾਪਸ 32` to `ਵਾਪਸ 7` changes compiled capacity | pass | `test_mobile_payload.FrontendFailClosed` (6 tests) |
| Generated-code semantics | interpreter executes real instruction words: `mobile_test` main, `hello_mobile` main | 42, 42 | `PayloadSemantics` |
| Export contract + boundaries | lifecycle edges, queue order/full-drop, touch/sensor rejects, dp i32 boundaries (MAX/160=MAX, MAX/120=-1), bounds MAX case | pass | `PayloadSemantics` |
| App-kit (#483) compiles | ui+input+storage+network+sensors+appkit_test main, when files present (skipped in stacked tree) | 42 locally with #483 files | `AppKitCompiles` |
| New encoders | adrp, ldr/str reg-offset vs clang integrated assembler | byte-identical | `EncoderDifferential` |
| Payload container | ET_DYN, e_machine=183, 15 exports, no DT_NEEDED, SONAME, RX + RW BSS 400 B separate pages, deterministic | pass; code 8296 B, `.so` 16949 B sha256 aa31b9a5… | `PayloadContainer`, readelf |
| Regression | #491 codegen tests unchanged | 14 tests pass (1 skip) | `test_aarch64_codegen.py` |
| APK package/sign/verify | NDK shell links payload (DT_NEEDED libnirmal_mobile.so), aapt2, both `.so` stored, zipalign, apksigner debug verify, badging | v2/v3 verify true, native-code arm64-v8a, APK 41511 B sha256 e04e160b… | `build_payload_apk.sh` run 2026-12-30 |
| qemu-aarch64 run | `mobile_test_aarch64` exit 42 expected | BLOCKED — qemu-aarch64 not installed; exec built (20480 B, sha256 da7cdc5c…) | gate report in build script |
| Emulator run | install/launch/logcat | BLOCKED — no /dev/kvm | gate report |
| Physical device run | install/launch/logcat `NirmalPayload` | BLOCKED — adb devices empty | gate report; commands in payload README |
| Release/store | owner keystore, store publish | NOT DONE by design | — |

Full suite: 27 tests OK (1 skipped) via
`python3 -m unittest discover -s compiler/cross -p 'test_*.py'`.

## Gate results

Build/package/sign/verify gates PASS as above. Run gates
(qemu/emulator/device) are BLOCKED separately and not claimed;
"runs on Android" is not claimed. NIR-CODE-04 remains open:
emulation + physical-board evidence, AAPCS64 C differential,
atomics/float, pure-Nirmal port of frontend/ELF writer/shell.

## Review and next action

Owner review of stacked draft PR (merge #491 first). Next: first
qemu-aarch64 run of `mobile_test_aarch64`, then physical ARM64
device install + logcat proof; add #483 app-kit modules to the
payload after #483 lands; release signing only on owner approval.
