# C ABI aggregate / bool / text export — design (not implemented)

Status: **design only, fail closed.** Today exports are scalar
only (integer widths, `ਦਸ਼ਮਲਵ੩੨/੬੪`, `ਅੱਖਰ`, unit result);
`ਤਰਕ`, text, struct, enum, reference, raw-pointer, fn-pointer
and DMA exports are rejected because their C ABI is undefined
(STATUS.md). This document defines the ABI before any of them
is implemented. Nothing here is a stability promise.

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

Only `ਸੀਬਣਤਰ` (C-layout) structs may cross the C boundary;
plain `ਬਣਤਰ` layout is unspecified and stays rejected.
SysV classification per eightbyte (INTEGER / SSE / MEMORY):
- size > 16 bytes, or any unaligned field, or x87/quad
  fields => MEMORY: passed on stack / returned via hidden
  sret pointer in rdi.
- otherwise each eightbyte classified by merging field
  classes (INTEGER wins over SSE; MEMORY anywhere => MEMORY).
- all-INTEGER => registers in order; SSE eightbytes => xmm.
Implementation must include a classification unit-test table
and a C-fixture differential (C caller <-> Nirmal callee and
reverse) at -O0/-O2 before the checker accepts any aggregate
export. Enums (tagged unions) stay rejected until their tag
+ payload layout is given a C form here; references and DMA
tokens never cross (no C meaning).

## Symbol naming

Exports keep stable `nirmal_x<hex-of-UTF8-name>`; a C-facing
alias name is an explicit export annotation (future syntax),
never derived by transliteration guessing.

## Fail-closed rules until implemented

Checker keeps rejecting bool/text/aggregate/enum/reference/
raw/fn-pointer/DMA exports with the existing diagnostic.
Native backend export stays i32->i32 wrapper only; other
scalar signatures fail closed there (LLVM path only).
