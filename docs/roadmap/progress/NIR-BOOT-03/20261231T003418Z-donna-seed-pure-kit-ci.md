# Progress event

- Blueprint: v1 (not modified)
- Milestone ID: NIR-BOOT-03
- Event: TESTED
- UTC date/time: 2026-12-31T00:34:18Z
- Worker and role: Donna, seed+CI worker (Task B)
- Unique attempt/event ID: donna-seed-pure-kit-ci-20261231
- Scope / acceptance slice: Verified seed binary/release plan with
  hashes/digests and pure-kit CI replacement (51/51, differential,
  bootstrap gen byte-identical, no Rust/C/Python/Clang fallback,
  fail closed), as the gate that must be green before PR #488
  deletion merges. No premature deletion, no release published,
  no merge, no spend.
- Base SHA: 48bd34b155fcd55ecf35e5dcb024cb0195d27977 (main,
  parmtech/Nirmal, verified via Parmtech GitHub Remote;
  merge of PR #511)
- Branch / PR: donna/seed-pure-kit-ci / draft PR (link in PR body)

## Verified state

- PR #488 "Delete old Rust/C/Python compiler system" is open,
  draft, mergeable=false / dirty, base 91d1650, head ce60550,
  90 files, +344/-55439. Its own blockers list the missing seed
  and missing pure-kit CI. It must be rebased and must not merge
  before this gate is green on its head.
- No GitHub Releases exist; no kit binary is in the repo. Seed
  publication is therefore an owner action (docs/SEED-RELEASE.md);
  this slice pins the manifest format and makes CI fail closed
  until the owner publishes and a manifest PR records real
  SHA-256 digests.
- Historical gen2=gen3 hashes at 91d1650 are recorded in
  docs/SEED-RELEASE.md as reference only, explicitly not pinned
  for current main.
- Library denominator: 51 `lib/**/*_test.nirmal` at base. The gate
  requires exactly 51 and all exit 42; PR #488 measured 43/51 at
  91d1650, so 51/51 is not yet proven at this base and deletion
  stays blocked until CI proves it.

## Added

- `.github/workflows/pure-kit.yml` — pinned checkout, contents:read,
  manifest gate, HTTPS seed download, tarball + per-executable
  SHA-256 verification, exactly-four-files check, full gate run.
- `compiler/selfhost/pure-kit-ci.sh` — shell-only gate: poisoned
  clang/cc/gcc/cargo/rustc/python/python3/ld, static audit of
  rebuild scripts, verify-pure-rebuild gen1=gen2 byte-identical,
  library 51/51 with shell dependency closure, seed-vs-gen2
  differential (both-reject = match, exit/stdout compared, gen2
  determinism byte-compared). No skip flag, no fallback.
- `compiler/selfhost/seed-manifest.txt` — status=UNPUBLISHED,
  source_sha pinned to base, digests UNSET (CI rejects).
- `docs/SEED-RELEASE.md` — owner publish procedure, deterministic
  packaging, SHA256SUMS + provenance, diverse double-compiling,
  rotation/rollback, no-premature-deletion rule.

## Tests

- `sh -n pure-kit-ci.sh` PASS; workflow YAML parses PASS.
- Manifest gate with status=UNPUBLISHED fails closed (exit 1)
  in a local harness; pure-kit-ci.sh with a seed missing
  nirmal-self exits 1 before any build.
- NOT run: end-to-end CI (no published seed exists to download),
  local rebuild/library/differential at this base. First real
  proof is the CI run after the owner publishes the seed and the
  manifest PR lands; until then this workflow is red by design
  on its trigger paths.
