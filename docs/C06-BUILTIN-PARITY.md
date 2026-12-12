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
| Read | ਪੜ੍ਹੋ | yes | E93 (pehlan doc galat si, emitter vich hai hi nahi si) |
| Fma | ਫਮਾ | yes | E67 |
| ArgCount | ਦਲੀਲਗਿਣਤੀ | yes | |
| Arg | ਦਲੀਲ | yes | |
| FileRead | ਫਾਈਲਪੜ੍ਹੋ | yes | |
| Slice | ਟੁਕੜਾ | yes | E71, alias ਹਿੱਸਾ |
| Find | ਲੱਭੋ | yes | E71, alias ਖੋਜੋ |
| Starts | ਸ਼ੁਰੂ | yes | E71, alias ਸ਼ੁਰੂਆਤ |
| Ends | ਅੰਤ | yes | E71, alias ਅੰਤਵਿੱਚ |
| CharCount | ਅੱਖਰਗਿਣਤੀ | yes | E70 |
| FileWrite | ਫਾਈਲਲਿਖੋ | yes | E70 |
| FileAppend | ਫਾਈਲਜੋੜੋ | yes | E109 |
| Checked conversion | ਜਾਂਚਬਦਲੀ | yes | N1 E71 merged main |
| Min/Max | ਘੱਟੋਘੱਟ/ਵੱਧੋਵੱਧ | yes | E66 |
| Alloc/Free | ਯਾਦਵੰਡ/ਯਾਦਛੱਡੋ | **no** | E64 unmerged (other worker) |
| Quota alloc | ਹੱਦਵੰਡ | **no** | depends on alloc |
| Spawn/Join | ਧਾਗਾਚਲਾਓ/ਧਾਗਾਉਡੀਕੋ | yes | |
| Partition spawn | ਵੰਡਚਲਾਓ | **no** | other worker |
| Prefetch | ਅਗਾਊਂਲਿਆਓ | **no** | other worker |
| DMA transfer/complete | ਡੀਐਮਏਸੌਂਪੋ/ਡੀਐਮਏਮੁਕੰਮਲ | yes | E62 |
| Volatile read/write | ਅਸਥਿਰਪੜ੍ਹੋ/ਅਸਥਿਰਲਿਖੋ | **no** | other worker |
| Atomic load | ਪਰਮਾਣੂਪੜ੍ਹੋ | yes | storage cell + raw *T (E72) |
| Atomic store | ਪਰਮਾਣੂਲਿਖੋ | yes | E68 storage, E72 raw *ਬਦਲ T |
| Atomic add | ਪਰਮਾਣੂਵਧਾਓ | yes | storage cell + raw *ਬਦਲ T (E72) |
| Fence | ਅੜਿੱਕਾ | yes | E68, unsafe-gated |
| Register read | ਰਜਿਸਟਰਪੜ੍ਹੋ | **no** | E64 unmerged (other worker) |

Not in stage0 at all (verified 2026-12-12): abs, clamp, sign,
saturating add/sub, clz/popcount, byte-swap, rotate, sqrt,
floor/ceil/round/trunc, exp/log/pow, memcpy/memset/memmove,
trap/unreachable, assume. Int-to-int checked narrowing is also
rejected by stage0 `conversion_allowed`.

No remaining independent C06 builtin gap after E72.
Remaining no-parity rows above belong to other workers
(volatile, prefetch, partition, register, alloc/quota,
register/alloc).

Differential check (E91, 2026-12-12): compiler/selfhost/
differential.py stage0 vs emitter, cases 36, match 22,
both-reject 4, known-gap 10, mismatch 0. Known gaps:
alloc/register/partition/quota/hardware/sync (other
worker), float char type/literal (E64 other worker),
reborrow (C05), immutable accept (C04), mixed-digits
accept (C01). Bool materialization bug functions.nirmal
vich labhya ate fix kita (E91).
