# Changelog

All notable changes to Nirmal are recorded here, per
`docs/STABILITY.md`. Nirmal is experimental; no version has
been released yet, so everything below is unreleased.

## Unreleased
- Pure-Nirmal DX tools (`tools/dx/dx.nirmal`, NIR-TOOL-01/02/03
  slice, draft): formatter `--diff`/`--write` via a new
  capture mode in `compiler/selfhost/fmt.nirmal`, lexical
  linter W001-W005, bounded stdio LSP (diagnostics, symbols,
  hover, definition, completion; one document), and an
  offline local-path package manager (`pkg
  init|check|tree|verify`, deterministic lock, stale/tamper
  verification, remote dependencies rejected). Not wired into
  the installed driver. See `tools/dx/README.md`.
- DX slice (LSP slice 6 + package slice 3 + getting
  started): `nirmal lsp` adds `textDocument/documentSymbol`
  (flat outline: top-level declarations plus struct fields /
  enum variants with `containerName`) and
  `textDocument/references` (same open document only;
  member/qualified/cross-file targets answer `null`, shadowed
  uses excluded; rename still not implemented/advertised).
  `nirmal pkg tree [DIR]` prints the resolved local
  dependency graph read-only (sorted, diamond repeats marked
  `(*)`, no lockfile write, no network). `fmt --check`
  before the first input now works as documented.
  New `docs/GETTING-STARTED.md` and verified `examples/`
  (hello 42, loop 15, enum/match 42, local-dependency
  package 42). See `docs/TOOLING.md`, `docs/PACKAGE.md`.
- Five/six-capture owned spawn (v0.12-46, CI
  pending): `ਸੌਂਪਚਲਾਓ੫(ਕੰਮ, a, b, c, d, e)` /
  `ਸੌਂਪਚਲਾਓ੬(ਕੰਮ, a, b, c, d, e, f)` (aliases
  `ਮੁੱਲਚਲਾਓ੫`/`ਮੁੱਲਚਲਾਓ੬`, spellings PROPOSED)
  hand five/six owned `ਪੂਰਨ੩੨` captures to a local
  five/six-parameter `ਕੰਮ -> ਖਾਲੀ/ਪੂਰਨ੩੨` worker
  by value, heap-boxed in one 20/24-byte `malloc`
  box exactly like the three/four-capture form
  (v0.12-32): trampoline loads the captures and
  frees the box exactly once before the worker,
  allocation failure traps before spawn,
  `pthread_create` failure frees then traps.
  Checker fail-closed mirroring v0.12-32 (capture/
  worker shape, interrupt direct+transitive,
  partition mixing, namesake per spelling), LLVM
  lowering and self-hosted emitter parity (fixture
  `box5-spawn.nirmal` exit 42, differential
  `box5-*`/`box6-*` accept/reject cases). Bounded
  at six: seven or more captures, closures, owned
  ref/raw/struct/droppable transfer and native
  parity not claimed. See `docs/CONCURRENCY-LIB.md`.
- Droppable-element container (v0.12-45, CI pending):
  lib/alloc slice 8 `ਸਫਾਈਸੂਚੀ` (spellings PROPOSED), a
  resizing 16-instance handle Vec over the static heap
  for the concrete droppable element `ਮਾਲਕਬਲਾਕ`, a
  move-only owner of one heap block whose registry-guarded
  `ਸਫਾਈ` destructor frees it exactly once (disarmed and
  duplicate owners are counted no-ops; drop count/tag are
  observable). Push/set consume the element either way —
  success transfers the plain (offset, tag) pair to the
  slot and disarms the moved-in owner, failure drops the
  element exactly once with the Vec unchanged — and
  overwrite/remove/pop/clear/free drop stored elements
  exactly once (reverse order on clear/free), take moves
  an owner back out, peeks are scalar-only. Generic
  droppable-element Vec/HashMap and droppable keys are
  not claimed: the checker rejects droppable nesting,
  storage elements, enum payloads and raw-pointer inners
  on every route, so generic drop glue needs compiler
  support, not lib code. See `docs/ALLOC-LIB.md`.
