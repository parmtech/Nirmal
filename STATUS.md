# Nirmal — STATUS

> **#488 build update.** Use the [Linux x86-64 pure kit](README.md#run-the-example)
> and [native tests](README.md#reproduce-the-tests). Stage0 commands, Cargo,
> Clang paths, LSP, packages and historical test counts below apply to the
> archived compiler at `48bd34b`. They are not current acceptance evidence.
> Contribution and approval rules still apply.

Last verified: 2026-12-19. Eh file sach dasdi hai: ki baneya hai, ki adhoora hai, ki sirf design hai.
Spec files history ne; je spec te eh file takraun, eh file te `docs/CONFORMANCE.tsv` sach ne.

## Score

Conformance (`docs/CONFORMANCE.tsv`, 187 cases): **181 covered, 6 partial, 0 deferred.**
The **Muse-base CI** evidence in the table refers to [compiler workflow 50496210986](https://github.com/parmtech/Nirmal/actions/runs/50496210986) on `bae86fa9ba90e8246074382ebc56c8d79d78b2af`. Its debug/release native tests, stage0/emitter differential, installed-driver checks and emulator tests passed. That run predates the independent review fixes and is not evidence for real-device MMIO, native-speaker validation, or untested target support. Those six cases remain partial. The hosted TCP review adds regression coverage for per-thread receive state and bounded accept; it does not expand the network scope beyond loopback.
Five/six-capture owned spawn (v0.12-46, Muse-base CI): ਸੌਂਪਚਲਾਓ੫/ਸੌਂਪਚਲਾਓ੬ (alias ਮੁੱਲਚਲਾਓ੫/ਮੁੱਲਚਲਾਓ੬, PROPOSED) panj/chhe owned ਪੂਰਨ੩੨ capture ikko malloc box (20/24 byte) vich, v0.12-32 wala hi heap-box raah, trampoline load karke box exactly ik vaar free karda hai, checker fail-closed, box5-spawn fixture exit 42, emitter parity differential;
native-backend closure-pair parity (v0.12-44, Muse-base CI): Nirmal-written x86-64 backend hun {code pointer, capture} pair construct/copy/pass (register ja stack words) te capture-first indirect call karda hai, partial pair/public-extern worker/float-8-16-bit shapes fail-closed reject;
Droppable-element container ਸਫਾਈਸੂਚੀ landed (v0.12-45, Muse-base CI): concrete ਮਾਲਕਬਲਾਕ move-only heap-block owner (registry-guarded ਸਫਾਈ destructor, exactly-once free, observable drop count/tag) in a resizing 16-instance handle Vec over the static heap — push/set consume the element, overwrite/remove/pop/clear/free drop stored elements exactly once; generic droppable Vec/HashMap still checker-rejected and not claimed.
  ਯਾਦਛੱਡੋ sirf ਅਸੁਰੱਖਿਅਤ andar. Concurrency subset (v0.4-19): ਧਾਗਾਚਲਾਓ/ਧਾਗਾਉਡੀਕੋ native threads + ਪਰਮਾਣੂਵਧਾਓ fetch-add; threaded module vich plain/volatile storage access reject, storage sirf atomics naal (safe code, --single-core lod nahi). Owned-capture spawn (v0.12-22): ਸੌਂਪਚਲਾਓ(ਕੰਮ, value) (alias ਮੁੱਲਚਲਾਓ, spellings PROPOSED) ik owned ਪੂਰਨ੩੨ capture by-value thread nu dinda hai (pthread arg register, koi allocation/borrow nahi); checker fail-closed — text/ref/raw/droppable capture, galat wor
Resizing text-key HashMap ਲਿਖਤਵਧਦੀਨਕਸ਼ਾ<V> landed (v0.12-41, Muse-base CI): 8-instance handle API, cap 16 doubling resize+rehash to 32768 ceiling, tombstones, ਲਿਖਤ keys by byte equality (borrowed views — caller keeps key bytes alive; owned key copy not claimed), scalar/text/plain-struct values, droppable/ਸੀਬਣਤਰ V checker-rejected, fail-closed invalid/wrong-size-V/double-free/full-table; hosted allocation backing, no freestanding/kernel claim.
Formatter slice 5 (v0.12-35): declaration/match item-per-line canonicalization, fail-closed to slice 4, idempotent. Formatter slice 6 (v0.12-43, Muse-base CI): comment attachment canonicalization + preservation — every comment classified leading/trailing/inline/detached/dangling from line context (trivia model in the formatter; the lexer drops comments before the parser, so the AST carries none), a block-comment run at a split boundary moves with the following statement/declaration/item/arm only when a classifiable token follows on the line and otherwise attaches trailing (`x = 1; /*c*/` stays, `x: T, /*c*/ }` keeps the comment on the item line), blank lines next to an own-line comment group cap at one with leading groups kept glued and detached groups kept detached, leading blank lines removed, block-comment interior blanks untouched, and the exact comment/literal text sequence verified against the slice-1 text (with block-comment interior whitespace preserved) with fail-closed fallback. Full AST re-print, line joining/wrapping, splitting
Phase 3 freestanding completion: constrained typed inline assembly
(`ਅਸੈਂਬਲੀ` allowlist, docs/FREESTANDING.md), per-CPU slots
(`lib/freestanding/percpu.nirmal`), interrupt-entry/QEMU acceptance
recorded (v0.12-01..03). Phase 4 lib/alloc (allocator/arena/
Vec/HashMap/HashSet multi-instance resize, i32) + lib/std hosted
slice (args/file/path/IO) landed (v0.12-04..06); generic bounded
ਸੂਚੀ<T> cap-16 by-value landed (v0.12-18); ਆਕਾਰ(T) for
scalar/text/plain-struct/generic types + resizing
ਵਧਦੀਸੂਚੀ<T> for integer/ਅੱਖਰ scalar T landed (v0.12-24;
plain ਬਣਤਰ layout defined field order/natural alignment,
text/struct/droppable resizing Vec not claimed); generic bounded
ਸੀਮਤਨਕਸ਼ਾ<K, V> HashMap cap-16 by-value (integer/ਅੱਖਰ keys,
scalar/text/struct values, fail-closed full/missing/corrupt)
added (v0.12-28; resizing generic HashMap and text/struct
keys not claimed); keys not claimed); text/struct Vec extension (v0.12-30):
raw-storage-copy resizing ਵਧਦੀਸੂਚੀ<T> for ਲਿਖਤ/struct T
recorded blocked at v0.12-30 (scalar-only pointers/storage,
no cast, ਜਾਂਚਬਦਲੀ numeric-only — bits unreachable; the
pointer half is lifted by v0.12-36 below and the cast
by v0.12-38, struct storage still absent), bounded
alternative landed instead: chunked ਵੱਡੀਸੂਚੀ<T> cap-256
by-value for copyable text/struct T (droppable T
checker-rejected) plus concrete resizing ਲਿਖਤਵਧਦੀਸੂਚੀ
over [ਲਿਖਤ; 8192] storage; droppable elements not
claimed. Resizing generic struct/text Vec
ਪਤਾਵਧਦੀਸੂਚੀ<T> landed (v0.12-38, Muse-base CI): ਜਾਂਚਬਦਲੀ
pointer cast (exclusive raw <-> exclusive raw,
exclusive raw <-> ਕੁਦਰਤੀਆਕਾਰ, unsafe-only, checker+
LLVM+emitter parity) turns ਯਾਦਵੰਡ's *ਬਦਲ ਕੁਦਰਤੀ੮ into
*ਬਦਲ T; 16-instance handle API mirroring scalar
ਵਧਦੀਸੂਚੀ<T>, cap 4 doubling whole-value copy,
fail-closed invalid/wrong-size-T/double-free/full-table,
droppable/ਸੀਬਣਤਰ/ਚੋਣ T checker-rejected. Backing is
hosted ਯਾਦਵੰਡ allocation, not the static heap, so no
freestanding/kernel claim for this form; resizing
text/struct HashMap still not claimed. Resizing generic HashMap
ਵਧਦੀਨਕਸ਼ਾ<K, V> (integer/ਅੱਖਰ scalar key/value over
heap cells, doubling resize+rehash, tombstones,
fail-closed) plus bounded text-key ਲਿਖਤਸੀਮਤਨਕਸ਼ਾ<V>
cap-16 by-value (byte equality + lib/core djb2 byte
hash, scalar/text/struct values, droppable rejected)
landed (v0.12-34; resizing text/struct/droppable
entries and resizing text-key map not claimed). Phase 5 hosted hooks landed: Phase 5 hosted hooks landed:
env/time/random/process builtins + lib/std wrappers,
fail-closed, emitter parity (v0.12-07). Bounded
multi-argument process spawning landed:
`ਹੁਕਮਚਲਾਓ੪(path, arg1, arg2, arg3, arg4)` (spelling
PROPOSED, up to four argv entries, trailing empty =
absent, empty-before-non-empty gap = -1 no spawn, no
shell/PATH/splitting; v0.12-15); variadic/argv-aggregate
and empty argv entries not claimed. Networking loopback slice landed: TCP 127.0.0.1-only hooks + lib/net, fail-closed, emitter parity (v0.12-13); DNS/TLS/UDP/IPv6/non-loopback not claimed. Package manager slice 1 landed: nirmal new + pkg check, offline local path deps, deterministic nirmal.lock (v0.12-14). Package build integration slice 2 (v0.12-40, Muse-base CI): nirmal pkg build/run resolve the same offline graph, verify-or-write the lockfile with stale-lock fail-closed (re-lock is the explicit pkg check step), link the root entry module with every dependency entry module through the existing module linker/build pipeline (root first, deps sorted by name; ਮੋਡੀਊਲ declaration + unique module names required with deps), default output target/<name>, pkg run forwards args after -- and propagates the exit code; no registry/network/publishing, version ranges, workspaces/features/dev-deps/scripts, pkg test, separate compilation or incremental rebuild claimed. Aggregate fields landed:
raw-pointer/text/nested struct fields with ownership
rules (v0.12-08); generic container API not yet claimed. C ABI bool/text/C-layout aggregate export implemented with
classification table + C-fixture differential (v0.11-05 covered);
reverse Nirmal->C aggregate calls landed (v0.12-19, eightbyte
coercion <=16B, byval/sret >16B, C-fixture differential);
packed-shape export coercion landed (v0.12-20, export wrapper
mirrors the reverse eightbyte coercion for {ਪੂਰਨ੩੨,ਪੂਰਨ੩੨}/
{ਦਸ਼ਮਲਵ੩੨,ਦਸ਼ਮਲਵ੩੨}/{ਦਸ਼ਮਲਵ੩੨,ਪੂਰਨ੩੨} param+result,
C-caller differential); emitter aggregate export landed (v0.12-23, differential cabi-export C-caller both IRs); emitter reverse parity landed (v0.12-33, differential cabi-reverse C-callee both IRs).
LSP slice 5 landed: `nirmal lsp` stdio JSON-RPC, hand-written
zero-dependency, diagnostics (v0.12-12) plus single-document
hover/definition/completion (v0.12-17), plus cross-file
hover/definition resolving top-level declarations in sibling
`.nirmal` files in the open document's directory, read from
disk, capped at 128 files / 1 MiB each, ambiguous duplicates
and directory escapes fail closed to null (v0.12-21), plus
field/variant/qualified hover/definition — struct field
`x.field` when the receiver type is lexically determinable
(annotation, struct-literal/call-return inference, copy/field
chain), enum variant `ਚੋਣ::ਰੂਪ` including generic
`ਚੋਣ<ਕਿਸਮ>::ਰੂਪ`, and qualified `ਮੋਡੀਊਲ::ਨਾਂ` /
`ਮੋਡੀਊਲ::ਚੋਣ::ਰੂਪ` for the own or an imported sibling
module with private/missing/ambiguous failing closed to null
(v0.12-26), plus member completion after `.`/`::` — the
fields of a lexically determinable receiver struct type,
the variants of an enum (generic and qualified included),
and the items of the own or an imported sibling module
(public only across a module boundary, `ਬਾਹਰੀ` interface
names as fallback), prefix-filtered with `.`/`:` trigger
characters and failing closed to an empty list on
unknown/ambiguous/private/missing-import (v0.12-31);
ordinary cross-file completion,
subdirectory/module following beyond the sibling scan,
ਮਿਲਾਨ arm variant resolution, built-in ਨਤੀਜਾ/ਚੋਣਵਾਂ variants
and an editor session not claimed. Formatter slice 4
added (CI green 559e1fa6): brace-depth re-indentation
(4 spaces/level, v0.12-16) plus token-aware spacing —
binary operators spaced, unary/borrow prefixes and
generic angles tight, comma/semicolon/colon/dot/`::`
canonical, literal and comment contents verbatim,
interior whitespace and blank lines collapsed, exactly
one trailing newline (v0.12-25) — plus
statement/declaration-per-line splitting: a new line
after a top-level (outside parentheses/brackets, any
brace depth) `;`-terminated statement/declaration and
after a `}` followed by a statement/declaration, at
the segment's brace indent, literal/comment-safe,
continuations (`} ਨਹੀਂਤਾਂ {`, `};`/`},`/`})`, operator
after `}`, trailing line comment, empty `;;`) never
split, idempotent (v0.12-29, CI green 559e1fa6); unbalanced
braces/parens/brackets, unterminated literal/comment
or an unrecognized character falls back to the slice-3
fail-safe (slice-1 normalization only), and an
unclassifiable boundary keeps the slice-3 rendering;
Formatter slice 5 (v0.12-35): declaration/match item-per-line canonicalization, fail-closed to slice 4, idempotent. Full AST re-print, line joining/wrapping, splitting
after `{`, comma-separated items and continuation-line
alignment not claimed. Versioning/stability policy Ramanpreet approved 2026-12-19,
published `docs/STABILITY.md` (PR #431/#432, row v0.11-06
covered; no stable release declared).
Dialect resolver subset chalda hai (v0.10-04..06/08..16/18..20 covered, 07 partial): alias canonical, correction/reported guard, byte-exact filename, script-matched numbered clarification, per-variety scoring, C19 clause-scoped negation ("ਨਾ ਖੋਲ੍ਹ, ਵਿਖਾ" = show) + sawaal/shart/taali/reported-Roman abstain guard. Bacha: per-boli native verification (01/02/03/17 partial harness, native pending) — fixture pass coverage da daava nahi.
License: Apache-2.0. Koi stable release nahi — experimental hai.

2026-12-19 nu dreamer branch main vich land ho gayi (PR #408-#410,
#414; slices 4-7 #414 vich combined, #411-#413 superseded close):
Nirmal-written emitter/driver, native x86-64 backend + linker,
freestanding driver, Dreamer engine + benchmark harness, kernel
payloads. Native backend hun SSA i32 parameters, 63-deep nested
regions, loop-continue two-arm regions te inner-loop final back
edge handle karda hai; emitter IR native object vich compile hunda
hai te self-driver CI (test + differential + shell-confirmation)
green hai. Bulk dreamer evidence JSON te archive main vich nahi
lande — oh dreamer branch te hi ne, summary/index main vich hai.

## Baneya hai (evidence naal)

- **Compiler (Rust):** Gurmukhi source → LLVM IR → Clang native x86-64 Linux program.
  Commands: `check`, `fmt`, `lsp`, `emit-ir`, `emit-obj`, `build`.
  Functions, immutable UTF-8 text (ਲਿਖਤ), input/output, Gurmukhi digits chalde ne.
  Integer widths ਪੂਰਨ੮/੧੬/੩੨/੬੪ + ਕੁਦਰਤੀ੮/੧੬/੩੨/੬੪ + ਪੂਰਨਆਕਾਰ/ਕੁਦਰਤੀਆਕਾਰ
  (x86-64 te 64-bit) native LLVM width te, literal range-check, koi implicit
  width/signedness conversion nahi, overflow/divide trap har width te.
  Float ਦਸ਼ਮਲਵ੩੨/੬੪ (IEEE, native float/double, NaN equality false, koi
  fast-math nahi) te ਅੱਖਰ (Unicode scalar, surrogate reject) vi chalde ne.
  Modules subset: ਮੋਡੀਊਲ/ਵਰਤ/ਜਨਤਕ (aliases ਇਕਾਈ/ਲਿਆਓ/ਸਾਂਝਾ), qualified
  call, private/missing/cyclic/duplicate-normalized reject, whole-program
  linking (koi runtime dispatch nahi). Separate compilation: ਬਾਹਰੀ ਕੰਮ
  interface declaration (alias ਬਾਹਰਲਾ, syntax PROPOSED) + stable hex symbol,
  per-module emit-obj link hunda hai, whole-program naal same behavior.
  Destructor ਸਫਾਈ (alias ਛੱਡੋ, syntax PROPOSED): ਸਫਾਈ ਵਾਲੀ ਬਣਤਰ move-only,
  scope exit/early return/break te reverse order exactly-once destruction
  (i1 live-flag, non-droppable te zero cost). Allocation ਯਾਦਵੰਡ (alias ਥਾਂਵੰਡ,
  syntax PROPOSED): ਚੋਣਵਾਂ<*ਬਦਲ ਕੁਦਰਤੀ੮> result, zero/PTRDIFF_MAX-to-vadda/
  allocator-null failure explicit ਕੁਝਨਹੀਂ variant hai (trap/silent null nahi),
  ਯਾਦਛੱਡੋ sirf ਅਸੁਰੱਖਿਅਤ andar. Concurrency subset (v0.4-19): ਧਾਗਾਚਲਾਓ/ਧਾਗਾਉਡੀਕੋ native threads + ਪਰਮਾਣੂਵਧਾਓ fetch-add; threaded module vich plain/volatile storage access reject, storage sirf atomics naal (safe code, --single-core lod nahi). Owned-capture spawn (v0.12-22): ਸੌਂਪਚਲਾਓ(ਕੰਮ, value) (alias ਮੁੱਲਚਲਾਓ, spellings PROPOSED) ik owned ਪੂਰਨ੩੨ capture by-value thread nu dinda hai (pthread arg register, koi allocation/borrow nahi); checker fail-closed — text/ref/raw/droppable capture, galat worker shape, interrupt context, te ਵੰਡਚਲਾਓ naal mixing reject; value-spawn fixture exit 42 O0/O2 CI, emitter parity differential match (KNOWN_GAPS khaali, known_gap=0), native parity claim nahi. Multi-capture owned spawn (v0.12-27): ਸੌਂਪਚਲਾਓ੨(ਕੰਮ, a, b) (alias ਮੁੱਲਚਲਾਓ੨, spellings PROPOSED, digit suffix ਹੁਕਮਚਲਾਓ੪ precedent) do owned ਪੂਰਨ੩੨ capture by-value thread nu dinda hai — dono spawner vich evaluate, ikko pthread arg word vich pack (pahla hethle 32 bit, dooja utle 32 bit, negative bit-exact), generated trampoline unpack karda hai, koi allocation/borrow nahi; checker fail-closed v0.12-22 barabar (galat worker shape, text/ref/bool capture kise vi position, interrupt context direct+transitive, ਵੰਡਚਲਾਓ naal mixing dono order, namesake har spelling layi alag); pair-spawn fixture exit 42 O0/O2 CI (i32 extremes dono position), emitter parity differential match (KNOWN_GAPS khaali, known_gap=0), native parity claim nahi. Three/four-capture owned spawn (v0.12-32): ਸੌਂਪਚਲਾਓ੩/ਸੌਂਪਚਲਾਓ੪ (alias ਮੁੱਲਚਲਾਓ੩/ਮੁੱਲਚਲਾਓ੪, PROPOSED) tin/char owned ਪੂਰਨ੩੨ capture ikko malloc box vich, trampoline load karke box exactly ik vaar free karda hai, checker fail-closed, box-spawn fixture exit 42, emitter parity. Owned text capture spawn (v0.12-37): ਸੌਂਪਚਲਾਓਲਿਖਤ heap-boxed text byte copy, trampoline frees box once after worker. Closures slice 1 (v0.12-39) landed; 5+-capture/owned ref transfer bacha hai. DMA ownership (v0.6-19): ਡੀਐਮਏਸੌਂਪੋ(&ਬਦਲ T) -> ਡੀਐਮਏ<T> move-only token (aliases ਯੰਤਰਸੌਂਪੋ/ਯੰਤਰਬਫਰ, syntax PROPOSED); token jinda hunde owner read/assign/re-borrow reject, ਡੀਐਮਏਮੁਕੰਮਲ completion (acquire fence) &ਬਦਲ T vapas dinda hai; device programming/mapping/cache maintenance platform obligation hai.
  Checked conversion ਜਾਂਚਬਦਲੀ (alias ਪਰਖਬਦਲੀ) — spelling PROPOSED hai,
  target context to aunda hai, guess nahi; NaN/inf/out-of-range trap karda
  hai jado tak ਨਤੀਜਾ (v0.5) value vich failure na deve.
- **Kernel experiment (QEMU):** frame allocator, timer, round-robin scheduler,
  2 logical CPU run queues, ring-3 user processes, Punjabi shell, files, calculator.
  W^X bootstrap map (code/rodata RX, data/stack RW+NX), runtime IPI + TLB
  shootdown (32/32 acked), per-CPU GS data, shell vich dialect forms +
  negation guard + clarification ("ਤੁਹਾਡਾ ਮਤਲਬ ਇਹ ਸੀ?"). 48 QEMU boot tests pass.
- **Diagnostics:** stable codes ਗ਼ਲਤੀ[E001–E004, E101–E118] + Punjabi ਸੁਝਾਅ hints +
  file:line:akhar span/caret (checker errors samet, PR #12/#16 merged;
  `docs/DIAGNOSTICS.md`). Phase 2 corpus test har 22 code di
  reachability + Punjabi hint CI vich prove karda hai. Formatter slice 1+2+3+4
  (v0.12-11, v0.12-16, v0.12-25, v0.12-29 CI green 559e1fa6:
  whitespace normalization + brace-depth re-indentation +
  token-aware spacing + statement/declaration-per-line
  splitting, unbalanced file te slice-1 fallback) te LSP
  slice 1+2+3+4+5 (v0.12-12 diagnostics, v0.12-17 single-document
  hover/definition/completion, v0.12-21 sibling-file
  hover/definition, v0.12-26 field/variant/qualified
  hover/definition, v0.12-31 member completion) ban gaye ne; AST re-print
  formatter agla kadam hai.
- **Fuzz CI (Phase 2):** `.github/workflows/fuzz.yml` deterministic
  seed 20261219, 300 case x check+emit-ir (token soup, mutated
  fixtures, random bytes); panic/signal/timeout/rc>1 te fail,
  exact `fuzz_cases=300 fuzz_bad=0` count summary vich. Generated
  code execute nahi hunda.
- **Benchmark pehla number** (`benchmarks/README.md`): 10M loop+fib28 run
  Nirmal 0.0122s / C 0.0111 / Rust 0.0112 / Zig 0.0165, binary 15,920 B
  sab to chhota, overflow trap on. Ik workload hai — wadda claim nahi. Teacher log: `docs/PERFORMANCE.md` (best/low + experiments).
- **lib/core slice 1 (Phase 3/4 start):** `lib/core/core.nirmal` module ਕੋਰ —
  owned text buffer + concat (all-or-nothing overflow), number format/parse
  (ASCII + Gurmukhi digits, overflow invalid), bounded list stable sort +
  binary/linear search, math/hash explicit invalid results; core_test exit 42
  O0/O2 CI, core_bench numbers CI log vich (speed claim nahi). Single-instance
  buffer limit + heap owned-text ownership design baki — docs/CORE-LIB.md.
- Kernel da zyada hissa hale C/assembly hai; Nirmal islands ne (frames, queues, scheduler logic).

## Adhoora / partial

- Copy scalar semantics (v0.4-03), debug/release synchronization behavior (v0.6-20).
  Lock/interrupt context restrictions (v0.7-12) covered hai (2026-12-19):
  general spinlock ਤਾਲਾਬੰਦੋ/ਤਾਲਾਕੋਸ਼ਿਸ਼/ਤਾਲਾਖੋਲ੍ਹੋ (PROPOSED) i32 storage cell te,
  interrupt context vich blocking acquire/spawn/join/alloc/hosted-IO/extern/
  indirect/recursion checker reject (direct+transitive), lock.nirmal O0/O2/O3
  exit 42 CI. Bacha sach: selfhost emitter lock parity, held-lock plain
  storage access, lock owner/ordering proof — docs/LOCK-INTERRUPT.md.
  Selfhost emitter lock parity differential vich hai. Debug/release kernel
  behavior (v0.7-20) covered hai: release + debug compiler dono O0/O2
  kernel 48-48 QEMU boots CI vich (2026-12-19).

### Phase 2 partial decisions (2026-12-19)

Conformance score at decision time: 127 covered, 8 partial, 0 deferred
(v0.7-20 + v0.7-12 covered, lib/core v0.11-01..04 naal hun 133/6/0).
Scope-out below means excluded from the Phase 2 exit gate with a stated
reason — it does **not** turn a partial into covered, and no unproven
claim is made. The TSV rows stay `partial` until real evidence lands.

Scoped out of Phase 2 exit (evidence needs people/hardware CI cannot supply):

- **v0.10-01, v0.10-02, v0.10-03, v0.10-07, v0.10-17** (per-boli OPEN
  intent, Pothohari/Jhangochi + Hindko/Saraiki tracks, script equivalence,
  negation in every variant, held-out speakers/regions): fixture/harness
  evidence stands as recorded in the TSV, but coverage requires
  native-speaker verification and held-out native corpora. No dialect
  coverage claim until that intake exists.
- **v0.6-20** (debug/release synchronization): mock-device and
  O0/O2/O3 emulator evidence stands as recorded in the TSV; the remaining
  gap is real-device MMIO behavior, which needs physical hardware.

Not scoped out — CI can prove these, they stay Phase 2 work:

- **v0.7-12** (lock/interrupt context restrictions): resolved 2026-12-19 —
  general spinlock + checker-enforced interrupt-context restrictions +
  negative tests + lock.nirmal CI evidence; row covered.
  Selfhost emitter lock parity differential fixture naal hai.
- **v0.7-20** (debug/release kernel behavior under emulator):
  resolved 2026-12-19 — CI test job hun debug compiler naal vi
  O0/O2 kernel smoke (48 boots) chalanda hai, release de 48 boots
  de naal; row covered.
- Exports scalar signatures tak vadhe (Phase 2): koi vi ginti scalar
  parameters (integer widths, ਦਸ਼ਮਲਵ੩੨/੬੪, ਅੱਖਰ) + scalar/unit result,
  native LLVM width, stage0 + selfhost emitter parity (differential
  export-wide/float/unit/zero-param cases). ਤਰਕ (i1 ≠ C _Bool ABI),
  text/struct/enum/reference/raw-pointer/fn-pointer/DMA exports hale
  reject — ohna da C ABI defined nahi, guess banned. Native backend
  export hale sirf i32→i32 wrapper samajhda hai; hor scalar signature
  native path te fail-closed reject hunde ne, LLVM path te chalde ne. Symbol naam
  stable hai (Phase 2): har function `nirmal_x<hex-of-UTF8-name>`,
  declaration order ton azad; provisional `nirmal_fn_N` gaya.
  Selfhost emitter de internal `@fN`/`@pub<hash>` naam hale ohde
  apne ne (link-visible nahi). Text view `{ptr, i32}`.
- `--single-core` plain storage layi workaround hai; threaded storage atomic-only hai (v0.4-19), captures/channels/locks hale design ne.

## Sirf design hai (baneya nahi)

- **Ownership/borrow checker da pehla subset chalda hai:** &T / &ਬਦਲ T
  scalar locals te, lexical lifetimes, exclusive reference move-only,
  shared copyable, return-local reject, native ptr codegen (koi runtime
  bookkeeping nahi). Raw pointers *T / *ਬਦਲ T + ਅਸੁਰੱਖਿਅਤ { } unsafe block
  vi chalde ne: deref/arithmetic/raw-to-reference sirf unsafe andar,
  ਖਾਲੀਪਤਾ null, native ptr codegen (docs/PERFORMANCE.md experiment 1).
  v0.12-36 (Muse-base CI): raw inner hun scalar ton vadh ke
  ਲਿਖਤ ate plain ਬਣਤਰ (non-droppable, non-ਸੀਬਣਤਰ) vi hai —
  *ਬਣਤਰ/*ਬਦਲ ਬਣਤਰ/*ਲਿਖਤ/*ਬਦਲ ਲਿਖਤ spelling, aggregate/text
  local da address-of, whole-value deref load/store ate
  pointer arithmetic sirf unsafe andar, fail-closed
  (droppable/ਸੀਬਣਤਰ/ਚੋਣ/reference inner reject; safe
  &ਬਣਤਰ/&ਲਿਖਤ haje vi reject), checker+LLVM+emitter parity
  differential synthetic cases naal (known_gap=0), fixture
  raw-aggregate-pointer exit 42. C ABI aggregate/text raw
  pointer ate native parity claim nahi; resizing generic
  struct/text Vec v0.12-38 vich ਪਤਾਵਧਦੀਸੂਚੀ<T> naal
  aaya (upar vekho), resizing text/struct HashMap haje
  claim nahi.
  Reborrow (C05, syntax PROPOSED): &*r / &ਬਦਲ *r child borrow,
  parent suspended while child lives, shared+shared coexist,
  exclusive parameter reborrowed repeatedly without move,
  native ptr load, koi runtime bookkeeping nahi.
  Bacha: text/aggregate ownership, captures/channels/locks;
  selfhost emitter vich reborrow parity hale baki hai.
- **Struct subset chalda hai:** ਬਣਤਰ (alias ਢਾਂਚਾ) scalar fields,
  construction saare fields exactly once, field access/assign,
  pass/return by value, native LLVM struct (docs/PERFORMANCE.md E5).
  Enum/match subset vi chalda hai: ਚੋਣ (alias ਚੁਣਾਅ) scalar-payload
  tagged union, ਨਾਂ::ਰੂਪ construction, ਮਿਲਾਨ (alias ਚੁਣੋ) exhaustive match
  (non-exhaustive reject, v0.5-17/18), native LLVM { i8, iN } tagged
  struct + switch dispatch, koi allocation/boxing nahi
  (docs/PERFORMANCE.md E6). Syntax PROPOSED.
  Generic ਨਤੀਜਾ<T,E> / ਚੋਣਵਾਂ<T> (Option) scalar payloads naal monomorphize hunde ne, instantiation context to, guess nahi.
  User generic functions (C11) implemented: ਕੰਮ ਨਾਂ<T, U>(...) -> ...,
  explicit type arguments ਨਾਂ<ਕਿਸਮ>(args) naal parse-time monomorphize,
  har instantiation concrete type naal check hundi hai, zero runtime
  cost (boxing/dispatch nahi), syntax PROPOSED (v0.5-21). User generic
  ਬਣਤਰ (E87): ਬਣਤਰ ਨਾਂ<T, U> { ... } + explicit ਨਾਂ<ਕਿਸਮ> type/
  construction, parse-time monomorphize, bare use reject, syntax
  PROPOSED (v0.5-22). Generic ਚੋਣ (E89) + type-argument inference
  (E90: bare call/construction sirf exact-typed value ton — ਤਰਕ/
  ਲਿਖਤ/ਅੱਖਰ literal, ordinary construction — direct parameter
  position vich; ambiguity/conflict/underdetermined reject, guess
  banned, v0.5-24). Cross-module generic (E91, v0.5-25): qualified explicit +
  bare-inferred generic fn/struct/enum, public/import rules,
  nested qualified, qualified/generic type arguments. Selfhost
  emitter parity E81/E87/E89/E90/E91 done (source-expansion pre-pass,
  nested closure, bootstrap byte-identical).
- C-layout fixture (v0.3-19 deferred; struct/ABI layout hale design hai).
- **Hardware subset chalda hai (v0.6):** ਅਸਥਿਰਪੜ੍ਹੋ/ਅਸਥਿਰਲਿਖੋ volatile MMIO,
  ਪਰਮਾਣੂਪੜ੍ਹੋ/ਪਰਮਾਣੂਲਿਖੋ atomics named orders naal (ਢਿੱਲਾ/ਗ੍ਰਹਿਣ/ਰਿਹਾਈ/ਗ੍ਰਹਿਣਛੱਡ/ਕ੍ਰਮਬੱਧ,
  invalid load/store order reject), ਅੜਿੱਕਾ fence — sab sirf ਅਸੁਰੱਖਿਅਤ andar,
  integer widths native LLVM volatile/atomic, koi lock fallback nahi
  (v0.6-05..11). ਰਜਿਸਟਰਪੜ੍ਹੋ (alias ਰਜਿਸਟਰਪੜ੍ਹ, PROPOSED): x86-64 GPR read
  sirf ਅਸੁਰੱਖਿਅਤ andar, invalid register operand static diagnose (v0.6-04).
  Syntax PROPOSED. Bacha: DMA ownership.
- Natural Punjabi interface (v0.9/v0.10) — implemented typed-intent subset, comprehensive language/speech understanding and native-speaker coverage pending; compiler to alag rakho. Owner requirement 2026-12-12: duniya bhar di Punjabi de saare roop/boliyaan, ikko gall de saare tareeke ikko canonical matlab den; sure na hove taan clarification ("ਤੁਹਾਡਾ ਮਤਲਬ ਇਹ ਸੀ?"), guess banned; system logical/galti-mukt (deterministic, validated intent to bina execution nahi).
- Full virtual memory (ASLR, COW, page-fault demand paging), driver model, GUI/mobile/server. W^X bootstrap + IPI/TLB shootdown ban chuke ne (upar dekho).

## Agla queue (blueprint order vich)

1. v0.4 bacha destructor/allocation/concurrency + v0.3-19 C-layout struct/ABI naal; conformance partial/deferred rows.
2. User generic functions ho gaye (C11); agla generic types.
3. Kernel hardening: page fault, typed MMIO ik driver vich (W^X/IPI/per-CPU ho chuke).
4. Bharosa: formatter, LSP basic, fuzzing CI, wadda benchmark suite — bina number de koi speed claim nahi.

## Rules jo nahi todne

- Formal Gurmukhi compiler, natural Punjabi layer, kernel/OS — teenon alag.
- LLVM backend hi rakho; self-hosted emitter subset di parity/bootstrap evidence rakho, poora compiler self-hosted claim bina proof nahi; stable ABI da vaada hun nahi.
- **Owner focus:** fast acting, memory-rich/efficient, powerful, reliable — machine/hardware level C/Rust/Zig wargi power/performance. Har feature eh test pass kare; speed da claim sirf benchmark number naal.
- **Sirf hardware limitation hai, baki koi nahi:** Nirmal apni koi hadd na lave — na size, na speed, na feature, na boli di. Je koi hadd hai taan oh hardware di hai (memory, CPU, device) ya safety/proof di; software di banayi hadd mile taan oh bug hai, theek karo ya wajah likho.
- **Ghatt resources, wadh results:** har cheez vich fast + reliable + secure + safe ikko vaar — ghatt memory/CPU/size vich wadh kam. Ik cheez tez karke dooji kamzor karna jeet nahi; har badlav chaar number naal parkho: runtime, memory, size, safety test.
- **Saariyaan vich agge:** speed, memory, size, reliability, security, safety, boli samajh, compile/boot time — har cheez vich agge rehna hai, ikko vich nahi. Je kise cheez vich pichhe haan taan oh gap likho te combination badal ke try jaari rakho, lukao na.
