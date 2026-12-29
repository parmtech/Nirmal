# Nirmal Forward Blueprint v1 — frozen execution plan

**Baseline:** main commit [66868601f27ae83f43ff93003f54b188b2ca5b6a](https://github.com/parmtech/Nirmal/commit/66868601f27ae83f43ff93003f54b188b2ca5b6a).
**Goal:** a practical, dependable general-purpose systems language with a
rich ecosystem comparable in capability to the tasks people use C and Rust for,
and eventually a usable operating system authored in Nirmal. This is a target,
not a current claim of parity, performance superiority, production readiness,
or full self-hosting. Neither C nor Rust syntax compatibility is implied.

## Binding worker protocol

1. Read [repo rules](../../AGENTS.md), [contributing](../../CONTRIBUTING.md),
   [status](../../STATUS.md) and [conformance](../CONFORMANCE.tsv). Preserve
   previous specs and blueprints as historical records. Treat STATUS and
   CONFORMANCE as the live record of demonstrated capability, not this plan.
2. This version and every milestone ID, dependency, scope, and acceptance test
   are immutable once adopted. Never cross off a milestone in this file.
   Any change needs a numbered successor proposal, explicit owner approval,
   a diff and rationale, mapping of old to new IDs, and re-evaluation of
   affected evidence. Retain this version and original records forever.
3. Select one ready milestone (or one small acceptance slice of it). Check
   its dependencies and active work first. Announce ownership via a new
   progress entry and isolate the branch/worktree. No unapproved overlap,
   unrelated refactor, silent scope expansion, or force-push. Every PR
   references its milestone, evidence record, exact baseline and tests.
4. Follow dependency order. Parallelize only independent ready slices.
   A dependency is satisfied only by verified completion at a compatible
   revision, not by its presence in a branch, checklist or old green run.
   If a discovered dependency is missing, block and record it; don't rewrite
   this version. Bugs impacting earlier accepted evidence reopen the
   affected milestone via a new record and invalidate dependent claims.
5. Before handoff, compare against current main, run targeted positive,
   negative, regression and applicable full gates; attach commands, versions,
   exact tested SHA(s), exit statuses and artifacts. Reconcile main changes;
   merge only when the tested final candidate and all required gates agree.
   Re-run tests affected by merge. Routine authorized repository reads,
   standard GitHub operations and existing authorized CI may proceed within
   their scope and budget. No payment, new external service or cloud instance,
   hardware flash, invasive setup or paid CI without separate approval.
   Do not reinterpret an unavailable test as passed. Observe repo
   release/authorization rules even when doing a review.
6. Record work only through the [progress ledger](progress/README.md).
   Independent reviewer confirms evidence before a COMPLETE claim.
   Any failing, skipped, blocked, stale or unavailable gate remains visible.
   Complete means all milestone criteria passed, evidence reviewed, exact
   resulting source integrated and no unresolved scope blocker. Owner approval
   is a separate gate where specified, never inferred from completion.
7. Formal programming grammar, natural Punjabi interpretation and kernel/OS
   remain separate. Natural speech cannot bypass permission or execute
   ambiguous/destructive commands. Never weaken memory safety or access
   control to hit a benchmark. Do not change the language solely for OS
   hardware support; make an explicit reviewed feature decision.

## Evidence at the baseline (not later progress)

- [STATUS](../../STATUS.md), [conformance](../CONFORMANCE.tsv), and the
  [prototype](../PROTOTYPE.md) record the existing compiler. The Muse-base
  [compiler workflow](https://github.com/parmtech/Nirmal/actions/runs/50496210986)
  tested commit bae86fa9ba90e8246074382ebc56c8d79d78b2af; it is not evidence
  for changes after that commit. The independent fixes and tests are recorded
  in baseline history; exact-head reproducibility is the first milestone.
- Existing Rust stage0 and Nirmal emitter/native subset, module checker,
  typed LLVM code generation, C layout/ABI subset, bounded ownership,
  collection, concurrency and hosted-I/O slices form the base. The
  [bootstrap proof](../BOOTSTRAP-PROOF.md) and [self-hosting notes](../SELF-HOSTING.md)
  are subset proofs, not a complete independent compiler or toolchain.
- [Core](../CORE-LIB.md), [alloc](../ALLOC-LIB.md), [std](../STD-LIB.md),
  [net](../NET-LIB.md), [package](../PACKAGE.md) and [tooling](../TOOLING.md)
  document existing pieces. TCP loopback is not Internet support; offline
  local dependencies are not a public package ecosystem; limited collections
  and captures are not general Rust ownership/concurrency. The formatter
  is not a full AST printer and LSP is not a complete IDE.
- [Kernel](../../kernel/README.md) contains Nirmal plus C and assembly and
  emulator proof. [Hardware targets](../../kernel/HARDWARE-TARGETS.md)
  outline distinct physical targets. Real device MMIO, hardware breadth,
  a full installed OS, and the removal of C dependencies are not proven.
- Native speaker evidence and physical MMIO are open in CONFORMANCE; do not
  count these as covered based on artificial fixtures or QEMU.
- [Stability](../STABILITY.md) is published policy, not a stable release.
  Historical [finish line](../FINISH-LINE.md), [phase 2](../PHASE2-PLAN.md)
  and [prototype roadmap](../PROTOTYPE-ROADMAP-v0.8.md) are retained unchanged.
  Keep the conformance score only in STATUS, as required by CONTRIBUTING.

## Required common verification

The checks below are cumulative. Record reason and owner-approved exception if a
gate is not applicable; do not silently waive a gate. A milestone with a mandatory
gate unavailable is BLOCKED, not COMPLETE.

- **G1 compiler:** offline locked debug/release test suite; native O0/O2 (O3
  when supported), positive/negative cases, stage0 vs selfhost differential,
  bootstrap proof and exact target-specific executable behavior; no unexpected
  lexer/parser/type/ownership/diagnostic failure. Run affected hosted safety,
  shell confirmation and fuzz tests. Capture deterministic seeds and counts.
- **G2 systems:** real link/run for supported host/target ABI, valid and invalid
  fixture behavior, allocation failure and resource cleanup. Run sanitizer or
  appropriate dynamic/race checks in testable code and disclose blind spots.
- **G3 OS:** blank disposable guest install/boot test, both debug/release
  compiler paths, QEMU smoke and specific driver/failure tests where applicable.
  Hardware is a separate gate: record board/CPU/storage/NIC/firmware, image hash,
  logs and physical outcome. No destructive test on a real disk.
- **G4 security:** deny by default, unsafe boundary documented and reviewed,
  threat model, malformed/untrusted input and privilege tests, no secrets in
  logs/artifacts, dependency/license review. Never use production services or
  data for tests without authority.
- **G5 performance:** follow [performance protocol](../PERFORMANCE.md). Fair
  identical algorithms/datasets and target/flags against C/Rust/Zig when
  relevant; correctness first; isolated representative hardware, warmups,
  at least 10 measured runs, median/p95, variance, compile latency, peak memory,
  binary size and power if measurable. Store raw data and versions. For
  regression thresholds compare same-target accepted baseline, investigate
  >10% median slowdown or >15% peak-memory growth, document disposition;
  no universal speed claim from microbenchmarks.
- **G6 release:** reproducible versioned artifacts, hashes/source mapping,
  clean install/upgrade/rollback, security and license checks, docs and
  changelog, conformance evidence; independent review and explicit owner
  authorization before publication or stable-version declaration.
- **G7 linguistic:** rights/consent, separate variety/script labels, held-out
  native speakers, no test leakage, negative/ambiguity/destructive-confirmation
  checks and honest scope. No universal understanding claim from a fixture.

## Fixed dependency-ordered milestones

Each row is an independently reviewable target; split work into smaller PRs and
log individual slices under the same ID. IDs are permanent, not version numbers.
Dependencies are direct prerequisites (transitive prerequisites apply too).
A named operating-system feature must be implemented in Nirmal except documented
minimal hardware glue until retirement milestone NIR-OS-12; C/assembly prototypes
must never be mislabeled pure Nirmal.

### Foundation and language core

| ID | Requires | Scope and measurable exit criteria |
|---|---|---|
| NIR-BASE-01 | none | Pin exact main snapshot, toolchains, target matrix, workflow evidence and known gaps. Re-run G1 locally on pinned source; list failures/skips explicitly, archive hashes and logs. |
| NIR-BASE-02 | NIR-BASE-01 | Stable compiler test harness: unique scratch directories, deterministic test isolation, explicit timeout and fail-closed checks. Run concurrent copies without collisions, inject failure and verify nonzero exit; G1. |
| NIR-CORE-01 | NIR-BASE-02 | Specify syntax, tokens, numeric/overflow/conversion, Unicode and source-span rules including diagnostics; fixtures for every documented rule and malformed boundary, stage0 and selfhost parity. |
| NIR-CORE-02 | NIR-CORE-01 | Complete type/aggregate/generic semantics: nested structs/enums, generic substitution, inference constraints and layout; matrix of valid/invalid monomorphization, cycles, recursion limits and identity; G1. |
| NIR-CORE-03 | NIR-CORE-02 | General ownership, moves, deterministic drop, partial moves and initialization; exercise each branch, nested/droppable generics, early exits and allocation failures; exactly-once destructor + leak/double-free negatives. |
| NIR-CORE-04 | NIR-CORE-03 | Borrow and lifetime model with reborrow, alias, return/escaping references, mutation, slices; publish explicit soundness limits, accept valid nonoverlap, reject dangling/duplicate mutable borrows, run negative corpus. |
| NIR-CORE-05 | NIR-CORE-04 | Unsafe boundaries, pointer provenance/alignment and raw memory, checked casts and explicit traps; unaligned/OOB/null/use-after-free and integer-boundary fixtures; no safe path crosses unsafe contract. |
| NIR-CORE-06 | NIR-CORE-04 | Generic abstractions/interfaces, trait-like constraints, coherence, compile-time constant evaluation and module visibility/import graph; series of valid implementations and incompatible/orphan/cycle/overflow rejects. |
| NIR-CORE-07 | NIR-CORE-03, NIR-CORE-06 | First-class callbacks, owned/borrowed closures and captures (not fixed small capture lists), type erasure or static dispatch specified; test zero/multiple/nested captures, escaping lifetime rejection, panic/error cleanup and parity. |
| NIR-CORE-08 | NIR-CORE-05, NIR-CORE-07 | Concurrency memory model, atomics ordering, safe transfer/shared ownership, synchronization/interrupt contracts; message passing, contention, cancellation, memory-order litmus tests, race and deadlock negatives; G1/G2. |
| NIR-CORE-09 | NIR-CORE-05, NIR-CORE-08 | Error/result/optional propagation, generics and pattern exhaustiveness, panic/trap policy; recoverable vs fatal errors observable, no leaks across all tested unwind/abort paths, documented limitations. |

### Code generation, architecture and bootstrap

| ID | Requires | Scope and measurable exit criteria |
|---|---|---|
| NIR-CODE-01 | NIR-CORE-05 | Stable IR, x86-64 SysV calling convention and layout; scalar/aggregate/float/vector as specified, stack alignment, variadic/extern boundaries, callbacks, linker symbol collisions; C differential with matching ABI and invalid shape failures. |
| NIR-CODE-02 | NIR-CODE-01 | x86-64 emitter/backend parity for complete supported core: differential output/exit, traps and rejection at O0/O2/O3; include stage1 native path and independent assembler/linker fixtures. |
| NIR-CODE-03 | NIR-CODE-01 | Target abstraction, explicit data layout and encodings, reproducible object/link/debug metadata; unsupported target/ABI mismatch rejects; cross-build matrix and real host run. |
| NIR-CODE-04 | NIR-CODE-03 | AArch64 Linux AAPCS64 and freestanding little-endian support; ELF machine code, ABI differential with C, atomics and trap tests in emulation plus physical ARM64 board before declaring native support. |
| NIR-CODE-05 | NIR-CODE-03 | RISC-V RV64GC Linux/freestanding and documented ABI; cross-build, emulator run, C interoperability, atomics/trap tests; physical target evidence separate. |
| NIR-CODE-06 | NIR-CODE-03 | Windows x64 PE/COFF and Windows ABI; cross/object validation, native Windows host run, DLL import/export, path/process tests, debugger stack metadata; macOS ARM64 and later target contracts separately in NIR-CODE-07. |
| NIR-CODE-07 | NIR-CODE-04, NIR-CODE-03 | macOS ARM64 Mach-O and platform ABI; native Mac test, dynamic library calls, correct platform linking and diagnostics. Optional x86-64 macOS only with separate accepted evidence; no implied iOS/Android support. |
| NIR-BOOT-01 | NIR-CORE-09, NIR-CODE-02 | Full formal lexer/parser/checker, including modules/generics/ownership/diagnostics, in Nirmal. Rust fallback clearly identified; run same positive/negative corpus and exact error classes. |
| NIR-BOOT-02 | NIR-BOOT-01 | Complete compiler driver/emitter, optimization, build/link and artifact path in Nirmal. Feature inventory shows no silent stage0 fallback; test all declared command surfaces and target paths. |
| NIR-BOOT-03 | NIR-BOOT-02 | Stage0 -> stage1 -> stage2 -> stage3 reproducible bootstrap on clean host; compare binaries or explicitly normalized canonical IR/artifacts, full differential; record dependency/CC/linker inventory and no Rust compiler on stage2->3 path. |
| NIR-BOOT-04 | NIR-BOOT-03, NIR-CODE-04, NIR-CODE-05 | Multiarch clean self-host/cross-host builds with reproducibility and signed manifest. Host-tool trust remains documented; Nirmal-native assembler/linker replacements only after separate verified parity, not assumed from compiler self-hosting. |

### Runtime, libraries and ecosystem

| ID | Requires | Scope and measurable exit criteria |
|---|---|---|
| NIR-LIB-01 | NIR-CORE-05 | Freestanding core: target integers, bit ops, align, option/result, slices, UTF-8/text and math primitives; no accidental allocator/host symbols in freestanding object, boundary/reference tests. |
| NIR-LIB-02 | NIR-LIB-01, NIR-CORE-03 | Allocator API, arenas and ownership-aware heap, checked capacity and failure; alloc/free/realloc alignment, fragmentation/OOM, exactly-once drop, sanitizer and fault-injection tests. Separate hosted/freestanding allocators. |
| NIR-LIB-03 | NIR-LIB-02, NIR-CORE-06 | Generic Vec/list/map/set/deque, iterators, owned strings and entry ownership; data/rehash/collision/delete/resizing, drop, OOM and randomized reference differential. |
| NIR-LIB-04 | NIR-LIB-01, NIR-CORE-08 | Threads, mutex/rwlock, channels, atomics, task lifetime and bounded queues; shutdown/timeouts/contention/stress/interrupt restrictions, sanitizer/race harness and documented memory model. |
| NIR-LIB-05 | NIR-LIB-03, NIR-CODE-01 | Hosted fs/path, buffered I/O, process/argv/env, clocks, randomness; binary/text, empty argv, errors/permissions, cancellation and Unicode paths. Secure random distinct from deterministic PRNG, no implicit shell. |
| NIR-LIB-06 | NIR-LIB-05, NIR-LIB-04 | TCP/UDP/IPv4/IPv6, DNS, sockets, timeouts/nonblocking and cancellation; local isolated multi-host test, malformed address and lifecycle/race tests, no live endpoint required. |
| NIR-LIB-07 | NIR-LIB-06 | Secure networking through reviewed cryptographic/TLS implementation or auditable licensed library; known-answer, invalid cert/hostname, downgrade, malformed handshake, entropy and secret lifetime tests. Never invent cryptography. |
| NIR-LIB-08 | NIR-LIB-03, NIR-LIB-05 | JSON, CBOR, bytes/endian, text encodings, streams, compression with explicit limits; roundtrip/reference vectors, malformed/oversized/decompression-bomb tests. |
| NIR-LIB-09 | NIR-LIB-04, NIR-LIB-06 | Async I/O/task runtime or documented equivalent: bounded queues, timers, cancellation, backpressure, wakeups; deterministic simulated and stress tests, clean shutdown. |
| NIR-LIB-10 | NIR-LIB-07, NIR-LIB-08, NIR-LIB-09 | HTTP clients/servers with protocol limits, routing, streaming and safe pooling; local interoperability, error/timeouts, request-smuggling and resource exhaustion tests; databases via licensed client/FFI with transaction/error tests. |
| NIR-TOOL-01 | NIR-CORE-01 | Formatter, parser-backed semantic preservation, idempotence and exact literal/comment fidelity; corpus/fuzz incl malformed code; no unintended rewriting in check mode, safe atomic writes. |
| NIR-TOOL-02 | NIR-CORE-06, NIR-TOOL-01 | LSP indexing across packages, rename/refactor, go-to, hover, completion, diagnostics, incremental updates; editor interoperability and Unicode/path-boundary tests. |
| NIR-TOOL-03 | NIR-LIB-08, NIR-CORE-06 | Versioned manifest/lock, workspace, dependency graph, test/build/incremental cache; offline repeat builds hash-match, conflict/cycle/tamper/stale locks fail, incremental output equals clean output. |
| NIR-TOOL-04 | NIR-TOOL-03, NIR-LIB-07 | Package signing and opt-in registry/index with reproducible publishing, license metadata, immutable versions, pinning and offline mirror; local fake-registry tamper/revocation/auth tests before any approved public rollout. |
| NIR-TOOL-05 | NIR-CODE-03, NIR-TOOL-03 | Debugger/profiler, symbol/source maps, stack trace and coverage/test/benchmark runners; native step/breakpoint, source mapping and sample accuracy tests; correct optimized builds. |
| NIR-TOOL-06 | NIR-TOOL-04, NIR-TOOL-05, NIR-LIB-10 | Publish documented example ecosystem across CLI, networking, serialization, native library/FFI, concurrent app and database client; independent clean install and run for every claimed host; G4/G6. |

### Native operating system

| ID | Requires | Scope and measurable exit criteria |
|---|---|---|
| NIR-OS-01 | NIR-CODE-02, NIR-LIB-01 | Document boot ABI, memory map and minimal freestanding runtime, early serial console and panic handler; reproducible x86-64 QEMU UEFI/boot, invalid memory map and boot failure tests. Inventory every non-Nirmal component. |
| NIR-OS-02 | NIR-OS-01, NIR-LIB-02 | Physical/virtual page allocation, paging, permissions, userspace isolation, heap; page fault isolation, invalid mapping, exhaustion/recovery, guard pages and leak tests; G3/G4. |
| NIR-OS-03 | NIR-OS-02, NIR-CORE-08 | Interrupt/timer, scheduler, timekeeping and SMP; context switch correctness, bounded critical paths, race/interrupt tests, stress repeated boot/scheduling and perf baseline. |
| NIR-OS-04 | NIR-OS-03 | Process loader, user/kernel ABI, credentials and typed IPC/handles; malformed ELF rejection, invalid syscalls, access denial, clean task exit and resource reclamation; no host-level privileges. |
| NIR-OS-05 | NIR-OS-04 | Driver model, bus enumeration, MMIO/DMA isolation and resource lifetime; serial, timer, virtual block/NIC drivers with failure injection; physical approved-device MMIO gate for the open conformance row. |
| NIR-OS-06 | NIR-OS-05 | Block stack, virtual FS, persistent filesystem, buffered I/O, journaling/recovery; blank disk install, interrupted write/power-loss simulation, corruption protection, reboot data persistence and permission tests. |
| NIR-OS-07 | NIR-OS-05, NIR-LIB-06 | NIC, Ethernet, ARP, IPv4/IPv6, ICMP, TCP/UDP, DNS/DHCP and socket API; isolated virtual peer + approved physical NIC, packet loss/reorder/malformed and firewall-denial tests, no external network claim until verified. |
| NIR-OS-08 | NIR-OS-06, NIR-OS-07, NIR-LIB-07 | OS accounts/capabilities, secure boot/update chain, entropy, key storage, authenticated remote administration, logging/audit, sandbox/service permissions; threat model, negative tests and independent security review; documented unimplemented controls. |
| NIR-OS-09 | NIR-OS-08, NIR-TOOL-03 | Init/service manager, shell, file utilities, installer/package manager and recovery; blank guest install, detach installation media, reboot, service start/stop/restart, backup restore and failed update rollback. |
| NIR-OS-10 | NIR-OS-09 | Practical desktop slice: framebuffer/display, input, window compositor, GUI toolkit, terminal/file manager and accessible controls. Automated and actual device tests for resize, focus, text/input and session recovery; approved physical display/input support. |
| NIR-OS-11 | NIR-OS-09, NIR-TOOL-06 | Practical server slice: multiuser remote access, process/resource limits, network/storage/service and app lifecycle, TLS-hosted example; two isolated client sessions, load, recovery and security tests. Hosting panel integration separate app boundary, no implied Linux/Windows binary compatibility. |
| NIR-OS-12 | NIR-OS-10, NIR-OS-11, NIR-BOOT-04 | Retire prototype C and required external runtime pieces one by one via test-equivalent Nirmal ports; source/dependency inventory and symbol/link audit proves OS core/services built from Nirmal; minimal unavoidable ISA/firmware glue documented, counted and reviewed. Do not claim literal 100% Nirmal if any remains. |
| NIR-OS-13 | NIR-OS-12, NIR-CODE-04, NIR-CODE-05 | ARM64 and RV64 portability: cross-build, emulated boot/install plus supported approved physical boards, storage/network/interrupt tests, power/reboot/recovery. Support list distinguishes emulated, experimental and native verified targets. |

### Dialect, performance and finish gates

| ID | Requires | Scope and measurable exit criteria |
|---|---|---|
| NIR-BOLI-01 | NIR-BASE-02 | Independent natural Punjabi track; rights-cleared native speaker dataset across varieties/scripts, separate annotation and held-out identities; publish provenance and per-variety counts, no PII; G7. |
| NIR-BOLI-02 | NIR-BOLI-01 | Typed intent and referent normalization, original text retention, negation/ambiguity/permission; held-out acceptance thresholds predefined per variety, zero unauthorized destructive actions in safety corpus, independent native evaluation and open conformance evidence. |
| NIR-BOLI-03 | NIR-BOLI-02 | Offline natural-language front end to formal Nirmal with structured preview, explicit authorization and safe cancellation; no arbitrary command execution; integration tests with fake actions, actual native evaluation separate. |
| NIR-QA-01 | NIR-BASE-02, NIR-CORE-01 | Fuzz lexer/parser/checker/emitter/formatter and package parser; seed corpus and limits, sanitize applicable bridge code, deterministic crash minimization and permanent regression fixtures; exact logs. |
| NIR-QA-02 | NIR-CORE-09, NIR-BOOT-03, NIR-QA-01 | Formal-language correctness/safety audit, no unresolved critical/high issues within supported scope, full negative and differential suite, memory/error model review; limitations disclosed. |
| NIR-PERF-01 | NIR-LIB-03, NIR-CODE-02 | Compiler/runtime/collections benchmarks with correctness-matched C/Rust/Zig and G5. Record baseline by target, representative allocations/strings/I/O, no unsupported claims. |
| NIR-PERF-02 | NIR-OS-11, NIR-PERF-01 | OS boot time, scheduler, latency, storage/network throughput, memory and power; same-hardware workload baseline including Linux where appropriate; G5 with correctness/isolation and stability; investigate threshold breaches before acceptance. |
| NIR-REL-01 | NIR-TOOL-06, NIR-QA-02, NIR-BOOT-04, NIR-CODE-06, NIR-CODE-07 | Language release candidate: comprehensive formal reference, tutorial, Punjabi diagnostics, stdlib docs/API examples and migration guide; reproducible release artifacts and fresh installs on each claimed platform; G6 and owner's stable declaration required separately. |
| NIR-REL-02 | NIR-OS-13, NIR-PERF-02, NIR-REL-01 | OS release candidate: documented target support, installer/rollback/backup, long-duration stability, vulnerability response and update policy; independent physical install and approved security review; no commercial-production claim or publication without owner approval. |
| NIR-REL-03 | NIR-REL-02, NIR-BOLI-03 | Final integrated audit of language, library/tools, OS and independent dialect track. Every milestone reconciled with accepted progress logs, exact source/build hashes and conformance outcomes. No unresolved required criteria. Publish supported scope only, with explicit owner sign-off. |

## Definition of practical capability

Language completion is not measured by a code-line count or by features named
in prose. It requires native binaries and libraries built and used through the
actual release toolchain; safe ownership, concurrency, interoperable ABI,
documented toolchain and package ecosystem, reproducible bootstrap, debugging,
network/storage and realistic workloads. OS completion requires installation on
supported hardware, reboot and recovery, actual drivers, security boundaries and
source/dependency inventory. Independent dialect completion is measured separately
on consented held-out evidence. If any evidence is absent, report the missing item
rather than ticking completion. The evidence ledger, not this document, carries
status.
