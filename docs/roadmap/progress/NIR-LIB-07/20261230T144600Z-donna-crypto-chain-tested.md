# Progress event

- Blueprint: v1
- Milestone ID: NIR-LIB-07
- Event: TESTED
- UTC date/time: 2026-12-30T14:46:00Z
- Worker and role: Donna (Muse subagent, crypto/chain slice)
- Unique attempt/event ID: donna-crypto-chain-tested-20261230
- Prior/superseded/reopened event paths:
  20261230T144500Z-donna-crypto-chain-claim.md (same directory)
- Scope / acceptance slice: SHA-256, HMAC-SHA-256, signature
  interface (reserved Ed25519/ML-DSA ids, not implemented),
  Merkle root, block/chain validation. Foundation slice only;
  NIR-LIB-07 dependencies (NIR-LIB-06 and below) not met, TLS /
  entropy / secret-lifetime / reviewed-implementation criteria
  untouched. TESTED is not COMPLETE.
- Dependencies and evidence paths: lib/freestanding/crypto_chain.nirmal
  sha256 45d2fbe4226afc8b862f5f84ac24e9414b3e46b14c97cdda7702155e81a7a0fc,
  crypto_chain_test.nirmal
  sha256 5e847d0d73024a946e35d6f126e22eb645c3e8c0ea97444cf384f627d65b07d0
- Base SHA: 169f4ed6048ad1fd3a8e3bcf21f69768e57df573
- Tested exact SHA: branch donna/nir-lib-07-crypto-chain head
  (files byte-identical to the hashes above)
- Branch / PR: donna/nir-lib-07-crypto-chain, draft PR for owner
  review, do not merge
- Integrated main SHA (required for COMPLETE): n/a
- Test environment: Linux x86-64; stage0 = Rust compiler built
  from base SHA (cargo release, offline); pure = Nirmal-built
  gen2 kit from the #454+#452 integration line (same kit that
  proved PR439-449), restricted to Nirmal-built tools.
- Approval references: owner assignment 2026-12-30; no spend.

## Changes and evidence

| Criterion | Test and expected outcome | Actual result / exit status | Evidence |
|---|---|---|---|
| SHA-256 known answers | FIPS 180-4 empty/abc/56-byte + 1000-byte multi-block vectors in crypto_chain_test.nirmal | pass (part of exit 42) | stage0 -O0 and -O2, pure kit |
| HMAC known answers | RFC 4231 cases 1, 2, 6 (incl. >block-size key) | pass | same |
| Signature interface honesty | ML-DSA/Ed25519 verify returns -2 not-implemented; unknown id -1; sizes 1312/2420, 2592/4627 | pass | same |
| Merkle | 0 leaves error, 1 leaf root=leaf, 3-leaf root vs reference SHA-256 | pass | same |
| Chain validation | genesis+2 blocks valid, prev-hash linkage, tampered timestamp rejected, restore valid | pass | same |
| Negative bounds | byte 256/-1 rejected, input capacity 1024, OOB digest/block -1 | pass | same |

Commands (test file first, as in PR439-449 pure proof):
- stage0: `nirmal build crypto_chain_test.nirmal crypto_chain.nirmal
  --single-core -O0|-O2 -o prog && ./prog` -> exit 42 both.
- pure: `nirmal-self build crypto_chain_test.nirmal
  crypto_chain.nirmal --native --single-core -o prog && ./prog`
  -> exit 42, prog 53,417 bytes, compile ~0.42s.
- pure kit built from main alone: build fails with
  `native backend does not support this IR` (u64 arithmetic;
  fixed on the #452/#458 integration line, not yet on main).
  Recorded as a known gap, not hidden.
- `nirmal emit-obj crypto_chain.nirmal --single-core -O2`:
  one undefined symbol, `memcpy` (compiler-generated); not zero.

## Gate results

G1 (local tests): PASS for this slice. G2-G7: NOT APPLICABLE /
BLOCKED — milestone dependencies unmet, no TLS/entropy/review,
no release claim. Code is unaudited and must not protect real
secrets. No post-quantum implementation or claim: ML-DSA is a
reserved identifier with published sizes only.

Next action: owner review of the draft PR; independent reviewer
before any COMPLETE event; real signature/PQC work only through
the NIR-LIB-07 reviewed-implementation gate.
