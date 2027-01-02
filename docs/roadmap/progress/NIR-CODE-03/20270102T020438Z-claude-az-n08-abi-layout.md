# Progress event

- Blueprint: v1
- Milestone ID: NIR-CODE-03 (A-Z N08)
- Event: TESTED
- UTC date/time: 20270102T020438Z
- Worker and role: Muse (Donna), implementation worker; owner/Codex review pending, Muse never merges
- Unique attempt/event ID: az-n08-abi-layout-20270102T020438Z
- Prior/superseded/reopened event paths: none for this slice
- Scope / acceptance slice: N08 slice: aggregate ABI layout (offsets/size/alignment/tail padding) for System V AMD64, AAPCS64, Microsoft x64; scalar/vector128/x87 f80 (f80 explicit unsupported off System V); aggregate pass-by-reference rules, stack slot rounding, Win64 32 B shadow space; relocation-kind and export-visibility validation with public spec numbers. Structural only: not link/emulator/physical evidence
- Dependencies and evidence paths: compiler/native/abi_layout.nirmal, compiler/native/abi_layout_test.nirmal (compiler/native tests are outside the library gate manifest, run directly)
- Base SHA: 5a559549a8806e504d64f299eaf77fd22ec45b0c (branch muse/nirmal-platform-readiness, PR #586 draft)
- Tested exact SHA: containing commit on muse/nirmal-platform-readiness (recorded in PR)
- Branch / PR: muse/nirmal-platform-readiness / draft PR #586
- Integrated main SHA (required for COMPLETE): not integrated; not COMPLETE
- Test environment: x86-64 Linux VM, pure kit rebuilt from published seed (gen2 driver)
- Approval references: owner A-Z assignment + explicit go-ahead to build/test cloned code

## Changes and evidence

| Criterion | Test and expected outcome | Actual result / exit status | Evidence |
|---|---|---|---|
| layout {i8,i64,i32} offsets 0/8/16 size 24 all 3 targets; {i32,vec128} 0/16 size 32 | abi_layout_test built+run with gen2 driver | exit 42 | direct build/run |
| f80 unsupported off SysV (-2), bad target/type fail closed (-1), no offsets published on failure | same | exit 42 | direct build/run |
| pass-by-ref rules, shadow space, reloc/export validation, cross-target kinds rejected | same | exit 42 | direct build/run |
| regression gate | bootstrap ci | library 72/72, differential mismatch=0, rc 0 | ci log |

## Gate results

G1 PASS. G2 PARTIAL: structural validation only; actual link/run per
target, shared-object import/export end-to-end, DWARF/PDB, callback
trampolines, physical native execution remain BLOCKED on hardware.
G3/G5/G7 NOT APPLICABLE. G4 PASS for slice. G6 BLOCKED (no release).

## Review and next action

Not VERIFIED for N08 overall. Independent Codex/owner review required.
Overall A-Z INCOMPLETE.