- Native-backend closure-pair parity (v0.12-44, CI pending):
  the Nirmal-written x86-64 backend now compiles closures
  slice 1 from emitter IR — `{code pointer, i32 capture}`
  (16 bytes) and `{code pointer, text descriptor}` (24
  bytes) pair construction with a patched worker address,
  whole-pair copy/reassignment (loop and branch-join
  included), passing a closure as a parameter in registers
  or stack words, and the capture-first indirect call.
  Partial pairs, public/extern/entry worker addresses,
  float and 8/16-bit indirect-call shapes, plain function
  pointers and malformed pair IR fail closed with no output
  published. Spawn capture trampolines (hosted `pthread`)
  and reverse C-ABI aggregate calls remain
  native-unsupported and reject. See `docs/CLOSURES.md`.
- Closures slice 2 (v0.12-42, CI pending): two explicit
  captures in the anonymous literal
  `ਬੰਦਕੰਮ [x: ਪੂਰਨ੩੨, s: ਲਿਖਤ] (y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ... }`
  and the closure value type
  `ਬੰਦਕੰਮ<cap, cap>(params) -> result`, each capture
  `ਪੂਰਨ੩੨` or `ਲਿਖਤ` in any combination/order, copied by
  value (`ਲਿਖਤ` view copy — bytes are not copied);
  captures + scalar call parameters ≤ 6, scalar/`ਖਾਲੀ`
  result, plus pair construction
  `ਬੰਦਕੰਮ(worker, cap, cap)`. The value is the triple
  {worker code pointer, capture, capture}, called
  indirectly captures-first in order, no allocation;
  the two-capture type never aliases the one-capture or
  `ਕੰਮਪਤਾ` type with the same worker signature. The
  slice-1 no-escape rules are unchanged: closure values
  live only in locals/parameters, and wrong capture
  count/type/order, duplicate capture names, assigning
  to a capture, returning, extern/C boundary, struct
  field, enum payload, storage, borrow, `ਆਕਾਰ` and
  interrupt-context indirect calls fail closed; no
  implicit or borrow capture. Checker, LLVM lowering
  and self-hosted emitter parity (fixture
  `closure2.nirmal` exit 42, differential `closure2-*`
  12 accept / 29 both-reject cases). Three or more
  captures, other capture types, escaping closures,
  generic/cross-module closure, C ABI and native
  parity not claimed. See `docs/CLOSURES.md`.
- Resizing text-key HashMap (v0.12-41, CI pending):
  lib/alloc slice 8 `ਲਿਖਤਵਧਦੀਨਕਸ਼ਾ<V>` (spelling
  PROPOSED), the resizing counterpart of the bounded
  `ਲਿਖਤਸੀਮਤਨਕਸ਼ਾ<V>`. 8-instance handle API mirroring
  `ਵਧਦੀਨਕਸ਼ਾ<K, V>`
  (`ਲਿਖਤਵਧਦੀਨਕਸ਼ਾਬਣਾਓ/ਪਾਓ/ਲਓ/ਹੈ/ਹਟਾਓ/ਸਾਫ਼/ਗਿਣਤੀ/
  ਸਮਰੱਥਾਗਿਣਤੀ/ਛੱਡੋ<V>`), initial capacity 16,
  doubling resize+rehash at 70% load counting
  tombstones to a 32768-slot ceiling, open addressing.
  Keys are ਲਿਖਤ by byte equality (djb2 byte hash);
  values are scalar (including ਤਰਕ), ਲਿਖਤ, or plain
  ਬਣਤਰ, copied whole. Storage is three parallel
  `ਯਾਦਵੰਡ` arrays (states/keys/values) coordinated on
  resize with rollback; fail-closed invalid handle,
  wrong-size V, corrupt slot state, allocation
  failure, ceiling and full handle table. Keys are
  borrowed views: the caller keeps key bytes alive
  while an entry is in the map — owned key copying is
  impossible at library level today and is not
  claimed. Droppable/ਸੀਬਣਤਰ V is checker-rejected;
  hosted-allocation backing, so no freestanding/kernel
  claim. See `docs/ALLOC-LIB.md` slice 8.
