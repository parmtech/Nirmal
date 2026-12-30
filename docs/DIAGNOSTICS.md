# Nirmal diagnostics — ਗ਼ਲਤੀ ਸੁਨੇਹੇ ਦਾ ਨਿਯਮ

Status: **codes + sujhaav + span/caret implemented (N2, PR #9/#12/#16 merged); C15: E115–E118 codes, poora-naa caret (`^^^`), tab/CRLF sahi, bina-code error te vi line:column+caret; C15 slice2: structured `Diagnostic{code,hint,byte,message}` + exact-format test manifest.** Formatter/LSP bacha hai. Hun error
`file: ਗ਼ਲਤੀ[code]: <message>` + `ਸੁਝਾਅ:` line hai; kuch message vich byte position hai,
kuch vich Punjabi hint hai, zyada English ne (`compiler/src/lib.rs`,
`parser.rs`, `check.rs`). Eh file oh target dasdi hai jo formatter te
LSP to pehla chahida hai ([TOOLING.md](TOOLING.md)).

ਪੰਜਾਬੀ ਵਿੱਚ ਮਤਲਬ: ਗ਼ਲਤੀ ਹੋਵੇ ਤਾਂ computer ਸਾਫ਼ ਦੱਸੇ — ਕਿਹੜੀ ਫਾਈਲ,
ਕਿਹੜੀ ਲਾਈਨ, ਕਿੱਥੇ, ਕੀ ਗ਼ਲਤ ਹੈ, ਤੇ ਕੀ ਹੋਣਾ ਚਾਹੀਦਾ ਸੀ। ਅੰਦਾਜ਼ਾ
ਲਾਉਣਾ ਨਾ ਪਵੇ।

## Format (target)

```text
sum42.nirmal:3:14: ਗ਼ਲਤੀ[E103]: 'ਨਤੀਜਾ' ਬਦਲਿਆ ਨਹੀਂ ਜਾ ਸਕਦਾ, ਇਹ ਰੱਖ ਨਾਲ ਬਣਿਆ ਹੈ।
  ਰੱਖ ਨਤੀਜਾ = 42; ਨਤੀਜਾ = 43;
                ^^^^^^
  ਸੁਝਾਅ: ਮੁੱਲ ਬਦਲਣਾ ਹੈ ਤਾਂ ਬਦਲ ਵਰਤੋ, ਜਾਂ ਨਵਾਂ ਨਾਂ ਰੱਖੋ।
```

- Pehli line: `file:line:column: ਗ਼ਲਤੀ[code]: <Punjabi wajah>`.
  Column **akhar (grapheme) gin ke**, byte nahi — Punjabi banda
  byte nahi ginda. Andar span byte range rakho (LSP layi), bahar
  line/akhar dikhao.
- Dooji line: source line jiven hai; teeji line caret `^^^` galat
  hisse thalle, akhar-width naal align.
- Chauthi line (jithe mumkin): `ਸੁਝਾਅ:` — ki karna hai, ik line.
- Ik error ik vaar; compiler pehli asal galti te ruke ya saaf
  recovery kare, galtiyaan di baarish nahi.
- Exit code non-zero; error stderr te, program output naal mix nahi.

## Error codes (stable, kabhi reuse nahi)

| Code | Matlab | Hun wala message (example) |
| --- | --- | --- |
| E001 | anjaan akhar / mixed script | `unsupported character`, `mixed identifier scripts` |
| E002 | ginti vich do script rale | `mixed numeral scripts` (Punjabi hint hai) |
| E003 | adhoori likhat/comment | `unterminated text/comment` |
| E004 | ginti hadd to bahar | `integer literal out of range` |
| E101 | kism mel nahi | `type mismatch` (Punjabi hint hai) |
| E102 | wapas jawab ghayab | `missing return` (Punjabi hint hai) |
| E103 | rakh badlan di koshish | `cannot assign to immutable` (Punjabi hint hai) |
| E104 | roko/chhaddo loop to bahar | `outside loop` (Punjabi hint hai) |
| E105 | entry signature galat | `entry must have signature ਕੰਮ … -> ਪੂਰਨ੩੨` |
| E106 | anjaan naa | `unknown local/function` |
| E107 | naa dobara / shadow | `duplicate`, `shadowed`, `conflicts` |
| E108 | argument ginti galat | `argument count` |
| E109 | kujh hor auna chahida si | `expected …` |
| E110 | storage naa/index galat | `unknown storage`, `requires an index` |
| E111 | udhaar/move niyam tuttya | `borrow conflicts`, `moved value`, `returning a reference to local` |
| E112 | kachcha pointer / unsafe | `raw pointer dereference`, `outside unsafe`, `mutation through shared pointer` |
| E113 | roop/khetar galat | `non-exhaustive match`, `has no variant/field`, `payload` |
| E114 | module galat | `missing import`, `unknown function in module` |
| E115 | hadd paar (limit) | `declaration limit`, `expression height limit` |
| E116 | likhat/akhar roop galat | `invalid text escape`, `empty char literal`, `expected a digit` |
| E117 | surakhya niyam tuttya | `prohibited in safe code`, `unsynchronized`, `unknown atomic order` |
| E118 | kism/matalab saaf chahida, andaza nahi | `needs a target type from context`, `never guessed` |
| E119 | ਵਾਪਸ/ਰੋਕ/ਜਾਰੀ to baad unreachable code | `unreachable statement` |

Phase 2 corpus gate (2026-12-19): `diagnostic_corpus_covers_every_documented_code`
test (`compiler/src/main.rs`) proves har documented code (E001–E004,
E101–E119, kul 23) ik representative compiler message ton reachable hai
te Punjabi ਸੁਝਾਅ hint naal hai. Code reachable na hove ja hint ghayab
hove taan CI fail — chup-chaap nahi.

## Warning codes (lint, `nirmal lint` + LSP severity 2)

| Code | Matlab |
| --- | --- |
| W001 | local banaya par vartya nahi (`_` prefix = jaan-bujh ke) |
| W002 | self-comparison `x < x` / `x > x` (hamesha jhooth; `x == x` NaN test hai, lint nahi) |
| W003 | self-assignment `x = x` |
| W004 | private function kade call nahi hunda (sirf single-file poora program) |

Warning format error wala hi hai: `file:line:col: ਚੇਤਾਵਨੀ[W001]: ...`
+ caret + `ਸੁਝਾਅ:`. E106 unknown-name error vich did-you-mean sujhaav
vi aunda hai jadon known naan nehde hove; nehde na hove taan guess nahi.

Nava error = nava code + Punjabi wajah + sujhaav + fixture test.
Code ik vaar ban gaya taan matlab nahi badalda; docs/LSP usi code
nu vartange.

## Migration order (chhota, ik-ik kadam)

1. Error type `String` to struct banao: `{code, span(byte range),
   punjabi, suggestion}`. Message text ohi rakho pehla — sirf
   structure badlo, test na tode.
2. Lexer/parser span har token/AST node naal rakho; byte position
   wale purane message span to banao.
3. `main.rs` format upar wala karo; line/akhar hisaab ik jagah,
   grapheme test naal (sihari/bindi wale shabad te caret sahi jagah).
4. Har fixture error case (`immutable`, `condition`,
   `missing-return`, `mixed-digits`, `stray-break`) da exact
   `line:column:code` manifest vich likho; CI ohi check kare.
5. Phir formatter, phir LSP `publishDiagnostics` — dono isse
   struct to, dobara hisaab nahi.

## Rules jo nahi todne

- Punjabi wajah pehla, English technical shabd sirf jithe lod hai
  (glossary rule). Dialect: wajah saaf Majhi vich, par user di boli
  de shabad nu galat na aakho — eh formal source di galti hai,
  boli di nahi.
- Sure na hove taan compiler guess nahi karda: jo pata hai ohi
  dasse, sujhaav sirf pakka hove taan deve.
- Speed/memory: diagnostics sirf error path te kharcha kare;
  sahi program di speed te koi asar nahi (owner focus).
