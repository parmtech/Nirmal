# P0 compiler CI stabilization (2026-12-13)

Baseline: eb59e95a4e40870b9c1fd59eb7d23680a7b5a89f. Separate from the kernel-confirmation PR #370.

## Synchronization fixture
GitHub run 49044112682 / job 150857226414 shows sync-mp.nirmal at -O3 returned 1 instead of 42. Exit 1 is reached only when the fixture exhausts 10,000,000 poll iterations, which do not represent a wall-clock or scheduling guarantee. An analogous C11 probe with a deliberately delayed producer reproduced bounded=1 and harness-bounded=42 using both GCC and Clang. This is evidence of a test-design problem, not proof of Nirmal codegen correctness. Remove the iteration cap, preserve acquire/release, the payload assertion, the join and the final 42. The existing native harness kills a timed-out fixture after five seconds; a missing publication still fails. Do not run the fixture directly without a timeout.

## Architecture
Raw Clang 17 locally emitted an AArch64 ELF object for a minimal x86_intrcc IRQ function. The GitHub Clang 18 differential has the same class of acceptance. The shipping stage0 is x86-64 only. Explicitly guard the experimental cross-object probe against x86 IRQ, register reads, x86 intrinsics and inline assembly. Positive portable probes still require the correct target ELF machine, and negative fixtures require a native x86-64 object, the expected guard reason, CLI refusal and no cross output. No known gaps or test skips. The guard is a conservative emitted-IR probe helper, NOT a general LLVM IR security parser or cross-platform support claim.

## Verification
Local: target guard 4 unittest methods passed (including both targets and all five disallowed constructs); C11 schedule analogue passed twice. Full Nirmal compiler, differential, native and QEMU tests must run in GitHub Actions. No Rust/Cargo toolchain or QEMU in this local audit environment. Do not merge on local analogue results alone.
