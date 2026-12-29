# C ABI aggregate / bool / text export — implemented subset

Status: **implemented subset, fail closed outside it.**
Exports: scalars, `ਤਰਕ` (C `_Bool`), `ਲਿਖਤ`
(`{const char*, int32_t}` borrowed-for-call, validated), and
`ਸੀਬਣਤਰ` C-layout aggregates with scalar int/float/`ਅੱਖਰ`
fields (SysV classification table in `classify_c_struct`,
C-fixture differentials at -O0/-O2 in native.rs
`cabi_pair_in_c_differential`/`cabi_pair_out_c_differential`/
`cabi_big_in_c_differential`/`cabi_big_out_c_differential`
and packed shapes in `cabi_packed_export_c_differential`).
The self-hosted emitter implements the same aggregate
export subset (v0.12-23, see below) and the reverse
Nirmal->C aggregate extern-call subset (v0.12-33,
see below).
Plain `ਬਣਤਰ`,
bool/text inside aggregates, enum, reference, raw-pointer,
fn-pointer and DMA exports stay rejected. Native backend
export stays i32->i32 only. Nothing here is a stability
promise.

Target: x86-64 System V AMD64 ABI (the only native target
today). Other targets need their own annex; no guessing.

## ਤਰਕ (bool)

Nirmal `ਤਰਕ` is LLVM `i1`, which is **not** C `_Bool`.
Export boundary converts: parameter `_Bool` (i8, value 0/1;
any nonzero byte is true per C, normalized on entry), result
`_Bool` zero-extended. Internal representation stays `i1`.
Reject bool inside aggregates until the aggregate rules below
are implemented and tested against a C fixture.

## Text (ਲਿਖਤ)

`ਲਿਖਤ` is a view `{ptr, i32 len}`, not NUL-terminated, not
owned. C export form is a struct by value
`struct { const char *ptr; int32_t len; }` — SysV class
MEMORY? Two eightbytes: INTEGER (ptr) + INTEGER (i32 + padding)
=> passed in registers rdi/rsi as two INTEGER eightbytes,
returned in rax/rdx. Ownership: borrowed for the call only;
C side must not retain or free. An owned-text export needs
the ownership design first and is **not** defined here.
Null ptr with len 0 is the empty text; null with len > 0 is
invalid and must be rejected/trap at the boundary, never
dereferenced.

## Aggregates (ਬਣਤਰ / ਸੀਬਣਤਰ)

Only `ਸੀਬਣਤਰ` (C-layout) structs may cross the C boundary.
Plain `ਬਣਤਰ` layout is defined inside Nirmal (v0.12-24:
field order, natural alignment, tail padding — the same
numbers ਆਕਾਰ/ਸਥਿਤੀ report), but it carries no C-ABI promise
and stays rejected at the boundary.
SysV classification per eightbyte (INTEGER / SSE / MEMORY):
- size > 16 bytes, or any unaligned field, or x87/quad
  fields => MEMORY: passed on stack / returned via hidden
  sret pointer in rdi.
- otherwise each eightbyte classified by merging field
  classes (INTEGER wins over SSE; MEMORY anywhere => MEMORY).
