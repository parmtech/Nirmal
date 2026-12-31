# Progress event

- Blueprint: v1
- Milestone ID: NIR-TOOL-02
- Event: TESTED
- UTC date/time: 2026-12-31T09:44:37Z
- Worker and role: Donna (Muse subagent), DX test conversion re-land
- Unique attempt/event ID: donna-dx-test-convert-528
- Prior/superseded/reopened event paths:
  docs/roadmap/progress/NIR-TOOL-02/20261231T063454Z-donna-dx-tools-83882a1f.md
  (test-evidence part only; that record is not edited)
- Scope / acceptance slice: replace the Python end-to-end test
  tools/dx/test_dx.py with a Nirmal test tools/dx/dx_test.nirmal
  (entry ਪਰਖ) covering the same fmt/lint/LSP/pkg cases; LSP server (diagnostics/symbols/hover/definition/completion) test evidence
- Dependencies and evidence paths: tools/dx/README.md,
  tools/dx/dx_test.nirmal, tools/dx/dx.nirmal
- Base SHA: 9a44763935b1b947eaa980d8c71ff7d71bfb4eba (main)
- Tested exact SHA: branch muse/convert-dx-test-nirmal tree with
  this change; dx.nirmal/fmt.nirmal blobs identical to main
  (94be6e09 / 58dafc08), dx_test.nirmal blob 38837e81
- Branch / PR: muse/convert-dx-test-nirmal (fresh draft PR,
  owner review; no merge by worker)
- Integrated main SHA (required for COMPLETE): n/a - not COMPLETE
- Test environment: Linux x86-64 VM, pure seed kit nirmal-self
- Approval references: PR #528 merged without the dx-test
  conversion commit 225b375; owner order to re-land that
  conversion alone on current main as a fresh draft PR;
  no merge, no release, no spend

## Changes and evidence

Cherry-pick equivalent of 225b375 (branch
muse/nir-tool-01-dx-tools) onto current main: tools/dx/test_dx.py
deleted, tools/dx/dx_test.nirmal added byte-identical, README
test section updated, this append-only progress record. No new
C, Python or shell files (the only Python change is a deletion).

| Criterion | Test and expected outcome | Actual result / exit status | Evidence |
|---|---|---|---|
| DX commands work end to end | build dx_test.nirmal with fmt.nirmal + dx.nirmal (--entry ਪਰਖ), run from a fresh work dir with kit + repo args | 39 passed, 0 failed, exit 0 | script output in PR |
| Case parity with retired Python test | same 39 named cases (build 1, fmt 8, lint 8, LSP 9, pkg 13) through the real nirmal-dx binary | 39/39, no case dropped | tools/dx/dx_test.nirmal |
| No Python test remains | tools/dx/test_dx.py deleted; README test command updated | deleted in this change | branch diff |

The Nirmal test builds ./nirmal-dx with the pure kit itself,
then drives the real binary: exit codes via ਹੁਕਮਚਲਾਓ੪ and
captured stdout via /bin/sh redirection, fixture directories
via /bin/mkdir (no subprocess-capture or mkdir builtin in the
language yet; staging only, all assertions in Nirmal).

## Gate results

G1-G7: not claimed complete. Known limits are recorded in
tools/dx/README.md (caps, hosted LSP input limits, scratch
file for path joining, FNV-1a-32 lock checksum is not a
signature, no driver integration).

## Review and next action

Owner review of draft PR. Integration into the installed
driver, rename/references/cross-file LSP, pkg build/run and
registry/signing (NIR-TOOL-04) remain open.
