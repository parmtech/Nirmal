# Nirmal tooling plan — formatter ਤੇ LSP

Status: **formatter slice 1+2+3+4+5+6 te LSP slice 1+2+3+4+5+6 ban gaye ne.**

> **Pure-Nirmal DX in the driver:** `tools/dx/dx.nirmal`
> adds formatter `--diff`/`--write`, a lexical linter
> (W001-W005), a bounded stdio LSP server
> (diagnostics/symbols/hover/definition/completion, one
> document) and the offline package manager in
> `docs/PACKAGE.md`, all in Nirmal. The installed driver
> (`nirmal-self`) exposes `fmt --diff`, `fmt --write`,
> `lint`, `lsp` and `pkg` alongside `fmt` stdout /
> `fmt --check`. Scope, caps and test commands:
> `tools/dx/README.md`.
Formatter (`nirmal fmt [--check]`): slice 1 whitespace
normalization (CRLF→LF, trailing whitespace, leading
tabs→4 spaces, blank-line collapse, final newline) +
slice 2 brace-depth re-indentation (4 spaces/level, line
starting with `}` dedents first; braces inside string
literals, char literals including `'\u{...}'`, `//` line
comments and `/* ... */` block comments do not change
depth; lines beginning inside a block comment are left
as-is) + slice 3 token-aware spacing (v0.12-25): binary
operators (`= == != < <= > >= << >> && || + - * / % & | ^`,
`->`, `=>`) ik space dono passe; unary/borrow prefixes
operand naal tight (`-1`, `!x`, `&ਬਦਲ x`, `*p` — `+ - * &`
sirf value-ending token to baad binary); comma/semicolon/
colon pehla tight, baad vich space (`f(a, b)`, `x: T`);
`.` te `::` dono passe tight; call/index tight (`f(x)`,
`a[0]`), keyword to baad `(` space rakhda hai (`ਜੇ (x)`);
generic angles tight (`ਸੂਚੀ<ਪੂਰਨ੩੨>`, nested `>>` samet)
jadon same line te matching `>` type-shaped tokens
gherda hove, nahi taan `<`/`>` spaced comparison ne —
multi-line ja function-type generic argument list
comparison wangu spaced ho sakdi hai (token-equivalent,
tight nahi hundi). Literal/comment contents verbatim
rehde ne (`"a+b"`, `'+'`, `// x=1`, `/* x=1 */` andar
spacing nahi badaldi); interior whitespace collapse,
blank lines vad to vad do, file ikko trailing newline
te mukdi hai; idempotent. Fail-safe: unbalanced braces,
parentheses ja brackets (negative depth ja non-zero
final depth), unterminated string/char literal ja block
comment, ja lexer symbol set to bahar da character —
koi partial re-indentation/spacing nahi, slice-1
normalization only, panic kade nahi. Slice 4
statement/declaration-per-line normalization
(v0.12-29, CI pending): ikko line te `;`-terminated
statements/declarations te `}` to baad aunda statement
ja declaration alag line te chala janda hai, sahi brace
indent naal (`ਰੱਖ x = 1; ਰੱਖ y = 2;` do line-an,
`} ਕੰਮ ਅਗਲਾ() { ... }` vich dooja `ਕੰਮ` navi line te).
Split sirf top-level hunda hai — parentheses/brackets to
bahar, kise vi brace depth te — taan array type
`[ਪੂਰਨ੩੨; 4]` da `;` ja call arguments andar da `;`/`}`
kade split nahi hunda, te literal/comment andar de
`;`/`}` vi nahi (oh ikko token ne). Trailing line comment
apne statement naal rehnda hai; block comment agle
statement naal chala janda hai. Continuation kade split
nahi hundi: `} ਨਹੀਂਤਾਂ {` (else, block comment vichkar
hove taan vi), `};`/`},`/`})` (struct literal), `}` to
baad operator, te khaali `;;` — jithe agla token navi
statement/declaration pakki taur te na pata lagge, othe
slice-3 rendering hi rehndi hai (fail closed, guess
nahi). Block comment andar shuru hon wali line pehlan
wangu bilkul as-is rehndi hai, split nahi hundi.
Unbalanced/unknown file te slice-4 vi kuch nahi karda:
slice-3 da fail-safe (slice-1 normalization only) hi
lagda hai. Slice 5 declaration/match item-per-line
canonicalization (v0.12-35, CI pending): top-level
struct/enum declaration jisda header ikko line te hove
(`ਬਣਤਰ`/`ਢਾਂਚਾ`/`ਸੀਬਣਤਰ`/`ਸੀਢਾਂਚਾ`/`ਚੋਣ`/`ਚੁਣਾਅ`,
generic type parameters samet) ik field/variant ik line
te lainda hai — opening `{` to baad navi line, har
item-separating comma to baad navi line, closing `}` vi
apni line te, trailing comma jiven likhya hai tiven
rehnda hai. `ਮਿਲਾਨ`/`ਚੁਣੋ` da pehla arm header line to
alag line te chala janda hai te closing `}` vi apni
line te (baad wale arm slice 4 naal `}` to baad pehlan
hi split hunde ne; match arm-an vich comma grammar vich
hai hi nahi). Context author line-an paar matching `}`
tak track hunda hai, taan multi-line declaration andar
ikko line te baithe item vi split ho jande ne. Comma
sirf tadon split hunda hai jadon agle token usi line te
pakka agla item dasde hon (struct: naan phir `:`; enum:
naan phir `(`, `,`, `}` ja line da ant), taan generic
type (`ਸੀਮਤਨਕਸ਼ਾ<K, V>`), call, array te struct-literal
de comma kade split nahi hunde, literal/comment andar
de vi nahi. Trailing line comment apne item naal
rehnda hai; block comment agle item naal chala janda
hai. Header line-an vich vandya hove ja agla item/arm
usi line te pakka na pata lagge, othe slice-4 rendering
hi rehndi hai (fail closed, guess nahi). Slice 6
comment attachment canonicalization + preservation
(v0.12-43, CI pending): har comment line context to
classify hunda hai — leading (own-line group code to
theek pehla, ja block comment code to pehla usi line
te), trailing (code to baad usi line te, baad vich sirf
closer ja kuch nahi), inline (dono passe code), detached
(own-line, code to pehla blank line — section header),
dangling (own-line, closing `}` ja file de ant to
pehla). Eh trivia model formatter vich hai, kyunki lexer
comments parser to pehla hi sutt dinda hai te parser AST
kol comments nahi hunde. Split boundary te block-comment
run agle statement/declaration/item/arm naal sirf tadon
janda hai jadon usi line te pakka agla token hove; line
te sirf comments reh jaan ja sirf closing `}` agge hove
taan comment pichle statement/item naal trailing rehnda
hai (`x = 1; /*c*/`, `x: T, /*c*/ }` vich `}` apni line
te janda hai, comment nahi) — comment kade split karke
ikko line te ikalla nahi rehnda, closer paar nahi janda.
Own-line comment group de aas-paas blank line-an vad to
vad ik rehndi hai (code-code vichkar slice-1 wala do da
cap ohhi hai), file di pehli line to pehla blank line-an
hat jandiyaan ne, te attachment barkarar rehnda hai:
leading group code naal chipkiya rehnda hai (blank line
insert nahi hundi), detached group theek ik blank line
naal detached hi rehnda hai (code naal merge nahi hunda).
Multi-line block comment de andar diyaan blank line-an
comment interior ne, kade collapse nahi hundiyaan. Ant
vich preservation check: formatted output vich comment
texts (line/block kind samet) te string/char literal
texts di exact sequence, usi order vich, slice-1 text
naal milni lazmi hai; nahi taan slice-1 text hi wapas
aunda hai (fail closed — slices 2-6 comment ja literal
ghayab, duplicate, reorder ja rewrite nahi kar sakde).
Full AST
re-print hale nahi (parser AST kol comments nahi hunde,
ohna to re-print karna comments ghayab kar devega; parse
karke galat file reject vi nahi hundi): line joining/
wrapping nahi, declaration reordering nahi, aam block
`{` to baad usi line te statement othe hi rehnda hai
(block brace te struct-literal brace token-an to alag
nahi pata lagde, split karna guess hovega), te
continuation-line alignment hale nahi hai.
LSP (`nirmal lsp`, stdio JSON-RPC, haath-likhya,
zero dependency): diagnostics — `initialize`/`initialized`,
`shutdown`/`exit`, full-sync `didOpen`/`didChange`/`didClose` →
`publishDiagnostics` (Punjabi message, stable code, sahi span) —
te slice 2 vich ik open document layi `textDocument/hover`
(declaration signature markdown vich), `textDocument/definition`
(usi file vich declaration di jagah) te `textDocument/completion`
(keywords + top-level naan + enclosing function de locals/params,
prefix-filtered). Slice 3 vich hover/definition (completion
nahi) usi directory diyaan sibling `.nirmal` files vich vi
top-level declaration labh lainde ne, jadon open document vich
oh naan declare na hoya hove. Slice 4 vich hover/definition
field (`x.field`, jadon receiver di
struct type lexically pata lagge), enum variant
(`ਚੋਣ::ਰੂਪ`, generic `ਚੋਣ<ਕਿਸਮ>::ਰੂਪ` samet) te qualified
(`ਮੋਡੀਊਲ::ਨਾਂ`, `ਮੋਡੀਊਲ::ਚੋਣ::ਰੂਪ`) naan vi resolve karde
ne; ambiguous ja unknown member/qualified naan `null` hai,
guess kade nahi (v0.12-26). Slice 5 vich member completion
vi hai (v0.12-31, CI pending): `.` to baad receiver struct
de field, `::` to baad enum de variant ja apne/import kite
module de item (module boundary paar sirf public, `ਬਾਹਰੀ`
interface naan fallback), prefix-filtered, `.`/`:` trigger
characters samet; unknown/ambiguous/private/missing-import
te khaali list, guess kade nahi. Ordinary completion hale
vi sirf open document layi hai. Capabilities vich sirf ehna implemented
cheezan da hi advertise hunda hai. AST re-print formatter hale nahi;
VS Code syntax highlighting ban gaya hai (`editors/vscode/`),
par extension hale LSP server launch nahi karda.
Linter slice 1 (`nirmal lint INPUT...`): check pass hon to baad
warnings W001-W004 — unused local (W001, `_` prefix = jaan-bujh ke),
self-comparison `x < x`/`x > x` (W002; `x == x` float NaN test hai,
lint nahi hunda), self-assignment `x = x` (W003), unused private
function (W004, sirf
jadon ik file bina import poora program hove — multi-file/LSP vich
sibling file call kar sakdi hai, false positive nahi dena). Har rule
fail-closed hai: span/fact pakka na hove taan chup, guess nahi.
Warning format error wala hi hai (`ਚੇਤਾਵਨੀ[W001]` + caret + ਸੁਝਾਅ),
koi warning hove taan exit non-zero (CI layi), saaf hove taan
`lint: ਸਾਫ਼`. LSP clean document te eh warnings severity 2 naal
publish karda hai (source `nirmal-lint`); galat document te sirf
error, warnings nahi. Formatter `nirmal fmt --diff` unified diff
(3-line context) dikhaunda hai te file kade nahi likhda; `--check`
naal vi chal sakda hai. Unknown name error (E106) hun did-you-mean
sujhaav dinda hai jadon koi known naan ik-do akhar farak te hove
(`ਕੀ ਤੁਹਾਡਾ ਮਤਲਬ 'ਨਤੀਜਾ' ਸੀ?`); nehde naan na hove taan koi guess nahi.
Sach layi
[STATUS.md](../STATUS.md) parho.