- all-INTEGER => registers in order; SSE eightbytes => xmm.
The export wrapper lowers a <=16B aggregate exactly like
the reverse direction below: each eightbyte crosses as one
coerced scalar (INTEGER `i64`, SSE `double`; a two-eightbyte
result as a two-scalar LLVM struct), unpacked/packed through
a zeroed 16-byte buffer so padding is defined — never the
raw LLVM struct type, whose one-register-per-element passing
disagrees with SysV for packed shapes such as
`{ਪੂਰਨ੩੨, ਪੂਰਨ੩੨}` (one INTEGER eightbyte),
`{ਦਸ਼ਮਲਵ੩੨, ਦਸ਼ਮਲਵ੩੨}` (one SSE eightbyte) and
`{ਦਸ਼ਮਲਵ੩੨, ਪੂਰਨ੩੨}` (INTEGER wins). >16B MEMORY keeps
`ptr byval` parameters and the hidden `ptr sret` result.
Classification unit-test table (`cabi_classification_table`),
export IR shape (`cabi_packed_export_aggregate_ir`) and
C-fixture differentials (C caller -> Nirmal callee, bool/
text/aggregate <=16B register classes incl. the packed
shapes above and a 12B partial second eightbyte, and >16B
MEMORY byval/sret) at -O0/-O2 gate this subset in CI:
native.rs `cabi_packed_export_c_differential` plus the
pair/big differentials named at the top. Enums (tagged
unions) stay rejected until their tag + payload layout is
given a C form here; references and DMA tokens never cross
(no C meaning).

## Reverse: Nirmal caller -> C callee (ਬਾਹਰੀ)

A `ਸੀਬਣਤਰ` aggregate in a `ਬਾਹਰੀ` (extern) declaration is a
C-boundary aggregate in the reverse direction too: the C
callee defines the stable mangled symbol
`nirmal_x<hex-of-UTF8-name>` with the matching C struct.
Lowering mirrors the classification exactly, never the raw
LLVM struct type (first-class struct passing assigns one
register per element, which disagrees with SysV eightbyte
packing for e.g. `{ਪੂਰਨ੩੨, ਪੂਰਨ੩੨}`, `{ਦਸ਼ਮਲਵ੩੨, ਦਸ਼ਮਲਵ੩੨}` and
`{ਦਸ਼ਮਲਵ੩੨, ਪੂਰਨ੩੨}`):

- <=16B: each eightbyte crosses as one coerced scalar —
  INTEGER as `i64`, SSE as `double` — packed/unpacked through
  a zeroed 16-byte buffer so padding is defined. A two-
  eightbyte result returns as a two-scalar LLVM struct.
- >16B MEMORY: parameter as `ptr byval`, result through a
  hidden `ptr sret` first argument, mirroring the export
  wrapper.

That declaration therefore denotes a C callee: a Nirmal
definition compiled as a separate object does not satisfy it
(its define keeps the internal ABI; whole-program linking
drops the declaration and calls the definition directly).
Use plain `ਬਣਤਰ` for Nirmal-to-Nirmal separate compilation.
The checker rejects a `ਸੀਬਣਤਰ` with bool/text/raw/nested
fields or a `ਸਫਾਈ` destructor in a `ਬਾਹਰੀ` signature (either
position), exactly as on the export side. Plain `ਬਣਤਰ` in a
`ਬਾਹਰੀ` signature stays the Nirmal-to-Nirmal separate-
compilation ABI and never crosses to C; scalar `ਤਰਕ`/`ਲਿਖਤ`
extern parameters likewise keep the internal ABI (the C
`_Bool`/text-view forms exist only on the export wrapper).
C-fixture differential: native.rs
`cabi_reverse_c_differential` at -O0/-O2, plus the
self-hosted emitter parity differential (v0.12-33,
below). The export wrapper
applies the same eightbyte coercion (see Aggregates above;
packed-shape export is v0.12-20), so both directions now
mirror the classification.

## Self-hosted emitter aggregate export (v0.12-23)

