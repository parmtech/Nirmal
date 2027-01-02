# Progress event

- Blueprint: v1
- Milestone ID: NIR-LIB-07 (A-Z N07)
- Event: TESTED
- UTC date/time: 20270102T020438Z
- Worker and role: Muse (Donna), implementation worker; owner/Codex review pending, Muse never merges
- Unique attempt/event ID: az-n07-replay-guard-20270102T020438Z
- Prior/superseded/reopened event paths: none for this slice
- Scope / acceptance slice: N07 slice: anti-replay sliding window (64 sequences/peer), key lifecycle add/rotate/revoke, expiry, constant-time tag comparison helper. No invented cryptography: caller authenticates with a standard AEAD/signature first; the guard only decides acceptance. Independent security review still required and BLOCKED on a reviewer
- Dependencies and evidence paths: lib/net/replay_guard.nirmal, lib/net/replay_guard_test.nirmal
- Base SHA: 5a559549a8806e504d64f299eaf77fd22ec45b0c (branch muse/nirmal-platform-readiness, PR #586 draft)
- Tested exact SHA: containing commit on muse/nirmal-platform-readiness (recorded in PR)
- Branch / PR: muse/nirmal-platform-readiness / draft PR #586
- Integrated main SHA (required for COMPLETE): not integrated; not COMPLETE
- Test environment: x86-64 Linux VM, pure kit rebuilt from published seed
- Approval references: owner A-Z assignment + explicit go-ahead to build/test cloned code

## Changes and evidence

Gate deliberately raised 70 -> 72 library tests together with N06
(manifest + validator + driver + workflow).

| Criterion | Test and expected outcome | Actual result / exit status | Evidence |
|---|---|---|---|
| replay (4) / too-old (5) rejected, out-of-order once, rejected records never burn sequence | replay_guard_test | exit 42 | pure-kit library gate PASS42 |
| rotate newer generation only, old generation (6), revoke terminal (2), expiry (3), unknown peer (1), bad sequence (7) | same | exit 42 | pure-kit library gate |
| constant-time tag compare equal/unequal/length/empty; peer independence | same | exit 42 | pure-kit library gate |
| whole gate | bootstrap ci | library 72/72, differential mismatch=0, rc 0 | ci log |

## Gate results

G1 PASS (pure-kit ci 72/72). G4 PARTIAL/BLOCKED: no independent
security review, no OS key protection/secure entropy binding, no TLS
server/client-cert/PSK, no CRL/OCSP revocation, no live interop.
G2 PASS for bounded slice. G3/G5/G7 NOT APPLICABLE. G6 BLOCKED.

## Review and next action

Not VERIFIED for N07 overall (review + platform key custody open).
Independent Codex/owner review required. Overall A-Z INCOMPLETE.
