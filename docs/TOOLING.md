# Nirmal tooling plan — formatter ਤੇ LSP

Status: **formatter slice 1+2 te LSP slice 1 ban gaye ne.**
Formatter (`nirmal fmt [--check]`): slice 1 whitespace
normalization (CRLF→LF, trailing whitespace, leading
tabs→4 spaces, blank-line collapse, final newline) +
slice 2 brace-depth re-indentation (4 spaces/level, line
starting with `}` dedents first; braces inside string
literals, char literals including `'\u{...}'`, `//` line
comments and `/* ... */` block comments do not change
depth; lines beginning inside a block comment are left
as-is; blank lines and literal/comment contents
preserved; idempotent). Fail-safe: unbalanced braces
(negative depth or non-zero final depth), an unterminated
string/char literal or an unterminated block comment
means no partial re-indentation — slice-1 normalization
only, never a panic. Continuation-line alignment and
token spacing hale nahi ne.
LSP (`nirmal lsp`, stdio JSON-RPC, haath-likhya,
zero dependency): sirf diagnostics — `initialize`/`initialized`,
`shutdown`/`exit`, full-sync `didOpen`/`didChange`/`didClose` →
`publishDiagnostics` (Punjabi message, stable code, sahi span).
Hover/completion/go-to-definition hale nahi ne te capabilities
vich advertise vi nahi hunde. AST re-print formatter hale nahi;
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
2. **Formatter `nirmal fmt`.** AST to dobara print karo, haath naal regex nahi.
3. **LSP basic `nirmal lsp` — slice 1 ban gaya** (diagnostics only). Hover/completion baad vich, hale claim nahi.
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
- Dooja version (hale nahi, claim nahi): hover (type dasse:
  ਪੂਰਨ੩੨/ਤਰਕ/ਲਿਖਤ), go-to-definition (ik file de andar),
  document symbols (ਕੰਮ list).
- Completion sab to baad; modules/ownership freeze hon to pehla
  completion da vaada na karo.
- Dependency faisla ho gaya: chhota haath-likhya JSON-RPC
  (`compiler/src/lsp.rs`), `compiler/Cargo.toml` vich zero
  dependency barkarar. Koi crate nahi laya gaya.
- Acceptance: `immutable.nirmal` wala case CI unit tests vich
  hai (`lsp::tests::diagnostics_for_immutable_source`: E103,
  Punjabi wajah, exact span; theek karke full `didChange` bhejo
  taan diagnostics khaali; clean file te vi khaali). Asli editor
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
