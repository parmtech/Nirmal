# Nirmal — Hardware access and target ABI v0.6
Status: proposed RFC. Compiler hai par **exports sirf i32→i32, symbol `nirmal_fn_N` provisional, `--single-core` workaround hai;** MMIO volatile + atomics + fence da pehla subset baneya hai (PROPOSED spellings: ਅਸਥਿਰਪੜ੍ਹੋ/ਅਸਥਿਰਲਿਖੋ, ਪਰਮਾਣੂਪੜ੍ਹੋ/ਪਰਮਾਣੂਲਿਖੋ orders ਢਿੱਲਾ/ਗ੍ਰਹਿਣ/ਛੱਡ/ਗ੍ਰਹਿਣਛੱਡ/ਕ੍ਰਮਬੱਧ, ਅੜਿੱਕਾ; sab sirf ਅਸੁਰੱਖਿਅਤ andar, integer widths, v0.6-05..11 covered); Register read subset baneya hai (v0.6-04 covered, PROPOSED spelling ਰਜਿਸਟਰਪੜ੍ਹੋ, alias ਰਜਿਸਟਰਪੜ੍ਹ): static text literal x86-64 GPR (rax..r15) sirf ਅਸੁਰੱਖਿਅਤ andar, inline asm mov, invalid/wrong-width/vector/system operand static diagnose; register write hale design hai. DMA ownership subset baneya hai (v0.6-19 covered, PROPOSED spellings ਡੀਐਮਏਸੌਂਪੋ/ਡੀਐਮਏਮੁਕੰਮਲ, aliases ਯੰਤਰਸੌਂਪੋ/ਯੰਤਰਮੁਕੰਮਲ, type ਡੀਐਮਏ<T> alias ਯੰਤਰਬਫਰ<T>): &ਬਦਲ T move hoke move-only token banda hai, token hunde CPU reuse (owner read/assign/re-borrow) reject, completion acquire fence naal &ਬਦਲ T vapas; transfer release fence. Device programming, mapping te non-coherent cache maintenance platform/unsafe obligation hai, abstraction sirf ownership prove kardi hai. Interrupt ABI subset baneya hai (v0.6-15 covered, PROPOSED spelling ਰੁਕਾਵਟ ਕੰਮ, alias ਵਿਘਨ): x86_intrcc codegen (iretq), ordinary call/function-pointer/entry reject, handler signature sirf `()` no result; vector table/EOI platform startup da kam hai, emulator proof v0.6-16 hale deferred. `--target`/`--target-feature` diagnosis baneya hai (v0.6-03 covered): sirf x86_64-unknown-linux-gnu + sse2/sse4.2/avx/avx2/bmi2/popcnt/lzcnt/fma, baki target/feature saaf diagnostic, output publish nahi hunda. Sach: [STATUS.md](../../STATUS.md). Apache-2.0. Extends v0.1–v0.5.

## 1. Execution profiles
Hosted programs use OS services and cannot assume privileged access. Freestanding programs may omit hosted libraries, allocation, unwinding and OS services. Initial targets x86-64 and AArch64; RISC-V later. Target descriptions specify architecture, OS/environment, endianness, pointer width, alignment, feature set, object format and ABI. Unsupported instructions and ABI combinations produce diagnostics. Target privileges are determined by execution environment, not by the source language.

## 2. Processor registers and instructions
Ordinary register allocation is compiler controlled. Named architectural/system register operations and inline assembly are target-specific unsafe intrinsics. Define operands, constraints, outputs, clobbers (including flags and memory), and side effects before optimization. Reject unsupported registers or instruction features where statically known. Privileged instructions require appropriate CPU mode. No guarantee that a source variable occupies a physical register. Inline assembly syntax remains open.