ਪੰਜਾਬੀ ਵਿੱਚ ਸੌਖਾ ਮਤਲਬ: formatter ਕੋਡ ਨੂੰ ਇੱਕੋ ਤਰੀਕੇ ਨਾਲ ਸਜਾਉਂਦਾ ਹੈ
(ਜਿਵੇਂ ਸਾਰਿਆਂ ਦੀ ਲਿਖਾਈ ਇੱਕੋ ਜਿਹੀ ਹੋ ਜਾਵੇ), ਤੇ LSP editor ਵਿੱਚ ਗ਼ਲਤੀ
ਉੱਤੇ ਲਾਲ ਲਾਈਨ ਵਿਖਾਉਂਦਾ ਹੈ ਤਾਂ ਜੋ ਗ਼ਲਤੀ ਚਲਾਉਣ ਤੋਂ ਪਹਿਲਾਂ ਹੀ ਦਿਸ ਪਵੇ।

## Order (pehla eh, phir oh)

1. **Diagnostics pakke karo (sab to pehla).** Har error naal: file, line,
   column, source line, Punjabi vich "ki galat hai + ki hona chahida si".
   Bina span de na formatter sahi chalega, na LSP laal line sahi jagah lavega.
   Span/caret ban chuka hai (DIAGNOSTICS.md); hun formatter agla hai.
