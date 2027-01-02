# Progress event

- Milestone ID: NIR-CODE-03 (A-Z N08 continuation)
- Unique attempt/event ID: az-n08-section-layout-20270102T130347Z
- Prior/superseded/reopened event paths: docs/roadmap/progress/NIR-CODE-03/20270102T054316Z-claude-az-n08-link-plan.md (not superseded; this fills its layout/relocation-value gaps)
- Scope / acceptance slice: output section layout in the link plan: insertion-order placement honouring per-section alignment with padding charged to the layout, W^X rejection (no writable+executable section), entry section must exist and be executable, total-size ceiling, whole-plan validation code 9 for an invalid layout when sections are present; checked relocation value computation in 64-bit (absolute S+A, PC-relative S+A-P, base-relative) with signed/unsigned field-width fit for 8/16/32/64-bit fields. Structural only: not a link, not emulator or physical execution
- Dependencies and evidence paths: compiler/native/link_plan.nirmal, compiler/native/link_plan_test.nirmal, compiler/native/target.nirmal (compiler/native tests are outside the library gate manifest, run directly)
- Blueprint: v1
- Event: TESTED
- UTC date/time: 20270102T130347Z
- Worker and role: Muse (Donna), implementation worker; owner/Codex review pending, Muse never merges
- Base SHA: fba331501e06a2e14e4a025355baf703aa7843e1 (branch muse/nirmal-platform-readiness, draft PR #586)
- Tested exact SHA: containing commit on muse/nirmal-n06-n08-20270102 (recorded in report; integrator merges into PR #586 branch)
- Branch / PR: muse/nirmal-n06-n08-20270102 / draft PR #586 (via integrator)
- Integrated main SHA (required for COMPLETE): not integrated; not COMPLETE
- Test environment: x86-64 Linux VM, pure kit rebuilt from published seed (digests verified against seed-manifest)
- Approval references: owner A-Z assignment + explicit 2027-01-02 23:54 AEDT confirmation (push karo, main vich na karo, saare test complete karo)

## Changes and evidence

| Criterion | Test and expected outcome | Actual result / exit status | Evidence |
|---|---|---|---|
| aligned offsets exact (0/104/160), total 170, duplicate/non-power-of-two alignment refused | link_plan_test built+run with gen2 driver | exit 42 | direct build/run |
| size ceiling, entry-section and W^X rejections distinct; whole-plan code 9 | same | exit 42 | direct build/run |
| reloc values exact; signed/unsigned width fit; negative base-relative and unknown class/width never fit | same | exit 42 | direct build/run |
| regression: abi_layout_test, target_test | direct build/run | exit 42 each | direct build/run |
| whole gate | bootstrap ci | library 84/84, differential mismatch=0, rc 0 | ci log |

## Gate results

G1 PASS. G2 PARTIAL: structural validation only; actual link/run
per target, shared-object import/export end-to-end, DWARF/PDB
emission, callback trampolines and physical native execution
remain BLOCKED on hardware/targets. G3/G5/G7 NOT APPLICABLE.
G4 PASS for slice. G6 BLOCKED (no release).

## Review and next action

N08 IN PROGRESS, not VERIFIED. Independent Codex/owner review
required. Overall A-Z INCOMPLETE.
