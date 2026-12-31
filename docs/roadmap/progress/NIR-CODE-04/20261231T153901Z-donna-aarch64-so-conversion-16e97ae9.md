# Progress event

- Blueprint: v1
- Milestone ID: NIR-CODE-04
- Event: TESTED
- UTC date/time: 2026-12-31T15:39:01Z
- Worker and role: Donna conversion worker
- Unique attempt/event ID: 16e97ae9
- Prior/superseded/reopened event paths: none
- Scope / acceptance slice: build_shared_object + _sysv_hash +
  start_wrapper from compiler/cross/aarch64_codegen.py converted
  to compiler/native/aarch64_so.nirmal, byte-identical output;
  old Python kept.
- Dependencies and evidence paths:
  compiler/native/aarch64_so_test.nirmal, pure-kit CI step
- Base SHA: 4f477f34a0b9665df7d708000debbc3c9b5f50db
- Tested exact SHA: draft PR head (see PR)
- Branch / PR: muse/convert-files-aarch64so-nirmal (draft)
- Integrated main SHA (required for COMPLETE): not applicable
- Test environment: Linux x86-64, pure kit rebuilt from base
  (gen1 = gen2 byte-identical), host Python for goldens only
- Approval references (only when required): owner conversion
  direction; draft only, owner merges

## Changes and evidence

Goldens computed by running the Python original on identical
inputs. Case 1 (2 exports, 16 KiB page): 17125 bytes, weighted
sum 178670322, sha256
4be09f9e8f1cd71b89ebf8137c4f5fde17f6b840e11dbf29d1cf8a4e813cffc4.
Case 2 (data+bss+relocations+soname+data symbol): 33509 bytes,
370425447, sha256
6c9440de558efb45834229bf237d2422dbd1699277a6d504bc74cb398a684655.
Case 3 (4 KiB page, no exports): 4813 bytes, 36444031, sha256
7daac7c24b3694af1f8cbd80737a1d1b712edf92e59ec00f660654d50cae8e01.
Case 4 (bss only): 33477 bytes, 339737974, sha256
140b53cdec3c990f4bb5570f7bb4669032a0ff918e3536b19c614caea2032c10.
SysV hash and start_wrapper word goldens, plus error categories
-1/-2/-4/-5/-6/-7/-8/-9/-10/-11 for the same inputs that raise
ValueError in Python. Bounded buffers fail closed (-13) where
Python is unbounded.

| Criterion | Test and expected outcome | Actual result / exit status | Evidence |
|---|---|---|---|
| Byte parity | aarch64_so_test exit 42 | exit 42 | local gen2 kit build+run |
| CI wiring | pure-kit ARM64 step builds+runs test | in draft PR | workflow diff |

## Gate results

Deletion BLOCKED: build_mobile_payload.py still calls the
Python builder; the frontend/IR compiler (nirmal_frontend.py,
compile_program_ex) is not yet in Nirmal, so aarch64_codegen.py
stays. No emulator/device claim. TESTED is not COMPLETE.

## Review and next action

Independent review of the draft PR. Next conversion slices are
recorded in the PR body inventory.
