# Nirmal (ਨਿਰਮਲ) — Language rules v0.1
Status: historical RFC. **Subset implemented hai** (ਪੂਰਨ੩੨, ਤਰਕ, ਲਿਖਤ, functions, control flow — `PROTOTYPE.md` asal reference hai); baaki rules design ne. Sach: [STATUS.md](../STATUS.md) + CONFORMANCE 57/110. Apache-2.0. Complements CORE-SPEC.md; this document defines the proposed source-language behavior before implementation.

## 1. Design contract
General-purpose, statically typed, native-compiled language for hosted applications and freestanding systems. Gurmukhi-first keywords and identifiers. Deterministic syntax, explicit low-level operations, safe defaults, no mandatory garbage collector, AI, network or hosted runtime. Natural spoken Punjabi commands are a separate optional interface, not executable source grammar. Programs must not silently infer ambiguous instructions.

## 2. Text and tokens
UTF-8 source; normalize identifiers to NFC, not string literal values. Unicode identifier start/continue rules with underscore allowed; reject invisible formatting controls in identifiers, diagnose mixed-script confusables. Case sensitive where applicable. Whitespace separates tokens; braces delimit blocks; semicolon terminates simple statements. // line comments and /* */ non-nesting comments. Longest token match. ASCII arithmetic and punctuation operators. ASCII digits are canonical in numeric literals; Gurmukhi digits U+0A66–U+0A6F are proposed equivalent in numeric literals and width keywords; do not mix scripts in one numeric literal. Decimal, hexadecimal (0x), binary (0b); underscores between digits only. UTF-8 strings, explicit escape sequences; character denotes one Unicode scalar, not necessarily a grapheme. All lexical failures produce diagnostics with source spans.

## 3. Initial keyword proposals
ਕੰਮ (function), ਰੱਖ (immutable binding), ਬਦਲ (mutable binding), ਜੇ (if), ਨਹੀਂਤਾਂ (else), ਜਦਤੱਕ (while), ਵਾਪਸ (return), ਰੋਕ (break), ਜਾਰੀ (continue), ਸੱਚ / ਝੂਠ (booleans), ਬਣਤਰ (struct), ਚੋਣ (tagged union), ਮਿਲਾਨ (match), ਵਰਤ (import), ਜਨਤਕ (public), ਅਸੁਰੱਖਿਅਤ (unsafe).
These spellings are provisional; no English keyword aliases by default. Library and ABI identifiers may use other scripts under identifier rules.

## 4. Grammar sketch (EBNF, initial subset)
```ebnf
program = { function } ;
function = "ਕੰਮ" identifier "(" [ parameter { "," parameter } ] ")" [ "->" type ] block ;
parameter = identifier ":" type ;
type = identifier ;
block = "{" { statement } "}" ;
statement = ("ਰੱਖ" | "ਬਦਲ") identifier [ ":" type ] "=" expression ";"
          | identifier "=" expression ";"
          | "ਵਾਪਸ" [ expression ] ";"
          | "ਜੇ" expression block [ "ਨਹੀਂਤਾਂ" block ]
          | "ਜਦਤੱਕ" expression block
          | "ਰੋਕ" ";" | "ਜਾਰੀ" ";" | expression ";" ;
expression = logicalOr ;
logicalOr = logicalAnd { "||" logicalAnd } ;
logicalAnd = equality { "&&" equality } ;
equality = comparison { ("==" | "!=") comparison } ;
comparison = additive [ ("<" | "<=" | ">" | ">=") additive ] ;
additive = multiplicative { ("+" | "-") multiplicative } ;
multiplicative = unary { ("*" | "/" | "%") unary } ;
unary = ("!" | "-") unary | primary ;
primary = literal | identifier [ "(" [ expression { "," expression } ] ")" ] | "(" expression ")" ;
```
This is a grammar sketch, not a complete lexical or parser specification. Later RFCs extend it with modules, aggregates, generics, pointers, attributes and ABI declarations.

## 5. Types and semantics
Fixed signed/unsigned 8,16,32,64-bit integers; target-width integers; IEEE binary32/64 floats; boolean; unit; Unicode scalar; UTF-8 strings. Proposed signed 32-bit spelling ਪੂਰਨ੩੨ (ASCII digit form ਪੂਰਨ32 equivalent). Remaining spellings require review. No implicit narrowing or signed/unsigned conversion; explicit casts with documented checked/truncating behavior. Local inference only when type is unambiguous. All reads require initialized values. Conditions must be boolean. Immutable by default. Lexical scoping, no implicit shadowing in initial subset. Functions have explicit parameter types; omitted return type is unit. Non-unit functions must return on all reachable paths. Evaluate operands and arguments left to right; logical operators short circuit. Integer overflow, divide-by-zero and out-of-bounds accesses trap in safe mode, independent of optimization; explicit wrapping/saturating operations may be added. No implicit numeric truthiness.

## 6. Memory and concurrency
Propose ownership, move semantics and checked borrows; shared references immutable and mutable references exclusive. Exact lifetime, aliasing and destruction rules require dedicated RFC and implementation tests. Allocation explicit in freestanding code. No use-after-free or data races permitted in safe code. Raw pointer dereference, MMIO, inline assembly and unsafe FFI require audited unsafe boundaries. Atomics and memory ordering need target-aware specification; volatile is not synchronization. No universal safety guarantee until validated.

## 7. Systems and interoperability
Hosted and freestanding profiles share semantics. Freestanding profile cannot depend on heap, OS, or unwinding by default. Define layout/alignment, ABI, calling conventions, target-specific assembly, linking and interrupt rules in separate RFCs. Hardware access follows privilege and OS constraints. Standard library layered into core, allocation and hosted facilities.

## 8. Illustrative source
```text
ਕੰਮ ਜੋੜ(ਅ: ਪੂਰਨ੩੨, ਬ: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ {
    ਵਾਪਸ ਅ + ਬ;
}

ਕੰਮ ਪਰਖ() -> ਪੂਰਨ੩੨ {
    ਰੱਖ ਨਤੀਜਾ = ਜੋੜ(20, 22);
    ਜੇ ਨਤੀਜਾ == 42 {
        ਵਾਪਸ 0;
    } ਨਹੀਂਤਾਂ {
        ਵਾਪਸ 1;
    }
}
```
Expected result: ਪਰਖ returns 0. Not executable until compiler exists.

## 9. Conformance and compatibility
Positive fixtures: arithmetic precedence, lexical scope, immutable binding, function calls, short-circuit evaluation, Gurmukhi identifiers and numeric literals. Negative fixtures: reassignment to immutable binding, non-boolean condition, uninitialized read, invalid UTF-8, mixed-script numeric literal, type mismatch, missing return and out-of-loop break. Runtime fixtures: overflow and divide-by-zero trap. Verify diagnostics and identical observable behavior across debug/release. Freeze accepted grammar and semantics per version; breaking changes require RFC and versioning. No claim of performance parity before controlled benchmarks.

## 10. Development order
Review language rules; settle complete type/keyword tables, Unicode/security and memory RFCs; build reference lexer/parser and tests; implement type checker and small executable subset; validate against conformance suite; add native backend; grow freestanding and hosted capabilities incrementally. Prototype findings can revise draft rules through RFCs. Do not implement the entire OS before basic semantics are validated.
