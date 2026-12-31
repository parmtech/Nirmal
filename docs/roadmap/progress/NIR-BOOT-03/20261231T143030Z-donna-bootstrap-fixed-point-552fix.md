# Progress event

- Blueprint: v1
- Milestone ID: NIR-BOOT-03
- Event: TESTED
- UTC date/time: 2026-12-31T14:30:30Z
- Worker and role: Donna (owner-delegated PR #552 CI fix worker)
- Unique attempt/event ID: 552fix
- Prior/superseded/reopened event paths:
  docs/roadmap/progress/NIR-PERF-01/20261231T134500Z-donna-ab-winners-7f3a91c2.md
  (its "seed republish required" conclusion is superseded by this entry)
- Scope / acceptance slice: root-cause fix for draft PR #552 pure-kit
  CI failure without publishing or republishing any seed.
- Dependencies and evidence paths: compiler/selfhost/verify-pure-rebuild.sh,
  compiler/selfhost/pure-kit-ci.sh, docs/SEED-ANCESTRY.md,
  docs/SEED-RELEASE.md; pinned seed seed-20261231-48bd34b unchanged.
- Base SHA: 4f477f34a0b9665df7d708000debbc3c9b5f50db
- Tested exact SHA: 8e2f60319ae4e331a5c226e4a457e078df9f1d20 plus this fix
- Branch / PR: perf/ab-algorithm-winners, draft PR #552 only
- Integrated main SHA (required for COMPLETE): n/a (TESTED, not COMPLETE)
- Test environment: Linux x86_64 shared VM; published seed kit verified
  against compiler/selfhost/seed-manifest.txt digests before use.

## Changes and evidence

Root cause: verify-pure-rebuild.sh required gen1 = gen2 byte-identical.
Any backend codegen change breaks that against the pinned seed by
construction: gen1 is the new source compiled with the old codegen,
gen2 is the same source compiled with the new codegen. On PR #552 only
nirmal-native differed between gen1 and gen2. That forced a seed
republish for every codegen change while proving nothing extra.

Fix: iterate generations (at most 4) until two consecutive kits are
byte-identical; non-convergence fails closed. The fixed point is the
bootstrap proof (the kit rebuilds itself byte for byte); gen1 = gen2
still holds whenever the seed already matches the source. Seed
manifest, seed release and digests are untouched; nothing published.

| Criterion | Test and expected outcome | Actual result / exit status | Evidence |
|---|---|---|---|
| Reproduce CI failure | verify-pure-rebuild.sh <published seed> out on PR #552 head 8e2f603 | exit 1, only gen1/gen2 nirmal-native differ | local run |
| Fixed point | same command after fix | exit 0: gen1 != gen2 (codegen shift), gen2 = gen3 byte-identical, no poisoned tool, no PT_INTERP, hello 42 | PASS pure rebuild line |
| Fixed-point kit hashes | sha256sum output kit | nirmal-self 313e74ca…, nirmal-emitter ea00d60b…, nirmal-native 0c1c27c1…, nirmal-link 08e6d8c6… | local run |
| Full pure-kit gate | pure-kit-ci.sh <published seed> results | exit 0: bootstrap fixed point, library 58/58, differential corpus=67 both-run=15 both-reject=52 mismatch=0, native bootstrap matches staged kit, formatter PASS | PASS pure-kit CI line |

## Gate results

Pure-kit gate PASS locally as above; CI rerun on the exact pushed head
is recorded in the PR. No seed republish, no release, no merge.
Optional future seed rotation may pin this fixed-point kit, but it is
not required for codegen changes any more.

## Review and next action

Owner/Codex review of draft PR #552. Not verified: diverse
double-compiling on a second host (only needed for a future seed
rotation, not for this fix).
