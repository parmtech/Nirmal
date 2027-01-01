# NIR-PERF-01 — CI run 1 verdict (branch H / divmod H / SIMD x4)

PR #581, code head `c66cecd4de67458b0e9bc69fcf1386b25d46e26e`,
stacked on #580 head `073912f`. Draft only; overall **INCOMPLETE**,
no superiority claim.

CI run 1: pure-kit run `53100631452` success; perf-ab run
`53100631451` success, comment `8274962476`. This runner was much
slower than #580's (branch F 7.142 ms here vs 4.779 ms there), so
ratios within the run are the evidence, not cross-run absolutes.

Keep-best Nirmal variants, run 1 medians:

- Branch: keep **E** 6.964 ms (F 7.142, G 7.353, H 7.801).
  Best safety-matched D/zig-safe 5.805 ms; E is 1.20x behind,
  F 1.23x behind. H slower than F on CI too, as locally.
- Divmod: keep **G** 1.588 ms (H 1.616, F 1.789).
  Best safety-matched H/zig-safe 1.346 ms; G is 1.18x behind.
- Array: keep **B** 1.895 ms, best safety-matched in this run
  (B/zig-safe 2.205 ms). Array was runner-unstable on #580, so
  run 2 must confirm before any array conclusion.
- Call: keep **A** 0.286 ms, best overall and safety-matched.

This docs-only commit triggers CI run 2 (second commented perf-ab
run plus pure-kit) on identical code. Final keep-best verdicts and
ratios from both runs go in the PR body.
