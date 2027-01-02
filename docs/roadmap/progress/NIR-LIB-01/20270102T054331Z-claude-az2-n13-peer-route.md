# Progress event

- Blueprint: v1
- Milestone ID: NIR-LIB-01 (host milestone; A-Z tracking label N13 has no official NIR milestone yet - numbered extension proposal required, not invented here)
- Event: TESTED
- UTC date/time: 20270102T054331Z
- Worker and role: Muse (Donna), implementation worker; owner/Codex review pending, Muse never merges
- Unique attempt/event ID: az2-n13-peer-route-20270102T054331Z
- Prior/superseded/reopened event paths: earlier N13 foundation slice on muse/nirmal-platform-readiness (PR #586); this entry extends it, nothing superseded
- Scope / acceptance slice: N13 continuation slice of the A-Z assignment, pure allocation-free Nirmal logic only, existing tests preserved and extended
- Dependencies and evidence paths: lib/freestanding/peer_route.nirmal + peer_route_test.nirmal
- Base SHA: ce42361326a29f9ffda5199fb9f0f15db7c0fe0a (muse/nirmal-platform-readiness head, draft PR #586)
- Tested exact SHA: containing commit on muse/nirmal-n13-n22 (recorded in branch/PR report)
- Branch / PR: muse/nirmal-n13-n22 (sub-branch for integrator into PR #586; not pushed to PR #586 branch directly, never main)
- Integrated main SHA (required for COMPLETE): not integrated; not COMPLETE
- Test environment: x86-64 Linux VM, pure kit rebuilt from published seed (hashes verified against seed-manifest), no socket/device/hardware touched by this module
- Approval references: owner A-Z assignment file + explicit owner confirmation 2027-01-02 to apply/build/test/commit/push despite execution-risk notice (draft only, never merge, no publish/spend)

## Changes and evidence

Route handover counting (direct <-> authorized relay only; outage/recovery not counted), live-route query, revocation clears live route, metadata-disclosure level per path (direct=1, relay=3).
Library gate unchanged at 82 (existing test files extended, no test
removed, no threshold lowered).

| Criterion | Test and expected outcome | Actual result / exit status | Evidence |
|---|---|---|---|
| N13 continuation acceptance cases incl. negative/boundary | module test built with --single-core, run | exit 42 exact | individual build/run + pure-kit library gate |
| Full regression | bootstrap/nirmal-self ci seed results | see containing-commit report (library 82/82 required) | ci log in report |

## Gate results

G1 PASS only as recorded in the containing-commit report.
G2 PASS for pure-logic slice. G3 NOT APPLICABLE.
G4 PARTIAL: refusal/consent/revocation logic tested where applicable;
independent security review still BLOCKED.
G5 NOT APPLICABLE (no perf claim). G6 BLOCKED (no release).
G7 NOT APPLICABLE.

## Review and next action

Independent Codex/owner review of exact candidate SHA required.
Remaining: Real discovery transport, QR (N12), identity keys (N07), two peers on real networks BLOCKED. Overall A-Z status INCOMPLETE; this package
is IN PROGRESS, not VERIFIED, until its device/network/hardware
gates pass.
