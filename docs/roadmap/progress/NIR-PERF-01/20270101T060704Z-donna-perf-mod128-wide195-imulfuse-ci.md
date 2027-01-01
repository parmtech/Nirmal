# NIR-PERF-01: mod-128/195-wide/imul-fuse CI verdicts (run 1 of 2)

CI on head a2a16ed: pure-kit run 53097770052 success;
perf-ab run 53097770004 success, comment 8274480524
(15 interleaved rotated rounds, median ms). A second
perf-ab run was dispatched on the same head
(workflow_dispatch run 53098075598, success; its numbers
are in the run logs, no PR comment is posted for dispatch
runs). This docs commit triggers a further perf-ab run so
two commented runs decide keep-best, array being
runner-unstable. Keep-best nirmal verdicts, run 1:
branch F, divmod G, array B, call A.

- branch F 4.779 keep F (G 5.149 same run, +7.7%; mod-128
  G loses in Nirmal despite fewer iterations, extra mask
  tests; every arm except zig-fast keeps D or F, none
  keeps G), still 1.10x behind best safety-matched
  D/zig-safe 4.339 and 1.03x behind F/zig-safe 4.645;
  ahead of D/rust-checked 4.803. Absolute F improved from
  #579's 5.091 on a different runner; ratio unchanged.
  INCOMPLETE.
- divmod G 1.024 keep G (F 1.084 same run, -5.5%; every
  arm keeps G), still 1.22x behind G/zig-safe 0.838
  (zig-safe gained more from G than Nirmal did; ratio
  widened from #579 F 1.15x while absolute Nirmal time
  fell 1.143 -> 1.024 across runners); ahead of
  G/rust-checked 1.240. INCOMPLETE.
- array B 1.924 keep B, not best safety-matched this run
  (B/zig-safe 1.095, B/rust-checked 1.450); no array code
  changed, absolute times shift across runners (#578
  1.698 best, #579 2.057, here 1.924). Unstable, second
  run decides nothing new unless B/A flips.
- call A 0.143 keep A, best overall and safety-matched.

No superiority claim for branch/divmod/array. Draft only,
no merge/publish/spend.
