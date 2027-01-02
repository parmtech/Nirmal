# Progress event

- Blueprint: v1
- Milestone ID: NIR-LIB-01 (host milestone; A-Z tracking label N17 has no official NIR milestone yet - numbered extension proposal required, not invented here)
- Event: TESTED
- UTC date/time: 20270102T110123Z
- Worker and role: Muse (Donna), worker 3 comms/media/realtime; owner/Codex review pending, Muse never merges
- Unique attempt/event ID: w3-n17-realtime-session-20270102T110123Z
- Prior/superseded/reopened event paths: earlier N17 foundation + continuation slices on muse/nirmal-platform-readiness (PR #586, head 3e6ed760831288d9e6f6e604b25c0263a60eea67); this entry extends them, nothing superseded
- Scope / acceptance slice: N17 next-gap slice of the A-Z assignment, pure allocation-free Nirmal logic only, existing tests preserved and extended
- Dependencies and evidence paths: lib/freestanding/realtime_session.nirmal + realtime_session_test.nirmal
- Base SHA: 3e6ed760831288d9e6f6e604b25c0263a60eea67 (muse/nirmal-platform-readiness head, draft PR #586)
- Tested exact SHA: containing commit on muse/nirmal-w3-comms-media (recorded in branch/PR report)
- Branch / PR: muse/nirmal-w3-comms-media (sub-branch for integrator into PR #586; not pushed to PR #586 branch directly, never main)
- Integrated main SHA (required for COMPLETE): not integrated; not COMPLETE
- Test environment: x86-64 Linux VM, pure kit seed hashes verified against seed-manifest, no socket/device/hardware touched by this module
- Approval references: owner A-Z assignment file + explicit owner confirmation 2027-01-02 to apply/build/test/commit/push despite execution-risk notice (draft only, never merge, no publish/spend)

## Changes and evidence

Mute/camera toggles only while active, busy as distinct end reason (hang-up/busy/ring-timeout/reconnect-deadline), packet loss percent from played/lost counters, stream stats reset on new stream.
Library gate unchanged (existing test files extended, no test
removed, no threshold lowered).

| Criterion | Test and expected outcome | Actual result / exit status | Evidence |
|---|---|---|---|
| N17 next-gap acceptance cases incl. negative/boundary | module test built with --single-core, run | exit 42 exact | individual build/run + pure-kit library gate |
| Full regression | pure-kit ci on exact tree | see containing-commit report (library 84/84 required) | ci log in report |

## Gate results

G1 PASS only as recorded in the containing-commit report.
G2 PASS for pure-logic slice. G3 NOT APPLICABLE.
G4 PARTIAL: refusal/consent/revocation logic tested where applicable;
independent security review still BLOCKED.
G5 NOT APPLICABLE (no perf claim). G6 BLOCKED (no release).
G7 NOT APPLICABLE.

## Review and next action

Independent Codex/owner review of exact candidate SHA required.
Remaining: real devices/networks/hardware, authenticated transport
and soak proof BLOCKED. Overall A-Z status INCOMPLETE; this package
is IN PROGRESS, not VERIFIED, until its device/network/hardware
gates pass.
