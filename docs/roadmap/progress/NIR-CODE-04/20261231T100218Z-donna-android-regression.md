# Progress event

- Blueprint: v1
- Milestone ID: NIR-CODE-04
- Event: TESTED
- UTC date/time: 2026-12-31T10:02:18Z
- Worker and role: Donna (Muse), Android regression slice
- Unique attempt/event ID: donna-android-regression-20261231
- Prior/superseded/reopened event paths: none; #531-535 untouched
- Scope / acceptance slice: missing-output regressions for
  android_test_aarch64 + mobile_test_aarch64, ARM64 ELF/alignment,
  all callback slots incl. empty, fresh APK vs current source,
  behavior mutation. Emulator/device gates BLOCKED (below).
- Dependencies and evidence paths: compiler/cross/build_mobile_payload.py,
  compiler/cross/test_mobile_payload.py
- Base SHA: 9a44763935b1b947eaa980d8c71ff7d71bfb4eba
- Tested exact SHA: branch head recorded in PR (this entry is in it)
- Branch / PR: muse/nir-code-04-android-regression (draft)
- Integrated main SHA (required for COMPLETE): n/a, not COMPLETE
- Test environment: Linux x86-64 VM, python3, clang present;
  /dev/kvm absent, adb/emulator/qemu-aarch64/qemu-aarch64-static absent,
  ANDROID_NDK_HOME unset
- Approval references: owner file Muse-Nirmal-Next_0_ojrq.md

## Changes and evidence

Tests first: new MissingOutputRegressions/CallbackSlotsExact/
FreshApkVsSource (6 tests) failed before the fix on exactly two
gaps (no verify_artifacts; *_aarch64 outputs not executable),
4 passed as regression lock-in. Fix: verify_artifacts() re-reads
every output and raises RuntimeError naming missing/truncated/
hash-mismatched files; main() chmods test execs 0755 and verifies
before reporting success. No artifact bytes changed.

| Criterion | Test and expected outcome | Actual result / exit status | Evidence |
|---|---|---|---|
| All 4 outputs written, exec bit, ET_EXEC/ET_DYN, machine 183, PT_LOAD congruence, .so align>=16384, entry in RX, exit-syscall tail | test_main_writes_all_artifacts_executable_and_elf | PASS | cross suite below |
| Missing/truncated/corrupt output fails closed per artifact | test_missing_truncated_corrupt_output_rejected | PASS | cross suite |
| Missing source / out-dir is a file fail closed | test_missing_source_and_bad_out_dir_fail_closed | PASS | cross suite |
| 16 callback slots, empty=[2,6,13,14,15]=0, 11 RELATIVE relocs, redraw duplicated | test_all_sixteen_slots_including_empty | PASS | cross suite |
| Fresh APK carries exact current-source .so, deterministic, manifest package/lib | test_fresh_apk_carries_current_source_so | PASS | cross suite |
| Mutation capacity 32->7 changes interp result, .so and APK hash | test_behavior_mutation_changes_result_lib_and_apk | PASS | cross suite |
| ARM64 semantics mobile/android/hello mains=42 (interpreter, not emulator) | existing PayloadSemantics | PASS | cross suite |
| Emulator install/launch/taps/Home/Back/force-stop | authorized isolated emulator | BLOCKED: no /dev/kvm, no adb, no emulator binary | env check 2026-12-31 |
| qemu-aarch64 run of both test execs exit 42 | qemu-aarch64 <exe> | BLOCKED locally (absent); CI step exists in pure-kit.yml | env check |

Commands (exact):
- `(cd compiler/cross && python3 -B -m unittest test_aarch64_codegen test_mobile_payload)` -> Ran 37 tests OK, exit 0 (baseline 31 OK)
- `(cd mobile/android && python3 -B -m unittest test_apk_pack)` -> Ran 10 tests OK, exit 0
- `python3 -B compiler/cross/build_mobile_payload.py /tmp/nir-android-out` -> exit 0; libnirmal_mobile.so 49989 B sha256 f9398bf02a095862c5c0226cfc6d3af15ab6333cd8aa3c240eaf4367e86a0497; mobile_test_aarch64 36864 B c7503322ea4e88472f2c3ef407fec53820de4348af71506c0510bdf3c495d250; hello_mobile_aarch64 28672 B 7456da75a2f96b50e3f46ffc65fef6b6d6bcb8aa62b1990bbfa9c1cfd4142eac; android_test_aarch64 40960 B 09c84b294254ab16b9880304daa57041f52f6f697e326eb030652c57ef64c270 (identical to pre-fix bytes; execs now 0755)

## Gate results

Focused suites PASS. Emulator/qemu/device gates BLOCKED with exact
missing prerequisites above; not claimed. No signing key touched.
Second review: diff re-read; verify_artifacts covers missing,
short and same-size-corrupt; empty-artifact list is not reachable
from main (fixed 4 artifacts). Remaining risk: stale artifacts in a
reused out-dir are overwritten then verified, but a build failure
before writing leaves prior outputs in place (CI uses fresh temp).

## Review and next action

Independent reviewer: Codex/owner. Next: CI on exact head (incl.
qemu-aarch64 both execs), then emulator gate on a host with
/dev/kvm + adb/emulator. Not COMPLETE.
