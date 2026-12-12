# Compiler 20 Parts — ownership plan (owner order, 2026-12-12)

Compiler kam 20 hisseyan vich vandeya, har hissa alag chat/branch.
Blueprint order = part number order. Har hissa apni files da malik;
dooja hissa ohna files nu nahi chhedega.

## Rules (sab layi)
1. Apni branch: `n<part>/<slug>` (e.g. `n1/selfhost-parity`).
   Draft PR, merge sirf owner/auto-approve te.
2. Apni files hi badlo (ownership table thalle). Shared files
   (`docs/PERFORMANCE.md`, `docs/SELF-HOSTING.md`,
   `compiler/tests/native.rs`, `STATUS.md`,
   `docs/CONFORMANCE.tsv`) vich sirf APPEND ik entry/line;
   coordinator merge karda hai, koi dooja entry overwrite nahi.
3. Push ton pehlan: `git fetch origin main`, merge main,
   `compare/main...branch` diff check — sirf apni intended files.
   Dooje worker da code overwrite/revert bilkul nahi.
4. Har slice: test number naal (stage0 vs stage1 exit barabar,
   bootstrap byte-identical je emitter chhoeya), cargo
   debug+release+clippy 0, safety suite pass.
5. Shared status file vich ik DONE/BLOCKED line + proof.
   Pending approval dashboard `nirmal-dashboard` addpending.
6. Hard limits: paisa nahi, bahar message nahi, production
   release nahi bina owner approval.
7. Performance claim sirf measured number naal; haar vi
   honestly document karo. Compile-time benchmark har slice:
   stage0/stage1/stage2 time + memory, C/Rust compare jithe lagu.
8. Blocked = agla independent hissa, idle nahi.

## Parts
| # | Hissa | Files/directory ownership | Interface contract (in -> out) | Test/proof |
|---|-------|---------------------------|-------------------------------|------------|
| 1 | Lexer (ਸ਼ਬਦ-ਵੰਡ) | `compiler/selfhost/lexer.nirmal`, `compiler/src/lexer.rs` | source text -> token stream (kind, span) | token fixtures, dialect digit/word variants |
| 2 | Parser (ਬਣਤਰ-ਪੜ੍ਹਾਈ) | `compiler/selfhost/parser.nirmal`, `compiler/src/parser.rs` | tokens -> AST nodes | parse fixtures, error span tests |
| 3 | Dialect intent resolver | `compiler/src/dialect.rs`, lexicon data | any-boli surface -> canonical meaning / "tuhada matlab eh si?" | per-variant tests, ambiguity tests |
| 4 | Type checker | `compiler/selfhost/checker.nirmal`, `compiler/src/check.rs` | AST -> typed AST / diagnostic | negative fixtures reject, positive accept |
| 5 | Borrow/move checker | `compiler/src/borrow.rs` (check.rs section) | typed AST -> ownership proof | borrow conflict fixtures |
| 6 | Proof check-elimination | `compiler/src/proof.rs` | proven bounds/range/overflow -> check removed | proof fixtures, safety suite |
| 7 | IR emitter core | `compiler/selfhost/emitter.nirmal` (core) | typed AST -> LLVM IR text | bootstrap byte-identical |
| 8 | Emitter parity slices | `compiler/selfhost/emitter.nirmal` (feature sections, coordinator-sequenced) | feature fixture -> stage1 exit = stage0 exit | per-feature fixture + bootstrap |
| 9 | Codegen/optimization | `compiler/src/llvm.rs` | IR -> optimized native (clang flags) | benchmark vs C/Rust/Zig |
| 10 | Runtime/host IO | `compiler/src/host_io.c`, runtime libs | IR extern calls -> OS services | IO fixtures |
| 11 | Modules/separate compilation | `compiler/src/modules.rs` | module graph -> linked symbols | separate-main link test |
| 12 | Generics/monomorphization | checker+emitter generic sections | generic decl -> concrete instantiations | Result/Option fixtures |
| 13 | Threads/atomics/sync | emitter+llvm sync sections | thread/atomic ops -> pthread/LLVM atomics | race fixtures, no lost updates |
| 14 | Unsafe/raw/hardware | emitter+llvm unsafe sections | raw ptr/MMIO/DMA -> volatile/atomic IR | hardware fixtures |
| 15 | Driver/CLI | `compiler/selfhost/driver.nirmal`, `compiler/src/main.rs` | argv+files -> build/check/run | CLI tests |
| 16 | Incremental/parallel/cache | driver cache layer (new) | unchanged input -> cached object, parallel units | compile-time benchmark, cache hit proof |
| 17 | Diagnostics/errors | `compiler/src/diag.rs` (new) | error -> Punjabi message + span | diagnostic fixtures |
| 18 | Test/conformance harness | `compiler/tests/`, `docs/CONFORMANCE.tsv` (append) | fixtures -> pass/fail counts | cargo test, recount |
| 19 | Benchmarks/performance | `docs/PERFORMANCE.md` (append), bench scripts | workload -> measured numbers | E-number entries |
| 20 | Docs/blueprint | `docs/`, `STATUS.md` (append) | merged work -> documented state | docs match code |

## Coordinator
N1 coordinator shared files merge karda hai, part order
(blueprint) barkarar rakhda hai, dashboard pending sambhalda
hai. Ik file do hisse ikko time nahi badalde — emitter.nirmal
(parts 7/8/12/13/14) coordinator sequence vich ik-ik slice.

## Current state (2026-12-12)
Parts 1-15 stage0 (Rust bridge) complete; selfhost emitter
parity E45-E65 (widths/float/struct/enum/match/borrow/modules/
generics/threads/atomics/unsafe/checked-arith/literals/storage/
destructor/fnptr/C-layout/interrupt/DMA/separate-comp/char/
convert/register/alloc/musttail/volatile/partition/prefetch/
quota/bitwise/minmax), bootstrap byte-identical har slice.
Bache: dialect resolver selfhost (3), proof elimination
emitter (6), mixed-payload enum (12), multi-file loading
(11/15), private visibility (4/11), incremental/cache (16).
