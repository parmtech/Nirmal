# Nirmal → Tong OS: kernel readiness audit (12 Dec 2026)
Status: independent planning/review document. No compiler, kernel, workflow, or test changes in this branch. Do not merge without review.
Baseline: Nirmal main `a833a9a3bd960ae11441ccac79a85e133c039843`; separate active natural-language work `research/natural-punjabi-01` at `2a73fde28f32a23909ff722ef92ed1a402ea6109`. Tong-OS research baseline `research/hybrid-kernel` `54f34e726199846abb4163cb6ba6d4b7dd2fcdff`.
This is a source review, not a new test run.

## Already implemented and independently checkable
- Compiler in `compiler/src/parser.rs` parses signed 32-bit values, bool, text, unit, functions, conditions, loops and fixed-size i32 module storage. `compiler/src/main.rs` emits LLVM IR/object and links native x86-64 with Clang.
- `kernel/frames.nirmal` implements a primitive physical-frame free-list used in the experimental kernel. `kernel/frames_test.c` includes sparse/full/empty model cases and 100,000 pseudorandom operations, checking allocator counts, invalid releases, and double-release rejection.
- `kernel/memory.c` supplies a C harness for memory mapping, page protections, and boot diagnostics; it does not establish that all memory management is authored in Nirmal.
- `kernel/smoke.sh` has existing QEMU boots and memory/scheduler/process/shell tests. Do not substitute a new 1,000-iteration demo for these stronger existing checks.
- Tong-OS `research/bitmap_ready.h` and `research/bitmap_kernel_test.c` have a 4096-slot C bitmap ready queue with 20,000 mixed operations, suited to a future Nirmal equivalence port.
- `docs/spec/DATA-TYPES-v0.3.md`, `MEMORY-OWNERSHIP-v0.4.md` and `HARDWARE-ABI-v0.6.md` are proposals, not proof of implemented features.
- Natural-Punjabi interpretation is an optional user-space-facing layer, not a mandatory runtime step for compiled programs or boot.

## Highest-priority unmet language contracts
1. Unsigned fixed-width integers (`u8/u16/u32/u64` semantics, Gurmukhi names if desired), bitwise `& | ^ ~ << >>`, shift/overflow rules, and deterministic optimization.
2. C-compatible ABI for scalar and aggregate arguments/results; exact alignment, layout, calling convention, and linker symbol visibility.
3. Arrays/structs/enums/modules/imports and explicit zero-cost representation for kernel data structures.
4. Freestanding compilation with linker sections, no implicit libc, heap, unwinding, or hidden runtime; verified x86-64 boot artifact.
5. Raw pointers, `unsafe` boundaries, MMIO/volatile operations, atomics, fences and interrupt calling conventions. Unsafe must be explicit and contained.
6. Ownership/borrowing/lifetime checks for safe code, initialized storage rules and predictable failure handling; these are substantial engineering projects, not completed by the existing RFC.
7. x86-64 first, AArch64 only after target-specific ABI/boot/tests are documented. No universal hardware-safety or speed claims.

## Ordered implementation gates (each on a separate development branch)
G0: Freeze repeatable existing toolchain + CI results and record exact commit, compiler, QEMU, CPU, test fixtures; keep all current tests green. No changes to active natural-Punjabi branch.
G1: Add unsigned integers and bitwise operations end-to-end (lexer→parser→type checker→LLVM). Tests: min/max, signedness mismatch rejection, shifts at width boundary, constant folding, `-O0/-O2` equivalence, C oracle on same x86-64 target. **Gate:** all new cases pass; no compiler/kernel regression.
G2: Port Tong-OS bitmap ready queue to a freestanding Nirmal module; compare result after each of 20,000 deterministic operations across empty, full, duplicate wake/block and boundary cases; keep C reference. **Gate:** exactly equal state/selection, no OOB, controlled performance measurement.
G3: Add documented structs, arrays, layout and C ABI; compile mixed C/Nirmal freestanding objects. **Gate:** measured field offsets, alignment and call ABI agree with C tests.
G4: Prototype bounded explicit low-level pointer/volatile/atomic primitives behind unsafe with static diagnostics. **Gate:** negative tests reject unsafe operations in safe context, correct codegen/ordering under O0/O2, QEMU boot and fault tests.
G5: Build and validate ownership rules for safe heap/borrowed references. **Gate:** compile-fail tests for use-after-move, overlapping mutable borrows, invalid lifetime, double-free; dynamic stress tests for alloc/free/exhaustion.
G6: Migrate one verified kernel module at a time (frame allocator, scheduler, console, timer, then process/IPC); leave assembly/C bootstrap adapters until equivalent contracts are proven. **Gate:** unchanged boot/output/permissions, repeatable fault-injection, benchmark no statistically unjustified regression.
G7: Integrate with Tong-OS on a dedicated integration branch and run full boot/ISO/scheduler/security matrix. Do not merge prematurely or disrupt the existing research branch.

## Benchmark integrity
- The earlier 32-bit i386 Tong-OS bench is not directly comparable with Nirmal x86-64 output. First make architecture/toolchain/optimization workloads equivalent.
- Functional checksums and deterministic test outputs must agree before timing. Report median, variability, CPU/QEMU settings, binary sizes and memory. Distinguish emulated ticks from real cycles.
- Record failures and security regressions. No blanket assertion that Nirmal beats C/Rust/Zig.

## Work isolation
- This branch changes documentation only; its contents do not alter the other device's compiler, ongoing branch, tests or workflows.
- Owner/workstream can cherry-pick reviewed requirements selectively. Do not automatically merge, rebase, force-push or rerun/cancel the other device's jobs.
