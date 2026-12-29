# Nirmal global use and assurance profiles • proposal 1

**Decision requested at review:** adopt these qualification examples for
the [frozen blueprint](FORWARD-BLUEPRINT-v1.md). All 61 IDs, dependencies,
acceptance rules and prior evidence map one-to-one without change. This
companion adds examples for international deployment and measurable release
decisions. It neither grants support nor reopens any completed item.
If a profile requires new language semantics or a new target, file a numbered
successor proposal before implementation. Keep this snapshot unchanged.
Workers record evidence only in [new events](progress/README.md).

## What a support claim means

Record each cell as **unverified**, **experimental**, **candidate** or
**supported**. The unit is a compiler host × emitted target × ABI × runtime
profile × library version × scenario. A board claim adds board revision,
firmware, device tree and peripheral list. Start all new cells unverified.
Experimental requires reproducible examples. Candidate requires the relevant
v1 gates plus an independent reproduction. Supported requires owner approval,
a named maintainer, documented update window, tested rollback and release
evidence. Reopen affected cells when any assumption changes. Publish failures.

### Execution sequence

1. **BASE-01/02**. Reproduce the x86-64 Linux reference from a clean checkout
   twice, with separate scratch paths. Keep debug and optimized logs, corpus
   versions, complete artifact hashes and failures. Resolve flaky storage
   results before treating this as a release reference.
2. **CORE-01…09, QA-01/02**. Freeze observable behavior before optimizing.
   For every feature pair a working example with rejected inputs, boundary
   values, expected diagnostics and equivalent behavior on each backend.
   Track moves, lifetime ends, aliasing, exactly-once drop, capacity overflow,
   concurrency ordering and error paths in a traceable test matrix.
3. **CODE-01…07, BOOT-01…04**. Separate reference driver, self-hosted driver
   and independent native backend results. Run mixed C/Nirmal calls in both
   directions, including aggregate returns, register spills, alignment and
   callbacks. Pin tools and sysroots. Verify interpreter-free output and
   bootstrap equivalence from clean inputs. Report fallback paths explicitly.
4. **LIB-01…10, TOOL-01…06**. Build core without an allocator, then test
   constrained allocation, owned collections and hosted adapters separately.
   Give each library a compatibility table, examples, error model, resource
   bounds, license inventory and maintainer. Include offline package mirrors,
   editor, debugger, profiler, formatter and migration tests.
5. **OS-01…13**. Build a minimal application interface above separate Linux
   and independent kernel implementations. Exercise boot, memory, timer,
   scheduling, userspace, handles, virtual drivers, filesystem recovery,
   networking, accounts, installation and upgrades in dependency order.
   Physical qualification remains per board. Keep each operator application
   outside the kernel with explicit device permissions.
6. **BOLI, PERF, REL**. Run linguistic verification separately from compiler
   conformance. Prove speed per workload and platform. Publish a versioned
   support matrix, limitations and migration path with each approved release.

These groups describe scope. The exact prerequisites in v1 govern work,
including independent tracks that can start earlier.

## Qualification matrix

| Scenario | Minimum demonstration | Failure and recovery evidence |
|---|---|---|
| CLI and education | Offline install, Bengali, Punjabi, Arabic and English text round trips, local package build, debugger stop | No network, invalid bytes, missing dependency, stable diagnostic and fix |
| Native libraries and compute | C consumer, Rust consumer through C ABI, vector and scalar numerical workload | No optional CPU feature, misalignment, overflow, NaN and reproducible result policy |
| Servers and cloud | Concurrent service with reviewed TLS library, database client, structured logs, resource quotas | Cancellation, backpressure, interrupted update, clean shutdown and restore |
| Desktop and accessibility | Window, keyboard, input method, screen reader, clipboard and file dialog | High DPI, right-to-left layout, lost display, permission denial, saved work recovered |
| Embedded and edge | Freestanding serial loop, timer, bounded allocator, small memory image | Exhaustion, device removal, interrupt storm simulation, watchdog and clean reboot |
| Mobile and web exploration | Isolated library through host bindings and a separate WebAssembly feasibility report | Lifecycle suspension, host API denial, offline restart. New targets require separate approval |
| Unix-like base and appliance | Same user-space test suite on Linux and the independent kernel, with separately versioned application profiles | Unknown system call, incompatible ABI, missing driver, power interruption and previous image recovery |

