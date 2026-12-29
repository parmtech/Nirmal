# Nirmal — Memory ownership v0.4
Status: proposed RFC. **Implemented subset (2026-12-12):** &T / &ਬਦਲ T over scalar locals with lexical lifetimes, exclusive references move-only, shared references copyable, return-local and outlive-owner rejected, native pointer lowering. Reborrow implemented 2026-12-12 (C05, syntax PROPOSED): &*r shared / &ਬਦਲ *r exclusive child borrow through a reference binding; the parent is suspended while the child lives (shared+shared coexist), an exclusive parameter can be reborrowed repeatedly instead of moving, a shared reference cannot grant exclusive access, and codegen is a plain native pointer load with no runtime bookkeeping. Self-hosted emitter parity is still pending. Raw pointers *T / *ਬਦਲ T + ਅਸੁਰੱਖਿਅਤ { } unsafe blocks implemented 2026-12-12 (deref/arithmetic/raw-to-reference only inside unsafe, ਖਾਲੀਪਤਾ null, native ptr lowering; spelling ਖਾਲੀਪਤਾ PROPOSED). Raw inner types widened 2026-12-19 (v0.12-36, CI pending): *T / *ਬਦਲ T also accept ਲਿਖਤ and a plain ਬਣਤਰ (non-droppable, non-ਸੀਬਣਤਰ) inner; address-of an aggregate/text local, whole-value dereference load/store and pointer arithmetic are unsafe-only, null/address equality stay safe, and droppable/ਸੀਬਣਤਰ/ਚੋਣ/reference inners fail closed in checker and self-hosted emitter alike. Safe references &T / &ਬਦਲ T remain scalar-only; no C ABI or resizing-container claim follows. Destructors implemented 2026-12-12: ਸਫਾਈ ਕੰਮ ਨਾਂ(ਆਪ: ਨਾਂ) { } (alias ਛੱਡੋ, syntax PROPOSED) — a struct with a destructor is move-only, destroyed exactly once in reverse declaration order at scope exit, early return and break/continue (i1 live flag cleared on move-out; traps may abort without cleanup). Allocation failure implemented 2026-12-12: ਯਾਦਵੰਡ(bytes: ਕੁਦਰਤੀਆਕਾਰ) -> ਚੋਣਵਾਂ<*ਬਦਲ ਕੁਦਰਤੀ੮> (alias ਥਾਂਵੰਡ, spelling PROPOSED) — zero size, size above PTRDIFF_MAX, or allocator null is the explicit ਕੁਝਨਹੀਂ variant (never trap/silent null; result type from context, never guessed); ਯਾਦਛੱਡੋ (alias ਥਾਂਛੱਡੋ) frees the matching allocation inside ਅਸੁਰੱਖਿਅਤ only. Allocator declared only when used. Concurrency subset implemented 2026-12-12 (v0.4-19): ਧਾਗਾਚਲਾਓ(ਕੰਮ) (alias ਕੰਮਚਲਾਓ, spelling PROPOSED) spawns a parameterless local function returning ਖਾਲੀ/ਪੂਰਨ੩੨ on a native thread, ਧਾਗਾਉਡੀਕੋ (alias ਧਾਗਾਉਡੀਕ) joins it; ਪਰਮਾਣੂਵਧਾਓ (alias ਪਰਮਾਣੂਵਧਾ) is fetch-add. Once a module spawns, plain and volatile shared-storage access is rejected everywhere in safe code — storage cells may only be touched through ਪਰਮਾਣੂਪੜ੍ਹੋ/ਪਰਮਾਣੂਲਿਖੋ/ਪਰਮਾਣੂਵਧਾਓ, which need no ਅਸੁਰੱਖਿਅਤ on a storage cell (raw-pointer atomics still do). Threaded modules need no --single-core promise; pthread is declared/linked only when spawn/join is used. Captures, channels, locks and Send/Sync traits are still design. Sach: [STATUS.md](../../STATUS.md). Extends language rules v0.1 and data types v0.3. Apache-2.0.

## Goals
Memory safety for safe source, predictable resource cleanup, no mandatory garbage collector, optional allocation, and low-level control for freestanding kernels and drivers. Performance and safety guarantees require implementation and verification.

## Ownership and moves
Each owned non-copy value has one owner. Assignment, by-value argument passing and return transfer ownership; the previous binding cannot be read until reinitialized. Fixed-width numeric, boolean and scalar values are copyable; aggregates are copyable only when all fields are copyable and the type explicitly permits copying. Shared references are copyable; exclusive references are not. Resource handles must not be implicitly duplicated. Partial moves and custom copy declarations are deferred. Destruction occurs once, in reverse declaration order at normal scope exit, including early return. Explicit resource release consumes ownership. Traps may abort without cleanup; no mandatory unwinding. Destructors must not assume cleanup on power loss or fatal faults.

