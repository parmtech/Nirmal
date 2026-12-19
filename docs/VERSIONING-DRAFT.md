# Versioning / stability policy — DRAFT, needs Ramanpreet approval

Status: **draft for owner approval. No stable promise is
published by this document.** Nirmal is experimental, has no
stable release, and STATUS.md remains the source of truth.
Ramanpreet must approve this policy before any of it is
promised to users.

## Proposed policy (for approval)

- Semantic versioning once a first tagged release exists:
  MAJOR = breaking language/ABI change, MINOR = additive
  feature, PATCH = bug fix with no surface change.
- Pre-1.0: MINOR may break, but every break is listed in a
  CHANGELOG entry in the same PR; silent breaks are bugs.
- Deprecation: a spelling/API marked deprecated keeps working
  for at least one MINOR release with a diagnostic hint,
  then may be removed in the next MAJOR (pre-1.0: next MINOR).
- PROPOSED spellings are explicitly unstable until STATUS.md
  drops the PROPOSED marker; that promotion is a recorded
  decision, not an accident of time.
- Conformance TSV is the compatibility scoreboard: a covered
  row regressing is a breaking change by definition.
- "Stable" (1.0) criteria = roadmap Phase 6 gate: conformance
  complete or partials explicitly scoped out, stdlib sufficient
  for OS components, tooling present, self-hosting proven,
  benchmark-backed performance, no known data-loss bugs.
  Ramanpreet declares the release.

## Open questions for Ramanpreet

1. Approve semver + deprecation rule above, or change it?
2. First tagged release number (0.1.0?) and when?
3. Changelog location/format (CHANGELOG.md in repo)?
