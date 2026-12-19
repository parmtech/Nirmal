# Nirmal Versioning & Stability Policy

**Approved by Ramanpreet · 19 December 2026 · Published policy**  
Nirmal is experimental and has no stable release. Ramanpreet
approved this policy on 2026-12-19; it takes effect on merge
of the publishing pull request. Only a separate owner
decision can declare `1.0.0` stable.

## Choosing a version

The compiler, language specification and bundled libraries share one `MAJOR.MINOR.PATCH` number under [Semantic Versioning 2.0.0](https://semver.org/spec/v2.0.0.html). Use the highest increase required by any component. During `0.x`, public features are still evolving. The table sets the minimum increase for each change.

| Change | Before 1.0 | From 1.0 |
| --- | --- | --- |
| Compatible fix only | PATCH | PATCH |
| Compatible addition or new deprecation | MINOR | MINOR |
| Incompatible change to a public feature | MINOR | MAJOR |

A MINOR increase resets PATCH to zero. A MAJOR increase resets both lower numbers. A candidate such as `1.0.0-rc.1` is for evaluation. Keep every published tag and its artifacts unchanged. Ship corrections under a new version.

## What users can rely on

**Public features.** The release lists the language rules, library APIs, compiler options and targets it supports. Experimental items are listed separately.

**Source and behaviour.** From `1.0.0`, valid programs using documented stable features must still compile and keep their specified behaviour throughout the same MAJOR series, on the same supported target with the same settings.

**Experimental features.** Label experimental APIs and mark unsettled spellings `PROPOSED` in `STATUS.md` and in their documentation. Promotion requires a recorded decision, tests and a changelog entry. A change confined to an experimental interface needs notice and at least a MINOR release. If it also breaks stable code, the MAJOR rule applies from 1.0. A stable feature cannot be relabelled to avoid a compatibility promise.

**Binary compatibility.** Users should rebuild when upgrading. From 1.0, the owner may separately declare a stable C application binary interface (ABI) for named targets, calling conventions and layouts backed by tests. Once declared, incompatible changes to that ABI require a MAJOR release.

## Deprecation and breaking changes

A change breaks compatibility if it rejects a valid program using a documented public feature, changes a specified result or removes a supported target or public interface. For example, changing defined integer overflow from a trap to wraparound is breaking even if every program still compiles.

### Before an incompatible change

1. **Announce the change in a MINOR release.** Keep the old form working. Emit a warning by default that names the replacement and earliest removal version. For a change the compiler cannot detect, give the same notice in the affected reference documentation and release notes.
2. **Provide a tested migration.** Show the old and new forms, explain any behaviour change and test both during the warning period. If there is no direct replacement, show a supported way to achieve the same result.
3. **Keep the warning for one MINOR series.** Keep the feature working in every patch of that series. Only a published MINOR release counts as notice. Repeat the migration instructions in the release that removes the feature.

| Warning first ships | Earliest ordinary removal | What remains supported |
| --- | --- | --- |
| `0.4.0` | `0.5.0` | All of `0.4.x` |
| `1.3.0` | `2.0.0` | All remaining `1.x` releases |

At the transition to `1.0.0`, a removal needs a warning in an earlier `0.x` MINOR release. If the feature ships as stable in `1.0.0`, removal must wait for a warning in a stable MINOR release and a later MAJOR release.

### Urgent corrections

If delaying a security or compiler soundness fix would leave users at risk, the owner may shorten the warning period. Record the reason, affected versions, migration or mitigation, approval and regression test. **The version rules still apply.** A fix that rejects only code already forbidden by the released specification may be a PATCH if it preserves every documented guarantee. Document any newly rejected pattern.

### Diagnostic identifiers

Keep each published error code tied to its original meaning. Reserve retired codes permanently. Messages, Punjabi hints and source locations may improve. A warning that becomes an error for valid source is a breaking change.

## Release checks

### For every release

1. **Compare with the last release.** Record the candidate commit, supported targets, settings and public features. For the first release, record the starting baseline. Check previously valid programs and their defined results against the candidate.
2. **Run continuous integration (CI).** Require passing compiler tests, differential tests and fuzz checks on the candidate commit, plus applicable hosted I/O, shell confirmation and target checks. A missing, failed or skipped required job blocks release. Repeat checks if the candidate changes.
3. **Reconcile conformance.** Compare row IDs in `docs/CONFORMANCE.tsv` and implementation claims in `STATUS.md`. Explain every addition, change, split or retirement. Treat a covered row that regresses as breaking. Fix it or document an intentional, correctly versioned change with replacement evidence and migration instructions.
4. **Update the changelog with each change.** In the same pull request, update the root `CHANGELOG.md` under Added, Changed, Deprecated, Removed, Fixed or Security. For each break, include the reason, affected users, first affected version and a tested migration. In the release notes, add the date, commit, CI links and before/after counts for covered, partial and deferred rows.

### What counts as evidence

A covered implementation row needs a passing CI test tied to its claim. Real-device behaviour also needs a physical-device result. Dialect claims need native-speaker verification for the named forms and varieties, including held-out speakers where required. Keep incomplete rows partial or deferred and state the missing evidence.

For a governance row, use the decision record, merged policy and passing checks on its pull request. A draft alone leaves the row partial. If the evidence, `STATUS.md` and the table disagree, resolve the discrepancy before release.

**If a break escapes review**, flag the affected release, identify a safe version and publish a migration or rollback path. Add a regression test. Restore the promised behaviour in a new compatible release or apply the breaking-change rules.

### Additional requirements for 1.0.0

- **Full conformance.** Cover every row tracked at the candidate commit, including earlier phase exclusions. Any partial or deferred row blocks 1.0.0.
- **Readiness.** Demonstrate the documented OS library and tooling workflows. Prove reproducible whole-compiler bootstrap and zero unexplained differential mismatches. Resolve known data-loss and soundness defects. For performance claims, publish the workload, hardware, toolchain, flags, repetitions and measured results.
- **Owner decision.** Record Ramanpreet's explicit approval of the exact version, commit, supported scope and evidence before publishing. Passing checks alone cannot declare stability.

## Owner review record

**Repository snapshot · 19 December 2026**  
At [main commit c8d6f647](https://github.com/parmtech/Nirmal/commit/c8d6f647c2fd1f447f61f503e8b2192f7dffa052), the conformance table contains **148 rows**. The counts below describe those revisions. Recount at each release.

| Revision | Covered | Partial | Deferred | Total |
| --- | --- | --- | --- | --- |
| Original draft · `b6252022` | 128 | 7 | 0 | 135 |
| Reviewed · `c8d6f647` | 141 | 7 | 0 | 148 |

The total stayed at seven partial rows because lock and interrupt restrictions (`v0.7-12`) gained coverage and the policy became a new partial row. The other 12 new rows were covered.

### Evidence still needed at the reviewed commit

| Row IDs | Requirement |
| --- | --- |
| `v0.6-20` | Verify synchronization and memory-mapped I/O effects on physical hardware in debug and release builds. |
| `v0.10-01`, `v0.10-02`, `v0.10-03`, `v0.10-07`, `v0.10-17` | Complete native-speaker checks for dialects, scripts, negation and held-out speakers or regions. Limit claims to verified forms. |
| `v0.11-06` | Owner approval recorded 2026-12-19. Row flips to covered only after this policy is merged through a passing pull request and that evidence is verified (follow-up change). |

### Decisions proposed for adoption

**Policy publication.** Ramanpreet approved this policy on 2026-12-19. It is published as `docs/STABILITY.md` through a pull request; `docs/VERSIONING-DRAFT.md` and `docs/RELEASE.md` are aligned with the approved wording. The policy separates C ABI stability from source stability and requires full conformance for `1.0.0`, even where earlier plans allowed exclusions.

**Preview and release authority.** Retain the preview checks in `docs/RELEASE.md` for cross-module generics, differential gaps and bootstrap evidence. The owner decides the first preview number, date and publication separately. Software releases require separate approval.

**Repository references**  
[Implementation status](https://github.com/parmtech/Nirmal/blob/c8d6f647c2fd1f447f61f503e8b2192f7dffa052/STATUS.md) · [Conformance table](https://github.com/parmtech/Nirmal/blob/c8d6f647c2fd1f447f61f503e8b2192f7dffa052/docs/CONFORMANCE.tsv) · [Versioning draft](https://github.com/parmtech/Nirmal/blob/c8d6f647c2fd1f447f61f503e8b2192f7dffa052/docs/VERSIONING-DRAFT.md) · [Release checklist](https://github.com/parmtech/Nirmal/blob/c8d6f647c2fd1f447f61f503e8b2192f7dffa052/docs/RELEASE.md)