2. **Formatter `nirmal fmt`.** Slice 1+2+3+4+5+6 ban gaye (whitespace,
   brace re-indentation, token-aware spacing,
   statement/declaration-per-line splitting v0.12-29,
   declaration/match item-per-line canonicalization
   v0.12-35, comment attachment canonicalization +
   comment/literal preservation check v0.12-43 CI
   pending); poora AST re-print hale agla
   kadam hai, haath naal regex nahi.
3. **LSP basic `nirmal lsp` — slice 1+2+3+4+5+6 ban gaye** (diagnostics, phir hover/definition/completion ik document layi, phir hover/definition sibling files layi, phir field/variant/qualified hover/definition, phir member completion, phir document symbols + same-document references).
4. **Editor extension** (VS Code) — basic syntax highlighting ban gaya hai (`editors/vscode/`); LSP server baad vich, laal line odo aavegi.

## Formatter design

- Command: `nirmal fmt INPUT` (stdout), `nirmal fmt --write INPUT`,
  `nirmal fmt --check INPUT` (CI layi; farak hai taan non-zero exit).
- Rules freeze karo pehla ik page vich: 4-space indent, `{` same line,
  ik statement ik line, operator de dono passe space, Gurmukhi digits
  jiven likhe ne tiven rakho (ASCII vich na badlo), comments ghayab na hon.
