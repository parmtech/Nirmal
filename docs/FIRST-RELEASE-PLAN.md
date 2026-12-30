# First release + GitHub language presentation — DRAFT PLAN (no publish)

Status: **plan only, owner review required.** Nothing here publishes a
release or package, merges anything, or changes the frozen blueprint.
Prepared 2026-12-31 against `main` `91d1650a52803124068c0fd436015d90f343dfc8`.
Blueprint link: NIR-REL-01 *prep slice only* — its dependencies
(NIR-TOOL-06, NIR-QA-02, NIR-BOOT-04, NIR-CODE-06/07) are not complete,
so the milestone is **not claimed**.

## 1. Why GitHub shows Rust 58.3% / Python 26.0% / C 12.5% and no Nirmal

Verified live 2026-12-31 via `GET /repos/parmtech/Nirmal/languages`
(owner screenshot matches): Rust 1,797,245 B (58.35%), Python 800,379 B
(25.98%), C 386,351 B (12.54%), Shell 1.79%, Assembly 0.65%, Zig 0.58%,
Linker Script 0.10%. Releases: 0.

Root cause: GitHub's Linguist only counts languages listed in its
`languages.yml`. `.nirmal` is not listed, so all 233 `.nirmal` files
(2,659,375 B — the largest code body in the repo) are invisible in the
bar. Linguist's own overrides doc states a language not in
`languages.yml` "will not be included in the language statistics, even
if you specify `*.mycola linguist-language=MyCoolLang
linguist-detectable`" (github-linguist/linguist `docs/overrides.md`).

True code-byte share at this commit (raw tree bytes, all code types):

| Language | Files | Bytes | Share |
|---|---:|---:|---:|
| Nirmal (`.nirmal`) | 233 | 2,659,375 | 45.6% |
| Rust (stage0) | 32 | 1,800,960 | 30.9% |
| Python (tests/tooling) | 39 | 864,468 | 14.8% |
| C + headers (seed/host/kernel glue) | 97 | 404,371 | 6.9% |
| Shell / Assembly / Zig / Linker | 44 | 106,812 | 1.8% |

So Nirmal is already the plurality language; GitHub simply cannot label
it yet. Any fix that makes the bar say otherwise today would be false.

## 2. What this branch does (honest, no falsification)

- `.gitattributes`: declares `*.nirmal linguist-language=Nirmal
  linguist-detectable=true` (future-proof; no-op until Linguist accepts
  Nirmal upstream) and `docs/** linguist-documentation`.
- Stage0 Rust, Python harnesses and C seed are **not** marked
  vendored/generated/documentation: they are authored product, test and
  seed code. Shrinking their percentages by relabelling would falsify
  the statistics.
- Expected language API after merge: **unchanged** (Nirmal still absent)
  until upstream Linguist support lands. The languages API reflects the
  default branch only, so a branch/PR cannot change it pre-merge; this
  was re-checked after branch creation (see progress entry).

## 3. Owner options if the bar must change sooner

- **A (recommended): honest path.** Keep the declaration above, show the
  true table (this doc / README) and pursue upstream Linguist support
  (section 4). Bar stays Rust-first until then.
- **B (not recommended): map `*.nirmal` to Rust** for syntax highlighting.
  Side effect: ~2.66 MB of Nirmal would be counted as Rust, making the
  bar ~78% "Rust" — a false label. Only on explicit owner order.
- **C (not recommended): exclude stage0/tests as "documentation".**
  Also false labelling, and Python tooling would then dominate instead.
  Only on explicit owner order.

## 4. Upstream Linguist path (long-term, real fix)

Linguist accepts a new language only with widespread public usage:
its CONTRIBUTING requires roughly 2,000 indexed files for the extension
(or hundreds of repositories), excluding forks, plus a redistributable
syntax grammar and real-world samples; very new/hobby languages are
closed. Today `.nirmal` exists essentially in this one repo, so an
upstream PR now would very likely be rejected — do not file yet.

Ready already: TextMate grammar `editors/vscode/syntaxes/nirmal.tmLanguage.json`
(Apache-2.0, same licence family Linguist accepts) and many real samples.
Missing: external adoption (other public repos using `.nirmal`), a chosen
language colour, and 2-3 licensed sample files prepared for Linguist.
Revisit when external `.nirmal` usage is measurable; track the count
honestly, never inflate it with generated/fork repos.

## 5. First release plan (draft, nothing published)

Current truth: no releases, no packages, CHANGELOG says no version has
been released; internal slices are numbered v0.12-xx and the package
manager is local-only/offline by design (`docs/PACKAGE.md`).

Proposed first release, only after owner approval of exact tag/artifacts:

1. **Version/tag:** `v0.1.0-preview.1` (pre-release, experimental —
   matches STATUS honesty; do not call it stable/1.0).
2. **Artifacts (GitHub Release assets, draft first):**
   - source tarball of the tagged commit;
   - pure-Nirmal native driver binary for x86-64 Linux (built via
     `compiler/selfhost/rebuild-native-driver.sh`), with the exact build
     command and commit recorded;
   - stage0 Rust driver binary, clearly labelled bootstrap/seed;
   - VS Code extension `.vsix` built from `editors/vscode/` (release
     asset first; Marketplace publishing is a separate owner decision);
   - `SHA256SUMS` for every asset; detached signatures only with the
     owner's own keys (private keys never leave the owner).
3. **Release notes:** from CHANGELOG Unreleased, trimmed to what is
   proven, with known gaps (supported subset, Linux x86-64, LLVM IR
   intermediate, no registry/network packages) stated up front.
4. **Gates before publish (blueprint G6 spirit):** clean-machine install
   + sum42/greet smoke test from the actual assets, hash verification,
   licence check, rollback = delete draft / mark pre-release. No
   auto-update channel in preview 1.
5. **Packages:** GitHub Packages has no generic binary-asset type that
   fits a compiler; do not force it. Real package channels later, each
   an owner decision: VS Code Marketplace (extension), a Nirmal registry
   only under NIR-TOOL-04 (signing, immutable versions, offline mirror),
   OS packages only under NIR-REL-01/02. No registry, no spending, and
   no publish step is authorised by this plan.

## 6. Next owner decisions

1. Option A/B/C above for the language bar.
2. Approve/reject the `v0.1.0-preview.1` scope and asset list.
3. Whether the true language table should also go in README.
