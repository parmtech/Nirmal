# Progress event

- Milestone ID: NIR-CODE-03 (A-Z N08 continuation)
- Unique attempt/event ID: az-n08-link-plan-20270102T054316Z
- Prior/superseded/reopened event paths: docs/roadmap/progress/NIR-CODE-03/20270102T020438Z-claude-az-n08-abi-layout.md (not superseded; this fills its named gaps)
- Scope / acceptance slice: whole link-plan validation against target.nirmal descriptors: every object arch/container matches the target, duplicate export/external definitions rejected, every import resolved by an export or declared external, shared needs exports and executable needs a defined entry, relocation arch/kind ranges per arch, FP mode fits the ABI (x87 SysV-only, soft-float rejected on hard-float ABIs), debug format fits the container (DWARF ELF/Mach-O, PDB PE), callback trampoline/shadow-space rule per ABI, signing-gated/unknown targets rejected explicitly. Structural only
- Dependencies and evidence paths: compiler/native/link_plan.nirmal, compiler/native/link_plan_test.nirmal, compiler/native/target.nirmal (compiler/native tests are outside the library gate manifest, run directly)
- Blueprint: v1
- Event: TESTED
- UTC date/time: 20270102T054316Z
- Worker and role: Muse (Donna), implementation worker; owner/Codex review pending, Muse never merges
- Base SHA: ce42361326a29f9ffda5199fb9f0f15db7c0fe0a (branch muse/nirmal-platform-readiness, draft PR #586)
- Tested exact SHA: containing commit on muse/nirmal-n06-n08 (recorded in report; integrator merges into PR #586 branch)
- Branch / PR: muse/nirmal-n06-n08 / draft PR #586 (via integrator)
- Integrated main SHA (required for COMPLETE): not integrated; not COMPLETE
- Test environment: x86-64 Linux VM, pure kit rebuilt from published seed (digests verified)
- Approval references: owner A-Z assignment + explicit 2027-01-02 confirmation to apply/build/test/commit/push cloned Nirmal code

## Changes and evidence

| Criterion | Test and expected outcome | Actual result / exit status | Evidence |
|---|---|---|---|
| Linux x86-64, macOS ARM64 shared, Windows x64 plans validate | link_plan_test built+run with gen2 driver | exit 42 | direct build/run |
| object mismatch, unresolved import, duplicate export, shape, reloc, FP, debug rejections distinct | same | exit 42 | direct build/run |
| iOS-device signing gate and unknown target explicit rejection | same | exit 42 | direct build/run |
| regression gate | bootstrap ci | library 84/84, differential mismatch=0, rc 0 | ci log |

## Gate results

G1 PASS. G2 PARTIAL: structural validation only; actual link/run
per target, shared-object import/export end-to-end, DWARF/PDB
emission, callback trampolines and physical native execution
remain BLOCKED on hardware/targets. G3/G5/G7 NOT APPLICABLE.
G4 PASS for slice. G6 BLOCKED (no release).

## Review and next action

N08 IN PROGRESS, not VERIFIED. Independent Codex/owner review
required. Overall A-Z INCOMPLETE.
