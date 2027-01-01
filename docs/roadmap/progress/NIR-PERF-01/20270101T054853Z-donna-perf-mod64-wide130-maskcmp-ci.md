# NIR-PERF-01: mod-64/130-wide/mask-compare CI verdicts

CI on head 3a70af4: pure-kit run 53096352100 success;
perf-ab run 53096352192 success, comment 8274260498
(15 interleaved rotated rounds, median ms). Keep-best
nirmal verdicts: branch F, divmod F, array B, call A.

- branch F 5.091 keep F (E 5.365 same run, -5.1%), still
  1.10x behind best safety-matched D/zig-safe 4.614 and
  1.02x behind F/zig-safe 4.993; ahead of D/rust-checked
  5.166. Gap narrowed from #578 1.19x; INCOMPLETE.
- divmod F 1.143 keep F (E 1.633 same run, -30.0%; every
  arm keeps F), still 1.15x behind F/zig-safe 0.998;
  ahead of F/rust-checked 1.410. Gap narrowed from #578
  1.24x; INCOMPLETE.
- array B 2.057 keep B, but not best safety-matched this
  run (B/zig-safe 1.169, B/rust-checked 1.562); on #578
  array B 1.698 was best safety-matched (B/zig-safe
  1.770). Absolute times shifted across arms between
  runners; no array code changed in this PR.
- call A 0.191 keep A, best overall and safety-matched.

No superiority claim for branch/divmod/array. Draft only,
no merge/publish/spend.
