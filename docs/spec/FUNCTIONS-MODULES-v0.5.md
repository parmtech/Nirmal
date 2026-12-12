# Nirmal — Functions, modules and errors v0.5
Status: draft RFC. **Functions implemented ne; modules subset + user generic functions implemented ne (C11, 2026-12-12): ਕੰਮ ਨਾਂ<T, U>(...) -> ... with explicit type arguments ਨਾਂ<ਕਿਸਮ, ...>(args), parse-time monomorphization into one concrete function per instantiation, checked with concrete types, zero runtime cost; syntax PROPOSED (v0.5-21). Generic ਬਣਤਰ (E87, v0.5-22) + generic ਚੋਣ declarations (E89, v0.5-23: ਚੋਣ/ਚੁਣਾਅ ਨਾਂ<T, U> { ... }, explicit ਨਾਂ<ਕਿਸਮ, ...> type + ਨਾਂ<ਕਿਸਮ, ...>::ਰੂਪ(...) construction, parse-time monomorphization, bare use never guessed; syntax PROPOSED) implemented ne; type-argument inference implemented hai (E90, v0.5-24: bare generic call/struct/enum construction infers only from exact-typed values — ਤਰਕ/ਲਿਖਤ/ਅੱਖਰ literals, ordinary struct/enum constructions — in direct type-parameter positions; integer/float literals, variables, calls and wrapper positions carry no proof and reject naming the explicit form; conflict/underdetermined reject, never guessed); cross-module generics implemented ne (E91, v0.5-25: qualified ਮੋਡੀਊਲ::ਨਾਂ<ਕਿਸਮ>(args) generic function, ਮੋਡੀਊਲ::ਨਾਂ<ਕਿਸਮ> generic struct/enum type + construction, bare qualified construction/call inference E90 rules naal, qualified ordinary nominal type; generic function layi ਜਨਤਕ/ਸਾਂਝਾ + ਵਰਤ import lazmi, struct/enum template qualified use layi import lazmi; private/missing-import/unknown/wrong-count/bare-type reject, never guessed; nested qualified generic template andar, qualified/generic type arguments, same template naam do module vich; syntax PROPOSED). Built-in generic ਨਤੀਜਾ<T,E> / ਚੋਣਵਾਂ<T> scalar payloads naal implemented 2026-12-12 (monomorphized tagged union, instantiation from context). Modules subset implemented 2026-12-12: ਮੋਡੀਊਲ (alias ਇਕਾਈ), ਵਰਤ (alias ਲਿਆਓ), ਜਨਤਕ (alias ਸਾਂਝਾ), qualified calls, private/missing-import/cyclic/duplicate-normalized rejected (v0.5-11..15), whole-program linking, CLI takes several INPUT files. Separate compilation implemented 2026-12-12 (v0.5-20): ਬਾਹਰੀ ਕੰਮ ਮੋਡੀਊਲ::ਨਾਂ(params) -> result; interface declaration (alias ਬਾਹਰਲਾ, syntax PROPOSED), qualified names map to a stable hex link symbol in every object, per-module emit-obj links with the same observable behavior as whole-program; signature mismatch against a present definition is an error. Function pointers implemented 2026-12-12: ਕੰਮਪਤਾ(params) -> result (alias ਕਾਰਜਪਤਾ), scalar signatures <=4 params packed in type, exact-match only, invalid signature rejected (v0.5-16), native indirect call, never null; syntax PROPOSED. Struct subset implemented 2026-12-12: ਬਣਤਰ (alias ਢਾਂਚਾ) scalar fields, construction all fields exactly once, field access/assign, by-value pass/return, native LLVM struct layout. Enum/match subset implemented 2026-12-12: ਚੋਣ (alias ਚੁਣਾਅ) scalar-payload variants, ਨਾਂ::ਰੂਪ(ਮੁੱਲ) construction, ਮਿਲਾਨ (alias ਚੁਣੋ) exhaustive match with payload binding, non-exhaustive rejected (v0.5-17/18), native LLVM { i8, iN } tagged struct + switch; syntax PROPOSED.** Sach: [STATUS.md](../../STATUS.md). Apache-2.0. Extends v0.1–v0.4 without replacing accepted semantics. All new syntax is provisional.

