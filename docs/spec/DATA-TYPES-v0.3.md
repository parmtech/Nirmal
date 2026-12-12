# Nirmal (ਨਿਰਮਲ) — Data types v0.3
Status: proposed normative rules for review. Implemented subset (2026-12-12): integer widths, ਦਸ਼ਮਲਵ੩੨/੬੪, ਅੱਖਰ, checked conversion — see STATUS.md and CONFORMANCE.tsv for what is proven; the rest is not implemented. Extends LANGUAGE-RULES.md and EXAMPLES-AND-RULES-v0.2.md. Apache-2.0.

## Primitive types
Canonical spelling uses Gurmukhi digits; ASCII digit equivalents are accepted in width keywords (reserved tokens). Widths are bits, not bytes. Integer representations are two's complement for signed and ordinary binary for unsigned.

| Canonical type | Meaning | Range / representation |
|---|---|---|
| ਪੂਰਨ੮ | signed 8-bit | -128..127 |
| ਪੂਰਨ੧੬ | signed 16-bit | -32768..32767 |
| ਪੂਰਨ੩੨ | signed 32-bit | -2147483648..2147483647 |
| ਪੂਰਨ੬੪ | signed 64-bit | -2^63..2^63-1 |
| ਕੁਦਰਤੀ੮ | unsigned 8-bit | 0..255 |
| ਕੁਦਰਤੀ੧੬ | unsigned 16-bit | 0..65535 |
| ਕੁਦਰਤੀ੩੨ | unsigned 32-bit | 0..2^32-1 |
| ਕੁਦਰਤੀ੬੪ | unsigned 64-bit | 0..2^64-1 |
| ਪੂਰਨਆਕਾਰ | signed pointer-width integer | target dependent |
| ਕੁਦਰਤੀਆਕਾਰ | unsigned pointer-width integer | target dependent |
| ਦਸ਼ਮਲਵ੩੨ | binary floating point | IEEE 754 binary32 |
| ਦਸ਼ਮਲਵ੬੪ | binary floating point | IEEE 754 binary64 |
| ਤਰਕ | boolean | ਸੱਚ / ਝੂਠ |
| ਅੱਖਰ | Unicode scalar | U+0000..U+10FFFF excluding surrogates |
| ਖਾਲੀ | unit | one value, no payload |

The floating-point names do not imply decimal arithmetic. Exact decimal/fixed-point arithmetic and 128-bit integers are deferred. Boolean storage proposed as one byte, valid values 0 and 1; Unicode scalar storage as four bytes. Unit has zero payload; ABI behavior requires target specification.

## Compound types (syntax proposed)
- [T; N]: fixed-size array, compile-time nonnegative length, contiguous elements. Index 0 through N-1; safe indexing checks bounds.
- [T]: unsized slice data; references to slices carry pointer and length, with representation and ownership to be finalized. No implicit copying of backing storage.
- ਲਿਖਤ: immutable UTF-8 text view, distinct from owned dynamic text; validate UTF-8 at safe construction; length in bytes, scalar iteration explicit; grapheme processing belongs to library.
- ਬਣਤਰ: nominal record, named fields; explicit initialization of all fields. Default layout unspecified unless ABI/layout attribute selected.
- ਚੋਣ: nominal tagged union, one active variant; safe access through exhaustive matching. No assumed in-memory tag layout.
- Optional and result values are tagged unions; no implicit null in safe references. Raw pointer/reference syntax, ownership and lifetime rules deferred to memory RFC.
- Function types specify parameter and return types and ABI; closure capture and representation deferred.
- Generics are statically checked; initial implementation may monomorphize. No implicit boxing or allocation.

## Type checking and conversions
Strong static typing, nominal records/unions; primitive aliases do not create distinct types unless explicitly declared as new types in a later RFC. No implicit integer width changes, signedness changes, float/integer conversions or truthiness. Context determines unsuffixed literal type when unambiguous, otherwise signed 32-bit for integer and binary64 for float; unrepresentable literals are errors. Unary negative integer literals are range-checked as signed values (allow -2147483648 in signed 32-bit). Local inference only with unique type; public function signatures explicit. Checked conversions fail explicitly using a result type; wrapping, saturating and truncating conversions must be separately named. Float-to-int checked conversion rejects NaN, infinity and out-of-range values, truncates toward zero otherwise. Integer-to-float may round; document this in conversion APIs. No pointer/integer conversion in safe code.

