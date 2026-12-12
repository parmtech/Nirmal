# C06 builtin/intrinsic parity list (stage0 vs selfhost emitter)

Source: `compiler/src/check.rs` (`builtin()`, `minmax()`, `is_*`,
`hardware()`, `atomic_order()`, `is_checked_conversion()`) compared
against `compiler/selfhost/emitter.nirmal`, 2026-12-12. Update this
list each C06 slice instead of re-grepping.

| Stage0 intrinsic | Canonical | Emitter | Note |
|---|---|---|---|
| Byte | ਬਾਈਟ | yes | |
| Length | ਲੰਬਾਈ | yes | |
| Write | ਲਿਖੋ | yes | |
| Read | ਪੜ੍ਹੋ | yes | |
| Fma | ਫਮਾ | yes | E67 |
| ArgCount | ਦਲੀਲਗਿਣਤੀ | yes | |
| Arg | ਦਲੀਲ | yes | |
| FileRead | ਫਾਈਲਪੜ੍ਹੋ | yes | |
| Slice | ਟੁਕੜਾ | **no** | C12 strings, emitter gap |
| Find | ਲੱਭੋ | partial | name occurs; verify alias ਖੋਜੋ |
| Starts | ਸ਼ੁਰੂ | partial | verify alias ਸ਼ੁਰੂਆਤ |
| Ends | ਅੰਤ | partial | verify alias ਅੰਤਵਿੱਚ |
| CharCount | ਅੱਖਰਗਿਣਤੀ | **no** | C12 strings, emitter gap |
| FileWrite | ਫਾਈਲਲਿਖੋ | **no** | C14 file IO, emitter gap |
| Checked conversion | ਜਾਂਚਬਦਲੀ | **no** | E64 unmerged (other worker) |
| Min/Max | ਘੱਟੋਘੱਟ/ਵੱਧੋਵੱਧ | yes | E66 |
| Alloc/Free | ਯਾਦਵੰਡ/ਯਾਦਛੱਡੋ | **no** | E64 unmerged (other worker) |
| Quota alloc | ਹੱਦਵੰਡ | **no** | depends on alloc |
| Spawn/Join | ਧਾਗਾਚਲਾਓ/ਧਾਗਾਉਡੀਕੋ | yes | |
| Partition spawn | ਵੰਡਚਲਾਓ | **no** | other worker |
| Prefetch | ਅਗਾਊਂਲਿਆਓ | **no** | other worker |
| DMA transfer/complete | ਡੀਐਮਏਸੌਂਪੋ/ਡੀਐਮਏਮੁਕੰਮਲ | yes | E62 |
| Volatile read/write | ਅਸਥਿਰਪੜ੍ਹੋ/ਅਸਥਿਰਲਿਖੋ | **no** | other worker |
| Atomic load | ਪਰਮਾਣੂਪੜ੍ਹੋ | yes | storage cell only |
| Atomic store | ਪਰਮਾਣੂਲਿਖੋ | yes | E68, storage cell only |
| Atomic add | ਪਰਮਾਣੂਵਧਾਓ | yes | storage cell only |
| Fence | ਅੜਿੱਕਾ | yes | E68, unsafe-gated |
| Register read | ਰਜਿਸਟਰਪੜ੍ਹੋ | **no** | E64 unmerged (other worker) |

Not in stage0 at all (verified 2026-12-12): abs, clamp, sign,
saturating add/sub, clz/popcount, byte-swap, rotate, sqrt,
floor/ceil/round/trunc, exp/log/pow, memcpy/memset/memmove,
trap/unreachable, assume. Int-to-int checked narrowing is also
rejected by stage0 `conversion_allowed`.

Remaining independent C06 gaps after E68: ਟੁਕੜਾ slice,
ਅੱਖਰਗਿਣਤੀ char count, ਫਾਈਲਲਿਖੋ file write, atomic raw-pointer
operand form, string builtin alias verification.
