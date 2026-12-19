# Phase 2 — Language core completion (plan)

Status: execution started 2026-12-19. Partial decisions recorded in
STATUS.md ("Phase 2 partial decisions"): v0.10-01/02/03/07/17 and the
real-device half of v0.6-20 are scoped out of the Phase 2 exit gate
(native speakers / physical hardware; rows stay partial, no coverage
claim); v0.7-12 and v0.7-20 stay open Phase 2 work because CI can
prove them. Conformance remains 127 covered / 8 partial / 0 deferred.
Phase 1 (dreamer landing) is complete:
PR #408-#410 and #414 merged (slices 4-7 combined in #414; #411-#413
superseded and closed), STATUS refresh in #415, main CI green
(test + differential, SELF_DRIVER_PASS modes=4). No stable release claim.

Goal: the language itself is finished and stable enough to build libraries on.
Exit gate: conformance 135/135 covered, or every partial explicitly scoped
out in STATUS.md with a reason; versioning policy published; fuzz CI running;
no known data-loss bugs. Every item lands as a PR with CI green
(test + differential + host-io/shell-confirmation where present), never
direct to main. Local execution is deferred by owner decision 2026-12-19;
CI is the verification gate until that changes.

## Partial conformance items to resolve or scope out

From docs/CONFORMANCE.tsv / STATUS.md (127 covered, 8 partial, 0 deferred):

1. v0.6-20 debug/release synchronization: real device MMIO evidence pending.
2. v0.7-12 lock/interrupt context restrictions: general locks remain open.
3. v0.7-20 debug/release kernel behavior under emulator: O0/O2 evidence
   needs completion, not just release-compiler objects.
4. v0.10-01 Majhi/Malwai/Doabi/Puadhi OPEN intent: native-speaker
   verification pending; fixture pass is not coverage.
5. v0.10-02 Pothohari/Jhangochi (+ Hindko/Saraiki separate tracks):
   native-speaker verification pending.
6. v0.10-03 Gurmukhi/Shahmukhi/Roman script equivalence: native-speaker
   verification pending.
7. v0.10-07 negation in every dialect variant: every-variant native
   corpus pending.
8. v0.10-17 held-out speakers/regions: native speakers pending; memorized
   fixture pass does not claim dialect coverage.

Copy-scalar semantics (v0.4-03) and the remaining STATUS partial list must
be re-checked against CONFORMANCE.tsv at the start of each PR; STATUS.md is
the source of truth over this plan.

## Core gaps (STATUS.md)

- Exports beyond i32->i32; stable symbol naming (replace provisional
  nirmal_fn_N); text view {ptr, i32} ownership.
- Text/aggregate ownership, captures, channels/locks; threaded storage
  beyond atomic-only; --single-core workaround retirement path.
- C-layout struct/ABI; selfhost emitter reborrow parity.

## Stability, diagnostics, fuzzing

- Semver + changelog + deprecation policy: owner approval required before
  publishing what "stable" promises.
- Diagnostics: stable codes E001-E110 exist; span/caret everywhere
  including checker; Punjabi hints; negative-test corpus per code.
- Fuzzing in CI: parser + checker + emitter; differential Rust-vs-selfhost
  parity maintained for every new feature. Fuzz harness must fail closed
  and report exact corpus/seed counts, never a bare pass claim.

## Sequencing

1. Re-verify partial list against CONFORMANCE.tsv; scope-out decisions
   recorded in STATUS.md first (no silent partials).
2. Core gaps in dependency order: symbol naming/exports, ownership,
   captures/threaded storage, C ABI.
3. Diagnostics corpus, then fuzz CI.
4. Versioning policy last, once the surface it promises is real.
