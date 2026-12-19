# Closures — slice 1 (v0.12-39)

Spelling `ਬੰਦਕੰਮ` is **PROPOSED**, not owner-approved/stable.

## What is implemented

One explicit capture, copied by value at construction, stored in a
closure value type, called indirectly. Checker, LLVM lowering and
the self-hosted emitter implement the same subset; the fixture
`compiler/tests/fixtures/closure.nirmal` (exit 42) and the
differential `closure-*` synthetic cases/reject set are the parity
evidence (CI pending, known_gap=0/mismatch=0 expected).

```nirmal
ਕੰਮ ਲਾਗੂ(c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨, y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ {
    ਵਾਪਸ c(y);
}
ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {
    ਬਦਲ x = 20;
    ਰੱਖ c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ =
        ਬੰਦਕੰਮ [x: ਪੂਰਨ੩੨] (y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x + y; };
    x = 100;              // capture already copied: c(22) is still 42
    ਵਾਪਸ ਲਾਗੂ(c, 22);
}
```

- Type: `ਬੰਦਕੰਮ<capture>(params) -> result`. Exactly one capture,
  `ਪੂਰਨ੩੨` or `ਲਿਖਤ`. Up to 5 scalar call parameters (capture +
  parameters ≤ 6, the packed-signature limit), scalar or `ਖਾਲੀ`
  result.
- Literal: `ਬੰਦਕੰਮ [name: capture-type] (params) -> result { body }`.
  The capture list is explicit and contains exactly one entry. The
  body is lifted to a top-level worker whose first parameter is the
  capture, so there is no implicit capture: any other outer local is
  unknown inside the body and rejects. The capture parameter is
  immutable inside the body, like any parameter.
- Pair construction: `ਬੰਦਕੰਮ(worker, capture)` pairs a bare named
  worker function — whose signature must be exactly
  `(capture, params...) -> result` — with a capture expression.
  This is the underlying pattern the literal desugars to.
  Construction needs the closure type from context (annotation,
  assignment or argument); it is never guessed.
- Representation: the pair `{worker code pointer, captured value}`
  (`{ptr, i32}` or `{ptr, %text}` / `{ptr, %x}`). No allocation, no
  dispatch table. Indirect call extracts both and calls the worker
  with the capture first.
- Capture semantics: `ਪੂਰਨ੩੨` is copied; later reassignment of the
  source local does not affect the closure. `ਲਿਖਤ` copies the text
  view `{ptr, i32}` by value, consistent with existing text
  struct-field semantics — the bytes are **not** copied and no owned
  heap text is claimed. Mutating or freeing the underlying bytes
  through unsafe/library operations between construction and call is
  not made safe by capture; that mirrors existing text-view rules.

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
worker, qualified `ਮੋਡ::ਕੰਮ` worker in pair construction, and a user
function/type named `ਬੰਦਕੰਮ` (reserved).

## Limits

- Literal nesting ≤ 32; total literals ≤ 256 per parse (stage0) /
  per combined emitter source. Corner: a multi-module program under
  256 literals per module but over 256 combined accepts in stage0
  and rejects in the emitter.
- Emitter lifted workers are named `ਬੰਦਕੰਮ__g<source-offset>`. A
  user function literally named `ਬੰਦਕੰਮ__g<that offset>` plus a
  closure literal at exactly that offset duplicates in the emitter
  and rejects, while stage0 accepts. Known limitation of slice 1.

## Not claimed

Multi-capture, borrow capture, capture types other than
`ਪੂਰਨ੩੨`/`ਲਿਖਤ`, text byte-copy/owned text, escaping/returning/
storing closures, closure in struct/enum/storage, text/struct/enum/
reference parameters or results, more than five call parameters,
generic closure instantiation, cross-module closure passing, C ABI,
native-backend parity, sizeof closure.