## Arithmetic and floating-point
Safe integer add/subtract/multiply overflow traps; divide/remainder by zero and signed MIN/-1 trap; division truncates toward zero, remainder follows dividend sign. Explicit wrapping/saturating alternatives. Shift counts must be within width; right shift signed arithmetic, unsigned logical; left shift bitwise truncation is explicit in shift semantics, not arithmetic multiplication. Bitwise `& | ^` and shifts `<< >>` are integer-only (PROPOSED precedence, implemented: `& ^ |` bind tighter than comparisons, shifts tighter than addition — unlike C); an out-of-width or negative shift count traps. A storage index of the form `x & MASK` with MASK inside the storage, a constant index inside the storage, or `j % M` for a proven non-negative loop counter with M inside the storage is bounds-proven and needs no runtime guard; all other indices keep the guard. Float operations use round-to-nearest ties-to-even by default; IEEE NaN, infinities and signed zeros supported. No implicit fast-math reassociation or contraction. Two explicit opt-in compiler flags exist (implemented, E25/E26): `--fma-contract` contracts `a*b+c` to a single-rounding FMA, and `--float-reassoc` permits reassociation of float add/mul (vector reduction) — NaN/infinity semantics are preserved in both (no nnan/ninf), only rounding order may change; the default remains exact IEEE order. The explicit ਫਮਾ/ਗੁਣਾਜੋੜ builtin is the source-level FMA spelling. exact NaN payload portability not promised. Equality follows IEEE for floats; no automatic total ordering. Boolean logical operators short circuit.

## Layout and hardware
8-bit bytes on initial targets x86-64 and AArch64. Scalar sizes fixed as above; pointer size and alignment target-defined. Array stride follows element size including padding. Default record field layout and padding not portable; explicit C ABI layout follows target C ABI, not universal byte format. Packed layout and unaligned access require defined operations; never silently create misaligned references. Endianness target-defined; file/network formats use explicit endian conversions. No raw byte reinterpretation of invalid boolean, scalar, reference or union values in safe code. Initialization required before reads; padding bytes not semantic values. No allocation, OS services or GC implied by primitive types.

## Examples
```text
ਕੰਮ ਜੋੜ(ਅ: ਪੂਰਨ੩੨, ਬ: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ {
    ਵਾਪਸ ਅ + ਬ;
}
ਕੰਮ ਪਰਖ() -> ਤਰਕ {
    ਰੱਖ ਨਤੀਜਾ: ਪੂਰਨ੩੨ = ਜੋੜ(20, 22);
    ਵਾਪਸ ਨਤੀਜਾ == 42;
}
```
Array/record/union declaration grammar awaits a separate RFC; do not treat it as parser-ready.

## Checked conversion spelling (PROPOSED, implemented)
`ਜਾਂਚਬਦਲੀ(x)` — alias `ਪਰਖਬਦਲੀ(x)`, one canonical meaning per the dialect alias layer. The target type comes from context (annotation, assignment, return, argument, operand) and is never guessed; without context the call is rejected. Allowed: float→int (rejects NaN/infinity/out-of-range, truncates toward zero), int→float (may round), float→float (checked narrowing: finite stays finite), int→ਅੱਖਰ (rejects surrogates and >U+10FFFF), ਅੱਖਰ→int. Failure currently traps like safe overflow; when ਨਤੀਜਾ (Result, v0.5) lands it should carry the failure as a value instead. Float literals are `digits.digits[e±digits]` in one numeral script; ਅੱਖਰ literals are `'c'` with `\u{...}` escapes, exactly one Unicode scalar.

## Proposed conformance cases
1. Signed 8-bit literal 127 accepted.
2. Signed 8-bit literal 128 rejected.
3. Signed 8-bit literal -128 accepted.
4. Unsigned 8-bit literal -1 rejected.
5. Signed 32-bit minimum literal accepted.
6. Mixed signed and unsigned addition rejected without explicit conversion.
7. Integer condition rejected.
8. Safe signed overflow traps.
9. Divide by zero traps.
10. Signed minimum / -1 traps.
11. Short-circuit skips invalid division.
12. Array index equal to length traps.
13. Invalid UTF-8 rejected by checked text construction.
14. Surrogate rejected as Unicode scalar.
15. NaN checked conversion to integer fails.
16. Float NaN equality false.
17. Gurmukhi and ASCII width spellings resolve to same primitive.
18. Pointer-width integer matches target pointer width.
19. C-layout fixture matches target ABI.
20. Freestanding primitive-only program has no heap dependency.

All tests are specified expectations, not executed results. Next RFC: ownership, borrowing, references, pointers and layout/ABI details. Review terminology with Punjabi speakers and systems developers before freezing grammar. No benchmark or compiler implementation claimed.