- **Idempotent lazmi:** `fmt(fmt(x)) == fmt(x)`. Eh test bina formatter
  bharose jog nahi.
- **Round-trip lazmi:** formatted file `check` pass kare te manifest
  outcome na badle (sum42 haje vi 42).
- Galat file te formatter kuch na likhe; Punjabi error de ke ruk jave.
  Adhoora format karke file kharab karna sab to waddi galti hai.
- Acceptance: sare `compiler/tests/fixtures/*.nirmal` + `kernel/*.nirmal`
  fmt karke idempotent + check-pass; ik jaan-bujh ke bigdi file da
  before/after example docs vich.

## LSP design (basic)

- Transport: stdio JSON-RPC, ik hi binary `nirmal lsp`. Koi network nahi,
  koi AI nahi — compiler wangu offline te deterministic.
- Pehla version ban gaya hai: `initialize`/`initialized`,
  `shutdown`/`exit`, full-sync `didOpen`/`didChange`/`didClose`,
  `publishDiagnostics` (Punjabi message + stable code + span;
  positions UTF-16 code units, LSP default). Unknown request
  method → `-32601`; malformed framing → server band (fail
  closed, guess nahi); invalid JSON body → `-32700` parse error.
  Ik document hi check hunda hai (CLI `check` wala hi pipeline):
  multi-file module program vich missing-import diagnostic aa
  sakda hai jo whole-program `check` vich nahi aunda, te
  `--single-core` storage gate vi `check` wangu hi report hunda
  hai (LSP layi ohda koi flag nahi).
- Dooja version ban gaya hai (slice 2): hover, go-to-definition
  te completion, sirf ik open document de andar. Declaration
  lookup lexical hai (AST kol declaration spans nahi ne): top-level
  ਕੰਮ/ਬਣਤਰ/ਚੋਣ/shared storage, te enclosing function de
  ਰੱਖ/ਬਦਲ bindings te parameters jo cursor to pehla declare hoye
  hon. Hover declaration line/signature markdown code block vich
  dinda hai — inferred type nahi dasda. Definition usi document
  vich declaration name di location dinda hai. Completion
  canonical keywords/types, top-level naan te ohna locals/params
  nu prefix naal filter karke dinda hai (har item naal
  CompletionItem kind te detail/signature). Unknown document ja
  malformed params te hover/definition `null`, completion khaali
  list — panic kade nahi. Positions UTF-16 code units ne;
  Gurmukhi combining marks identifier da hissa ne, taan cursor
  matra utte hove taan vi poora naan milda hai.