- Formatter slice 6 (v0.12-43, CI pending): comment
  attachment canonicalization + preservation on top
  of slices 1+2+3+4+5. Every comment is classified
  from line context — leading, trailing, inline,
  detached (own-line with a blank line before its
  code) or dangling (own-line before a closing `}`
  or end of file) — in a trivia model inside the
  formatter, since the lexer drops comments before
  the parser and the AST carries none. At a split
  boundary a block-comment run moves with the
  following statement/declaration/item/arm only
  when a classifiable token follows it on the line;
  otherwise it attaches trailing (`x = 1; /*c*/`
  stays on its line, `x: T, /*c*/ }` keeps the
  comment on the item line with `}` on its own
  line), so a split never strands a comment alone
  on a line or moves it across a closer. Blank
  lines next to an own-line comment group collapse
  to at most one (leading groups stay glued to
  their code, detached groups stay detached with
  exactly one blank line, the code-to-code cap of
  two is unchanged), blank lines before the first
  line are removed, and blank lines inside a
  multi-line block comment are never collapsed.
  The formatted output is verified to carry the
  exact comment and string/char literal text
  sequence of the slice-1 text, in order, failing
  closed to slice 1 otherwise. Idempotent. Full
  AST re-print, parser comment retention, line
  joining/wrapping, comment reordering/rewording
  and doc-comment semantics are not claimed. See
  `docs/TOOLING.md`.
- Package build integration slice 2 (v0.12-40, CI
  pending): `nirmal pkg build [DIR] [-o FILE]
  [-O0|-O2|-O3]` and `nirmal pkg run [DIR] [-- ARGS...]`
  over the slice-1 offline local-path graph — no public
  registry, no network, no shell. Resolution is
  deterministic (root entry first, dependency entries
  sorted by package name) and fails closed on missing,
  cyclic or conflicting dependencies; a missing
  `nirmal.lock` is written, a stale one fails the build
  until `nirmal pkg check` re-locks explicitly. With
  dependencies every package entry source declares
  `ਮੋਡੀਊਲ ਨਾਂ;` (unique across the graph) and imports
  dependency modules with `ਵਰਤ ਨਾਂ;`; entry modules link
  through the existing v0.5 module linker and native
  build pipeline to `target/<name>` by default. `pkg run`
  forwards arguments after `--` and exits with the
  program's exit code. No version ranges/solver,
  workspaces, features, dev-dependencies, scripts,
  `pkg test`, separate compilation or incremental
  rebuild claimed. See `docs/PACKAGE.md`.
- Closures slice 1 (v0.12-39, CI pending): anonymous
  literal `ਬੰਦਕੰਮ [x: ਪੂਰਨ੩੨] (y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ... }`
  (spelling PROPOSED) with one explicit capture copied
  by value (`ਪੂਰਨ੩੨`, or `ਲਿਖਤ` view copy — bytes are
  not copied), stored in the closure value type
  `ਬੰਦਕੰਮ<capture>(params) -> result` (up to five scalar
  call parameters, scalar/`ਖਾਲੀ` result), plus explicit
  pair construction `ਬੰਦਕੰਮ(worker, capture)`; the value
  is the pair {worker code pointer, capture}, called
  indirectly capture-first, no allocation. Closure
  values live only in locals/parameters: returning,
  extern/C boundary, struct field, enum payload,
  storage, borrow, `ਆਕਾਰ` and interrupt-context indirect
  calls fail closed; no implicit or borrow capture.
  Checker, LLVM lowering and self-hosted emitter parity
  (fixture `closure.nirmal` exit 42, differential
  `closure-*` accept/reject cases). Multi-capture,
  other capture types, escaping closures, generic/
  cross-module closure, C ABI and native parity not
  claimed. See `docs/CLOSURES.md`.
