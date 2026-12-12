# Nirmal (ਨਿਰਮਲ) — Core specification and engineering blueprint v0.1
Status: historical proposal (v0.1). **Reality hun badal gayi hai:** Rust compiler, LLVM IR, native ELF, QEMU kernel te Apache-2.0 license ban chuke ne; Gurmukhi digits chalde ne. Sach layi [STATUS.md](../STATUS.md) te `CONFORMANCE.tsv` (57 covered / 4 partial / 69 deferred, 130 cases) parho. Eh file design history hai, current state nahi. Scope: a general-purpose native programming language spanning freestanding kernels, drivers, operating systems, embedded firmware, CLI, desktop/mobile applications, servers, scientific computing and libraries.

## Principles
Gurmukhi-first source; precise deterministic grammar; offline compiler and tooling; no mandatory AI or garbage collector; no mandatory OS or runtime for freestanding targets. Optional natural Punjabi command interface is separate from the compiler and must resolve ambiguity before execution. Native performance and memory safety are measurable goals, not established claims.

## Owner focus (2026-12-12) — power, speed, memory, reliability

**Ghatt resources, wadh results.** Har hisse vich chaar gallan ikko vaar: fast, reliable, secure, safe. Ghatt memory/CPU/binary size vich wadh kam hi asal jeet hai; speed layi safety, ya safety layi speed be-wajah ghatana manzoor nahi — static proof naal dono vadhao.

**Sirf limitation hardware di hai, baki koi nahi.** Nirmal apni koi hadd nahi lavegi — jo hardware kar sakda hai, Nirmal us nu karan deve; jo rok hai oh ya hardware di hai ya safety/proof di, software di banayi rok bug hai.

Total focus eh hai: **fast acting, memory-rich/efficient, powerful,
reliable — machine/hardware level te C/Rust/Zig wargi power te performance.**
Matlab: native machine code, koi interpreter/GC/AI runtime raste vich nahi;
memory te pura control (ownership, explicit layout, zero-cost abstraction —
jo vartya nahi, ohda kharcha nahi); hardware naal seedhi gall (MMIO, DMA,
interrupts, atomics) safe boundary de andar; te reliability pehla darja —
deterministic behaviour, trap/Result naal saaf galti, test bina claim nahi.
Eh focus har design faisle da test hai: je koi feature speed, memory ya
reliability ghatave bina waddi wajah de, oh feature rukega. Par sach eh vi
hai: power/performance da **claim sirf benchmark number naal** hovega —
ikko algorithm, ikko hardware, C/Rust/Zig/Nirmal, runtime + memory +
binary size + compile time. Bina number de "fast hai" kehna banned hai.

## Source and semantics
UTF-8 source, NFC normalization, documented Unicode identifier rules and diagnostics for confusable or invisible characters. Gurmukhi keywords; ASCII operators; Gurmukhi digits hun numeric literals vich chalde ne (mixed-script literal reject hunda hai). Static typing; explicit integer widths, signedness, floats, booleans, arrays, slices, strings, structs, tagged unions, generics, modules, functions and exhaustive pattern matching. Specify evaluation order, overflow, alignment, initialization, aliasing and concurrency semantics. Illustrative syntax only: `ਕੰਮ ਜੋੜ(ਅ: ਪੂਰਨ੩੨, ਬ: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਅ + ਬ; }`. Final grammar and keyword choices require review.

## Memory and hardware
Evaluate ownership and borrowing for safe code; explicit unsafe boundary for raw pointers, inline assembly, MMIO, interrupts, DMA and FFI. Specify allocation, lifetimes, atomics, data races, volatile operations and target memory models. Freestanding builds must not implicitly allocate, unwind, or rely on hosted services. Support C ABI interoperability, explicit layout and linker scripts. Kernel hardware access depends on CPU privilege and platform, not the source language.

## Compiler
Source -> lexer -> parser/AST -> semantic/type checks -> typed IR -> optimization -> target code generation -> object/linking -> executable or firmware image. Propose LLVM as initial backend, with alternative/custom backend evaluated later. Target x86-64 and AArch64 first, then RISC-V and other targets. Define target ABI, executable formats, debug information, cross-compilation and reproducible builds. Bootstrap with an existing implementation language, then evaluate self-hosting.

## Libraries and tooling
Layered core (no OS), allocation, hosted standard library; filesystem, networking, concurrency, Unicode, testing, package manager, formatter, debugger integration, editor/LSP, documentation generator. Platform bindings for applications; UI and OS frameworks are separate projects. Compatibility and package security policies required.

## Operating system track
Freestanding hello/serial output, boot protocol, memory management, interrupts, scheduler, syscall ABI, driver model, storage, networking, userspace isolation, security and application APIs. Test first in an emulator, then supported hardware. Nirmal language and OS are separate deliverables.

## Milestones and acceptance
M0 grammar, type system, safety model and threat model RFCs; M1 minimal compiler and arithmetic/control-flow tests; M2 functions/modules/FFI and native executable; M3 freestanding object and bootable kernel demonstration; M4 memory safety, concurrency, libraries and tooling; M5 hosted applications and cross-platform support; M6 compatibility, self-hosting and production readiness gates. Use conformance tests, fuzzing, differential testing, sanitizers where applicable, reproducible builds, emulator and hardware tests. Benchmark equivalent workloads against optimized C/Rust/Zig using same hardware, algorithms and comparable build settings; report runtime, memory, binary size and compile time. No performance guarantees before measurement.

## Governance
Public specification and research; use RFCs and versioned compatibility rules. License: Apache-2.0 (decided; see `LICENSE`). No credentials, private business code or unrelated proprietary materials. Repository phase hun implementation hai (compiler + kernel experiment); eh v0.1 line sirf history hai.