## References and borrowing
Proposed syntax &T for shared reference and &ਬਦਲ T for exclusive mutable reference; syntax subject to review. A shared reference permits reads but not mutation of the borrowed data, except through a future explicitly synchronized interior-mutability abstraction. An exclusive reference permits mutation and forbids conflicting accesses for its active lifetime. Reborrowing suspends conflicting use of the parent reference. No reference may outlive its storage, point to uninitialized or invalid data, be null, or violate alignment. Borrow checking is static; initial implementation may conservatively use lexical lifetimes. Returning references requires a lifetime tied to valid caller-owned or static storage; never return a reference to a local. Explicit lifetime syntax and advanced non-lexical analysis require separate RFC. No implicit heap allocation for borrows.

## Raw pointers and unsafe boundaries
Proposed *T and *ਬਦਲ T raw pointer types. Raw pointers can be null and copied; dereference, pointer arithmetic, conversion to references, and address/integer conversions are unsafe. Raw pointers do not prove liveness, alignment, bounds, provenance or aliasing rights. Unsafe blocks (ਅਸੁਰੱਖਿਅਤ) permit designated operations, not bypass ordinary type checking. Caller/implementation safety obligations must be documented. Pointer arithmetic must respect allocation bounds and provenance; exact exposed-address and device-memory model is deferred before compiler optimization rules are frozen. Pointer-to-integer round trips do not automatically establish dereference permission. C FFI is unsafe unless wrapped in a validated safe interface.

## Allocation and layout
Stack storage for eligible locals is an implementation choice, not a promise of physical placement. Static storage and explicit allocator interfaces supported in planned profiles. Heap allocation is opt-in; allocation failure is represented explicitly, not silently ignored. Allocation and deallocation use matching allocator and layout. Ownership wrappers free exactly once; shared ownership (reference counting) is optional library functionality, never implicit. Cycles require explicit design. Initialization tracked before safe reads; padding is not semantic data. No safe unaligned reference; explicit byte/unaligned operations need defined validity checks. Array indexing checks bounds; optimizers may eliminate checks only when proven redundant.

## Hardware and concurrency
MMIO, DMA, interrupts and privileged instructions use target-specific unsafe APIs, with explicit volatile operations, fences and platform-specific ordering. Volatile does not guarantee atomicity or thread synchronization. Device pointers must not be treated as normal references without a validated mapping and access contract. Safe concurrent access requires ownership transfer or synchronized sharing; conflicting non-atomic accesses are forbidden. Atomic orderings and interrupt-safe abstractions require separate RFC. Kernel safety also depends on correct hardware initialization and unsafe code.

## Illustrative rules
- Moving an owned buffer into another binding invalidates the old binding until reinitialized.
- Two shared borrows may coexist; an exclusive borrow conflicts with any active overlapping borrow.
- Returning a reference to local storage is rejected.
- Dropping an owner while an active borrow exists is rejected.
- A raw pointer dereference outside an unsafe block is rejected.
- A primitive-only freestanding routine need not link an allocator or garbage collector.
These are semantic examples, not compiled programs; concrete ownership wrapper and lifetime syntax remains open.

## Proposed conformance cases
1. Read after move rejected.
2. Reinitialization after move accepted.
3. Copy scalar retains original.
4. Move-only resource cannot be implicitly copied.
5. Shared borrows coexist.
6. Shared and overlapping exclusive borrow conflict.
7. Two overlapping exclusive borrows conflict.
8. Mutation through shared reference rejected.
9. Returning local reference rejected.
10. Owner destruction during active borrow rejected.
11. Null safe reference rejected.
12. Raw pointer dereference outside unsafe rejected.
13. Valid unsafe pointer operation allowed when obligations satisfied.
14. Uninitialized read rejected.
15. Safe out-of-bounds access traps.
16. Normal early return destroys live owners once.
17. Allocation failure handled explicitly.
18. Freestanding primitive-only program has no allocator dependency.
19. Conflicting unsynchronized access prohibited in safe code.
20. Misaligned reference construction rejected or requires unsafe contract.

## Next work
Review Punjabi terminology and syntax, formalize lifetime and provenance models, define ABI, allocator and atomic semantics, and then build reference compiler checks. All cases above are proposed expectations; none have been executed. No compiler implementation in this commit.