For every scenario record unsupported operations. Never infer certification,
hard real-time behavior, universal language understanding or compatibility
with an existing operating system from a passing demo.

## Hardware and library boundaries

| Platform | First proof | Before declaring support |
|---|---|---|
| Linux AMD64 | Current native baseline, SysV ABI and ELF | Generic CPU plus optional feature combinations on distinct Intel and AMD machines |
| Linux ARM64 | CODE-04, cross-link, emulated ABI suite, then a named [Armbian board](https://docs.armbian.com/) | Same binaries on hardware, boot logs, libc, storage, network, interrupts, thermal and reboot tests |
| Linux RV64GC | CODE-05 with separate ABI manifest | Emulator and named physical board with recorded extensions |
| Windows x64 and macOS ARM64 | CODE-06/07, native formats and calling conventions | Native install, debugger, paths, process creation, dynamic loading and uninstall on each host |
| Freestanding | Per-architecture startup, interrupt handling, linker script and allocation boundary | OS-13 plus board-specific storage, networking, power, recovery and DMA isolation |

Track ARM32, additional CPU families, GPUs and mobile targets in separate
feasibility records. For a new CPU, first document endianness, pointer width,
alignment, atomic guarantees, calling convention, object format, relocation,
trap semantics, linker, debugger and emulator. Reject unsupported combinations.
A Linux board image is a hosted test platform. An independent kernel requires
its own board initialization and drivers.

## Safe defaults and fast execution

- **Safety case per release.** Map every safe operation to an invariant and
  test. Keep an inventory of unsafe blocks, raw pointers, FFI, MMIO and
  allocator assumptions with reviewer and caller responsibilities. Require
  bounded parsing, memory and cancellation at service boundaries. Exercise
  cleanup after partial initialization. No unexplained sanitizer findings,
  hangs, crashes or backend disagreements in the release corpus.
- **Supply chain and response.** Pin tools and dependencies, reproduce
  artifacts on independent builders, verify provenance, test rejected or
  revoked packages with isolated fixtures and document recovery. Provide
  private issue intake, triage ownership, patch branches, advisory process,
  support windows and a rehearsed rollback. No production credentials in CI.
- **International use.** Keep canonical Gurmukhi syntax stable. Localize
  messages and documentation by stable diagnostic ID with fallback text.
  Test normalization, combining marks, bidirectional display, confusable
  names, UTF-8 and UTF-16 spans, filesystem differences, time zones, locale
  and decimal separators. Keep program meaning locale-independent. Maintain
  consented held-out data by variety and script, review ambiguous requests
  and prohibit natural-language execution without required confirmation.
- **Performance experiment.** Record source, compiler flags, hardware,
  governor, dataset and full result digest. Compare equivalent safety,
  algorithm and allocation policies against C/Rust/Zig. Separate cold build,
  incremental build, startup, steady state and tail latency. After warmup
  collect at least ten samples per configuration, more for tail estimates.
  Report median, p95, variation, peak RSS, binary size and power where
  measurable. Apply [existing thresholds](../PERFORMANCE.md) and G5.
  Investigate regressions before acceptance. Do not trade away checks.
- **Review.** Each draft names one primary milestone, exact dependency
  evidence, completed and remaining cases, commands and failures. Follow
  [owner integration rules](../../AGENTS.md). No self-certification. A
  reviewer should reproduce from the PR tree and identify all affected
  support cells before recommending acceptance.
