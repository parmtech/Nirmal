# Progress event

- Blueprint: v1
- Milestone ID: NIR-PERF-01
- Event: TESTED
- UTC date/time: 2027-01-01T04:31:14Z
- Worker and role: Donna (Muse subagent), speed compiler slice
- Unique attempt/event ID: 9c41f7a7
- Scope: CI verdicts for the arm-temp/divmod-inner/SIMD-x2
  prototype (previous entry 9c41f7a6) and a v2 adjustment.
  INCOMPLETE overall: branch and divmod remain behind
  safety-matched peers; array and call are best
  safety-matched in their tables. No superiority claim.
  Draft only; no merge/publish/spend.

## First CI round (head ea0327e)

An inverted short-exit condition in the first push
(bde3965) made inner loops run their body on the exit edge:
pure-kit failed and perf-ab hung, both caught by CI. Fixed
by inverting the short-jcc condition and counting checked
pairs by their overflow call (the arm scan records checked
pair definitions with the value kind, so guard fusion had
not fired). On ea0327e: pure-kit run 53088182819 success,
perf-ab run 53088182853 success, evidence comment
8273072294. Nirmal median ms with best safety-matched peer
(15 interleaved rotated rounds, runtime bounds):

| workload | Nirmal A / B | keep | best safety peer |
|---|---:|---|---:|
| branch | 10.377 / 9.838 | B | B/zig-safe 7.562 |
| array | 5.021 / 1.696 | B | B/nirmal 1.696 |
| divmod | 24.875 / 24.782 | B | A/rust-checked 11.654 |
| call | 0.160 / 15.054 | A | A/nirmal 0.160 |

Verdicts (keep-best only):
- array B SIMD x2: KEEP. 1.696 ms is best safety-matched,
  ahead of B/zig-safe 1.773 and B/rust-checked 2.177 in the
  same run. Still behind unsafe B/zig-fast 0.313.
- call A: KEEP, best overall and safety-matched (0.160).
- branch B 9.838 remains 1.30x behind B/zig-safe 7.562
  (branch A 10.377 is ahead of A/zig-safe 11.006). Guard
  fusion plus short jumps did not close the B gap in this
  run; branch remains INCOMPLETE.
- divmod B 24.782 is 2.13x behind A/rust-checked 11.654 and
  behind B/zig-safe 20.555; the ratio regressed against the
  PR #573 run, so divmod remains INCOMPLETE and the inner
  short-exit form is suspect: it turns the inner header's
  not-taken exit jump into a taken hop into the body on
  every inner iteration.

## v2 adjustment in this commit

The short forward-exit form is removed everywhere (inner
loops and the SIMD loop return to the rel32 exit jump with
fallthrough into the body). Kept: branch arm-temp guard
fusion, rel8 loop back edges where in range, and SIMD x2.
CI perf-ab + pure-kit rebench on this head decides whether
divmod/branch recover while array keeps its win.

Owner/Codex review; draft only, no merge/publish/spend.
