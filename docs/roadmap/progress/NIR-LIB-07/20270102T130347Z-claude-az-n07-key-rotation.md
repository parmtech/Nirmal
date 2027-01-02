# Progress event

- Milestone ID: NIR-LIB-07 (A-Z N07 continuation)
- Unique attempt/event ID: az-n07-key-rotation-20270102T130347Z
- Prior/superseded/reopened event paths: docs/roadmap/progress/NIR-LIB-07/20270102T054316Z-claude-az-n07-protected-envelope.md (not superseded; this fills its key-lifecycle gap)
- Scope / acceptance slice: key rotation for a pinned peer: caller presents current generation, new generation and expiry must both move forward, custody re-locks until unlock with the new generation, old generation rejected, sequence/nonce/accepted/fingerprint state preserved so rotation cannot reset replay protection; revoked or destroyed peers cannot rotate; refusals change nothing. Aggregate per-code rejection counters and rotation count for privacy-preserving failure reporting (no peer id or fingerprint in counters). No invented cryptography; independent security review and OS key-store binding remain BLOCKED
- Dependencies and evidence paths: lib/net/protected_envelope.nirmal, lib/net/protected_envelope_test.nirmal
- Blueprint: v1
- Event: TESTED
- UTC date/time: 20270102T130347Z
- Worker and role: Muse (Donna), implementation worker; owner/Codex review pending, Muse never merges
- Base SHA: fba331501e06a2e14e4a025355baf703aa7843e1 (branch muse/nirmal-platform-readiness, draft PR #586)
- Tested exact SHA: containing commit on muse/nirmal-n06-n08-20270102 (recorded in report; integrator merges into PR #586 branch)
- Branch / PR: muse/nirmal-n06-n08-20270102 / draft PR #586 (via integrator)
- Integrated main SHA (required for COMPLETE): not integrated; not COMPLETE
- Test environment: x86-64 Linux VM, pure kit rebuilt from published seed (digests verified against seed-manifest)
- Approval references: owner A-Z assignment + explicit 2027-01-02 23:54 AEDT confirmation (push karo, main vich na karo, saare test complete karo)

## Changes and evidence

| Criterion | Test and expected outcome | Actual result / exit status | Evidence |
|---|---|---|---|
| wrong old generation / non-forward generation or expiry / revoked rotation refused, no change | protected_envelope_test | exit 42 | direct build/run + library gate |
| rotation re-locks custody; old generation code 5, locked code 9, unlock new generation only | same | exit 42 | direct build/run + library gate |
| replay sequence and nonce reuse still rejected after rotation; next envelope accepted past old expiry | same | exit 42 | direct build/run + library gate |
| aggregate rejection counters exact per code 1..9 | same | exit 42 | direct build/run + library gate |
| whole gate | bootstrap ci | library 84/84, differential mismatch=0, rc 0 | ci log |

## Gate results

G1 PASS (pure-kit ci 84/84). G4 PARTIAL/BLOCKED: no independent
security review, no OS key-store/entropy binding, no live TLS
interop or standard test-vector run in this slice. G2 PASS for
bounded slice. G3/G5/G7 NOT APPLICABLE. G6 BLOCKED.

## Review and next action

N07 IN PROGRESS/BLOCKED on independent security review and OS
key custody binding; not VERIFIED. Overall A-Z INCOMPLETE.
