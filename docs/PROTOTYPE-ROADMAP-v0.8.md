# Nirmal v0.8 — Prototype roadmap
Status: design approved for drafting; implementation and execution pending. Apache-2.0. Builds on v0.1–v0.7.

## Gate A: reference subset
Reconcile existing RFCs; define canonical Unicode tokens, grammar, integer semantics, function signatures and diagnostics. Freeze only the initial subset: signed 32-bit integers, booleans, immutable/mutable locals, arithmetic, comparisons, control flow and functions. Keep ownership, aggregate layout, atomics and target ABI explicitly provisional until their own gates. Maintain a traceability matrix of the 110 previously listed test cases; deduplicate before reporting executed totals.

## Gate B: native compiler prototype
Proposed bootstrap implementation: Rust frontend and LLVM backend, initially targeting x86-64 Linux ELF; validate dependencies and pin versions before implementation. CLI: check, emit IR, emit object, build. Lexer -> parser -> typed AST -> typed IR -> LLVM IR -> verified object -> linker. No interpreter-only result counts as native compilation. Support checked integer arithmetic and traps independent of optimization, deterministic evaluation, UTF-8 diagnostics and an explicit entry wrapper. Positive fixtures return 42 and 15; negative fixtures reject immutable assignment, invalid types and missing returns. Inspect object machine code and run binaries, record exit status and toolchain versions. No AI or network dependency at runtime.

## Gate C: freestanding kernel
Add explicit target ABI, entry symbol, section placement, no implicit allocation or hosted runtime, target-specific volatile I/O and unsafe boundary. Start x86-64 QEMU with documented boot protocol and minimal assembly or existing bootloader shim. Link Nirmal object into kernel, inspect symbols and unresolved dependencies. Boot success means serial output marker NIRMAL_BOOT_OK from a Nirmal routine, not merely bootloader output. Capture emulator log, image hash and repeatability. Validate traps before memory manager work.

## Gate D: parallel OS design
Define boot info contract, physical frame allocator and virtual address ownership, interrupts, timer, scheduler, user/kernel isolation and syscall ABI. First userspace target is a serial shell; filesystem and graphical desktop follow only after isolation tests. Keep hosted language functionality independent of this OS.

## Gate E: comparison and release criteria
Compare equivalent algorithms and safety semantics against optimized C/Rust, same hardware/toolchain settings, measure execution time, compile time, binary size and memory. Publish raw results, repeat counts and caveats. No speed claims until measured. CI builds pinned dependencies, runs positive/negative fixtures and emulator smoke test; distinguish skipped, failed and passed. Document source/compiler versions and licenses. No stable release until conformance, security and reproducibility review.

## Immediate deliverables
1. Consolidated minimal reference and fixture manifest.
2. Compiler repository structure and lexer/parser implementation.
3. Type checker and native object emission.
4. Minimal Nirmal kernel source and boot harness.
5. OS interfaces and memory design in parallel.

This commit contains a roadmap only, not compiler, executable or boot image. Rust, LLVM, Linux ELF and QEMU are proposed implementation choices, not finalized guarantees.