The self-hosted emitter (`compiler/selfhost/emitter.nirmal`)
implements the export direction above with the same
classification and fail-closed rules: it records the
`ਸੀਬਣਤਰ`/`ਸੀਢਾਂਚਾ` keyword per struct (plain `ਬਣਤਰ`
stays rejected), rejects empty/droppable aggregates and
bool/text/raw/nested/enum/reference fields, lowers
<=16B aggregates as coerced eightbytes (INTEGER `i64` /
SSE `double`, two-eightbyte result as a two-scalar LLVM
struct) packed/unpacked through a zeroed 16-byte buffer,
and >16B MEMORY aggregates as `ptr byval` parameters /
hidden `ptr sret` result, with the C struct alignment.
Wrapper parameter/result naming (`%argN_J`, `%sret`,
`%pbufN`, `%rbuf`) mirrors stage0. Evidence:
`compiler/selfhost/differential.py` cabi-export section —
one source through stage0 `emit-ir` and the emitter, both
IRs linked with the same C caller at clang -O0/-O2,
exit 42 (packed/mixed/12B/big shapes, scalar before and
after an aggregate), emitter IR define-line needles, and
plain/bool/text/raw/nested/empty/drop/enum export
rejects on both paths; plus the cli `export-aggregate*`
match cases. Not claimed: native-backend aggregate
export, and generic `ਸੀਬਣਤਰ<T>` instantiation export
(no fixture). Emitter reverse aggregate calls are
v0.12-33, below.

## Self-hosted emitter reverse aggregate calls (v0.12-33)

The self-hosted emitter implements the reverse direction
above with the same classification and fail-closed
rules: a `ਬਾਹਰੀ` declaration whose parameter or result
is a classifiable `ਸੀਬਣਤਰ` is declared and called with
the coerced form — <=16B eightbytes (INTEGER `i64` /
SSE `double`, two-eightbyte result as a two-scalar LLVM
struct) packed/unpacked through a zeroed 16-byte buffer,
>16B MEMORY as `ptr byval` parameter / hidden
`ptr sret` first argument, with the C struct alignment.
Scalar parameters before/after an aggregate, a unit
result with an aggregate parameter, a nested aggregate
call as an argument, a discarded aggregate result and
field access on an aggregate result all take the same
path; the result is always materialized. An
unclassifiable `ਸੀਬਣਤਰ` (bool/text/raw/nested field,
empty, or `ਸਫਾਈ` destructor) in a `ਬਾਹਰੀ` signature is
rejected by the emitter before any IR is emitted,
mirroring the stage0 checker. Plain `ਬਣਤਰ` and scalar
`ਤਰਕ`/`ਲਿਖਤ` extern signatures keep the internal
Nirmal-to-Nirmal ABI in the emitter exactly as in
stage0. Evidence: `compiler/selfhost/differential.py`
cabi-reverse section — one source through stage0
`emit-ir` and the emitter, both IRs linked against the
same C callee at clang -O0/-O2, exit 42 (two-eightbyte
INTEGER+SSE, packed {i32,i32} INTEGER / {float,float}
SSE / {float,i32} INTEGER-wins, 12B {i32,i32,i32},
>16B big byval+sret, scalar before and after an
aggregate, unit-result aggregate parameter, nested
call, discard, result field chain), emitter IR
declare/call needles, bool/text/raw/nested/empty/drop
extern rejects on both paths, and a plain-struct plus
scalar bool/text extern accept on both paths. Symbol
naming is not part of the claim: stage0 declares the
stable `nirmal_x<hex-of-UTF8-name>` symbol, the emitter
binds the plain C name through `--extern-symbol`, and
the differential C callee aliases one implementation
under both names. Not claimed: native-backend reverse
aggregate calls, generic `ਸੀਬਣਤਰ<T>` instantiation in a
`ਬਾਹਰੀ` signature (no fixture), and fn-pointer
aggregate signatures crossing to C.

## Symbol naming

Exports keep stable `nirmal_x<hex-of-UTF8-name>`; a C-facing
alias name is an explicit export annotation (future syntax),
never derived by transliteration guessing.

## Fail-closed rules outside the subset

Export validation keeps rejecting plain-ਬਣਤਰ/enum/reference/
raw/fn-pointer/DMA exports, and aggregates containing
bool/text fields. Reverse validation keeps rejecting
unclassifiable ਸੀਬਣਤਰ aggregates in ਬਾਹਰੀ signatures.
Native backend export stays i32->i32 wrapper only; other
scalar signatures fail closed there (LLVM path only).
