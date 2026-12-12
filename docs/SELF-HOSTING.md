# Self-hosting — stage0 Rust, stage1 Nirmal-in-Nirmal

Rust bridge sirf temporary hai. Har hissa ik-ik karke Nirmal vich,
har stage proof naal; complete da daava sirf bootstrap proof te.

## Stage1 subset baneya (2026-12-12, N1)

- `compiler/selfhost/lexer.nirmal` (1,856 B): word/number/symbol
  tokenizer, embedded source 12 tokens sahi, exit 42.
  Binary 15,920 B, compile 0.135s (stage0 Rust compiler naal).
- `compiler/selfhost/parser.nirmal` (2,876 B): recursive-descent
  expression parser/evaluator (+ - * / parentheses), 3 cases
  sahi, exit 42. Binary 15,992 B, compile 0.148/0.160s.
- `compiler/selfhost/checker.nirmal` (4,274 B): symbol table
  hash map (open addressing, bounded djb2, duplicate reject,
  unknown -1), 9 names + duplicate/unknown cases exit 42.
  Binary 16,048 B, compile 0.155/0.160s.
- `compiler/selfhost/driver.nirmal` (461 B): argv driver
  (ਦਲੀਲਗਿਣਤੀ/ਦਲੀਲ), arg echo exit 42, bina arg exit 1.
  Binary 17,024 B, compile 0.180/0.184s.
- `compiler/selfhost/emitter.nirmal` (54,459 B): IR emitter
  subset — ਫਾਈਲਪੜ੍ਹੋ poori file, function-table pre-scan,
  i32 functions/params, ਰੱਖ/ਬਦਲ locals (%vN alloca), assignment,
  calls, ਵਾਪਸ, control flow (ਜੇ/ਨਹੀਂਤਾਂ ਜੇ/ਨਹੀਂਤਾਂ, ਜਦਤੱਕ,
  ਰੋਕ/ਜਾਰੀ, comparisons, short-circuit &&/||/! phi naal,
  ਸੱਚ/ਝੂਠ, block-local scope pop), expressions (literals
  + - * / % parentheses unary minus, division zero/INT_MIN
  trap), storage globals index read/write bounds-trap naal,
  string literal ਲਿਖੋ nirmal_write naal, LLVM IR %tN temps
  naal; clang build stage0 barabar exit (42 literal/variables-
  calls/control-flow/nested-loop/bootstrap-subset, 48
  expression, native test); unknown var/call/storage,
  redeclaration, integer condition, ਰੋਕ outside loop,
  missing-return fallthrough, unreachable statement explicit
  exit 1; division-by-zero/storage-OOB SIGILL trap. Binary
  43,744 B, compile stage0 release 9 runs 1.219/1.320s min/med.
- `compiler/selfhost/bootstrap.nirmal` (1,024 B): bootstrap
  subset proof program (storage, index, division/modulo,
  string, control flow, calls); stage1 emitter compile karda
  hai, clang+host_io exit 42 + stdout stage0 barabar, emit
  0.0036/0.0042s min/med.
- Typed emitter E45: text/bool/void value types, builtins
  ਲੰਬਾਈ/ਬਾਈਟ/ਫਾਈਲਪੜ੍ਹੋ/ਦਲੀਲ/ਦਲੀਲਗਿਣਤੀ. Bootstrap proof DONE
  subset layi: stage1 emitter apne source (75,533 B) nu compile
  karda hai, stage2 IR stage1 IR naal byte-identical (native
  test), self-emit stage1 0.2488/0.2532s stage2 0.2487/0.2562s
  min/med, binary stage1 52,288 B stage2 60,432 B. Subset sach:
  stage0 poori feature parity hale baaki — complete compiler
  da daava nahi.
- Stage0 Rust compiler binary 1,229,112 B; Rust parser.rs 60,769 B
  (poora parser hai, subset naal seedha compare nahi — sach).

## Feature gaps jo rokde ne

- Else-if DONE: ਨਹੀਂਤਾਂ ਜੇ chain, nested-brace AST barabar.
- Hash map DONE subset vich (checker symbol table); dynamic
  string builder hale nahi — IR emitter layi chahida.
- Argv DONE (ਦਲੀਲਗਿਣਤੀ/ਦਲੀਲ); file read DONE (ਫਾਈਲਪੜ੍ਹੋ
  whole-file, empty explicit error te). Dynamic string builder
  hale nahi — emitter pieces ਲਿਖੋ naal chalda hai.
- Reserved alias takraav: ਛੱਡੋ destructor alias hai, aam naam
  nahi ban sakda — dialect namespace saaf karna hai.

## Bootstrap proof rasta

1. Stage0 (Rust) stage1 (Nirmal lexer/parser/checker/emitter)
   compile kare.
2. Stage1 apne source nu compile karke stage2 banave.
3. Stage1 te stage2 output byte-identical — oh hi proof.
4. Har hisse da number: compile time, binary, correctness
   (conformance suite stage1 naal pass).
- Width parity E46: ਪੂਰਨ੮/੧੬/੬੪ + ਕੁਦਰਤੀ੮/੧੬/੩੨/੬੪ emitter
  vich, context-typed range-checked literals, bootstrap
  byte-identical barkarar (sha256 8b22ba26, 323,514 B IR).
  Literal magnitude i32-bounded hale gap hai.
