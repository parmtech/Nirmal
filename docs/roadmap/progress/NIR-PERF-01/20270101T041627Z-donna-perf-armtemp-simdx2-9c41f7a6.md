# Progress event

- Blueprint: v1
- Milestone ID: NIR-PERF-01
- Event: TESTED
- UTC date/time: 2027-01-01T04:16:27Z
- Worker and role: Donna (Muse subagent), speed compiler slice
- Unique attempt/event ID: 9c41f7a6
- Scope: branch arm-temp guard fusion, divmod inner-loop short
  jumps, and SIMD x2 unroll on a prototype branch stacked on
  draft PR #573 (head 2557d1d). Backend only
  (compiler/native/x86-64.nirmal); emitter unchanged.
  INCOMPLETE overall: branch/divmod/array remain behind
  safety-matched peers until CI rebench proves otherwise;
  no superiority claim. CI-route only for this slice: read and
  pushed through the GitHub API, no local checkout execution;
  CI perf-ab + pure-kit decide keep/drop.
- Base SHA: 2557d1d107c4610e0aa65c7e647ae516a7a8ad79
  (PR #573 head, stacked on PR #572). Draft only; no
  merge/publish/spend.

## Changes

1. Branch arm-temp guard fusion: in a two-arm if-converted
   diamond, when every checked pair defined in the arms has a
   recorded guard and each guard flag temp is used only by its
   extract definition and guard branch, the checked operation
   tests its SETO flag against the selection already in R8D
   (and edx,r8d / cmp r8d,edx, both-constant form in EAX) and
   traps exactly when the selected arm overflowed. The flag
   never round-trips through its stack slot and the deferred
   guard reload/test after both arms is skipped. Any other
   shape keeps the previous slot + deferred-guard form.
2. Divmod inner loop: inner-loop headers emit a two-byte short
   conditional exit over a rel32 jump instead of a six-byte
   rel32 conditional, and loop back edges (inner and outer)
   use a two-byte rel8 jump when the header is in range. The
   divmod remainder inner loop and the Collatz inner loop both
   run their header test every iteration, so the hot path
   carries fewer jump bytes; semantics are unchanged.
3. SIMD x2: the SSE2 vectorized reduction main loop now runs
   two chunks (eight elements) per iteration while
   counter <= bound-8, with both loads issued up front and one
   combined lane-overflow test (por of both sign-identity
   masks) per pair of chunks. Both chunk entries satisfy the
   scalar header condition, so loads stay inside the
   proof-indented range; a single-chunk tail loop preserves
   the exact iteration count and trap behaviour for the
   remaining iterations.

Owner/Codex review; draft only, no merge/publish/spend.
CI perf-ab + pure-kit rebench on this head decides keep-best
verdicts against zig-safe/rust-checked.
