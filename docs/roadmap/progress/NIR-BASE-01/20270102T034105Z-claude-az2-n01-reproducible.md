# Progress event

- Blueprint: v1
- Milestone ID: NIR-BASE-01 (assignment N01)
- Event: TESTED
- UTC date/time: 2027-01-02
- Worker and role: Muse (implementation, A-Z continue slice N01-N05)
- Unique attempt/event ID: claude-az2-n01-reproducible
- Prior/superseded/reopened event paths: NIR-BASE-01 20270102T015406Z-claude-az-n01-reproducible.md (extended, not superseded)
- Scope / acceptance slice: two independent clean builds, offline rebuild, simultaneous test runs
- Dependencies and evidence paths: compiler/selfhost/seed-manifest.txt, .github/workflows/pure-kit.yml recipe
- Base SHA: d83e53fb0a52d374a5474bf538fa932e650f4f14 (PR #586 head at slice start; main d25ba46 unchanged)
- Tested exact SHA: working tree of this commit (code identical to tested tree; only progress entries added after)
- Branch / PR: muse/nirmal-platform-readiness / PR #586 draft, never merged by Muse
- Test environment: x86-64 Linux, pinned seed seed-20261231-48bd34b

## Changes and evidence

No compiler change in this slice. Two clean copies of the tree (no .git,
no prior bootstrap/results/seed) at different paths were built from the
pinned seed tarball. Seed asset SHA-256 verified against the manifest
(b386628a...588a8) and each seed tool digest verified before use; no
download was needed or made. Build B ran inside a network namespace
with only loopback up (external network unreachable, verified), with a
different TZ, umask 077 and SOURCE_DATE_EPOCH=0.

| Criterion | Test and expected outcome | Actual result / exit status | Evidence |
|---|---|---|---|
| Clean build A | workflow recipe + `bootstrap/nirmal-self ci seed results` | exit 0, library 82/82, bootstrap byte-identical, differential mismatch=0 | gen2 hashes below |
| Clean build B (offline) | same, in netns, different path/env | exit 0, library 82/82, differential mismatch=0 | gen2 hashes below |
| Reproducibility | cmp all four gen2 tools A vs B | all byte-identical, no differences to explain | sha256 below |
| Simultaneous runs | 4x http_server_test + 4x net_test in parallel | 8/8 exit exactly 42 | this entry |

gen2 SHA-256 (both builds): nirmal-self
2e8fb2129fe4f46f34b2e15f1008c609db4c3973db6fd63ff7a2a4c561338b1c,
nirmal-emitter efcfb2fe35dc981853352045592e69581db97b135988805984eb52bb519f56dd,
nirmal-native 1e736f30ad3087da8714d50392c6f0e1f5ca90bc1a7a7afa0439ddf3b7d0d2c8,
nirmal-link c97a1cb37dc2612feb34178eb60de30464e998e878ba26f373ac0337e234060c.

## Gate results

G1 PASS (locked seed, bootstrap fixed point, differential mismatch=0 in
both builds). G6 partial: reproducible artifacts proven for the four
tools on this host; debug/release parity modes and a second host remain
unverified. N01 stays IN PROGRESS, not VERIFIED.

## Review and next action

Independent review pending (Codex stage). Next: debug/release parity
evidence and a second-host rebuild when available.