- Teeja version ban gaya hai (slice 3, v0.12-21): hover te
  definition hun sibling files vich vi jande ne. Jadon open
  document vich identifier di koi declaration na mile (local,
  parameter ja top-level — oh hamesha pehla jitde ne, slice 2
  wala behaviour bilkul ohhi hai), server open document de
  `file://` URI wali directory diyaan `.nirmal` files disk to
  parh ke ohna diyaan top-level declarations (ਕੰਮ/ਬਣਤਰ/ਚੋਣ/
  shared storage) vich oh naan labhda hai; dooji file de locals/
  parameters kade nahi. Definition sibling file da `file://`
  URI (percent-encoded, Gurmukhi filename samet) te declaration
  name di location dinda hai; hover signature naal declaring
  file da naan vi dasda hai. Open document disk te hona lazmi
  nahi (unsaved buffer chalega, sirf directory honi chahidi
  hai), te open document di apni file scan vicho bahar hai taan
  jo purani disk copy unsaved buffer nu shadow na kare.
  Fail-closed haddan: scan sorted filename order vich vad to
  vad 128 sibling files, har file vad to vad 1 MiB (vaddi file
  bina parhe chhad ditti jandi hai); missing/unreadable
  directory, unreadable/non-UTF-8/unlexable sibling, ja iko
  naan do sibling files vich declare hoya hove (ambiguous) —
  sab `null`, guess kade nahi. Directory to bahar traversal
  nahi: directory canonicalize hundi hai, har candidate vi
  canonicalize karke sidha usi directory vich hona lazmi hai
  (bahar jaan wala symlink chhad ditta janda hai), te document
  URI vich `%2F`/`%5C` ja `.`/`..` segment reject hunde ne.
  Non-`file://` URI (maslan `untitled:`) layi cross-file nahi,
  par single-document hover/definition ohhi chalda hai.
  Completion hale vi sirf open document layi hai.
