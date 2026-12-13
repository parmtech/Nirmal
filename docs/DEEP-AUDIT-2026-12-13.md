# Deep audit stabilization — 2026-12-13

Baseline main: eb59e95a4e40870b9c1fd59eb7d23680a7b5a89f. Integration parent: 84e147071dee9d206c5635bdbe687ba039a0dd4d. No main merge or settings change.

## Evidence and changes
- The compiler branch 94cd4f52a1ad4dcf34c82fa5de62b2d1a9a543be passed both test and differential/three-stage bootstrap jobs in Actions run 49046292959. This includes the previous float flag, cross-target and synchronization fixes. The independent shell safety workflow passed GCC and Clang 18 (run 49045049207). The integrated commit still requires its own full CI.
- Stage0 codegen used process-wide atomic FMA/reassociation switches. A mutex around selected tests did not isolate other callers. Pass immutable CodegenOptions into every lowering instance; CLI uses explicit options. Legacy setters remain thread-local compatibility only; capture once per invocation. Added concurrent regression with controlled ordering and explicit default override.
- Natural Punjabi resolver could ignore an unmatched explicit filename and choose a different singleton context. Both Rust and Nirmal now clarify unknown or punctuation-altered path-like raw tokens. This is a conservative subset guard, not a full pathname parser or comprehensive language understanding; unsupported dotfiles/punctuation may clarify. Rust canonical_call no longer emits any delete/confirmation call representation. Execution capability checks remain separate. Added tests for mismatch, pending confirmation, curly quotes and Shahmukhi question punctuation.
- Docs-only changes previously did not trigger the compiler workflow even though conformance reads docs and STATUS. Include those paths. README and STATUS now distinguish implemented subset from aspirational coverage/self-hosting.
- These new changes are source-reviewed, not locally compiled: current audit container has GCC/Clang/Python, not Rust/Cargo or QEMU. GitHub CI is mandatory. Do not claim the new integrated head passed until exact-commit jobs complete.

## Remaining audit queue
1. Full combined regression: debug/release, native, all QEMU boots, shell safety, differential, stage1/2/3 bootstrap. No test suppression or known-gap hiding.
2. Corpus PR #317: preserve 2,752 rows, 332 unresolved; check exact source/projection, all speech acts and per-variety splits. Rename misleading 2560 fixture, retain non-executable editorial status and independent review. Do not publish unlicensed sources or personal information.
3. Resolver parity: Unicode punctuation/whitespace and tokenization, unknown plain-name requests, speech act/actor, remove vs erase, contextual correction, bounded selfhost buffers. Verify stage0 and selfhost on the same held-out corpus. Do not treat the path guard as comprehensive safety.
4. Audit prototype resource limits and kernel interfaces, real hardware, full ownership/ABI, formatter/LSP, reproducible benchmarks. Update status from verified evidence, not worker claims.
5. Main is unprotected and release remains experimental. Coordinate required-check policy once full CI is green; do not change visibility, delete branches or publish a release without owner direction.