- Pointer cast + resizing struct/text Vec (v0.12-38, CI
  pending): `ਜਾਂਚਬਦਲੀ` (alias `ਪਰਖਬਦਲੀ`) gains the
  pointer form — exclusive raw pointer <-> exclusive
  raw pointer and exclusive raw pointer <->
  `ਕੁਦਰਤੀਆਕਾਰ`, unsafe-only (`ਅਸੁਰੱਖਿਅਤ { }`), target
  type from context, never guessed. Shared pointers
  neither cast nor are produced (no shared-to-exclusive
  upgrade), no other integer width forges or receives
  an address, and droppable/ਸੀਬਣਤਰ inners fail closed
  on either side. Checker, LLVM lowering (plain-`ptr`
  retag, `ptrtoint`/`inttoptr`) and self-hosted emitter
  parity (differential `ptr-cast-*` accept/reject
  cases, known_gap=0). On top of it, lib/alloc slice 7
  `ਪਤਾਵਧਦੀਸੂਚੀ<T>` (spellings PROPOSED): resizing
  generic Vec for plain-ਬਣਤਰ/ਲਿਖਤ T, 16-instance
  handle API mirroring scalar `ਵਧਦੀਸੂਚੀ<T>`
  (`ਪਤਾਵਧਦੀਸੂਚੀਬਣਾਓ/ਪਾਓ/ਲਓ/ਹੈ/ਰੱਖੋ/ਕੱਢੋ/ਸਾਫ਼/ਗਿਣਤੀ/
  ਸਮਰੱਥਾਗਿਣਤੀ/ਛੱਡੋ<T>`), initial capacity 4, doubling
  resize with whole-value copy over `ਯਾਦਵੰਡ` allocation,
  fail-closed invalid/freed/wrong-size-T/corrupt
  handle, out-of-range, allocation failure and full
  handle table; droppable/ਸੀਬਣਤਰ/ਚੋਣ T is
  checker-rejected. Backing is hosted allocation, not
  the static heap: no freestanding/kernel claim for
  this form, and resizing text/struct HashMap, C ABI
  and native parity are not claimed.
- Owned text capture spawn `ਸੌਂਪਚਲਾਓਲਿਖਤ(ਕੰਮ, text)`
  (alias `ਮੁੱਲਚਲਾਓਲਿਖਤ`, spellings PROPOSED): one
  owned `ਲਿਖਤ` byte copy heap-boxed (i32 length +
  bytes), trampoline builds a view over the box,
  calls the `ਕੰਮ(ਲਿਖਤ) -> ਖਾਲੀ/ਪੂਰਨ੩੨` worker and
  frees the box exactly once after it returns;
  checker fail-closed mirroring v0.12-22/32 plus a
  transitive no-escape scan (no storage/dereference
  write, no extern/unknown/indirect callee in the
  worker closure, destructors included), emitter
  parity (v0.12-37); closures, owned ref/raw/struct/
  droppable transfer and native parity not claimed.
