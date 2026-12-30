# Progress event

- Blueprint: v1
- Milestone ID: NIR-LIB-01
- Event: TESTED
- UTC date/time: 2026-12-30T13:12:30Z
- Worker and role: Donna, validation worker 1/5 (owner-resumed 2026-12-30)
- Unique attempt/event ID: b4444aa3
- Prior/superseded/reopened event paths: docs/roadmap/progress/NIR-LIB-01/20261230T104628Z-donna-fixedbuffer-83f1afa2.md (IN_PROGRESS; this entry adds the compiler evidence it required, it does not rewrite it)
- Scope / acceptance slice: repo-compiler validation of lib/freestanding/fixed_buffer.nirmal + fixed_buffer_test.nirmal only; no code change needed
- Dependencies and evidence paths: percpu_test route in compiler/tests/native.rs (freestanding_asm_and_percpu_exit_42); lib/freestanding/fixed_buffer.nirmal, fixed_buffer_test.nirmal
- Base SHA: 169f4ed6048ad1fd3a8e3bcf21f69768e57df573 (main)
- Tested exact SHA: 0ddfc9f69dfdfc87bfa41ae2b653dcf2e3022f21 (PR #441 head before this progress-only commit; code files unchanged by this entry)
- Branch / PR: donna/nir-lib-01-fixed-buffer / draft PR #441
- Integrated main SHA (required for COMPLETE): n/a, not COMPLETE, no merge
- Test environment (OS, hardware or emulator, compiler/toolchain versions): Linux 7.0.0-58-generic x86_64; repo compiler built from main 169f4ed with rustc 1.88.0 (cargo build --offline --locked, dev profile); Ubuntu clang 23.1.8; GNU nm
- Approval references (only when required): owner MANJINDER resumed Nirmal 2026-12-30 and approved running the repo compiler for this validation; draft branch only, never merge main, no compiler/blueprint change, no spend

## Changes and evidence

No code fix was needed: the component as committed passes the
repo-compiler route. This entry is progress evidence only.

| Criterion | Test and expected outcome | Actual result / exit status | Evidence |
|---|---|---|---|
| Baseline sanity | percpu_test + percpu, --single-core -O0/-O2, exit 42 | build exit 0, program exit 42 at -O0 and -O2 | compiler/tests/native.rs route |
| Acceptance exit | `nirmal build lib/freestanding/fixed_buffer_test.nirmal lib/freestanding/fixed_buffer.nirmal --single-core -O0/-O2 -o prog`, program exits 42 only if exact | build exit 0, program exit 42 at -O0; build exit 0, program exit 42 at -O2 | fixed_buffer_test.nirmal |
| Freestanding object, zero undefined | `nirmal emit-obj lib/freestanding/fixed_buffer.nirmal --single-core -O0/-O2 -o lib.o`, then `nm -u lib.o` empty | emit-obj exit 0 at -O0 and -O2; nm -u output 0 lines (zero undefined symbols) at both | shared storage: emit-obj without --single-core correctly rejected (exit 1, shared-storage diagnostic); with --single-core emit-obj exit 0 |
| Memory/perf | As stated in the prior IN_PROGRESS entry / README | No new benchmark number claimed in this validation | prior entry |

## Gate results

Compiler evidence gate for this slice: PASS (exit 42 O0/O2,
zero undefined symbols). This is TESTED for this component
slice only — not milestone COMPLETE, no STATUS/CONFORMANCE
tick, spellings remain PROPOSED, draft PR stays for owner
review. No secret, PII, spend or hardware claim.

## Review and next action

Owner review of draft PR #441. Remaining NIR-LIB-01 scope and
integration are owner decisions; do not merge without owner
review.
