# Progress event

- Blueprint: v1
- Milestone ID: NIR-PERF-01
- Event: TESTED
- UTC date/time: 2027-01-01T02:05:00Z
- Worker and role: Donna (owner-delegated, PR #556 CI fix)
- Unique attempt/event ID: a1b2c3d4
- Prior/superseded/reopened event paths:
  docs/roadmap/progress/NIR-PERF-01/20270101T015500Z-donna-call-magic32-c41a9e02.md
- Scope / acceptance slice: fix PR #556 pure-kit CI bootstrap
  gen1 != gen2 only, by stacking perf/call-magic32 onto PR #552
  perf/ab-algorithm-winners (62d9cea, fixed-point verify script).
  No code change to the magic32 sequence itself; draft only.
- Base SHA: 62d9cea02256 (PR #552 head, verified via Parmtech
  GitHub Remote before work)
- Branch / PR: perf/call-magic32, draft PR #556, no merge

## Result
Rebase onto 62d9cea clean, no conflicts. Local pure-kit CI with
pinned seed: bootstrap gen1 != gen2 (codegen shift), fixed point
gen2 = gen3 byte-identical, library 58/58, differential
corpus=67 mismatch=0, no Rust/C/Python/Clang invoked.
Traps preserved with rebuilt kit: INT32_MIN / -1, 5 % 0 and
INT32_MAX + 1 all exit 132 (ud2); sanity (-100 % 89) + (100 / 7)
exits 3. No seed republish needed.