## 3. Device memory and I/O
Separate normal memory from MMIO and port I/O. Unsafe device mapping requires valid address range, access width, alignment, permissions, memory attributes and device ownership. Device accesses use explicit volatile read/write operations; no elimination or merging of required observable accesses. Volatile is neither an atomic operation nor a hardware memory barrier. Device-specific ordering, read/write side effects and posted writes follow platform contracts. Do not fabricate ordinary safe references to device addresses. Drivers should expose checked interfaces around small audited unsafe sections. Port I/O only on supporting targets.

## 4. Interrupts and exceptions
Interrupt handlers use a target-specific calling convention distinct from normal functions. Entry/exit code must preserve architecturally required context, stack alignment and return state. Configure vectors, interrupt controller and privilege in platform startup. Handler acknowledgement and end-of-interrupt follow controller/device requirements. Avoid blocking, heap allocation and unwinding unless explicitly supported and proven interrupt-safe. Nesting and interrupt masking policies are explicit; disabling local interrupts does not synchronize other cores. Exception handlers must not resume invalid execution. Handler attributes and stack-switching ABI require architecture-specific RFCs.

## 5. Atomics, ordering and concurrency
Propose relaxed, acquire, release, acquire-release and sequentially consistent orders with C/C++-compatible semantics to be formalized. Reject invalid order combinations for loads, stores and compare-exchange. Ordinary conflicting accesses from multiple execution contexts require synchronization. Expose target capability for atomic width/alignment; no hidden lock-based fallback in freestanding code unless explicitly enabled. Distinguish compiler barriers, CPU memory fences and device barriers. DMA requires buffer ownership transfer, mapping, cache maintenance on non-coherent systems, and completion synchronization before CPU reuse.

## 6. ABI and linking
Use a documented native ABI; support explicit C ABI interoperability (platform-specific calling convention). Specify argument/return classification, stack alignment, register preservation, aggregate layout and symbol naming before stabilization. Initial object formats ELF for freestanding experiments; PE/COFF and Mach-O to be evaluated for hosted targets. Linker scripts define sections, entry points, alignment and placement for firmware/kernel images. Startup establishes stack, required CPU state and static storage initialization (including BSS zeroing) before ordinary language code. No assumed universal executable format. Raw pointers crossing FFI require valid lifetime, representation and ownership contracts. Unwinding across incompatible ABI boundaries forbidden.

## 7. Security and optimization
Safe code cannot directly issue privileged operations, dereference raw addresses or bypass checked ownership. Unsafe does not disable type checking. Compiler must preserve defined volatile effects, atomic semantics, explicit barriers and required traps. OS and drivers still need privilege separation, access control and validation. No claim of hardware-independent safety or performance parity.

## 8. Proposed conformance checks
1. Hosted primitive program needs no privileged instructions.
2. Freestanding arithmetic object has no implicit hosted runtime dependency.
3. Unsupported target feature diagnosed.
4. Invalid register operand diagnosed where statically known.
5. Privileged intrinsic requires unsafe boundary.
6. Raw MMIO dereference in safe code rejected.
7. Required volatile reads not removed.
8. Required volatile writes not merged.
9. Invalid atomic load order rejected.
10. Invalid atomic store order rejected.
11. Unsupported atomic width explicitly diagnosed or handled by opted-in fallback.
12. C ABI scalar call agrees with reference C fixture.
13. C ABI aggregate layout matches target fixture.
14. Stack alignment preserved at ABI boundary.
15. Interrupt handler cannot use ordinary call ABI accidentally.
16. Emulator interrupt entry and return preserve required context.
17. Startup zeroes designated BSS storage.
18. Linker section placement matches declared layout.
19. DMA buffer cannot be safely reused while transferred to device, once abstraction implemented.
20. Debug/release preserve defined synchronization and observable device effects.
All cases are proposed; architecture-specific emulator and physical hardware verification required.

## 9. Next steps
Define architecture-specific ABI annexes, complete aggregate/generic/pattern matching grammar, formalize memory and atomic semantics, then approve minimal compiler milestone. Proposed choices above are not frozen. No implementation code in this commit.
