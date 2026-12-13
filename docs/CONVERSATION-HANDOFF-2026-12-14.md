# Nirmal — conversation handoff and compiler completion brief
Date: 2026-12-14 (Australia/Sydney)
Status: planning/handoff; not a claim of completed implementation.

## Product direction
Build Nirmal as a Gurmukhi-first systems programming language capable of building a reliable, memory-efficient, high-performance kernel. Punjabi language and script support must not be confused with compiler safety or performance. Support dialect-aware linguistic tooling separately from executable language semantics.

## Historical dictionary work (reported in conversation; independently revalidate artifacts)
- NPUD v0.4: 341 editorial senses, bilingual glosses, 1,226 indexed lookup keys; PR #380 reportedly merged.
- v0.5: source-aware staging/import, rights evidence, quarantine; PR #381 reportedly merged.
- v0.6: six Wikidata lexemes pilot; PR #382 reportedly merged.
- v0.7: 200 lexemes; PR #383 reportedly merged.
- v0.8: cumulative 600 lexemes, 1,503 senses, 13,033 form records, 8,692 external lookup keys; PR #384 reportedly merged.
- v0.9: dated Wikidata lexeme dump, reportedly 3,780 Punjabi lexemes, 8,320 senses, 57,269 forms; PR #385 reportedly merged. Maintain raw evidence, revision IDs, hashes, licensing, and separation from executable command resolver.
- Do not equate editorial draft meanings or unreviewed external lexemes with approved vocabulary.

## Compiler state and caveats
Conversation reports Nirmal-written lexer/parser/checker/LLVM IR emitter, multi-stage bootstrap, Nirmal-written CLI prototype, and Linux native builds using LLVM/Clang plus a platform support shim. PR #386 was reported merged. PR #387 (three-generation self-rebuild) was observed OPEN and DRAFT on 2026-12-14; do not mark merged without verifying.
A Nirmal-authored compiler is not the same as a fully independent toolchain: LLVM, linker, host runtime/shims, OS and platform objects may remain dependencies. Claims of 100% self-hosting, production readiness, or top-world performance require evidence.

## Immediate priority: complete reliable Nirmal compiler
1. Audit main, PR #387, branch diffs, workflows and artifacts. Record exact commit, checks, coverage, known gaps. Do not overwrite concurrent work.
2. Implement Nirmal-owned compiler CLI with `check`, `emit-ir`, `emit-obj`, `build`, deterministic options, useful diagnostics, safe path handling, atomic output and no partial artifacts.
3. Ensure semantic checking traverses all function bodies, including unused functions. Enforce ownership/borrowing, aliasing, bounds, shared-storage and unsafe/FFI rules. Negative tests must fail predictably.
4. Close feature parity gaps between bootstrap compiler and self-hosted compiler; remove fixed compiler limits using bounded dynamic memory; preserve deterministic compilation and Unicode correctness.
5. Gradually replace C/POSIX host shims with Nirmal implementations where technically feasible; document unavoidable external ABI/OS/LLVM/linker dependencies.
6. Verify stage 1 -> stage 2 -> stage 3 self-rebuilds with byte-identical normalized IR or reproducible binaries, and explicitly test post-bootstrap builds without invoking Rust.
7. Build a test matrix: unit, parser/type negative, fuzz/property, differential vs reference, sanitizers, kernel QEMU boot, Linux x86-64, arm64, cross-compilation and Windows/macOS when supported. Report actual supported targets, not aspirational ones.
8. Benchmark compiler throughput, peak RSS, binary size, runtime latency, cold boot and kernel stability against pinned C/Clang, Rust, Zig configurations on identical hardware and workloads. Avoid unsupported 'world's fastest' claims.
9. Use staged PRs with CI gating, code review, reproducible release artifacts and rollback instructions. Merge only after checks pass; keep source data licensing separate from Apache-licensed application code.

## Kernel goals
Prioritize memory safety where possible, minimal trusted computing base, deterministic boot, robust interrupt/memory/scheduler handling, isolation, observability, fault recovery and hardware compatibility. Treat 'fastest, most stable, least resources' as measurable goals with trade-offs, not guaranteed outcomes.

## Final instruction for next agent
Continue in parmtech/Nirmal without interrupting other workers. Read this handoff, inspect main and open PRs first. Focus on making the compiler functionally complete and genuinely Nirmal-authored while retaining LLVM/Clang as a temporary backend. Implement one verifiable milestone at a time, run CI and native/kernel tests, preserve safety and provenance, and report commit/PR links, test evidence, limitations and next steps. Do not claim a feature or merge succeeded without observing the GitHub result.
