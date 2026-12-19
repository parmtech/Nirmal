# Nirmal tooling plan — formatter ਤੇ LSP

Status: **formatter slice 1+2+3 te LSP slice 1+2+3 ban gaye ne.**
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
normalization only, panic kade nahi. Full AST re-print,
line joining/splitting/wrapping te continuation-line
alignment hale nahi ne; statement layout author da hi
rehnda hai.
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
oh naan declare na hoya hove. Capabilities vich sirf ehna implemented
cheezan da hi advertise hunda hai. AST re-print formatter hale nahi;
VS Code syntax highlighting ban gaya hai (`editors/vscode/`),
par extension hale LSP server launch nahi karda.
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
2. **Formatter `nirmal fmt`.** Slice 1+2+3 ban gaye (whitespace,
   brace re-indentation, token-aware spacing); poora AST
   re-print hale agla kadam hai, haath naal regex nahi.
3. **LSP basic `nirmal lsp` — slice 1+2+3 ban gaye** (diagnostics, phir hover/definition/completion ik document layi, phir hover/definition sibling files layi).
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
- Slice 2+3 diyaan haddan (claim nahi): subdirectory ja module
  import follow nahi hunda — sirf usi directory diyaan sibling
  files; field (`.` to baad), enum variant ja qualified naan
  (`::` to baad) hale vi resolve nahi hunde — hover/definition
  `null`, completion khaali. Sibling file je editor vich khulli
  hove taan ohda unsaved buffer nahi, disk wali copy parhi
  jandi hai. ਮਿਲਾਨ arm bindings locals vich nahi aunde. Jo
  document lex hi nahi hunda, ohde layi koi declaration nahi
  milda (hover/definition `null`, completion sirf keywords).
  String/char literal de andar hover/completion nahi; comment
  de andar wala naan galti naal match ho sakda hai. Document
  symbols (ਕੰਮ list), references te rename hale nahi ne te
  advertise vi nahi hunde. Windows drive-letter URI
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
  `cross_file_member_position_still_null`. Asli editor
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
