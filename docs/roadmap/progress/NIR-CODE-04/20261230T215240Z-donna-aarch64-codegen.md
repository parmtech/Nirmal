# Progress event

- Blueprint: v1
- Milestone ID: NIR-CODE-04
- Event: TESTED
- UTC date/time: 2026-12-30T21:52:40Z
- Worker and role: Donna (Muse), Android priority A worker
- Unique attempt/event ID: 20261230T215240Z-donna-aarch64-codegen
- Prior/superseded/reopened event paths:
  docs/roadmap/progress/NIR-CODE-04/20261230T144306Z-donna-mobile-47eef92c.md
  (PR #470 Android foundation; its blocker 3, "no AArch64 Nirmal
  backend yet", is what this slice starts removing)
- Scope / acceptance slice: AArch64 backend codegen core only —
  pure-Nirmal encoders/emit/frame helpers/sample builder, reference
  IR codegen + ELF64 ET_DYN (.so for lib/arm64-v8a) and ET_EXEC
  writers, tests. No blueprint/STATUS/CONFORMANCE edit, no merge,
  no store publish, no Android support claim.
- Dependencies and evidence paths: PR #470 merged via #479;
  compiler/cross/AARCH64.md; mobile/README.md blockers.
- Base SHA: 91d1650a52803124068c0fd436015d90f343dfc8
- Tested exact SHA: base 91d1650 plus this branch's new files only
  (5 new files, 0 modified)
- Branch / PR: donna/nir-code-04-aarch64-codegen (draft, owner review)
- Integrated main SHA (required for COMPLETE): n/a — not complete
- Test environment (OS, hardware or emulator, compiler/toolchain
  versions): Linux x86_64 host; clang 23.1.8 (Ubuntu) integrated
  AArch64 assembler; Python 3.12.3; pure Nirmal kit driver
  (nirmal-self) for the .nirmal acceptance. No qemu-aarch64, no
  Android SDK/NDK/adb/emulator, no physical ARM64 device on host.
- Approval references (only when required): owner Android priority
  order 2026-12-31; owner direction same day that the whole repo,
  Android included, is to be 100% Nirmal (hence pure-Nirmal core,
  Python as test harness/reference only).

## Changes and evidence

Checked before work: main 91d1650; PR #470 closed/merged (mobile/
in tree); 9 open PRs, none AArch64/Android — no duplication.

New files:
- compiler/native/aarch64.nirmal (402 lines) — pure-Nirmal backend
  core: fail-closed encoders, emit buffer + branch patching,
  movz/movn+movk constant loading, AAPCS64 prologue/epilogue and
  frame-slot helpers, sample builder (square_add internal call,
  nirmal_aarch64_probe loop, nirmal_mobile_tap lifecycle gate,
  main exit-42 check).
- compiler/native/aarch64_test.nirmal (49 lines) — exit-42 acceptance.
- compiler/cross/aarch64_codegen.py (672 lines) — reference IR
  codegen + ELF64 ET_DYN/ET_EXEC writers (harness until ported).
- compiler/cross/test_aarch64_codegen.py (483 lines) — 14 tests.
- compiler/cross/AARCH64.md — contract, proven/blocked, next steps.
- This progress entry.

| Criterion | Test and expected outcome | Actual result / exit status | Evidence |
|---|---|---|---|
| Encodings correct | clang --target=aarch64-linux-gnu assembles 43 forms + b/bl/b.cond; byte-compare vs encoders | identical | test_encodings_match_clang |
| Encoders fail closed | out-of-range imm/offset/branch rejected | ValueError / 0 sentinel, all cases | test_range_checks_fail_closed, aarch64_test rejects |
| Pure-Nirmal core works | pure-kit build aarch64_test + aarch64, run | exit 42 | host run 2026-12-30 |
| Nirmal = reference codegen | sample 98 words, offsets probe 60 / tap 216 / main 300, rotate-xor fold | fold 1144844932 both sides | aarch64_test + reference |
| Generated-code semantics | interpreter executes emitted words: probe(0/1/4/10), probe(-1 via i32 sign-ext), tap gate, main=42, sdiv/srem/shift/cmp, div-by-zero trap, >512B frame | all exact; Trap raised on /0 | Semantics tests (7) |
| Android container shape | ET_DYN e_machine=183, exports via SysV hash, no DT_NEEDED, deterministic, apk_pack build+verify | libnirmal_aarch64.so 4984 B sha256 1848b9ff…e97fd; exports probe 0x103c, tap 0x10d8 | Container tests (4) |
| Static exec form ready for emulator | ET_EXEC e_machine=183, entry = _start wrapper (bl main; mov x8,#93; svc 0) | 4500 B sha256 11f56d8e…23cdbe7a0 | test_determinism_and_exec_form |
| No regression in cross/ | full compiler/cross unittest discovery | 19/19 OK (14 new + 5 existing) | host run |

## Gate results

Gates G1–G7: NOT APPLICABLE as milestone-completion gates for this
slice (NIR-CODE-04 exit criteria are not met and not claimed).
Blocked, explicitly: emulation run (no qemu-aarch64), physical
ARM64 board, AAPCS64 differential with C, atomics/trap tests under
an OS, Android device/emulator install (no SDK/NDK/adb, unsigned,
owner keystore), driver/emitter-IR integration, ELF writer still
Python reference, float/SIMD, >8 params, INT64_MIN/-1 trap.
Kit limitation found and worked around in-tree: pure-kit checker
rejects a second 64-bit global-array write in one function and
unused variables; shift amounts must be u64 (documented in
aarch64.nirmal comments).

## Review and next action

Independent reviewer: owner. Not verified: any execution on
AArch64 hardware/emulator/Android; ABI differential; signing.
Next action in dependency order: (1) port ELF container writer to
Nirmal and consume emitter IR in aarch64.nirmal like x86-64.nirmal;
(2) qemu-aarch64 run of the static exec + C ABI differential;
(3) compile mobile.nirmal into the .so and retire the C queue
duplicate; (4) SDK/NDK manifest re-verify, owner-keystore signing,
emulator then physical ARM64 device. Draft PR, do not merge.
