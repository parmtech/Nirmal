# Progress event

- Blueprint: v1
- Milestone ID: NIR-LIB-07
- Event: IN_PROGRESS
- UTC date/time: 2026-12-30T14:45:00Z
- Worker and role: Donna (Muse subagent, crypto/chain slice)
- Unique attempt/event ID: donna-crypto-chain-20261230
- Prior/superseded/reopened event paths: none (first NIR-LIB-07 entry)
- Scope / acceptance slice: foundation only — SHA-256 (FIPS 180-4),
  HMAC-SHA-256 (RFC 2104), signature-algorithm interface with
  reserved Ed25519/ML-DSA identifiers (no implementation, no PQC
  claim), bounded Merkle tree and block/chain validation core.
- Dependencies and evidence paths: NIR-LIB-07 requires NIR-LIB-06,
  which is NOT met; this slice does not claim the milestone.
  Existing-work check: no SHA-256/HMAC/Merkle/blockchain code in
  lib/ on main, no open PR for it (open PRs #437-#466 checked
  2026-12-30); checksum16 (#443) is corruption detection only.
- Base SHA: 169f4ed6048ad1fd3a8e3bcf21f69768e57df573
- Tested exact SHA: see TESTED entry in this directory
- Branch / PR: donna/nir-lib-07-crypto-chain (draft, owner review)
- Integrated main SHA (required for COMPLETE): n/a
- Test environment: Linux x86-64, stage0 Rust compiler built from
  base SHA, pure Nirmal kit (integration gen2)
- Approval references: owner resumed Nirmal work 2026-12-30 and
  assigned this slice; no merge, no blueprint edit, no spend.

## Changes and evidence

New files only: lib/freestanding/crypto_chain.nirmal,
crypto_chain_test.nirmal, README-crypto-chain.md, and progress
entries. No compiler, blueprint, STATUS or CONFORMANCE change.
Standard published algorithms only; no invented cryptography.