## 1. Functions
The existing keyword ਕੰਮ introduces a named function. Parameter types are explicit, return type follows ->, omitted return means ਖਾਲੀ. Arguments are positional and evaluated left to right exactly once; arity and types checked statically. No implicit narrowing, coercion, default arguments or overload resolution in the initial subset. Non-unit functions return a value on every reachable normal path. Recursion is allowed; no guaranteed tail-call elimination. Stack requirements remain target-dependent. By-value calls move non-copy values; shared/exclusive borrows obey v0.4. Public signatures must not leak inaccessible types. Function pointers carry a complete signature and ABI; indirect calls are type checked. Closures and variadics deferred.

## 2. Scope and declarations
Lexical block scope; declarations visible after their initializer, except named module-level functions whose signatures are collected before body checking. Duplicate names in a namespace rejected. Initial subset disallows implicit shadowing of visible local names; no implicit globals. Module-level immutable constants require compile-time evaluation under bounded compiler resources. Mutable global storage is a separate unsafe/synchronization design decision. No hidden module initialization code in the initial subset.

## 3. Modules and imports
Propose ਇੱਕ canonical module declaration keyword ਮੋਡੀਊਲ, existing ਵਰਤ for imports, ਜਨਤਕ for exported items. Dotted module paths identify modules, :: qualifies names. Each source file has one logical module; one module per file initially. File extension .nirmal proposed, not frozen. Package manifest maps module names to paths; resolution must be deterministic, case-sensitive, NFC-normalized, and reject duplicate/confusable paths. Imports are explicit; no wildcard imports initially. Imported names are private unless explicitly re-exported under a future rule. Default visibility private to defining module; public exports form an explicit interface. Private members cannot be accessed through qualification. Initial implementation rejects cyclic imports with a diagnostic; later RFC may permit type-only cycles. No network fetch during compilation unless explicitly requested by separate tooling.

## 4. Errors
Recoverable errors are typed values represented by tagged unions, not hidden exceptions. Proposed standard result type ਨਤੀਜਾ<T,E> with ਸਫਲ(T) and ਅਸਫਲ(E) variants; exact generic and pattern matching grammar awaits RFC. Handling must inspect the active variant; no unchecked access. Failure propagation shorthand is deferred until ownership and cleanup semantics are specified. Fatal traps remain distinct from recoverable errors, may abort without unwinding as in v0.4. No implicit exception runtime. Freestanding programs can provide a target-specific trap handler, which must not return to an invalid execution state.

## 5. Interoperability and optimization
Native calling convention and symbol mangling to be specified per ABI. External C calls require explicit ABI and audited unsafe boundary. No implicit conversion between incompatible function pointer types. Inlining is an optimization, not a semantic requirement. Optimizations must preserve observable behavior including evaluation order, required traps and synchronization. No mandatory runtime dispatch or allocation for ordinary calls. Separate compilation records interface signatures and target compatibility; link-time optimization optional.

## 6. Illustrative two-module example
ਗਣਿਤ module:
```text
ਮੋਡੀਊਲ ਗਣਿਤ;
ਜਨਤਕ ਕੰਮ ਜੋੜ(ਅ: ਪੂਰਨ੩੨, ਬ: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ {
    ਵਾਪਸ ਅ + ਬ;
}
```
ਪਰਖ module:
```text
ਮੋਡੀਊਲ ਪਰਖ;
ਵਰਤ ਗਣਿਤ;
ਜਨਤਕ ਕੰਮ ਜਾਂਚ() -> ਤਰਕ {
    ਵਾਪਸ ਗਣਿਤ::ਜੋੜ(20, 22) == 42;
}
```
Expected: ਜਾਂਚ returns ਸੱਚ. Module syntax and file mapping are proposals; this example is not executable yet.

## 7. Proposed conformance checks
1. Valid function call returns expected value.
2. Wrong argument count rejected.
3. Wrong argument type rejected.
4. Left-to-right argument evaluation preserved.
5. Missing non-unit return rejected.
6. Use after move across call rejected.
7. Conflicting borrowed arguments rejected.
8. Recursion with a base case accepted.
9. Duplicate declaration rejected.
10. Local scope escape rejected.
11. Public module export accessible.
12. Private item access rejected.
13. Missing import diagnosed.
14. Duplicate normalized module name rejected.
15. Cyclic imports diagnosed in initial subset.
16. Invalid function pointer signature rejected.
17. Recoverable error represented by active tagged variant.
18. Non-exhaustive result handling rejected once match is specified.
19. Freestanding ordinary calls introduce no mandatory allocator dependency.
20. Separate compilation matches whole-program observable behavior.

## 8. Open decisions
Review Punjabi terminology, full module/import grammar, generic types and pattern matching, ABI, package manifest format, external declarations and error propagation. No compiler code or executed tests in this RFC. Next: hardware access, interrupts, device communication and target ABI.
