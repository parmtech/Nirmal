# Progress event

- Blueprint: v1
- Milestone ID: NIR-REL-01 (prep slice only; dependencies NIR-TOOL-06,
  NIR-QA-02, NIR-BOOT-04, NIR-CODE-06/07 not complete, milestone NOT claimed)
- Event: IN_PROGRESS
- UTC date/time: 2026-12-30T21:47:12Z
- Worker and role: Donna (owner task 2026-12-31: GitHub languages fix +
  first release/package plan draft, no publish)
- Unique attempt/event ID: donna-linguist-release-plan-9776cd9a
- Prior/superseded/reopened event paths: none. No .gitattributes existed
  on main; no open PR touched linguist/release presentation.
- Scope / acceptance slice: honest Linguist classification + draft
  first-release/package plan. No code, blueprint, STATUS or CONFORMANCE
  change; no release/package published.
- Base SHA: 91d1650a52803124068c0fd436015d90f343dfc8
- Tested exact SHA: 91d1650a52803124068c0fd436015d90f343dfc8 (language API + tree byte counts, read-only)
- Branch / PR: donna/nir-rel-01-linguist-release-plan, draft PR
- Test environment: Parmtech GitHub Remote API reads; Linguist
  docs/overrides.md + CONTRIBUTING.md (web, 2026-12-31)

## Changes and evidence

Owner screenshot (Rust 58.3%, Python 26%, C 12.5%, no Nirmal, no
releases/packages) verified live: languages API Rust 1,797,245 B
58.35%, Python 800,379 B 25.98%, C 386,351 B 12.54%, Shell 1.79%,
Assembly 0.65%, Zig 0.58%, Linker Script 0.10%; releases 0. Tree at
base SHA: 233 .nirmal files, 2,659,375 B (45.6% of code bytes, largest
body) — invisible because Nirmal is not in Linguist languages.yml, and
Linguist docs state unknown languages are excluded even with
linguist-language + linguist-detectable. Upstream acceptance needs
~2,000 indexed files / hundreds of repos plus grammar + samples;
grammar exists (editors/vscode, Apache-2.0), external usage does not
yet, so no upstream PR filed.

Files: .gitattributes (declare *.nirmal as Nirmal, future-proof no-op
today; docs/** documentation; stage0 Rust/Python tests/C seed
deliberately NOT vendored/generated/documentation — authored code,
relabelling would falsify stats), docs/FIRST-RELEASE-PLAN.md (true
language table, owner options A/B/C, upstream path, v0.1.0-preview.1
draft asset/gate plan, no publish), this entry.

| Criterion | Test and expected outcome | Actual result / exit status | Evidence |
|---|---|---|---|
| Language API before | matches owner screenshot | Rust 58.35 / Python 25.98 / C 12.54, no Nirmal | API read 2026-12-31 |
| Language API after branch | unchanged (API = default branch; unknown language excluded) | re-checked after branch creation, recorded in PR | API read |
| No falsification | no vendored/generated/doc relabel of authored code | only *.nirmal declaration + docs/** | .gitattributes comments |
| No publish/merge/spend | draft PR only | draft PR, no release/package created | PR state |

## Gate results

G1-G5 NOT APPLICABLE (docs/classification only, no code change).
G6 BLOCKED for any real release: plan only, owner approval of tag,
artifacts and signing required before publish. G7 NOT APPLICABLE.
