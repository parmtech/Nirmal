# Progress event

- Blueprint: v1
- Milestone ID: NIR-PERF-01
- Event: TESTED
- UTC date/time: 2027-01-01T03:21:58Z
- Worker and role: Donna (Muse subagent), speed compiler slice
- Unique attempt/event ID: 9c41f7a3
- Scope: CI rebench of the perf-backend slice (previous entry
  9c41f7a2) plus a correctness fix the pure-kit gate caught.
  INCOMPLETE overall: array and divmod remain behind
  safety-matched peers; no superiority claim.
- Base SHA: 4c1af18f2aaba651b67fc6b53372083e3b0a1e6c
  (PR #572 head). Draft PR #573 stacked on #572; no
  merge/publish/spend.

## CI rebench (perf-ab run 53080719075, comment 8271895046)

15 interleaved rotated rounds, runtime bounds, oracle exits
checked. Nirmal median ms A -> B, with best safety-matched peer:

| workload | Nirmal A -> B | keep | best safety peer |
|---|---:|---|---:|
| branch | 10.172 -> 8.952 | B | B/zig-safe 6.292 |
| array | 5.898 -> 3.235 | B | B/zig-safe 1.892 |
| divmod | 25.088 -> 21.459 | B | A/rust-checked 15.964 |
| call | 0.295 -> 16.717 | A | A/nirmal 0.295 |

Against PR #572 CI (different runner load, ratios indicative):
branch keep flips A -> B (B 10.231 -> 8.952; A 10.031 -> 10.172,
flat on CI, so the local branch-A regression did not confirm
and nothing is reverted), array B 9.195 -> 3.235 (keep flips
to B; still 1.71x behind zig-safe B, SIMD reduction still
owed), divmod B 26.634 -> 21.459 (still 1.34x behind
rust-checked A), call A 26.426 -> 0.295 via the guarded
summary, best overall and best safety-matched in its table.
Nirmal compile 2.93-4.81 ms, binary 8193 B in every arm.

## Correctness fix (pure-kit run 53080719012)

The QEMU native-boot step failed twice: trap-native exited 65
instead of 35. Root cause: checked arithmetic with two
constant operands compile-time folded in the backend, so the
SETO/JO overflow test read stale flags and
`2147483647 + 1` (kernel/trap.nirmal) never trapped. The
emitter's switch of i32 constant arithmetic to the checked
intrinsic exposed it; the old guard-icmp form trapped.
Fix: emit_checked_arithmetic passes fold=false to
emit_binary_pair; immediate folding still applies and sets
real flags. This also covers unsigned add/sub both-constant
overflow, which had the same stale-flag hole.

Evidence after the fix, local: trap payload exits SIGILL;
kernel smoke --native-boot PASS (30 native-payload boots,
overflow trap included); bootstrap generations byte-identical
(nirmal-self/emitter/native/link); library gate PASS 84/84;
local 15-round rebench medians unchanged in shape (branch
17.469/17.364, array 10.331/5.785, divmod 41.023/32.439, call
0.530/25.741 ms A/B). CI rerun on the fix commit decides the
gate; this entry does not claim it green.

Owner/Codex review; draft only, no merge/publish/spend.
