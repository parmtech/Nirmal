# Nirmal — Codex takeover, 2026-12-13

## Exact starting point

- Main at handover: eb59e95a4e40870b9c1fd59eb7d23680a7b5a89f. Existing main has red CI; do not reset it to a historical green revision or overwrite worker work.
- Previous successful main CI: 48983205638 (603b3522e40d03aa05cd0d42d5458d763a5bfcc3). Latest failed main CI: 49044112682.
- P0 kernel safety: PR #370, e076107737348c7c659b4e398f1e77a70b6d783a; dedicated GCC/Clang CI succeeded (run 49045049207). Focused host test 13/13, original 8 failures.
- P0 compiler CI: PR #371, 5fdb6186590f0b99e8412515d07306f7b79fcfd1; scheduling fixture and experimental retarget guard patches. Local C11 analogue and guard unit tests passed; full Nirmal CI must pass.
- This branch contains both changes without merging into main. Preserve independent PRs until combined verification. No stable release or publishing approval.
- Existing Muse PRs must be reviewed and preserved: #317 (2,752 form corpus, 332 held, proposed data only), #335 (shell run aliases), #368 (deferred-time corpus), #369 (matrix sync). Do not assume unmerged local work is uploaded; compare all remote branches and handover evidence.

## First gate: validate, then repair

1. Fetch origin; verify exact HEAD and working tree. Record compiler versions and clean state. Do not force-push, delete branches, merge stale PRs or silently reset main. Use the integration branch or a new branch based on it; only one coordinator merges.
2. Run cargo debug and release locked/offline tests, Clippy with warnings treated as errors where available, full native fixtures O0/O2/O3; repeat sync-mp stress under CPU contention with wall-clock deadlines. If flag never publishes, data is wrong, join fails, or timeout occurs, investigate lowering/runtime rather than masking it. No skips or retries that hide failures.
3. Run Python target guard tests, complete differential (known_gap=0 mismatch=0), and stage1/2/3 byte-identical emitter bootstrap. Experimental AArch64/RISC-V object smoke is not product target support; assert explicit refusal of unsupported architecture-specific IR.
4. Run full QEMU smoke (48 documented boots), kernel sanitizer suite, focused 13-case shell confirmation tests, file storage integrity, SMP and isolation. Test negative authorization paths and stale pending actions.
5. Reconcile parallel PRs individually and only after passing their intended suites on the current combined base. A single verified integration commit must have every required CI job green. Keep main unmodified until that gate. Owner must approve any policy/release change; configure required checks and no bypass in consultation with owner.

## Next priorities after P0

- Audit resolver semantics: explicit unknown referents must not fall back to the only available file; third-person/report/questions/conditional/deferred/negation must never auto-execute. Test all scripts and all intents, not only Majhi OPEN/SHOW. Keep formal language grammar deterministic and separate from natural-language data. Remove/dismiss is not necessarily destructive delete.
- PR #317: rename misleading dialect-forms-2560.tsv to dialect-forms-2752.tsv, preserve originals/provenance, do not merge a red PR. Expand 2,752-row tests across all labels, 332 review rows stay non-executable; no claims of comprehensive dialect coverage or native certification. Preserve separate Hindko/Saraiki tracks and holdout split by speaker/source/paraphrase family. Import only licensed dictionary sources with provenance; do not copy private source data or redistribute unverified licensed content.
- Finish compiler parity and real full-driver self-hosting; exact diagnostics, stable grammar, ABI decisions, comprehensive type/ownership/borrow rules, fuzz/property tests, platform target policy.
- Kernel: expand physical/virtual memory, storage and shell limits with explicit resource safety, drivers/interrupt/locks, full userspace isolation, real hardware validation. Current QEMU prototype is not production OS.
- Formatter/LSP, VS Code diagnostics, documented developer workflow and reproducible performance baselines before preview.
- Keep STATUS.md, CONFORMANCE.tsv, FINISH-LINE.md and RELEASE.md consistent; no percentages that imply all Punjabi or production complete. Measured benchmarks only, identical safety semantics.

## Required final report for each slice

Commit SHA and exact diff; toolchain versions; commands, exit codes, test counts and logs; known gaps; before/after performance where relevant; failures and why; no unsupported completion claim. Do not change repository visibility, credentials, user devices, deploy, publish releases, or spend funds without separate authorization. Do not modify the pre-existing Muse branches merely to tidy them.