- Raw pointer extension (v0.12-36, CI pending): `*T` /
  `*ਬਦਲ T` inner types widen from scalar-only to also
  accept ਲਿਖਤ and a plain ਬਣਤਰ (non-droppable,
  non-ਸੀਬਣਤਰ; generic instantiations included), in
  parameter/result/struct-field/enum-payload positions.
  Taking the address of an aggregate/text local,
  whole-value dereference load/store and pointer
  arithmetic are unsafe-only (`ਅਸੁਰੱਖਿਅਤ { }`); null
  and address equality stay safe, as for scalars, and
  scalar address-of stays safe. Droppable/ਸੀਬਣਤਰ/ਚੋਣ/
  reference/ਖਾਲੀ/ਕੰਮਪਤਾ/ਡੀਐਮਏ inners, shared-pointer
  writes, shared-to-exclusive upgrades and fresh
  address-of-local returns fail closed; safe references
  `&ਬਣਤਰ`/`&ਲਿਖਤ` remain rejected. Checker, LLVM
  lowering (whole-value struct/`%text` load/store,
  inner-stride `getelementptr`, plain native `ptr`) and
  self-hosted emitter parity (differential synthetic
  accept/reject cases, known_gap=0) plus the
  `raw-aggregate-pointer` fixture (exit 42). No C ABI
  claim for aggregate/text raw pointers, no native
  parity claim, and no resizing generic Vec/HashMap
  claim follows from this alone.
- Formatter slice 5: declaration/match item-per-line
  canonicalization on top of slices 1+2+3+4 — a
  top-level struct/enum declaration whose header fits
  on one line (`ਬਣਤਰ`/`ਢਾਂਚਾ`/`ਸੀਬਣਤਰ`/`ਸੀਢਾਂਚਾ`/
  `ਚੋਣ`/`ਚੁਣਾਅ`, generic type parameters included)
  gets one field/variant per line with the closing
  `}` on its own line and any trailing comma kept; a
  `ਮਿਲਾਨ`/`ਚੁਣੋ` first arm sharing the header line
  and a closing `}` sharing an arm's line likewise
  move to their own lines. Context is tracked across
  author lines, literal/comment contents are verbatim
  and never split points, generic/call/array/
  struct-literal commas never split, and a header,
  item or arm that cannot be classified on the line
  keeps the slice-4 rendering (fail closed),
  idempotent (v0.12-35, CI pending); full AST
  re-print, declaration reordering, line
  joining/wrapping and continuation-line alignment
  not claimed.
- Containers in lib/alloc (v0.12-34): resizing generic
  HashMap `ਵਧਦੀਨਕਸ਼ਾ<K, V>` for integer/ਅੱਖਰ scalar
  key/value over the ਵਧਦੀਸੂਚੀ<T> heap-cell encoding
  (5-cell slots, capacity 16 doubling resize+rehash at
  70% load, tombstones, update-in-place, fail-closed
  invalid handle / wrong-size K,V / missing key /
  non-round-tripping key or value / corrupt metadata
  or slot state), plus bounded text-key HashMap
  `ਲਿਖਤਸੀਮਤਨਕਸ਼ਾ<V>` (capacity 16 by value, ਲਿਖਤ keys
  by byte equality with the lib/core djb2 byte hash,
  scalar/text/struct values, droppable value rejected
  by the checker, fail-closed full/missing/corrupt).
  Resizing text/struct/droppable entries, a resizing
  text-key map, HashDoS resistance and iteration order
  not claimed; spellings PROPOSED.
- Self-hosted emitter reverse Nirmal->C aggregate
  extern-call parity (v0.12-33): a classifiable
  `ਸੀਬਣਤਰ` parameter/result in a `ਬਾਹਰੀ` declaration
  is declared and called with the stage0 SysV form
  (<=16B eightbyte coercion INTEGER `i64` / SSE
  `double` through a zeroed 16-byte buffer, >16B
  MEMORY `ptr byval` / hidden `ptr sret`), with
  differential cabi-reverse evidence (same C callee,
  stage0 and emitter IR, clang -O0/-O2, exit 42).
  Unclassifiable `ਸੀਬਣਤਰ` extern shapes
  (bool/text/raw/nested/empty/drop) fail closed in
  the emitter as in the stage0 checker; plain
  `ਬਣਤਰ` and scalar `ਤਰਕ`/`ਲਿਖਤ` extern signatures
  keep the internal ABI. Symbol-name parity,
  native-backend reverse calls and generic
  `ਸੀਬਣਤਰ<T>` extern signatures not claimed.
