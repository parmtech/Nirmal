# C12 Strings (ਲਿਖਤ)

ਲਿਖਤ is an immutable UTF-8 view `{ptr, i32 len}`: literals, ਪੜ੍ਹੋ(),
ਦਲੀਲ(i), ਫਾਈਲਪੜ੍ਹੋ(path). Existing: ਲੰਬਾਈ (bytes), ਬਾਈਟ(s, i)
(-1 out of range), ਲਿਖੋ(s), `==` / `!=` by content.

C12 additions (spellings PROPOSED, canonical + dialect alias; a
user-declared function of the same name wins). All zero-allocation,
freestanding (no libc/allocator symbols), and total — invalid input
gives an explicit empty/-1/false result, never a trap, a partial
codepoint, or silent garbage:

| Call | Result |
|---|---|
| `ਟੁਕੜਾ(s, start, len)` / `ਹਿੱਸਾ` | view slice; `""` if range invalid or either end is not a UTF-8 boundary |
| `ਲੱਭੋ(s, needle)` / `ਖੋਜੋ` | byte index of first match, `-1` if absent; empty needle = 0 |
| `ਸ਼ੁਰੂ(s, part)` / `ਸ਼ੁਰੂਆਤ` | prefix test (ਤਰਕ) |
| `ਅੰਤ(s, part)` / `ਅੰਤਵਿੱਚ` | suffix test (ਤਰਕ) |
| `ਅੱਖਰਗਿਣਤੀ(s)` / `ਅੱਖਰਾਂਦੀਗਿਣਤੀ` | codepoint count (not graphemes) |
| `a < b`, `<=`, `>`, `>=` | lexicographic byte order = codepoint order for valid UTF-8 |

Not yet: concatenation / owned mutable strings (needs an ownership +
allocator story for the result), grapheme clusters, case folding,
split/join, number formatting/parsing, and self-hosted-emitter parity
for the new builtins. ਲੱਭੋ is a naive scan; a memchr/SIMD first-byte
skip is the known next optimization.

Measured 2026-12-12 (shared/throttled CPU, min of 5, 200k iterations
of slice+find+char-count over a 224-byte window, -O2): Nirmal 0.324 s
/ 15,880 B binary, C (strstr) 0.291 s / 16,112 B, Rust (find+chars)
0.235 s / 3,667,696 B. No speed lead claimed; size lead is real.
