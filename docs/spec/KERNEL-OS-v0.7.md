# Nirmal — Kernel subset and operating system blueprint v0.7
Status: draft RFC. **QEMU kernel experiment baneya hai** (frames, scheduler, 2 CPU queues, ring-3, Punjabi shell, 48 boot tests CI vich; zyada hissa C/assembly); full VM/W^X, asal SMP, driver model design ne. Sach: [STATUS.md](../../STATUS.md). Apache-2.0 for this repository's materials. Extends v0.1–v0.6. The OS project name and eventual repository arrangement remain open.

## 1. Parallel development
Maintain three coordinated tracks: (A) Nirmal language specification and conformance fixtures, (B) native kernel architecture and freestanding requirements, (C) operating system architecture and user-space interfaces. Track B/C requirements feed back through reviewed language RFCs rather than silently changing language rules. Keep Nirmal general-purpose; kernel restrictions are a build profile, not restrictions on hosted applications.

## 2. Kernel source profile
Required initial features: fixed-width integers, boolean, unit, arrays, explicit layout records, functions, modules, deterministic control flow, typed errors, raw pointers behind unsafe boundaries, target intrinsics, volatile I/O, compile-time constants and explicit linkage. Ownership checking must apply to safe code. No implicit heap, garbage collector, hosted library, dynamic loader, exceptions/unwinding or blocking operations in early boot. Allocation permitted later through explicitly initialized kernel allocators. Recursion and large stack objects should be reviewed against stack budgets; no blanket promise of bounded execution. Trap handler, startup, ABI and interrupt code are target-specific.

## 3. Boot and architecture
Initial proof-of-concept target x86-64 in QEMU with UEFI boot using an existing documented loader/protocol or minimal startup shim; AArch64 follows with a platform-specific boot path. Record boot protocol and memory-map ownership before choosing final implementation. Boot sequence: establish valid CPU/stack state, initialize required static data, validate boot information, initialize early diagnostics, establish physical frame management, install virtual memory mappings and exception vectors, initialize timers and scheduler, then drivers and user-space launch. Do not assume identical register or interrupt conventions across targets. Minimal assembly or existing toolchain support is acceptable for bootstrap; progressively move portable kernel logic into Nirmal and document unavoidable target-specific code.

## 4. Memory and concurrency
Separate physical addresses, virtual addresses and device addresses through typed wrappers. Reserve firmware/kernel ranges; frame allocator owns free frames; virtual mapper manages page permissions and mapping lifetimes. Use guard pages, non-executable data and read-only code where hardware supports them. Kernel heap comes after frame/page initialization. Define synchronization, interrupt context and lock ordering; start single-core then enable SMP. Per-core state, atomic operations, scheduling and cross-core invalidation need architecture-specific verification. Safe wrappers around page table operations and DMA must document invariants.

## 5. Kernel architecture
Propose modular monolithic kernel initially: memory subsystem, scheduler/task lifecycle, interrupt/timer subsystem, syscall dispatch, driver interfaces, virtual filesystem and networking. Modular boundaries permit later design reevaluation; no assumption of stable binary driver ABI yet. Prefer minimal trusted core and isolate user processes. Use explicit resource ownership, capability-like handles with rights checks and validated user/kernel boundary. No direct unvalidated user pointers. Initial scheduler policy proposed round-robin for verification, not final performance design.

## 6. Operating system architecture
Layers: boot firmware/loader -> Nirmal kernel -> syscall/IPC ABI -> system services -> standard library/SDK -> shell and applications -> optional graphical desktop and mobile adaptation. Define process creation/termination, address spaces, executable loading, filesystem paths and permissions, device discovery, time, IPC, networking, service startup and diagnostics. Begin with serial console and a tiny user-space shell; graphical stack, installer, signed updates, package management and accessibility are later milestones. Separate kernel ABI from public application API. Security design includes least privilege, process isolation, input validation, auditable updates and recovery. OS is a separate deliverable from compiler; portable applications should not require this OS.

## 7. Milestones and gates
K0: specify freestanding subset, target ABI, boot contract and emulator acceptance cases.
K1: compiler emits freestanding object; link minimal kernel with startup shim and boot under QEMU; deterministic serial marker.
K2: validated memory map, frame allocator, page mapping, exception and timer handling.
K3: kernel tasks, context switching and synchronization; then SMP.
K4: user-mode process, syscall boundary, executable loader and isolation checks.
K5: storage/VFS, minimal shell, essential drivers and system services.
K6: networking, package/update security, SDK and hosted applications.
K7: physical hardware qualification, performance/security review and optional GUI.
Language implementation proceeds incrementally; no milestone is complete solely because its specification exists.

## 8. Proposed acceptance cases
1. Freestanding arithmetic object has no hosted runtime dependency.
2. Kernel links with explicit entry and section layout.
3. Emulator boots and prints known serial marker.
4. Invalid boot info rejected safely.
5. Reserved physical frames never allocated.
6. Frame allocation/free preserves ownership.
7. Invalid page mappings rejected.
8. Write to read-only page faults appropriately.
9. Exception entry/return preserves required state.
10. Timer interrupt delivered and acknowledged.
11. Two tasks switch without register corruption.
12. Lock/interrupt context restrictions enforced or tested.
13. User-mode privileged instruction faults.
14. Invalid user pointer rejected at syscall boundary.
15. Process cannot access another process's private memory.
16. Process exit reclaims owned resources.
17. Minimal executable launches in user mode.
18. Shell can perform a basic syscall and display output.
19. Filesystem access respects permissions once implemented.
20. Same defined kernel behavior in debug/release under emulator.
These are planned tests, not executed results. Hardware and security claims require actual verification.

## 9. Open decisions
Bootloader/protocol, exact kernel architecture tradeoffs, syscall ABI, OS branding/repository/license for future implementation, allocator design, atomic model, aggregate grammar and compiler backend. Next deliverables: consolidated language reference and target ABI annex, boot contract, kernel memory design, and OS syscall/service design. No actual implementation is introduced by this RFC.