- Chautha version ban gaya hai (slice 4, v0.12-26): hover
  te definition hun member te qualified naan vi resolve
  karde ne. Token context faisla
  karda hai, sirf naan nahi:
  - Field (`x.field`): receiver di struct type lexically
    pata lagni chahidi hai — parameter/local di nominal type
    annotation (`p: ਬਿੰਦੂ`, `p: ਗਣਿਤ::ਬਿੰਦੂ`, generic
    `p: ਡੱਬਾ<ਕਿਸਮ>`), struct-literal initializer
    (`ਰੱਖ q = ਬਿੰਦੂ { ... };`), call da declared result type
    (`ਰੱਖ s = ਬਣਾਓ();`, sidha `ਬਣਾਓ().x` vi), dooje binding
    di copy, ja nominal field type raahi chain (`b.inner.x`).
    Hover `ਬਿੰਦੂ.x: ਪੂਰਨ੩੨` dasda hai, definition field
    declaration te janda hai; struct-literal construction
    vich field naan (`ਬਿੰਦੂ { x: ੧ }`) te declaration site
    wala field/variant naan vi ohhi member resolve karda hai.
    Receiver type pata na lagge (unknown/scalar/reference/
    array type, unknown call, index receiver `a[0].x`), field
    struct vich na hove, ja iko struct naan do jagah declare
    hoya hove (ambiguous) — sab `null`. Do structan vich iko
    field naan hove taan receiver type hi sahi wala chunda hai.
  - Enum variant (`ਰੰਗ::ਲਾਲ`, payload wala `ਰੰਗ::ਹਰਾ(੧)`,
    generic `ਡੱਬਾ<ਪੂਰਨ੩੨>::ਭਰਿਆ(੧)` te bare
    `ਡੱਬਾ::ਖਾਲੀਰੂਪ`): enum declaration open document ja iko
    sibling file vich labhdi hai, hover `ਰੰਗ::ਲਾਲ` /
    `ਰੰਗ::ਹਰਾ(ਪੂਰਨ੩੨)` dasda hai. Unknown variant/enum,
    generic type-argument count mismatch, ja iko enum naan do
    sibling files vich — `null`. Built-in `ਨਤੀਜਾ`/`ਚੋਣਵਾਂ`
    variantan di koi source declaration nahi, oh `null` ne.
  - Qualified (`ਗਣਿਤ::ਜੋੜ(...)`, `ਗਣਿਤ::ਬਿੰਦੂ { ... }`,
    `ਗਣਿਤ::ਰੰਗ::ਲਾਲ`, generic `ਗਣਿਤ::ਪਛਾਣ<ਕਿਸਮ>(...)`):
    module open document da apna (`ਮੋਡੀਊਲ ਪਰਖ;` vich
    `ਪਰਖ::ਜੋੜ`) ja `ਵਰਤ` naal import kita hona chahida hai,
    te defining file usi directory di sibling honi chahidi
    hai jis vich `ਮੋਡੀਊਲ ਗਣਿਤ;` declare hoya hove. Function
    `ਜਨਤਕ` hona chahida hai (struct/enum layi visibility
    syntax nahi, import hi shart hai); private function,
    missing import/module/item, do sibling files vich iko
    module, ja qualifier jo module vi ho sakda hai te enum/
    local declaration vi (ambiguous) — sab `null`. Explicit
    type arguments declaration de type-parameter count naal
    match karne chahide ne. `ਬਾਹਰੀ ਕੰਮ ਗਣਿਤ::ਜੋੜ(...);`
    interface declaration defining file na hove taan vi
    jawab dindi hai. Qualifier utte hover/definition
    `ਮੋਡੀਊਲ ਗਣਿਤ;` declaration te janda hai.
  Cross-file member/qualified resolution slice 3 wala hi
  sibling scan vartdi hai (128 files / 1 MiB cap, traversal
  band, hover vich declaring file da naan). Bare struct/enum
  type sibling vich declare hoya hove taan ohde field/variant
  vi resolve hunde ne, par iko type naan do siblings vich
  ambiguous hai te `null` hai.
- Panjva version ban gaya hai (slice 5, v0.12-31; CI
  pending): member completion. `.` to baad (typed prefix
  samet) receiver di lexically pata lagdi struct type de
  field milda ne — slice 4 wali hi receiver inference
  (annotation, struct-literal/call-return, copy, field
  chain), field kind (5) te hover signature detail vich.
  `::` to baad enum de variant (kind 20, generic
  `ਡੱਬਾ<ਕਿਸਮ>::` te qualified `ਮੋਡੀਊਲ::ਚੋਣ::` samet,
  type-argument count check samet) ja apne/import kite
  sibling module de function/struct/enum item (apna module
  private samet, dooja module sirf public; defining file
  sibling na hove taan `ਬਾਹਰੀ` interface naan) milde ne.
  Prefix filter slice 2 wangu hai, `.`/`:` trigger
  characters advertise hunde ne, te unknown/ambiguous/
  private/missing-import, comment/literal andar da `.`/`::`
  ja ikalla `:` — sab khaali list, keywords kade nahi.
  Bare struct/enum type iko sibling file vich declare hoya
  hove taan ohde field/variant vi completion vich aunde ne,
  hover/definition wangu hi.
