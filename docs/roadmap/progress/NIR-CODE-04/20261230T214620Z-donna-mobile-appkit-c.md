# Progress event

- Blueprint: v1
- Milestone ID: NIR-CODE-04 (mobile exploration slice; AArch64 codegen itself not claimed)
- Event: TESTED
- UTC date/time: 2026-12-30T21:46:20Z
- Worker and role: Donna subagent, Android priority C
- Unique attempt/event ID: donna-mobile-appkit-c-20261230
- Prior/superseded/reopened event paths: docs/roadmap/progress/NIR-CODE-04/20261230T144306Z-donna-mobile-47eef92c.md (extended, not superseded)
- Scope / acceptance slice: mobile libraries UI/input/storage/network/sensors abstraction + sample app logic, host-proven only
- Dependencies and evidence paths: mobile/README.md blockers (no SDK/NDK, no device, NIR-CODE-04 AArch64 backend pending)
- Base SHA: 91d1650
- Tested exact SHA: working tree on 91d1650 (files below, sha256 in PR body)
- Branch / PR: feat/mobile-appkit-c (draft PR, no merge)
- Integrated main SHA (required for COMPLETE): n/a — not COMPLETE
- Test environment (OS, hardware or emulator, compiler/toolchain versions): Linux x86-64 host, stage0 cargo release + pure self-hosted kit nirmal-self; no Android device/emulator
- Approval references (only when required): owner Android priority C instruction 2026-12-31 AEDT; no store publishing

## Changes and evidence

New allocation-free, integer-only Nirmal modules: `mobile/ui.nirmal`
(32-node widget table, hit test, focus), `mobile/input.nirmal`
(tap/long-press/swipe gestures, Android keycode mapping),
`mobile/storage.nirmal` (16-entry KV + checksum), `mobile/network.nirmal`
(connectivity + 16-deep offline queue, retry/backoff),
`mobile/sensors.nirmal` (monotonic samples, low-pass filter, tilt),
`mobile/appkit_test.nirmal`, `mobile/examples/notes_app.nirmal`
(integrated sample), README section. Rendering/sockets/TLS/persistence/
sensor hardware remain platform-shell duties.

| Criterion | Test and expected outcome | Actual result / exit status | Evidence |
|---|---|---|---|
| App-kit acceptance exact | stage0 build ui+input+storage+network+sensors+appkit_test --single-core -O0 and -O2, run | exit 42 both | host run 2026-12-30 |
| Sample app flow exact | stage0 build mobile+appkit+notes_app --single-core -O0 and -O2, run | exit 42 both | host run 2026-12-30 |
| Pure kit | nirmal-self build --single-core (appkit_test; notes_app), run | exit 42 both; 15175B / 16940B binaries | host run 2026-12-30 |
| Regression | stage0 mobile+mobile_test -O2, run | exit 42 | host run 2026-12-30 |
| Negative cases | dup id/kind, disabled hit fall-through, up-without-down, storage bounds, offline send, head-mismatch completion, 3-attempt failure, non-monotonic/bounded sensor reject — all asserted in appkit_test | pass (within exit 42) | mobile/appkit_test.nirmal |

## Gate results

G1-G7: host logic PASS; device/emulator/signing/store BLOCKED as in
mobile/README.md (no SDK/NDK, owner keystore, NIR-CODE-04 AArch64
backend pending). No Android-runs claim, no store publishing.

## Review and next action

Independent review of draft PR; then NIR-CODE-04 backend, SDK/NDK
re-verify + owner signing, emulator then physical ARM64 device test.
