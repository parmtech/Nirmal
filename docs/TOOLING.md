# Nirmal tooling plan — formatter ਤੇ LSP

Status: **formatter slice 1 ban gaya hai** (`nirmal fmt [--check]`,
whitespace normalization: CRLF→LF, trailing whitespace, leading
tabs→4 spaces, blank-line collapse, final newline; idempotent,
comments/literals preserved). AST re-print formatter te LSP hale
nahi; VS Code syntax highlighting ban gaya hai (`editors/vscode/`).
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
3. **LSP basic `nirmal lsp`.** Sirf diagnostics pehla; hover/completion baad vich.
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
- Pehla version sirf eh: `initialize`, `didOpen`/`didChange`/`didClose`,
  `publishDiagnostics` (Punjabi message, sahi line/column span naal).
- Dooja version: hover (type dasse: ਪੂਰਨ੩੨/ਤਰਕ/ਲਿਖਤ), go-to-definition
  (ik file de andar), document symbols (ਕੰਮ list).
- Completion sab to baad; modules/ownership freeze hon to pehla
  completion da vaada na karo.
- Dependency faisla gate: hun `compiler/Cargo.toml` vich zero dependency hai.
  LSP layi ya taan chhota haath-likhya JSON-RPC rakho, ya ik reviewed crate
  lao te `Cargo.lock` vich pin karo — faisla likh ke, chup-chaap nahi.
- Acceptance: editor vich `immutable.nirmal` kholo taan ਰੱਖ dobara
  assign karan wali line te laal nishan + Punjabi wajah; theek karo taan
  nishan aap ghayab. Test: LSP nu script naal didOpen bhej ke
  diagnostics da exact jawab check karo (CI vich, editor bina).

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
