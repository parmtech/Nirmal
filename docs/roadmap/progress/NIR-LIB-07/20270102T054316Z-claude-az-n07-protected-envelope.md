# Progress event

- Milestone ID: NIR-LIB-07 (A-Z N07 continuation)
- Unique attempt/event ID: az-n07-protected-envelope-20270102T054316Z
- Prior/superseded/reopened event paths: docs/roadmap/progress/NIR-LIB-07/20270102T020438Z-claude-az-n07-replay-guard.md (not superseded; this fills its named gaps)
- Scope / acceptance slice: protected-record envelope gate with pinned peer identity (constant-time 16 B fingerprint compare), key-custody state (locked default, generation-checked unlock, terminal destroy), strictly increasing sequence, 32-entry nonce-reuse registry, exact tag length and bounded AAD/ciphertext, expiry and terminal revocation; distinct rejection codes, rejection burns neither sequence nor nonce. Entropy sanity gate over caller-supplied OS entropy (length/diversity only, not a source). No invented cryptography: caller authenticates with a standard AEAD/signature and OS key protection first
- Dependencies and evidence paths: lib/net/protected_envelope.nirmal, lib/net/protected_envelope_test.nirmal
- Blueprint: v1
- Event: TESTED
- UTC date/time: 20270102T054316Z
- Worker and role: Muse (Donna), implementation worker; owner/Codex review pending, Muse never merges
- Base SHA: ce42361326a29f9ffda5199fb9f0f15db7c0fe0a (branch muse/nirmal-platform-readiness, draft PR #586)
- Tested exact SHA: containing commit on muse/nirmal-n06-n08 (recorded in report; integrator merges into PR #586 branch)
- Branch / PR: muse/nirmal-n06-n08 / draft PR #586 (via integrator)
- Integrated main SHA (required for COMPLETE): not integrated; not COMPLETE
- Test environment: x86-64 Linux VM, pure kit rebuilt from published seed (digests verified)
- Approval references: owner A-Z assignment + explicit 2027-01-02 confirmation to apply/build/test/commit/push cloned Nirmal code

## Changes and evidence

Library gate deliberately raised 82 -> 84 together with N06
(manifest + validator + driver + workflow).

| Criterion | Test and expected outcome | Actual result / exit status | Evidence |
|---|---|---|---|
| unknown/revoked/expired/wrong-generation/identity-mismatch rejected with distinct codes | protected_envelope_test | exit 42 | pure-kit library gate PASS42 |
| replay sequence, nonce reuse, bad version/tag/shape rejected, nothing burned | same | exit 42 | pure-kit library gate |
| custody locked blocks, unlock restores, destroy terminal, re-pin after revoke refused | same | exit 42 | pure-kit library gate |
| entropy gate: short/constant fail, varied 32 B pass | same | exit 42 | pure-kit library gate |
| whole gate | bootstrap ci | library 84/84, differential mismatch=0, rc 0 | ci log |

## Gate results

G1 PASS (pure-kit ci 84/84). G4 PARTIAL/BLOCKED: no independent
security review, no OS key-store/entropy binding, no live TLS
interop or standard test-vector run in this slice. G2 PASS for
bounded slice. G3/G5/G7 NOT APPLICABLE. G6 BLOCKED.

## Review and next action

N07 IN PROGRESS/BLOCKED on independent security review and OS
key custody binding; not VERIFIED. Overall A-Z INCOMPLETE.
