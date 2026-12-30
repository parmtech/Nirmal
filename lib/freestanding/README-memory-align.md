# Memory + alignment helpers (NIR-LIB-01)

Allocation-free, stateless `ਪੂਰਨ੬੪` address/size helpers in
`memory_align.nirmal` (module `ਯਾਦਸੰਰੇਖਣ`, spellings PROPOSED)
for kernel/allocator layout code. No globals, no allocation, no
hosted IO: zero static memory, O(1) per call except
`ਅਗਲਾਦੋਘਾਤ`/`ਸੰਰੇਖਣਘਾਤ` (at most 62 loop steps).

Alignment must be a positive power of two and addresses/sizes
must be `>= 0`; invalid input or overflow returns `-1`/`ਝੂਠ`
explicitly, never a trap or wrap.

| Helper | Meaning |
|---|---|
| `ਸੰਰੇਖਣਠੀਕ(align)` | alignment is a positive power of two |
| `ਸੰਰੇਖਿਤ(addr, align)` | address already aligned |
| `ਉੱਪਰਸੰਰੇਖਣ(addr, align)` | align up, `-1` on overflow |
| `ਹੇਠਾਂਸੰਰੇਖਣ(addr, align)` | align down |
| `ਸੰਰੇਖਣਪੈਡ(addr, align)` | padding bytes to align up |
| `ਆਕਾਰਸੰਰੇਖਣ(size, align)` | size rounded up (allocation sizing) |
| `ਸੀਮਾਠੀਕ(size, offset, length)` | overflow-safe range check |
| `ਪੰਨਾਉੱਪਰ` / `ਪੰਨਾਹੇਠਾਂ` / `ਪੰਨਾਗਿਣਤੀ` | 4096-byte page helpers |
| `ਅਗਲਾਦੋਘਾਤ(n)` | smallest power of two `>= n` (`-1` if `n > 2^62`) |
| `ਸੰਰੇਖਣਘਾਤ(align)` | alignment exponent (4096 → 12) |

Example: `ਉੱਪਰਸੰਰੇਖਣ(4097, 4096)` returns 8192;
`ਉੱਪਰਸੰਰੇਖਣ(13, 3)` returns -1.

Test: `memory_align_test.nirmal` exits 42 only if boundary,
invalid and overflow cases are exact. Compile with the repo
compiler the same way as `percpu_test.nirmal`. Not yet
compiler-verified in the authoring environment (see the
NIR-LIB-01 progress entry); no speed claim without numbers.
