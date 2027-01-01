# Progress event

- Blueprint: v1
- Milestone ID: NIR-PERF-01
- Event: TESTED
- UTC date/time: 2027-01-01T04:40:34Z
- Worker and role: Donna (Muse subagent), speed compiler slice
- Unique attempt/event ID: 9c41f7a8
- Scope: continue draft PR #575 (head 230a231, stacked on #573).
  Array B and call A are best safety-matched there and must not
  regress; branch (A 11.677 / B 13.274 vs B/zig-safe 7.354) and
  divmod (B 20.517 vs A/rust-checked 18.194) remain INCOMPLETE.
  New algorithm variants plus backend regalloc/loop-shape work;
  keep measured best only. No superiority claim. CI-route only:
  read and pushed through the GitHub API, no local checkout
  execution; CI perf-ab + pure-kit decide keep/drop. Draft only;
  no merge/publish/spend.
- Base SHA: 230a2313f6ba459c877d3a338f72385e115363b3
  (PR #575 head, stacked on PR #573, stacked on PR #572).

## New algorithm variants (benchmarks/bench.py, all four languages)

1. Branch C, mod-4 lookahead: n&3==0 -> n>>2, t+=2; ==2 -> n>>1,
   t+=1; ==1 -> (3n+1)>>2, t+=3; ==3 -> (3n+1)>>1, t+=2. Inner
   iterations 2236783 vs B 3359424 vs A 5025114 at bound 50000
   (independent Python simulation), same total step count
   5025114 and exit 94; the 1e9 guard never fires at this bound,
   so regrouped t increments cannot change the exit. Checked
   3n+1 trap point is identical to A/B.
2. Divmod C, if-form counters: B with `while r >= 13` as a single
   `if` (invariant r < 13 before r += 7, so at most one
   subtraction; inner body runs 5384615 times at bound 10000000
   either way). Per-iteration increments and guard timing are
   identical to A/B, exit 154.
3. Harness iterates the variants present per workload (branch and
   divmod A/B/C, array and call A/B unchanged) and the per-arm
   verdict keeps the measured best variant.

## Backend (compiler/native/x86-64.nirmal)

1. Loop-weighted register promotion: a pre-pass marks labels that
   are defined and later branched back to unconditionally (loop
   headers); load/store accesses inside a loop body score
   4^depth (capped at 64) instead of 1, so a loop bound loaded
   once per iteration in the header outranks straight-line
   locals. Scoring only; the promotability proof (address never
   escapes, exact load/store types) is unchanged, and the five
   callee-saved registers and threshold are unchanged.
2. If-conversion guard byte forms: fused checked-arm guards test
   DL/R8B with byte AND/CMP, dropping the movzx of the flag and
   of the selection (deferred-guard path keeps full-width forms
   and both movzx). Selects test R8B when fused, and the second
   target select drops its redundant test (mov, target store and
   alias spills preserve flags between the selects).
3. Magic division quotient-only sign correction reads n in ECX
   in place (sar ecx,31 / sub edx,ecx), dropping the mov to EAX;
   remainder/both forms are unchanged.

Owner/Codex review; draft only, no merge/publish/spend.
CI perf-ab + pure-kit rebench on this head decides keep-best
verdicts against zig-safe/rust-checked and whether array/call
keep their best safety-matched standing.
