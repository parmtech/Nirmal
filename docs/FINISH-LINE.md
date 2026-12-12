# Compiler finish line (2026-12-12, N1)

1. Cross-module generics: DONE, merged PR #223 (`843afd9`),
   conformance v0.5-25 covered.
2. Conformance: 127 covered / 6 partial / 2 deferred of 135.
   Partial: v0.6-20 (real device MMIO pending), v0.7-12
   (kernel lock/interrupt, N3), v0.7-20 (kernel debug/release
   emulator, N3), v0.10-07 (negation every dialect, native
   corpus pending). Deferred: v0.10-01/02/03/17 (per-boli
   native-speaker verification). No row claimed covered
   without proof.
3. Differential known gaps: 0. 419 cases, mismatch 0
   (E92 fixture gaps + E93 typed storage, PR #227 merged,
   PR #231 merged).
4. Per-boli verification: NOT claimed. Ready checklist in
   docs/PER-BOLI-VERIFICATION.md; needs actual native
   speakers per variety.
5. Bootstrap: byte-identical self-emit proof passes
   (source 479,419 B, IR 1,338,034 B, SHA-256 prefix
   52821633). Emitter is the self-hosted compiler subset;
   whole-compiler framing stays honest in SELF-HOSTING.md.
6. Stable release: preparatory faisla B (preview tayyari,
   N4 docs/RELEASE.md) choose kitta gaya hai owner
   auto-approve naal; release PUBLISH NAHI bina owner di
   alag approval. Current state experimental, no stable
   release claimed.