- Three/four-capture owned spawn `ਸੌਂਪਚਲਾਓ੩(ਕੰਮ, a, b, c)`
  / `ਸੌਂਪਚਲਾਓ੪(ਕੰਮ, a, b, c, d)` (aliases
  `ਮੁੱਲਚਲਾਓ੩`/`ਮੁੱਲਚਲਾਓ੪`, spellings PROPOSED): three/
  four owned ਪੂਰਨ੩੨ captures heap-boxed in one malloc
  box, trampoline loads them and frees the box exactly
  once, checker fail-closed as v0.12-22/27, emitter
  parity (v0.12-32); closures/5+-capture, owned
  text/ref transfer and native parity not claimed.
- LSP slice 5: member completion in `nirmal lsp` — after
  `.` the fields of the receiver's lexically determinable
  struct type, after `::` the variants of an enum
  (generic `ਚੋਣ<ਕਿਸਮ>::` and qualified
  `ਮੋਡੀਊਲ::ਚੋਣ::` included) or the items of the own or
  an imported sibling module (public only across a module
  boundary, `ਬਾਹਰੀ` interface names as fallback),
  prefix-filtered with `.`/`:` trigger characters;
  unknown, ambiguous, private and missing-import targets
  fail closed to an empty list (v0.12-31); ordinary
  cross-file completion, ਮਿਲਾਨ arm variants, built-in
  ਨਤੀਜਾ/ਚੋਣਵਾਂ variants and an editor session not claimed.
- Text/struct Vec extension in lib/alloc (v0.12-30):
  raw-storage-copy resizing `ਵਧਦੀਸੂਚੀ<T>` for ਲਿਖਤ/struct
  T recorded blocked (scalar-only raw pointers/storage,
  no pointer cast, `ਜਾਂਚਬਦਲੀ` numeric-only), with checker
  negatives pinning the blocker; bounded alternative
  landed: chunked `ਵੱਡੀਸੂਚੀ<T>` (capacity 256, by-value,
  fail-closed) for copyable text/plain-struct T with
  droppable T rejected by the checker, plus concrete
  resizing `ਲਿਖਤਵਧਦੀਸੂਚੀ` over `[ਲਿਖਤ; 8192]` storage.
  Resizing generic struct Vec and droppable elements not
  claimed.
- Formatter slice 4: statement/declaration-per-line
  normalization on top of slices 1+2+3 — a new line
  after a top-level (outside parentheses/brackets, any
  brace depth) `;`-terminated statement/declaration and
  after a `}` followed by a statement/declaration, at
  the segment's brace indent; literal/comment contents
  verbatim and never split points, continuations
  (`} ਨਹੀਂਤਾਂ {`, `};`/`},`/`})`, operator after `}`,
  trailing line comment, empty `;;`) never split,
  idempotent; unbalanced/unknown input falls back to
  the slice-3 fail-safe (slice-1 normalization only)
  and an unclassifiable boundary keeps the slice-3
  rendering (v0.12-29); full AST re-print,
  line joining/wrapping, splitting after `{` and
  continuation-line alignment not claimed.
- Generic bounded HashMap `ਸੀਮਤਨਕਸ਼ਾ<K, V>` (capacity 16,
  by-value, open addressing, fail-closed) in lib/alloc:
  integer/ਅੱਖਰ keys, scalar/text/struct values, droppable
  K/V rejected by the checker (v0.12-28); resizing generic
  HashMap and text/struct keys not claimed.
- Two-capture owned spawn `ਸੌਂਪਚਲਾਓ੨(ਕੰਮ, a, b)` (alias
  `ਮੁੱਲਚਲਾਓ੨`, spellings PROPOSED): two owned ਪੂਰਨ੩੨
  captures packed into the one pthread argument word,
  checker fail-closed as v0.12-22, emitter parity
  (v0.12-27); closures/3+-capture and native parity not
  claimed.
