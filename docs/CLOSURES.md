# Closures — slice 1 (v0.12-39) + slice 2 (v0.12-42)

Spelling `ਬੰਦਕੰਮ` is **PROPOSED**, not owner-approved/stable.

## What is implemented

One or two explicit captures, copied by value at construction,
stored in a closure value type, called indirectly. Checker, LLVM
lowering and the self-hosted emitter implement the same subset;
the fixtures `compiler/tests/fixtures/closure.nirmal` and
`closure2.nirmal` (both exit 42) and the differential `closure-*`
/ `closure2-*` synthetic cases/reject sets are the parity
evidence (CI pending, known_gap=0/mismatch=0 expected).

```nirmal
ਕੰਮ ਲਾਗੂ(c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨, ਲਿਖਤ>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨, y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ {
    ਵਾਪਸ c(y);
}
ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {
    ਬਦਲ x = 20;
    ਰੱਖ s = "ਪੰਜਾਬੀ";
    ਰੱਖ c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨, ਲਿਖਤ>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ =
        ਬੰਦਕੰਮ [x: ਪੂਰਨ੩੨, s: ਲਿਖਤ] (y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ {
            ਵਾਪਸ x + ਲੰਬਾਈ(s) + y;
        };
    x = 100;              // captures already copied: c(4) is still 42
    ਵਾਪਸ ਲਾਗੂ(c, 4);
}
```

- Type: `ਬੰਦਕੰਮ<captures>(params) -> result`. One or two
  captures, each `ਪੂਰਨ੩੨` or `ਲਿਖਤ` in any combination and
  order (`<ਪੂਰਨ੩੨, ਪੂਰਨ੩੨>`, `<ਪੂਰਨ੩੨, ਲਿਖਤ>`, `<ਲਿਖਤ, ਪੂਰਨ੩੨>`,
  `<ਲਿਖਤ, ਲਿਖਤ>`). Captures + call parameters ≤ 6 (the
  packed-signature limit), so up to 5 scalar call parameters
  with one capture and 4 with two; scalar or `ਖਾਲੀ` result.
  The two-capture form is a distinct type from the one-capture
  form and from `ਕੰਮਪਤਾ` even when the worker signature is the
  same: `ਬੰਦਕੰਮ<ਪੂਰਨ੩੨, ਪੂਰਨ੩੨>() -> ਪੂਰਨ੩੨`,
  `ਬੰਦਕੰਮ<ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨` and
  `ਕੰਮਪਤਾ(ਪੂਰਨ੩੨, ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨` never alias, and assigning
  one to another rejects.
- Literal: `ਬੰਦਕੰਮ [name: capture-type, ...] (params) -> result
  { body }`. The capture list is explicit and contains one or
  two entries; duplicate capture names and a capture name equal
  to a parameter name reject. The body is lifted to a top-level
  worker whose first parameters are the captures in order, so
  there is no implicit capture: any other outer local is unknown
  inside the body and rejects. Capture parameters are immutable
  inside the body, like any parameter.
- Pair construction: `ਬੰਦਕੰਮ(worker, captures...)` pairs a bare
  named worker function — whose signature must be exactly
  `(captures..., params...) -> result` — with the capture
  expressions in order. This is the underlying pattern the
  literal desugars to. Construction needs the closure type from
  context (annotation, assignment or argument); it is never
  guessed, and a capture-expression count, type or order that
  disagrees with the contextual type rejects.
- Representation: the pair `{worker code pointer, captured
  value}` for one capture, the triple `{worker code pointer,
  capture, capture}` for two (`{ptr, i32, i32}`,
  `{ptr, i32, %text}`, `{ptr, %text, i32}`, `{ptr, %text, %text}`
  / emitter `%x` spelling). No allocation, no dispatch table.
  Indirect call extracts the worker and both captures and calls
  the worker with the captures first, in order. Capture
  expressions evaluate left to right at construction.
- Capture semantics: `ਪੂਰਨ੩੨` is copied; later reassignment of
  the source local does not affect the closure. `ਲਿਖਤ` copies the
  text view `{ptr, i32}` by value, consistent with existing text
  struct-field semantics — the bytes are **not** copied and no
  owned heap text is claimed. Mutating or freeing the underlying
  bytes through unsafe/library operations between construction
  and call is not made safe by capture; that mirrors existing
  text-view rules.

## Escape restrictions (fail closed)

A closure value may live only in a local binding or a function
parameter, be copied/reassigned between locals of the same closure
type, be passed as an argument, and be called indirectly. Passing
as a parameter is sound under these rules because the callee also
cannot return or store it, and the caller frame outlives the call.

Rejected: closure result type, returning a closure, `ਬਾਹਰੀ`
(extern) parameter/result, struct field, enum payload, storage
element, raw-pointer/reference/DMA inner type, field access,
arithmetic, ordering, equality, borrow of a closure, `ਆਕਾਰ`
(sizeof) of a closure type, indirect closure call inside a
`ਰੁਕਾਵਟ` interrupt handler, interrupt/extern/local-shadowed
worker, qualified `ਮੋਡ::ਕੰਮ` worker in pair construction, and a
user function/type named `ਬੰਦਕੰਮ` (reserved). Three or more
captures, a capture type other than `ਪੂਰਨ੩੨`/`ਲਿਖਤ` in either
position, and captures + parameters over six also reject.

## Limits

- Literal nesting ≤ 32; total literals ≤ 256 per parse (stage0) /
  per combined emitter source. Corner: a multi-module program
  under 256 literals per module but over 256 combined accepts in
  stage0 and rejects in the emitter.
- Emitter lifted workers are named `ਬੰਦਕੰਮ__g<source-offset>`. A
  user function literally named `ਬੰਦਕੰਮ__g<that offset>` plus a
  closure literal at exactly that offset duplicates in the
  emitter and rejects, while stage0 accepts. Known limitation.

## Not claimed

Three or more captures, borrow capture, capture types other than
`ਪੂਰਨ੩੨`/`ਲਿਖਤ`, text byte-copy/owned text, escaping/returning/
storing closures, closure in struct/enum/storage, text/struct/
enum/reference parameters or results, captures + parameters over
six, generic closure instantiation, cross-module closure passing,
C ABI, native-backend parity, sizeof closure.
