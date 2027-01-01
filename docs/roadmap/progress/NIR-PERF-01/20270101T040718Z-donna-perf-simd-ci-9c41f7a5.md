# Progress event

- Blueprint: v1
- Milestone ID: NIR-PERF-01
- Event: TESTED
- UTC date/time: 2027-01-01T04:07:18Z
- Worker and role: Donna (Muse subagent), speed compiler slice
- Unique attempt/event ID: 9c41f7a5
- Scope: CI rebench of the SIMD/two-target-if-conversion/lean
  codegen commit d4ee811 (previous entry 9c41f7a4) on draft
  PR #573. INCOMPLETE overall: branch and divmod remain
  behind safety-matched peers; array and call are now best
  safety-matched in their tables. No superiority claim.
- Base SHA: d4ee811f94e319447c4a433fbcb799d1a62dd561.
  Draft only; no merge/publish/spend.

## CI rebench (perf-ab run 53085610219, comment 8272638384;
## pure-kit run 53085610204, success)

15 interleaved rotated rounds, runtime bounds, oracle exits
checked. This runner was slower overall than the 6cce094 run
(e.g. branch B/zig-safe 9.499 vs 6.292 ms), so ratios against
same-run peers govern, not absolute deltas. Nirmal median ms
with best safety-matched peer:

| workload | Nirmal A / B | keep | best safety peer |
|---|---:|---|---:|
| branch | 12.831 / 13.180 | A | B/zig-safe 9.499 |
| array | 10.835 / 2.081 | B | B/nirmal 2.081 |
| divmod | 27.791 / 33.098 | A | A/rust-checked 14.844 |
| call | 0.181 / 19.969 | A | A/nirmal 0.181 |

Verdicts (keep-best only):
- array B SIMD: KEEP. 2.081 ms is best safety-matched,
  ahead of B/zig-safe 2.228 and B/rust-checked 2.653 in the
  same run (was 1.71x behind zig-safe at 6cce094). Still
  behind unsafe B/zig-fast 0.373; no claim beyond
  safety-matched.
- call A: KEEP, best overall and safety-matched (0.181).
- branch: two-target if-conversion fires and branch A beats
  A/zig-safe (12.831 vs 14.172), but keep flips to A and
  B/nirmal 13.180 remains 1.39x behind B/zig-safe 9.499.
  Not a keep-best win yet; code kept because both arms
  improved locally and A is ahead of its safety peer, but
  branch remains INCOMPLETE against zig-safe B.
- divmod: keep flips to A; A/nirmal 27.791 is 1.87x behind
  A/rust-checked 14.844 and B/nirmal regressed relative to
  B/zig-safe (33.098 vs 25.885) despite local improvement.
  Recorded as a CI regression to investigate (alignment
  lottery vs lean-codegen shape on the CI CPU); divmod
  remains INCOMPLETE. A confirmation perf-ab rerun was
  dispatched (run 53085982956, success; workflow_dispatch
  posts no PR comment) and this entry's push triggers a
  fresh PR perf-ab comment to confirm or refute.

Pure-kit gate on d4ee811: success (seed bootstrap fixed
point, library tests, differential). Nirmal compile
3.26-4.52 ms, binary 8193 B in every arm.

Owner/Codex review; draft only, no merge/publish/spend.