- Float parity E47: ਦਸ਼ਮਲਵ੩੨/੬੪ emitter vich, bootstrap byte-identical sha256 19fdf796.
- Struct parity E48: ਬਣਤਰ emitter vich, bootstrap byte-identical sha256 13cb1775.
- Enum/match parity E49: ਚੋਣ/ਮਿਲਾਨ emitter vich, bootstrap byte-identical sha256 13c75c17.
- Borrow parity E50: &T/&ਬਦਲ T + conflict check emitter vich, bootstrap byte-identical sha256 402b9fa6.
- Modules parity E51: ਮੋਡੀਊਲ/ਵਰਤ/ਜਨਤਕ + qualified call, bootstrap byte-identical sha256 c7c8a889.
- Generics parity E52: ਨਤੀਜਾ/ਚੋਣਵਾਂ emitter vich, bootstrap byte-identical sha256 f2b17ba0.
- Threads/atomics parity E53: pthread + atomicrmw emitter vich, bootstrap byte-identical sha256 706abefc.
- Unsafe/raw-pointer parity E54: *T/ਖਾਲੀਪਤਾ/ਅਸੁਰੱਖਿਅਤ emitter vich, bootstrap byte-identical sha256 3cfe450f.
- Checked arithmetic E55: overflow trap emitter vich, bootstrap byte-identical sha256 ae1d1d14.
- i64/u64 literals E56: full-range + bound check, bootstrap byte-identical sha256 8d9d95ab.
- Storage types E57: typed storage emitter vich, bootstrap byte-identical sha256 3fded3e4.
- Destructor parity E58: ਸਫਾਈ exactly-once emitter vich, bootstrap byte-identical sha256 b8f7f2a0.
- Function-pointer parity E59: ਕੰਮਪਤਾ emitter vich, bootstrap byte-identical sha256 815d1024.
- C-layout parity E60: ਸੀਬਣਤਰ/ਆਕਾਰ/ਸਥਿਤੀ emitter vich, bootstrap byte-identical sha256 bad1659b.
- Interrupt ABI parity E61: ਰੁਕਾਵਟ x86_intrcc emitter vich, bootstrap byte-identical sha256 f5aacfc9.
- DMA parity E62: ਡੀਐਮਏ token emitter vich, bootstrap byte-identical sha256 a745bdf1.
- Separate compilation E63: ਬਾਹਰੀ/ਜਨਤਕ symbol emitter vich, bootstrap byte-identical sha256 9b69ad64.
- Mixed-payload parity C09: ਚੋਣ widest-iN slot + ਨਤੀਜਾ<T,E> T != E emitter vich, bootstrap byte-identical sha256 e8a000bd.
- Modules visibility C10: private/missing-import/unknown-module/cyclic/duplicate-module/bare-cross-module reject, same-name functions in two modules (module-hashed public symbol), duplicate-normalized nukta compare, multi-file driver loading (1 MiB cap), qualified fn-pointer/spawn visibility, bootstrap byte-identical sha256 f3299306.
- Min/max parity E66 (C06): ਘੱਟੋਘੱਟ/ਵੱਧੋਵੱਧ emitter vich, bootstrap byte-identical sha256 4bd422e7.
- FMA parity E67: ਫਮਾ/ਗੁਣਾਜੋੜ llvm.fma.f64 emitter vich, bootstrap byte-identical sha256 f7a9cdd3.
- Atomic store + fence parity E68 (C06): ਪਰਮਾਣੂਲਿਖੋ/ਅੜਿੱਕਾ emitter vich, bootstrap byte-identical sha256 46b924df.
- File-write + char-count parity E70 (C06): ਫਾਈਲਲਿਖੋ/ਅੱਖਰਗਿਣਤੀ emitter vich, bootstrap byte-identical sha256 d9e05666.
- Slice/find/starts/ends parity E71 (C06): ਟੁਕੜਾ/ਲੱਭੋ/ਸ਼ੁਰੂ/ਅੰਤ + aliases emitter vich, bootstrap byte-identical sha256 88da9740.
- Proof check-elimination E72 (N1): constant-temp tracking, identity/fold overflow + known-safe divisor + constant-index bounds check emitter vich hatde han, unproven trap barkarar, bootstrap byte-identical sha256 674829e3.
- Loop-counter/accumulator proof E75 (N1): body token pre-scan, proven s = s +/- i/k te i = i +/- 1 da checked trap dead (add/sub nsw), doubt te check barkarar, bootstrap byte-identical sha256 48706a9c IR 1,119,133 B.
- Atomic raw-pointer parity E72 (C06): ਪਰਮਾਣੂਪੜ੍ਹੋ/ਲਿਖੋ/ਵਧਾਓ *T/*ਬਦਲ T operand emitter vich, bootstrap byte-identical sha256 6ab4ba13. C06 independent builtin parity mukammal.
- Dead-helper elimination E73 (C06): usage-flag declares/helpers, LLVM intrinsic declares drop; chhota program IR 7,798 -> 382 B (-95.1%), bootstrap byte-identical sha256 9f6bcceb.
- Unused user-function elimination E74 (C06): root-reachability token-edge scan, unused-chain fixture IR 2,832 -> 1,175 B (-58.5%), bootstrap byte-identical sha256 cc3d41cc.
- Reachability scan hash-bucket index E75 (C06): 1024-bucket exact+normalized chain, nukta fold; self-emit median 19.89 -> 18.39 ms (30 run interleaved), purana/nava IR byte-identical ikko source te, bootstrap byte-identical sha256 3976a18d.
- String-constant dedup E76 (C06): 1024-bucket hash canonical @str, fixture IR -27.5%, self-emit @str 914 -> 390 IR -2.61%, time barabar, bootstrap byte-identical sha256 bc18701f.
- Shared trap block E77 (C06): per-function ikko trap label, trap sites 1,676 -> 58, self-emit IR -6.98% (973,669 B), fixture -9.2% exit 42, OOB exit 132 barabar, time dawa nahi, bootstrap byte-identical sha256 f275aef9.
- Base36 temp/label naam E78 (C06): internal counter base36, self-emit IR -5.89% (916,295 B), fixture exit 42 barabar, time barabar, bootstrap byte-identical sha256 75a1903d.
- Leading-space compaction E79 (C06): instruction indent khatam, IR machine layi, ikko-input IR exact minus-indent proof, self-emit IR -5.78% (863,302 B), fixture clang -O0/-O2 exit 42 barabar, time barabar, bootstrap byte-identical sha256 af5003d2. Agla waste: align attributes.
- Align compaction E80 (C06): ABI-default align (storage load/store, @g, @str, text helper) hata ditta, atomic align barkarar, ikko-input IR exact minus-align proof, self-emit IR -1.80% (847,798 B), fixture clang -O0/-O2 exit 42 barabar, bootstrap byte-identical sha256 b28adc36. Agla waste: @str globals ~10%.
- User generic function parity E81 (N1): ਕੰਮ ਨਾਂ<T, U>(...) + explicit ਨਾਂ<ਕਿਸਮ>(args) emitter vich source-expansion pre-pass naal (stage0 C11 mirror), nested generic closure, same-arguments reuse, bootstrap byte-identical sha256 a834c674. Bacha: generic ਬਣਤਰ/ਚੋਣ, type-argument inference, cross-module generic call.
- User generic struct parity E87 (N1): ਬਣਤਰ/ਢਾਂਚਾ/ਸੀਬਣਤਰ/ਸੀਢਾਂਚਾ ਨਾਂ<T, U> { ... } + explicit ਨਾਂ<ਕਿਸਮ> type/construction stage0 (parser monomorphize) + emitter source-expansion (ਸਾਂਚਾਕਿਸਮ struct template), multi-param, C-layout generic, generic fn taking generic struct, bare/wrong-count/duplicate/recursive/ਸਫਾਈ/ਆਕਾਰ/qualified reject dono stage, bootstrap byte-identical sha256 1cdc901e, IR 984,556 B, source 340,158 B, stage1 166,040 B, stage2 173,968 B, self-emit ~34-36 ms. Bacha: generic ਚੋਣ, type-argument inference, cross-module generic.
- String-global compaction E81 (C06): @str measure 395 constant 51,788 B (6.22% IR), printable ASCII literal, quote/backslash/non-ASCII hex, naam @sN, blob/substring sharing ref-bloat karke reject; ikko-input IR exact transform proof, self-emit IR -2.22% (815,326 B), fixture -3.17% exit 42, time barabar, bootstrap byte-identical sha256 d909ef1d. Agla waste: call/br/load pattern.
- GEP compaction E82 (C06): icmp/br pehlan hi direct (1345/2010 sirf br), redundant load sirf 12/332 B — dono slice nahi bane; asal waste storage GEP 1116 line, inbounds [N x T] + i32 0 hataya (index-check pehlan trap), ikko-input IR exact transform proof, self-emit IR -3.18% (788,301 B, kul -22.8%), fixture -4.84% exit 42, OOB 132 barabar, time barabar, bootstrap byte-identical sha256 b294ce2a. Agla waste: call/br/load, extractvalue pair.
- Named-type compaction E83 (C06): checked site 576 saare i32, dono extract hamesha — %o { i32, i1 } + %x { ptr, i32 } named type, defs 35 B bina shart (chhota fixture +33 B sach), ikko-input IR exact transform proof, self-emit IR -4.40% (753,649 B, kul -26.2%), fixture -3.44% exit 42, overflow trap 132 barabar, time barabar, bootstrap byte-identical sha256 d17ae3e9. Agla waste: br/load/call.
- Space/helper-naam compaction E84 (C06): call naam measure — user @fN pehlan hi, intrinsic/runtime alias declaration te clang invalid, sirf @text_* -> @h0-@h4; asal waste spaces " = " 15,741 + ", " 23,501 vaar, dono compact; ikko-input IR exact transform proof, self-emit IR -7.30% (697,946 B, kul -31.7%), fixture -8.38% exit 42, time noise barabar, bootstrap byte-identical sha256 94f977b9. Agla waste: br/load/call bache pattern.
- Digit-table number printing E85 (C06): scaling profile synthetic N=100-800 ratio 1.96/1.96/2.20 lagbhag linear; hotspot nirmal_write 375,943 tiny call/self-emit (har digit ik call), hun decimal/base36 table slice naal 313,537 call (-16.6%), self-emit median 27.58 -> 25.61 ms (-7.1%, 60-run interleaved), ikko-input IR byte-identical proof, source +6,030 B table cost sach, bootstrap byte-identical sha256 0b9d357c.
- Prefix-name write-call compaction E86 (C06): write call measure 315,806/self-emit (1-2 B 78.1%, sab ton wadda caller ਨਾਮਅੰਕਛਾਪੋ 50,050); ਉਪਸਰਗਨਾਮਛਾਪੋ prefix+leading-digit ikko slice call (%t/%v/%L/L), pair table source dedup; write call 265,583 (-15.9%), ikko-input IR byte-identical proof, time p25/p10/min halka behtar median noise, source -1,255 B, self-emit IR +0.42% cost sach, bootstrap byte-identical sha256 a1f235f3.
- Type+space write-call compaction E87 (C06): 1-2 B caller measure — "\\n" 19,058, " " 10,616, transition "i32"+" " 6,822 sab ton wadda; ਕਿਸਮਥਾਂਛਾਪੋ type+space ikko literal, 53 site, write call 266,831 -> 258,391 (-3.16%), space call 10,616 -> 2,176, time median -3.1% (60-run interleaved), ikko-input IR byte-identical proof, peak RSS 8,600 KiB barabar, self-emit IR +0.15% cost sach, bootstrap byte-identical sha256 9cebb6b8.
- Type-suffix write-call fusion E88 (C06): transition measure "\n" 19,135 (prev pair 13,851/number 5,234), "," 4,628; suffix-table experiment write call -10.0% par time +2.4..3.3% slow reject, source-byte 3-pack BSS -2.80 MB par time +49.5% reject; ship ਕਿਸਮਪੀਟੀਆਰਛਾਪੋ/ਕਿਸਮਨਵੀਂਛਾਪੋ/ਲੋਡਕਿਸਮਛਾਪੋ literal fusion, write call 259,026 -> 249,221 (-3.79%), ikko-input IR byte-identical, time median -1.0% noise, RSS barabar, bootstrap byte-identical sha256 6918759c.
- Br-pattern write-call fusion E89 (C06): transition measure store 2,042 / icmp ~1,755 / br 13,897 sab ton wadda; ਸ਼ਾਖਾਲੇਬਲਛਾਪੋ/ਕੌਮਾਲੇਬਲਛਾਪੋ/ਸ਼ਰਤਸ਼ਾਖਾਛਾਪੋ table-slice fusion, write call 290,593 -> 276,696 (-4.78%), ikko-input IR byte-identical, CPU time noise barabar slow nahi, RSS barabar, source +1,700 B cost sach, bootstrap byte-identical sha256 c020ae73.
- Store+icmp/fcmp write-call fusion E90 (C06): ਸਟੋਰਕਿਸਮਛਾਪੋ/ਤੁਲਨਾਕਿਸਮਛਾਪੋ literal fusion, write call 278,204 -> 274,421 (-1.36% ikko input), IR byte-identical, CPU median -0.49%/-1.05% do 60-run interleaved, RSS 9,080 KiB barabar, source +5,338 B / self-emit IR +1.46% cost sach, bootstrap byte-identical sha256 741f900e.
- Differential check + bool materialization E91 (C06): compiler/selfhost/differential.py stage0 vs emitter exit/stdout compare, cases 36 match 22 both-reject 4 known-gap 10 mismatch 0 (28 non-ਮੁੱਖ entry rows skip); asal bug functions.nirmal si — comparison/&&/|| value context vich reject hunda si, hun decl/return/assignment/call-arg vich chalda hai, int condition reject barkarar; parity no-rows (volatile/prefetch/partition/register/alloc-quota) hale main vich nahi; bootstrap byte-identical sha256 44e3fb26, cargo full native 22/22.
- Entry-select E92 (C06): emitter --entry NAME (unknown/galat-signature exit 1), differential saariyaan manifest rows cases 64 match 48 both-reject 4 known-gap 12 mismatch 0 skipped 0; naal parenthesized-shift comparison bug + negate -(MIN) checked trap fix; bootstrap byte-identical sha256 84ce8729, cargo full native 22/22.
- Differential all-files E93 (C06): manifest ton bahar de saare .nirmal (bache fixture + kernel/ + selfhost/ + compiler/selfhost/) cases 94 match 67 both-reject 15 known-gap 12 mismatch 0; host_io.c link + stdin fix; ਪੜ੍ਹੋ() builtin emitter vich add (greet stage0 barabar output), ਸਥਿਤੀ storage shadow fix (lexer.nirmal hun emit hunda hai); bootstrap byte-identical sha256 83126497, cargo full native 22/22.
- User generic enum E89 (N1): ਚੋਣ/ਚੁਣਾਅ ਨਾਂ<T, U> template stage0 + emitter source-expansion (ਸਾਂਚਾਕਿਸਮ 2), explicit ਨਾਂ<ਕਿਸਮ> type + ਨਾਂ<ਕਿਸਮ>::ਰੂਪ(...) construction, bare/wrong-count/duplicate/recursive/qualified reject dono stage, bootstrap byte-identical sha256 5c042b1d, IR 983,782 B, source 340,035 B, stage1 166,040 B, self-emit 32/30 ms.
- Differential argv/stdin E94 (C06): synthetic ਦਲੀਲਗਿਣਤੀ/ਦਲੀਲ (0/1/3/khaali/Punjabi/5000-char/space arg) + ਪੜ੍ਹੋ stdin (line/khaali/bina-newline/5000-char/Punjabi/do-line) 13 case dono raah match; differential cases 107 match 80 both-reject 15 known-gap 12 mismatch 0; bootstrap byte-identical sha256 e7267eae.
- Differential error E95 (C06): synthetic galat program 24 case (unknown/type/arity/duplicate/int-condition/overflow/missing-return/borrow/syntax/bad-entry) dono raah reject exit 1 compare; immutable assign (ਰੱਖ/param/field) emitter hun reject karda hai, known-gap 12 -> 11; differential cases 131 match 80 both-reject 40 mismatch 0; bootstrap byte-identical sha256 b8979f74.
- Differential runtime trap E96 (C06): synthetic trap 14 case (div/mod zero, INT_MIN/-1, negate, overflow add/sub/mul, OOB read/write/negative, shift wide/negative, stdout-before-trap) dono raah ikko signal/exit + stdout, timeout 10s; null/raw pointer nahi (crash signal platform-nirbhar); differential cases 145 match 94 both-reject 40 known-gap 11 mismatch 0; bootstrap byte-identical sha256 b8979f74.
- Type-argument inference E90 (N1): bare generic call/struct/enum construction stage0 + emitter, exact-typed value (ਤਰਕ/ਲਿਖਤ/ਅੱਖਰ literal, ordinary construction) direct parameter position ton infer, ambiguity/conflict/underdetermined/wrapper reject dono stage, nested bare template andar closure, bootstrap byte-identical sha256 90b1d56e, IR 1,069,381 B, source 368,376 B, stage1 178,976 B, stage2 186,960 B, self-emit 34/33 ms. Conformance 126/4/4 of 134 (v0.5-24).
- Differential float edge E97 (C06): synthetic NaN/inf/-0.0/subnormal f32-f64/narrowing/rounding/convert-trunc-overflow/ਫਮਾ-exact/minmax-NaN/literal-parse 12 match + print-format dono-reject (float print builtin nahi); 3 bug fix — float != fcmp one -> une, -0.0 literal sign (fadd -0 base), underflow literal signed zero (ਦਸ਼ਮਲਵਸਿਫ਼ਰ threshold digit-compare); differential cases 158 match 106 both-reject 41 known-gap 11 mismatch 0; bootstrap byte-identical sha256 e9de335a.
- Differential string/unicode edge E98 (C06): synthetic khaali/combining-nukta/emoji/escape/slice-mid/find/starts-ends/compare-saare-op/long-5000 12 match + invalid-escape/control/NUL/concat 9 dono-reject + char-literal known-gap; 2 bug fix — text comparison @h5 lexicographic byte (pehlan reject), invalid escape pre-scan reject stage0 lexer barabar (pehlan literal byte); differential cases 180 match 118 both-reject 50 known-gap 12 mismatch 0; bootstrap byte-identical sha256 38cc5420.
- Differential integer width edge E99 (C06): synthetic min/max har width/hex-binary/shift-boundary/div-sign/compare-sign/convert-widen-narrow-trap/overflow-trap-har-width/minmax 17 match + literal-out-of-range/invalid-base/mixed-width 10 dono-reject; bug fix — 0x/0b literal emitter vich hai hi nahi si, hun decimal digit array range-check + emission u64-max-hex samet, invalid/empty/upper reject stage0 barabar; differential cases 207 match 135 both-reject 60 known-gap 12 mismatch 0; bootstrap byte-identical sha256 73e30262.
- Differential struct/enum/match edge E100 (C06): synthetic field-order/copy-mutation/param-return/generic-struct-enum/field-payload-scalar/nested-match 15 match + nested-empty-struct/mixed-struct-payload/enum-in-struct/wildcard-guard/struct-enum-compare/missing-unknown-dup-field/nonexhaustive-dup-arm/unknown-variant/payload-type-arity/immutable-field/text-ptr-field/recursive-struct/same-var-binding 24 dono-reject; 4 bug fix — nested match seen-arm save/restore (pehlan reject), struct/enum compare reject (pehlan invalid IR), struct field sirf scalar (pehlan text/enum/recursive accept, construction segfault), nested binding duplicate reject; differential cases 246 match 150 both-reject 84 known-gap 12 mismatch 0; bootstrap byte-identical sha256 15e73b1b.
- Differential array/storage edge E101 (C06): synthetic storage-basic/zero-init/wadda-10000/OOB-trap/index-side-effect/store-order/loop-sum/length-text 10 match + nested-empty-init-storage/local-array/length-storage/array-param/bina-unsafe/immutable/index-float-text-bool-i64/whole-assign-compare/dup-storage/shadow-local-param-binding/compound-assign 20 dono-reject + non-i32-element 5 known-gap (typed storage emitter-ahead E57, stage0 sirf ਪੂਰਨ੩੨); bug fix — local/param/binding storage shadow reject E107 barabar (pehlan accept); differential cases 281 match 160 both-reject 104 known-gap 17 mismatch 0; bootstrap byte-identical sha256 05d79195.
- Differential control-flow edge E102 (C06): synthetic nested-break-continue/break-outer-flag/return-nested-loop/else-if-chain/short-circuit-side-effect-order/precedence/recursion-fib-deep-mutual/musttail-2M/loop-mutation/condition-call/while-false-true/nested-if/bool-condition 21 match + loop-shadow/break-continue-bahar/break-if/compare-chain/missing-return/return-type/unreachable/do-while/for 10 dono-reject; koi bug nahi labhya, parity pehlan sahi si; differential cases 312 match 181 both-reject 114 known-gap 17 mismatch 0; bootstrap byte-identical sha256 05d79195.
- Cross-module generics E91 (N1): qualified explicit + bare-inferred generic fn/struct/enum stage0 (linker re-parse monomorphize defining module vich) + emitter source-expansion (module-aware template table, public/import check), qualified ordinary nominal type, nested qualified generic template andar, qualified/generic type arguments, same template naam do module, private/missing-import/unknown/wrong-count/bare-type/integer-inference reject dono stage, musttail nested-arg bug fix, forward type-name pre-register emitter vich, bootstrap byte-identical sha256 9d745e30, IR 1,167,877 B, source 412,633 B, stage1 196,480 B, stage2 200,136 B, self-emit 38/39 ms. Conformance 127/4/4 of 135 (v0.5-25).
- Differential generics edge E103 (C06): synthetic generic-fn-har-type/do-param/nested-call/nested-return-call/recursion/multi-inst/generic-struct-enum-do-param/fn-struct-arg/match-struct/struct-type-arg/unused-param 22 match + inference-fn-struct-enum/nested-generic-struct/arity/mismatch-arg-ret/unknown-type/field-payload-mismatch/dup-param/bound 15 dono-reject; koi C06 bug nahi, nested-return-call stage0 musttail bug main E91 vich fix ho chuka, hun match; differential cases 349 match 203 both-reject 129 known-gap 17 mismatch 0; bootstrap byte-identical sha256 470a1be7.
- Differential modules edge E104 (C06): synthetic multi-file import/qualified/dup-naam-alag-module/cross-generic-fn-struct-enum/struct-enum-type-decl-returned/storage-counter/alias-ਇਕਾਈ-ਲਿਆਓ-ਸਾਂਝਾ/reversed-order/three-chain/private-helper 15 match + private/bina-import/missing-module-fn/circular/self-dup-import/dup-module/bina-decl/unqualified/transitive/public-struct-enum-storage-syntax/storage-direct/wildcard/generic-arity 20 dono-reject; 2 bug fix (ਸਾਂਝਾ public alias reject, duplicate ਵਰਤ accept — dono stage0 barabar); differential cases 384 match 218 both-reject 149 known-gap 17 mismatch 0; bootstrap byte-identical sha256 8938b6cc.
- Differential borrow/ownership edge E105 (C06): synthetic &T/&ਬਦਲ T param/do-shared/shared-copy/mut-move/loop-borrow/param-ref-return/assign-through-block/i64-bool-float-inner 13 match + use-after-move/mut-shared-conflict/do-mut/dangling-return/struct-field/immutable-mut/shared-write/text-struct-enum-inner/temp-expr-nested/storage 20 dono-reject + reborrow 2 known-gap C05; 3 bug fix (dangling return accept, ਰੱਖ/param te &ਬਦਲ accept, ਲਿਖਤ/ਬਣਤਰ/ਚੋਣ inner accept — hun reject stage0 E101 barabar); differential cases 419 match 231 both-reject 169 known-gap 19 mismatch 0; bootstrap byte-identical sha256 b2679350.
- Differential dialect alias edge E106 (C06): synthetic har emitter-relevant alias (type-digit/ਢਾਂਚਾ/ਚੁਣਾਅ/ਚੁਣੋ/ਸੀਢਾਂਚਾ/ਪਰਖਬਦਲੀ/ਗੁਣਾਜੋੜ/ਛੋਟਾ-ਵੱਡਾ/ਦਲੀਲਾਂਗਿਣਤੀ/ਫਾਈਲਪੜ੍ਹ/string-alias/atomic-order-fence-alias/ਕਾਰਜਪਤਾ/ਬਾਹਰਲਾ/ਛੱਡੋ/ਵਿਘਨ/thread-alias/nukta-variant/user-declared-alias) 38 match + Roman/Devanagari-keyword/mixed-digits 3 dono-reject + alloc/quota/volatile/register/DMA/partition/prefetch alias 7 known-gap (canonical vi emitter vich nahi); 3 bug fix (ਦਲੀਲਾਂਗਿਣਤੀ/ਫਾਈਲਪੜ੍ਹ/ਕਾਰਜਪਤਾ alias reject si, hun stage0 barabar); differential cases 467 match 269 both-reject 172 known-gap 26 mismatch 0; bootstrap byte-identical sha256 b910eee7.

## E92 differential known-gaps closed (2026-12-12)

Emitter parity for the last 10 differential known gaps:
mixed-digit literal reject, `ਅੱਖਰ` type/literal + checked
conversion, volatile load/store, register read, reborrow
(`&*r`/`&ਬਦਲ *r`), allocation `ਯਾਦਵੰਡ`/`ਹੱਦਵੰਡ`/`ਯਾਦਛੱਡੋ`
(explicit `ਕੁਝਨਹੀਂ` on zero/huge/over-quota/null), partitioned
spawn `ਵੰਡਚਲਾਓ` (duplicate-id reject) + prefetch
`ਅਗਾਊਂਲਿਆਓ`, float-literal width flexibility (`1.0 / f32`).
Original 10 fixture known gaps closed; only C06 E101
typed-storage emitter-ahead gaps (5) remain.
Bootstrap byte-identical: source 479,419 B, stage1 213,656 B,
stage2 221,352 B, IR 1,338,034 B, SHA-256 prefix `52821633`,
self-emit stage1 119 ms / stage2 104 ms.
- Differential file IO edge E107 (C06): synthetic temp-dir case dono raah alag dir ikko setup, exit+stdout+snapshot (bytes/mode/symlink/residue) compare — roundtrip/missing-empty-read/empty-write/100KB/Punjabi/overwrite-shorter/bad-dir-dir-write-(-1)/dir-read-empty/invalid-UTF8-empty/NUL-roundtrip/symlink-write-(-1)-read/mode-preserve-0600/new-0644/relative/empty-long-path/write-read-write/CRLF/no-trailing-newline 22 match + append-builtin-absent (C14 gap, ਫਾਈਲਜੋੜੋ unknown)/arity-type 8 dono-reject; binary sirf valid-UTF-8 text hai, invalid file read empty; koi bug nahi labhya. Differential cases 497 match 308 both-reject 181 known-gap 8 mismatch 0; bootstrap byte-identical sha256 289a9cdc.
- Differential threads/atomics edge E108 (C06): synthetic atomic load/store/add har order (ਢਿੱਲਾ/ਗ੍ਰਹਿਣ/ਰਿਹਾਈ/ਗ੍ਰਹਿਣਛੱਡ/ਕ੍ਰਮਬੱਧ)/negative-add/i64-u8-width/fence/volatile-seq/storage-cell/plain-no-spawn/thread-join-counter-1000/thread-two-10000/thread-eight/i32-return-worker (join 0) 14 match + galat-order/arity/bina-unsafe/spawn-unknown-arg-param-bool-text/join-arity/spawn-nonfn/atomic-float/mutex-absent/threaded-plain-storage-read-write 24 dono-reject; bug fix — param/bool/text-return spawn ate threaded plain storage emitter accept karda si, hun reject stage0 E117 barabar (token-scan ਧਾਗਾਹੈ, library vi, partition-only barkarar); join non-handle dono segfault, checker gap dono taraf note kita. Differential cases 535 match 327 both-reject 205 known-gap 3 mismatch 0 (main typed-storage merge baad); bootstrap byte-identical sha256 c7e4f833.
- Differential known-gap band E109 (C06): alloc/quota/DMA canonical pehlan si, sirf alias ghat san — ਥਾਂਛੱਡੋ/ਕੋਟਾਵੰਡ/ਯੰਤਰਸੌਂਪੋ/ਯੰਤਰਮੁਕੰਮਲ + ਯੰਤਰਬਫਰ type hun stage0 barabar; volatile/register/partition/prefetch pehlan hi match, stale KNOWN_GAPS saaf, list khaali. Differential cases 535 match 330 both-reject 205 known-gap 0 mismatch 0; bootstrap byte-identical sha256 5918a92d.
- Differential CI pakka E110 (C06): alag parallel `differential` job differential.py (535 cases, local serial 189.8-234.2 s, mismatch 0) + bootstrap.sh byte-identical proof chalanda hai, mismatch te job fail; clang NIRMAL_CLANG env ton, elapsed_s print. Bootstrap 21.8 s sha256 5918a92d.

## E93 typed storage stage0 (2026-12-12)

Stage0 storage element type: any scalar (integer widths,
float, `ਤਰਕ`, `ਅੱਖਰ`, `ਲਿਖਤ`); aggregates/references/
pointers rejected. Checker index/store/atomic-cell type =
element type; LLVM global `[N x elem]`. Differential
349 cases mismatch 0, known_gap 0. Bootstrap unchanged
byte-identical SHA prefix `52821633` (emitter untouched).
- Differential speed E111 (C06): host_io.o precompile + pehla case-set worker pool (jobs env), work dir cleanup; CPU user+sys 162.6 -> 90.2 s (-44%), wall 207.2 -> 100.2 s load ghat te, cases 536 match 331 mismatch 0 known-gap 0 barabar.
- Differential synthetic parallel E112 (C06): E94-E108 synthetic section worker pool vich, har case apna subdir, tally lock, mismatch sort deterministic; wall median 81.8 -> 80.3 s (noise, shared 1.5-CPU cell), CPU median 85.5 -> 87.6 s, cases 536 match 331 mismatch 0 known-gap 0 har run barabar.
- Conformance v0.6-20 emitter O0/O2 sync E113 (C06): 5 sync program stage0 -O0/-O2 + emitter IR clang -O0/-O2 chaaron exit 42, 10 navin match; cases 546 match 341 mismatch 0 known-gap 0; real MMIO pending, item partial hi.
- O0/O2 representative differential E114 (C06): sync 5 + arithmetic/loop/struct/enum/string/float/trap 12 program chaaron raah (stage0 -O0/-O2, emitter IR clang -O0/-O2) ikko exit/stdout, trap signal vi barabar; cases 570 match 365 mismatch 0 known-gap 0, elapsed 72.0 s.
- Sanitizer differential E115 (C06): E114 representative 17 program emitter IR clang -O1 -fsanitize=address,undefined naal, stage0 barabar exit/stdout, stderr khaali (koi ASan/UBSan report nahi, trap signal barabar); local clang runtime missing karke gcc link fallback, dono fail = mismatch; cases 587 match 382 mismatch 0 known-gap 0, elapsed 80.9 s.
- Cross-target IR verify E116 (C06): E114 representative 17 program emitter IR clang --target=aarch64-linux-gnu + riscv64-linux-gnu -O2 -c compile-only, ELF e_machine 183/243 verify; x86-specific register rsp/rbp + x86_intrcc interrupt cross fail expected (native theek), host_io.c cross nahi hunda (sysroot headers missing) is layi sirf IR verify, cross run dawa nahi; cases 625 match 420 mismatch 0 known-gap 0, elapsed 75.7 s.
- IR verifier + opt pipeline E117 (C06): opt tool nahi, clang equivalent — representative 17 program + self-emit IR clang -x ir parse-verify + clang -O2 -S -emit-llvm pipeline, koi verifier error nahi; size sach emitter IR kul 1,374,211 B vs clang -O2 reprint 2,387,477 B (+73.7% verbose reprint, emitter compact form chhota), self-emit -O0 reprint 2,527,458 B ton -O2 2,340,710 B (-7.4%); cases 643 match 438 mismatch 0 known-gap 0, elapsed 87.7 s.
- Compile-time benchmark E118 (C06): representative 17 program + self-source stage0 emit-ir vs emitter 30-run interleaved median/p25/min; representative median-of-medians stage0 1.96 ms vs emitter 1.35 ms, IR 47,082 vs 23,920 B (-49.2%); self-source stage0 237.64/200.83/162.24 ms vs emitter 118.19/95.31/65.70 ms, IR 1,671,708 vs 1,350,291 B (-19.2%), loadavg 0.63/1.89/1.21 shared machine, speed assert nahi; cases 661 match 456 mismatch 0 known-gap 0, elapsed 154.2 s.
- Generated-code runtime benchmark E119 (C06): benchmarks 6 + string/struct synthetic, stage0 IR vs emitter IR dono clang -O2, exit/stdout barabar, 30-run interleaved median; array/call/divmod/float/workload/string ~barabar (~1% noise), branch 14.83 -> 16.67 ms (+12.4% emitter slow, Collatz hotspot), struct 11.93 -> 9.47 ms (-20.6% emitter tez), loadavg 5.59/2.72/1.61; binary stage0 15,880-15,920 B vs emitter 18,104-22,224 B (+14% aam, host_io.o link); cases 669 match 464 mismatch 0 known-gap 0, elapsed 122.0 s.
- Branch range-check form E120 (C06): Collatz slow karan intrinsic checked-arith si (inner loop 3 call+extract+br), stage0 range-check mirror; i32 constant-operand add/sub/mul hun icmp range + plain op, ohi trap, 146 boundary case bad 0; bench purana 17.00 -> nava 15.33 ms (-9.8%), stage0 15.45 ms barabar is run vich; cases 680 match 472 mismatch 0 known-gap 0, bootstrap 727d4389 byte-identical.
- Range-check hor width E121 (C06): stage0 ikalla constant op har width intrinsic, fused x*a+b range-check; E120 form i16/u8/u16/u32 te vadaya (unsigned mul ikko ugt bound, u32 bound split hisaab/print), i64/u64 intrinsic barkarar (bound i32 print vich nahi); boundary runtime 768 case bad 0, model 526,384 bad 0; width-heavy bench purana 24.32 -> nava 13.87 ms (-43%), stage0 13.70 barabar; cases 680 match 472 mismatch 0 known-gap 0, bootstrap 6f7ce1e5 byte-identical.
- u64 range-check E122 (C06): u64/usize add/sub constant result-compare form (plain op + icmp ult/ugt, ohi trap), Collatz u64 bench 16.71 -> 16.08 ms, IR 2210 -> 1931 B; signed i64 intrinsic barkarar (result-compare/bound/sign teeno form bench vich slow san 15.85 -> 19.84/20.15/20.34 ms, jo flag muft hai), mul intrinsic hi; boundary runtime 176 case bad 0; cases 680 match 472 mismatch 0 known-gap 0, bootstrap 326fa376 byte-identical.
- Fused x*a+b E123 (C06): stage0 fused_ax_b mirror, ikko range-check pair mul+add dono trap (3 icmp/2 br -> 2 icmp/1 br, unsigned ikko ugt), vk E120 set hi, i64/u64 purana raah sach note; Collatz IR 1905 -> 1837 B, bench median purana 15.11/15.50 nava 14.92/15.22 stage0 14.81/14.98 ms, boundary 630 case bad 0, self-emit barabar 68.0 ms dono (pattern-first scan); cases 680 match 472 mismatch 0 known-gap 0, bootstrap 3dc523b5 byte-identical.
- Literal operand E124 (C06): known-constant temp da def defer, operand thaan sidha immediate (stage0 mirror); self-emit IR 1,365,093 -> 1,240,646 B (-9.12%), add-0 def 5,839 -> 11, self-emit median 69.3 -> 67.0 ms; cases 682 match 474 mismatch 0 known-gap 0, bootstrap 386249d7 byte-identical.
- Statement call discard E126 (C06): ikko-call statement (user/builtin) bare call, nested/expression assigned barkarar, constructed-result builtin assigned; self-emit zero-use assigned call 1 -> 0, IR -6 B ikko-input, time noise barabar; cases 683 match 475 mismatch 0 known-gap 0, bootstrap 284d8267 byte-identical.
- Storage gep-zero E127 (C06): index known-0 te gep line dead, ptr sidha @gN (read/write/atomic/prefetch), nonzero gep barkarar; top waste br 20.9% load 17.7% icmp 12.9% call 11.8% gep 7.2%; self-emit IR -3.82% ikko-input, time median -1.7%; cases 683 match 475 mismatch 0 known-gap 0, bootstrap 0e59d8dd byte-identical.
- If-no-else E128 (C06): khaali else block (label + br join) dead, cond sidha join label te, 512-byte pre-scan cap fail-safe purana raah; fallthrough br 3,291 (48,977 B), khaali block 2,055; self-emit IR -2.50% ikko-input, time load vich pakka nahi speed dawa nahi; cases 686 match 478 mismatch 0 known-gap 0, bootstrap ebf84e30 byte-identical.
- Range pair single-compare E133 (C06): signed mul + fused x*a+b da slt+sgt+or pair (self-emit 122 vaar / 11,365 B) hun sub + ikko icmp ugt hai ((x-lo) u> (hi-lo), model har width bad 0, caller c/a >= 2 guarantee); ikko-input IR -0.288%, icmp 4,720 -> 4,598, pair pattern 0 differential verify karda hai; boundary runtime 134 case bad 0 stage0 barabar, mul-heavy bench median -1.2%/-1.7%, Collatz noise barabar; cases 725 match 517 mismatch 0 known-gap 0, bootstrap f2aab41b byte-identical.
- Call internal linkage E134 (C06): self-emit call 4,016 (152,062 B, 13.0%), top nirmal_write 904 f40 401 f13 304; private @fN define hun internal linkage (public/entry/interrupt/drop external barkarar), IR +0.13% par binary -2.39% (234,480 -> 228,880 B) ate self-emit runtime median -2.5% hand-measure; external @fN 0 differential call section verify karda hai; cases 744 match 536 mismatch 0 known-gap 0, bootstrap ef690d64 byte-identical.
- Bool literal constant E132 (C06): icmp 5,751 (165,402 B) vicho bool literal constant icmp def 797 (1,1: 186, 0,1: 611) ate icmp eq i1 x,0 293 waste si; hun bool known-constant temp (E124), bool eq/ne fold identity/xor, NaN fcmp barkarar; ikko-input IR -1.81%, icmp 5,751 -> 4,954, const-bool icmp 0 differential section verify karda hai, time noise barabar; cases 725 match 517 mismatch 0 known-gap 0, bootstrap 672f66a2 byte-identical.
- Load pattern E131 (C06): self-emit load 9,208 (18.9% IR), 7,670 local alloca, stage0 vi 9,209; same-block redundant sirf 90, call-paar cache fayda vad ton vad 0.8% IR ate invalidation risky, is layi emitter cache nahi paya; clang mem2reg -O2 load 9,208 -> 3,041 (-67%) alloca 1,546 -> 31 proof differential section har vaar verify karda hai; cases 705 match 497 mismatch 0 known-gap 0, bootstrap 2f00ad66 byte-identical.
- While-end continuation E130 (C06): block da akhri ਜਦਤੱਕ sidha continuation label te (outer cond/if join/match join), khaali while-end dead; ਸਫਾਈ local ate unsafe vich purana raah, 2048-byte pre-scan cap fail-safe; khaali block 435 -> 407, self-emit IR -0.049% ikko-input, time noise barabar speed dawa nahi; cases 687 match 479 mismatch 0 known-gap 0, bootstrap 2f00ad66 byte-identical.
- Else-if join reuse E129 (C06): andar wala ਜੇ bahar wale join label hi vartda hai, khaali join chain dead; khaali block 643 -> 431, self-emit IR -0.373% ikko-input, time noise barabar speed dawa nahi; cases 686 match 478 mismatch 0 known-gap 0, bootstrap 2aa5b88d byte-identical.
- Statement write discard E125 (C06): zero-use temp def 891 saare call (890 nirmal_write), pure koi nahi; statement ਲਿਖੋ hun bare call, expression assigned barkarar; self-emit IR 1,240,646 -> 1,235,120 B (-0.445%), time noise barabar; cases 683 match 475 mismatch 0 known-gap 0, bootstrap 2aa5f8ae byte-identical.
- File-append E109 (N1): ਫਾਈਲਜੋੜੋ/ਫਾਈਲਜੋੜ stage0 + emitter parity, differential cases 545 match 334 both-reject 208 known-gap 3 mismatch 0; bootstrap byte-identical native suite vich.
- Storage/global linkage E136 (C06): private storage @gN pehlan hi internal global, string @sN private unnamed_addr constant, public storage syntax dono reject (E104); differential linkage section representative 17 + self-emit te external @g/@s 0 verify karda hai; cases 762 match 554 mismatch 0 known-gap 0, bootstrap ef690d64 byte-identical.
- Function attributes E137 (C06): har define noredzone nounwind, extern declare noredzone nounwind, main nounwind, stage0 parity (pehlan sirf helpers, 172 define vicho 7); builtin declare plain barkarar, readnone/readonly andaze naal nahi; IR +0.272% ikko-input, binary -8 B, runtime noise barabar; cases 780 match 572 mismatch 0 known-gap 0, bootstrap e081bc3d byte-identical.
- Parameter/return attributes E138 (C06): stage0/emitter dono param attribute 0 san (172 define, 331/332 param); hun sirf internal define te noundef har param + non-void return, narrow signed signext, unsigned/bool zeroext, reference param nonnull dereferenceable align; public/entry/extern/main plain, readonly/nocapture andaze naal nahi; IR +0.343% ikko-input, binary barabar, runtime noise barabar speed dawa nahi; cases 798 match 590 mismatch 0 known-gap 0, bootstrap 12d85a2b byte-identical.
- Load/store alignment E139 (C06): stage0 load align sirf 22/9325, store/alloca/noundef 0, storage global align 4 (206); har load/store/alloca align + noundef load transform IR +18.7% binary +8 B runtime noise karke reject; ship sirf storage global element align stage0 parity, atomic/volatile align pehlan ton; IR +0.137% ikko-input, binary barabar, runtime noise speed dawa nahi; cases 816 match 608 mismatch 0 known-gap 0, bootstrap 706141ea byte-identical.
- Branch weight / cold trap E140 (C06): stage0/emitter dono !prof 0; self-emit trap br 2249/5741 cond br, 133 function shared trap block; !prof transform IR +1.68% (1206258 -> 1226538 B), binary 228912 barabar, runtime 30-run interleaved median noise barabar karke reject; trap layout pehlan hi cold hai (normal target fallthrough 2249/2249, trap block function-end 133/133) ate differential cold section representative 17 + self-emit ohi verify karda hai (trap_br_total 2264); fixture trap exit 132 stage0 barabar, normal exit 42; cases 834 match 626 mismatch 0 known-gap 0, bootstrap 706141ea byte-identical.
- Loop metadata / vectorize E141 (C06): stage0/emitter dono !llvm.loop 0; array bench clang -O2 te bina metadata vectorize hunda hai (emitter 2 loop, stage0 1, width 4), checked trap wala inner loop vi; !llvm.loop transform self-emit IR +0.30% (1206258 -> 1209823 B, 250 backedge), vectorized ginati ohi, clang warning, wadda array bench 30-run interleaved metadata fayda noise vich measure nahi hoya karke reject; differential loop section representative 17 + self-emit !llvm.loop 0/backedge 257 ate array vectorized >= 1 verify karda hai; cases 853 match 645 mismatch 0 known-gap 0, bootstrap 706141ea byte-identical.
- Restrict/noalias E142 (C06): &ਬਦਲ param te noalias guarantee saaf nahi -- emitter conflicting borrowed arguments f(&ਬਦਲ x, &ਬਦਲ x)/mixed/reborrow accept karda si stage0 E111 de khilaf (hun call-frame temporary borrow registry naal dono-reject fix, shared+shared/nested match exit 42), stage0 raw pointer alias f(&ਬਦਲ x, p) accept karda hai; noalias transform reference-heavy bench 30-run interleaved do vaar median 620.49/598.23 -> 622.05/607.31 ms binary barabar fayda nahi karke reject; differential noalias section representative 17 + self-emit noalias/restrict 0 verify (noalias_cases 18); cases 876 match 665 both-reject 211 mismatch 0 known-gap 0, bootstrap 7bb5ec31 byte-identical.
- Borrow gehara E143 (C06): struct/enum/storage literal borrow + match arm dono-reject pehlan hi; emitter held-borrow sidha assign, held reborrow parent use/sibling, dangling reborrow/copy return accept karda si stage0 de khilaf -- parent-chain owner tracking naal dono-reject fix; *(expr) temporary deref emitter reject karda si stage0 accept -- hun match exit 42; returned-borrow owner stage0 checker track nahi karda (known-gap sach), emitter stage0 barabar; differential cases 904 match 676 both-reject 228 mismatch 0 known-gap 0, bootstrap 62ebab2e byte-identical.
