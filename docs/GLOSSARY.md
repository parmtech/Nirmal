# Nirmal glossary — ਕਿਹੜਾ ਸ਼ਬਦ ਪੰਜਾਬੀ, ਕਿਹੜਾ technical

Rule: jo shabd Punjabi banda roz bolda hai, oh Punjabi rakho. Jo technical
term duniya bhar vich ikko hai (LLVM, DMA, IRQ, ABI), oh ohi rakho —
zabardasti Punjabi naam banan naal samajh ghatdi hai, vadhti nahi.
Nava keyword freeze karan to pehla native-speaker review lazmi hai;
alias dialect layi hai, canonical ikko rehnda hai.

## Formal keyword (canonical → matlab)

| Canonical | Alias | Matlab (English) |
| --- | --- | --- |
| ਕੰਮ | — | function |
| ਰੱਖ | — | immutable binding (let) |
| ਬਦਲ | — | mutable binding / mutable borrow |
| ਵਾਪਸ | — | return |
| ਜੇ / ਨਹੀਂਤਾਂ | — | if / else |
| ਜਦਤੱਕ | — | while |
| ਰੋਕ / ਜਾਰੀ | — | break / continue |
| ਸੱਚ / ਝੂਠ | — | true / false |
| ਮੁੱਖ | — | main entry |
| ਪੂਰਨ੮/੧੬/੩੨/੬੪ | ਪੂਰਨ8/16/32/64 | signed integer widths |
| ਕੁਦਰਤੀ੮/੧੬/੩੨/੬੪ | — | unsigned integer widths |
| ਪੂਰਨਆਕਾਰ / ਕੁਦਰਤੀਆਕਾਰ | — | isize / usize |
| ਦਸ਼ਮਲਵ੩੨/੬੪ | — | float32 / float64 |
| ਤਰਕ | — | bool |
| ਲਿਖਤ | — | text (UTF-8, immutable) |
| ਅੱਖਰ | — | Unicode scalar (char) |
| ਖਾਲੀ | — | unit / void |
| ਬਣਤਰ | ਢਾਂਚਾ | struct |
| ਚੋਣ | ਚੁਣਾਅ | enum |
| ਮਿਲਾਨ | ਚੁਣੋ | match (exhaustive) |
| ਨਤੀਜਾ | — | Result<T,E> |
| ਚੋਣਵਾਂ | — | Option<T> |
| ਮੋਡੀਊਲ / ਵਰਤ / ਜਨਤਕ | ਇਕਾਈ / ਲਿਆਓ / ਸਾਂਝਾ | module / use / pub |
| ਅਸੁਰੱਖਿਅਤ | — | unsafe |
| ਖਾਲੀਪਤਾ | — | null pointer value |
| ਜਾਂਚਬਦਲੀ | ਪਰਖਬਦਲੀ | checked conversion (spelling proposed) |
| ਅਸਥਿਰਪੜ੍ਹੋ/ਲਿਖੋ | — | volatile read/write (MMIO) |
| ਪਰਮਾਣੂਪੜ੍ਹੋ/ਲਿਖੋ | — | atomic read/write |
| ਅੜਿੱਕਾ | — | fence/barrier |
| ਕੰਮਪਤਾ | — | function pointer |
| ਲੰਬਾਈ / ਬਾਈਟ | — | byte length / byte access |
| ਪੜ੍ਹੋ / ਲਿਖੋ | — | input line / output |
| ਗ਼ਲਤੀ / ਸੁਝਾਅ | — | error / suggestion (diagnostics) |
| ਫਮਾ | ਗੁਣਾਜੋੜ | fused multiply-add (float intrinsic) |
| ਦਲੀਲਗਿਣਤੀ / ਦਲੀਲ | — | argv count / argv |
| ਫਾਈਲਪੜ੍ਹੋ / ਫਾਈਲਲਿਖੋ | ਫਾਈਲਪੜ੍ਹ / ਫਾਈਲਲਿਖ | whole-file read / atomic whole-file write (-1 = failure) |
| ਫਾਈਲਜੋੜੋ | ਫਾਈਲਜੋੜ | file append, not atomic (PROPOSED, -1 = failure) |
| ਘੱਟੋਘੱਟ / ਵੱਧੋਵੱਧ | ਛੋਟਾ / ਵੱਡਾ | min / max (branchless intrinsic) |

## Technical term jiven hai tiven (Punjabi naam nahi banana)

LLVM, IR, ABI, DMA, IRQ, MMIO, SMP, IPI, TLB, W^X, ELF, QEMU, LSP,
formatter, compiler, kernel, scheduler, borrow checker, conformance.
Ehna di vyakhya Punjabi vich karo, naam na badlo — bahar wala banda
documentation labh sakda hai, te galatfahmi nahi hundi.

## Dialect rule

- Canonical ikko hai; alias har boli/register layi vadha sakde ho
  (ਢਾਂਚਾ, ਚੁਣਾਅ, ਇਕਾਈ wangu), par matlab ikko canonical ID naal judda hai.
- User di boli nu galat na aakho. Anjaan shabad aave taan guess nahi —
  "ਤੁਹਾਡਾ ਮਤਲਬ ਇਹ ਸੀ?" clarification.
- Nava alias = conformance case + example sentence. Bina test de alias nahi.
- Formal source Gurmukhi hai; Shahmukhi/Roman natural layer vich hai,
  formal grammar vich nahi (do script = do guna test bojh).