- LSP slice 4: field/variant/qualified hover and
  go-to-definition in `nirmal lsp` — struct field `x.field`
  when the receiver type is lexically determinable, enum
  variant `ਚੋਣ::ਰੂਪ` (generic `ਚੋਣ<ਕਿਸਮ>::ਰੂਪ` included),
  qualified `ਮੋਡੀਊਲ::ਨਾਂ` / `ਮੋਡੀਊਲ::ਚੋਣ::ਰੂਪ` for the
  own or an imported sibling module; private, missing and
  ambiguous names fail closed to null (v0.12-26); member completion not claimed.
- Formatter slice 3: token-aware spacing normalization
  on top of slices 1+2 — binary operators spaced,
  unary/borrow prefixes and generic angles tight,
  comma/semicolon/colon/dot/`::` canonical, literal
  and comment contents verbatim, idempotent;
  unbalanced braces/parens/brackets, unterminated
  literal/comment or unrecognized characters fall
  back to slice-1 normalization only (v0.12-25);
  full AST re-print not claimed.
- Reverse Nirmal->C aggregate extern calls (SysV
  eightbyte coercion, byval/sret) with C-fixture
  differential (v0.12-19); emitter parity not claimed.
- Generic bounded Vec `ਸੂਚੀ<T>` (capacity 16, by-value,
  fail-closed) in lib/alloc (v0.12-18); resizing generic
  containers not claimed.
- LSP slice 2: single-document hover, go-to-definition
  and completion in `nirmal lsp` (v0.12-17); cross-file
  and field/variant resolution not claimed.
- Bounded multi-argument process spawning
  `ਹੁਕਮਚਲਾਓ੪(path, arg1, arg2, arg3, arg4)` (spelling
  PROPOSED) + `lib/std` wrapper `ਹੁਕਮਚਲਾਓ੪ਮਿਆਰੀ`:
  up to four argv entries, boundaries preserved, no
  shell/PATH search, trailing empty = absent,
  empty-before-non-empty = -1 with no spawn
  (conformance v0.12-15).
- Package manager slice 1: `nirmal new`, `nirmal pkg check`,
  offline local path dependencies, deterministic `nirmal.lock`
  (conformance v0.12-14); no registry or network.
- Formatter slice 2: brace-depth re-indentation
  (4 spaces/level) on top of slice 1, braces in
  string/char literals and line/block comments ignored,
  unbalanced input falls back to slice-1 normalization
  only (v0.12-16); AST re-print not claimed.
- Formatter slice 1 `nirmal fmt [--check]` (v0.12-11).
- Networking loopback hooks (TCP 127.0.0.1 only) and
  `lib/net` wrappers (conformance v0.12-13); DNS/TLS/UDP
  not claimed.

### Added

- Versioning & stability policy (`docs/STABILITY.md`),
  approved by Ramanpreet on 2026-12-19: semantic versioning,
  deprecation/breaking-change rules, diagnostic-code
  permanence, release evidence rules, and full-conformance
  requirement for `1.0.0`. Publishing the policy is not a
  stable-release declaration.
- Hosted env/time/random/process hooks and `lib/std`
  wrappers (conformance v0.12-07).
- Aggregate text/raw-pointer/nested struct fields with
  ownership rules (conformance v0.12-08).
- C ABI >16-byte MEMORY aggregate export via byval/sret.
- lib/concurrency bounded channels + mutexes (v0.12-09).
- lib/json validation + extraction (v0.12-10).
- Formatter slice 1 `nirmal fmt [--check]` (v0.12-11).
- LSP slice 1 `nirmal lsp`: stdio JSON-RPC (hand-written,
  zero dependencies), diagnostics only — initialize/
  shutdown/exit, full-sync didOpen/didChange/didClose ->
  publishDiagnostics with Punjabi message, stable code and
  span; hover/completion/definition not yet (v0.12-12).
