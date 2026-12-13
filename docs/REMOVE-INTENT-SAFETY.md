# Separate remove from deletion — 2026-12-13

Base 31cb4d146bb6d3508983d426730e0a5bbf287360. The current Rust resolver, selfhost resolver and kernel shell classified remove forms as deletion. Remove may instead mean hide, dismiss, detach, move or another context-specific operation. No generic remove executor or capability exists.

Changes:
- Introduce a fourth typed intent, Remove, in stage0. Keep Open/Show/Delete IDs stable; the selfhost packed result assigns intent 3 to Remove. Negative remove reports Blocked(Remove). Positive remove requires clarification; it does not produce Act or Confirm(Delete). Canonical service strings are allowlisted only for Open/Show, including manually constructed resolutions.
- Separate exact aliases across Gurmukhi, Roman, Shahmukhi, Devanagari and English, as proposed fixtures, not native-certified dialect labels.
- Kernel shell drops three ambiguous delete aliases. Explicit ਮਿਟਾਓ and rm retain the adjacent-confirmation behavior. Regression sequences verify repeated remove requests do not mutate files, including canceling a preceding delete confirmation, then exercise a separate explicit deletion.
- All 128 remove-labelled editorial corpus records (256 raw/corrected evaluations) must have no Act/Confirm, no Delete label, and no canonical executable call. Existing 2752 rows and review status are unchanged.
- Rust and selfhost include matching focused regressions; documentation clarifies the new policy. No compiler syntax or kernel syscall ABI change.

The 24 raw / 18 corrected ambiguous actor candidates and 332 linguistic holdouts remain review items. This is a conservative safety change, not a guarantee of comprehensive semantics. Full exact-head CI, bootstrap, QEMU and corpus checks required before merging. No release or visibility change.
