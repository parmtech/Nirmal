# Progress event

- Blueprint: v1
- Milestone ID: NIR-CODE-03
- Event: TESTED
- UTC date/time: 2026-12-31T15:38:58Z
- Worker and role: Donna subagent, milestones/libraries/DX/platform worker
- Unique attempt/event ID: 20261231T153858Z-donna-target-matrix-a0016f07
- Prior/superseded/reopened event paths: none (new slice; checked open PRs #547-#558, #541, #539, #525, #526 for duplicates - none touch these files)
- Scope / acceptance slice: target combination matrix in one place: OS/CPU/format validation with distinct diagnostic codes 0-5, pointer width/endian, same-source two-target check, honest evidence levels (Linux x64 native=3; Windows/macOS/Android console-or-emulator=2; Linux ARM64/RV64/iOS structural=1; valid-unproven=0)
- Dependencies and evidence paths: NIR-CODE-01 PARTIAL; files: lib/platform/target_matrix.nirmal + target_matrix_test.nirmal (new); gate library 58 -> 63 (manifest + pure_kit_gate.nirmal + pure-kit-ci.sh + workflow)
- Base SHA: 4f477f34a0b9665df7d708000debbc3c9b5f50db
- Tested exact SHA: branch head of this draft PR (see PR; local seed-kit tests below at base + this change)
- Branch / PR: muse/nir-lib09-cbor-registry-trace-target (draft, owner review)
- Integrated main SHA (required for COMPLETE): not integrated; TESTED is not COMPLETE
- Test environment (OS, hardware or emulator, compiler/toolchain versions): Linux x86_64 VM, pinned seed kit seed-20261231-48bd34b (asset sha256 verified b386628a...), nirmal-self build --single-core
- Approval references (only when required): none; no merge/publish/spend/flash

## Changes and evidence

Tests-first: all five new *_test.nirmal files were written first and
failed to build (RED, missing modules), then implementations were
added in Nirmal only and each test exited 42 (GREEN). Existing
library files were not edited, avoiding overlap with drafts
#549/#550 (allocator/files/concurrency/network/package) and #541 (DX).

| Criterion | Test and expected outcome | Actual result / exit status | Evidence |
|---|---|---|---|
| NIR-CODE-03 slice behaviour incl. negative cases | new *_test.nirmal exit 42 | exit 42 locally with pinned seed | PR CI pure-kit exact head |
| Gate integrity | manifest library count = tree count = 63 | 63 = 63 locally | pure-kit-ci.sh in CI |
| No blueprint change | blueprint file untouched | untouched | PR file list |

## Gate results

Gates: pure-kit CI on exact PR head is the gate (bootstrap
byte-identical, library 63/63, differential mismatch=0).
Blockers/gaps: Native Windows/Mac/iOS/RISC-V/Armbian runs BLOCKED on hardware; matrix records evidence, it does not create it.
No hardware, native-platform, signing, or COMPLETE claim.

## Review and next action

Independent reviewer: owner/Codex on the draft PR exact head.
Next: merge-order note - gate count 63 will conflict textually
with any other gate-bumping draft (#547/#553/#554/#555); rebase
and recount, never silently. Milestone stays PARTIAL (or
NOT STARTED -> PARTIAL candidate for LIB-09/TOOL-04/TOOL-05)
until exit criteria + independent COMPLETE event.
