# crypto_chain — SHA-256 / HMAC / signature interface / Merkle / chain core

Milestone: NIR-LIB-07 foundation slice. The blueprint dependencies
of NIR-LIB-07 (NIR-LIB-06 and below) are **not yet met**; this slice
does not complete or claim the milestone. It exists so later
secure-networking work has standard, known-answer-tested building
blocks instead of invented cryptography (blueprint: "Never invent
cryptography").

## What is implemented

- **SHA-256** (FIPS 180-4) over a bounded 1024-byte caller input
  buffer. Verified against FIPS examples (empty, `abc`, the 56-byte
  example) and a 1000-byte multi-block vector.
- **HMAC-SHA-256** (RFC 2104), key up to 256 bytes, keys longer
  than the 64-byte block hashed first. Verified against RFC 4231
  cases 1, 2 and 6. Digest-vs-expected comparison is constant-time
  over 32 bytes.
- **Signature interface (identifiers only)**: algorithm ids
  0 none, 1 HMAC-SHA-256 (a symmetric MAC, *not* a signature),
  2 Ed25519 (reserved), 3/4/5 ML-DSA-44/65/87 (reserved,
  FIPS 204 post-quantum) with published public-key/signature
  sizes, so callers can be algorithm-agile. **No signature
  algorithm is implemented**; verify for ids 2–5 returns the
  explicit not-implemented status `-2`, never a fake pass. There
  is no post-quantum security claim of any kind.
- **Merkle tree**: up to 8 leaves (leaf = SHA-256 of caller
  input), odd level duplicates the last node, single-leaf root is
  the leaf, zero leaves is an explicit error.
- **Block/chain core**: up to 16 blocks;
  `hash = SHA-256(prev[32] || merkle_root[32] || height BE32 ||
  timestamp BE32 || nonce BE32)`; genesis prev is 32 zero bytes;
  validation recomputes every hash and prev-hash link and rejects
  tampered fields. No proof-of-work, consensus or networking.

## Limits (read before use)

- **Not audited. Do not protect real secrets with this code.**
  NIR-LIB-07 still requires a reviewed implementation or auditable
  licensed library, entropy, secret-lifetime/erasure, certificate
  and TLS work.
- Single instance, fixed buffers, no allocation, no hosted IO.
  Storage is `ਪੂਰਨ੩੨`; 32-bit words are computed in `ਕੁਦਰਤੀ੬੪`
  locals masked to 32 bits.
- No constant-time or side-channel claim for SHA-256/HMAC
  themselves (only the 32-byte tag comparison is constant-time),
  and no secret erasure: key/input buffers keep their contents
  until overwritten or `ਕ੍ਰਿਪਟੋਸਾਫ਼()` resets the counters.
- Spellings PROPOSED.

## Test

`crypto_chain_test.nirmal` exits 42 only if every known-answer
vector and negative case (invalid byte, capacity, wrong tag,
unknown/not-implemented algorithm, zero leaves, tampered block)
is exact.