- Slice 2+3+4+5 diyaan haddan (claim nahi): subdirectory ja module
  import follow nahi hunda — sirf usi directory diyaan sibling
  files; ordinary (non-member) completion hale vi sirf open
  document layi hai, sibling naan ohde vich nahi aunde.
  Field receiver di type
  lexically pata na lagge taan hover/definition `null` hai
  (inferred type guess nahi hunda); ਮਿਲਾਨ arm vich variant/
  binding resolve nahi hunda; built-in `ਨਤੀਜਾ`/`ਚੋਣਵਾਂ`
  variant `null` ne. Sibling file je editor vich khulli
  hove taan ohda unsaved buffer nahi, disk wali copy parhi
  jandi hai. ਮਿਲਾਨ arm bindings locals vich nahi aunde. Jo
  document lex hi nahi hunda, ohde layi koi declaration nahi
  milda (hover/definition `null`, completion sirf keywords).
  String/char literal de andar hover/completion nahi; comment
  de andar wala naan galti naal match ho sakda hai. Slice 6 vich document symbols (flat outline: top-level
  declaration + struct field/enum variant `containerName`
  naal; locals/parameters outline vich nahi) te references
  (sirf usi open document vich, declaration usi document
  vich hove taan; member/qualified/cross-file target `null`,
  shadowed use bahar, `includeDeclaration` mannda hai) ban
  gaye ne. Rename hale nahi hai te advertise vi nahi hunda. Windows drive-letter URI
  (`file:///C:/...`) da daava nahi.
- Dependency faisla ho gaya: chhota haath-likhya JSON-RPC
  (`compiler/src/lsp.rs`), `compiler/Cargo.toml` vich zero
  dependency barkarar. Koi crate nahi laya gaya.
- Acceptance: `immutable.nirmal` wala case CI unit tests vich
  hai (`lsp::tests::diagnostics_for_immutable_source`: E103,
  Punjabi wajah, exact span; theek karke full `didChange` bhejo
  taan diagnostics khaali; clean file te vi khaali). Slice 2 de
  unit tests: `hover_function_returns_signature`,
  `definition_returns_declaration_location`,
  `completion_filters_by_prefix`,
  `hover_unknown_identifier_is_null` te
  `gurmukhi_position_hover_and_definition` (combining mark utte
  cursor, haath naal ginne UTF-16 positions). Slice 3 de unit
  tests (temp directories vich asli sibling files likh ke):
  `cross_file_definition_resolves_sibling_function`,
  `cross_file_hover_resolves_sibling_declaration`,
  `cross_file_local_declaration_shadows_sibling`,
  `cross_file_missing_or_unreadable_sibling_is_null`,
  `cross_file_does_not_escape_document_directory`,
  `cross_file_ambiguous_sibling_declarations_are_null`,
  `cross_file_caps_file_count_and_size` te
  `cross_file_member_position_still_null`. Slice 4 de unit
  tests: `field_hover_and_definition_from_param_and_local`,
  `field_unknown_or_ambiguous_is_null`,
  `variant_hover_and_definition`,
  `qualified_module_hover_and_definition`,
  `qualified_private_missing_or_ambiguous_is_null` te
  `cross_file_field_and_variant_resolution`. Slice 5 de unit
  tests (CI pending): `field_completion_from_receiver_type`,
  `field_completion_unknown_or_ambiguous_is_empty`,
  `variant_completion_after_colons` te
  `module_member_completion_public_only`. Asli editor
  session vich laal nishan hale verify nahi hoya — oh daava
  nahi hai, VS Code extension nu server launch karna sikhauna
  agla kadam hai.

## Ki NA karo

- Formatter/LSP nu natural-Punjabi layer naal na jodo — eh formal
  Gurmukhi source layi hai, teen-layer rule nahi todna.
- Pehle din to package manager/debugger/profiler na shuru karo;
  diagnostics → fmt → LSP-diagnostics hi queue hai.
- Speed da koi claim bina benchmark de nahi (STATUS rule).

## Agla chhota kadam (ik hi)

Poora format/code/migration plan: [DIAGNOSTICS.md](DIAGNOSTICS.md).

Diagnostics span: parser/check error vich line+column+source-line add
karo, fixtures de error cases (`immutable`, `condition`,
`missing-return`, `mixed-digits`, `stray-break`) te exact span test lao.
Eh ho gaya taan formatter te LSP dono da rasta khul janda hai.

### File replacement and server framing

For a changed file, fmt stages its result beside the destination and
checks the original bytes before renaming. Use ordinary writable files
in writable directories. Symlinks, Unix hard links and special mode bits
are refused for changed files. Mode bits are preserved. Replacement creates
a new inode and does not promise extended attributes, ACLs or concurrent
edit isolation. Use --check for read-only inspection. Each file commits
separately. The stdio server limits header lines to 8192 bytes and the
header block to 64 KiB including line endings.
