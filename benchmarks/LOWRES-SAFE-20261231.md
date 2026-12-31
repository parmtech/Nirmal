# Low-resource + safety measurement — INCOMPLETE (2026-12-31)

Owner direction: ghat resources, ghat memory, best performance, naal
security/safe. Milestones: NIR-PERF-01, NIR-CORE-05, NIR-QA-01.
Base: fresh `main` `4f477f34a0b9665df7d708000debbc3c9b5f50db`
(merge of PR #546). **No Nirmal number in this file was measured on
that SHA.** Read the blocker first; bina number de koi claim nahi.

## Blocker (why INCOMPLETE)

The fresh clone of `main` failed an execution-risk check in this
session, so its code was not built, run, or tested here — only read
as plain text. Measuring Nirmal compile/run/RSS and running the
safety fixtures needs the owner to approve executing the fresh-main
code in this environment, or a CI run of `benchmarks/lowres_safe.py`.
Until then every Nirmal figure below is labelled with the older SHA
it actually came from. Zig is also missing on this VM
(`zig: command not found`, no `ziglang` module) — reported missing,
never guessed. No merge, publish, spend, or device use happened.

## What was measured today (C/Rust baseline + harness validation)

Harness: `benchmarks/lowres_safe.py` (this PR). Round-robin samples,
compile median of 5, run median of 15, CPU time = `wait4`
ru_utime+ru_stime, peak RSS = ru_maxrss, exit-code checksum checked
on every sample (all matched: 226/175/94/154/8/107, alloc 69 both).
Machine: Linux x86_64 VM, 4 vCPU (shared), loadavg 1.5–6.7 during
runs (parallel workers) — wall times inflated, CPU medians used.
clang 23.1.8 `-O2`; rustc 1.75.0 `-O` (old — note version).
Fairness: same algorithm in each language; Nirmal i32 overflow
traps always on vs C UB / Rust `-O` checks off — safety cost differs
and must stay visible in any comparison.

| Workload | C run CPU ms | Rust run CPU ms | C compile CPU ms / RSS KiB | Rust compile CPU ms / RSS KiB | Run RSS KiB C/Rust | Size B C (stripped) | Size B Rust (stripped) |
|---|---:|---:|---:|---:|---:|---:|---:|
| workload | 12.17 | 23.76 | 110.94 / 103568 | 366.75 / 133080 | 10772/10768 | 15968 (14488) | 13243472 (371096) |
| call | 16.71 | 46.97 | 106.12 / 103404 | 316.81 / 134892 | 10784/10784 | 15936 (14488) | 13243400 (371096) |
| branch | 13.27 | 13.15 | 97.69 / 101716 | 336.30 / 133704 | 10788/10788 | 15936 (14488) | 13243408 (371096) |
| divmod | 63.66 | 33.14 | 111.37 / 101204 | 315.31 / 136368 | 10792/10792 | 15936 (14488) | 13243400 (371096) |
| array | 8.00 | 8.29 | 106.16 / 103136 | 326.36 / 133000 | 10980/10792 | 15960 (14488) | 13243400 (371096) |
| float | 375.37 | 370.53 | 99.27 / 101332 | 320.00 / 129084 | 10796/10796 | 15936 (14488) | 13243400 (371096) |
| alloc (64 MiB touched) | 59.40 | 57.55 | 117.45 / 104808 | 381.06 / 140936 | 66664/67640 | 16160 (14584) | 13243424 (371096) |

Recheck (workload/call/divmod, run median of 21) agreed on ordering
and exits; wall medians swung 3–10x under load, CPU medians within
~5%. Rust `call`/`workload` CPU here is worse than the 91d1650-era
run — same rustc, different generated source shape (no `#[inline]`
hint) and a loaded VM; treat cross-day Rust deltas as unproven.

Reading: run RSS for tiny workloads sits at the ~10.8 MiB ru_maxrss
accounting floor for both languages — differences below the floor
are not measurable this way. `alloc` lifts RSS above the floor
(C 66,664 KiB vs Rust 67,640 KiB peak for 64 MiB touched): that is
the shape a real Nirmal run-RAM claim needs (allocating workload,
VmHWM cross-check). Compile RSS: clang ~100–105 MiB, rustc
~129–141 MiB on these single files.

## Nirmal figures — STALE, older SHA, not fresh main

From the 2026-12-31 low-resource report on main `91d1650`
(pure kit rebuilt from that source, driver 54,807 B): run CPU ms
workload 4.3 / call 81.2 / branch 30.9 / divmod 64.7 / array 27.3 /
float 169.2 vs C 12.9/16.9/11.7/65.1/8.8/360.5; Nirmal binary
453–749 B (float 4,152 B) vs C ~15,936 B; compile CPU ~5 ms and
compile RSS at the ~10.8 MiB floor vs clang ~101–155 ms /
~99–104 MiB. Ahead: workload, float, divmod-tied, compile time/RSS,
binary size. Behind: call 4.8x, array 3.1x, branch 2.6x vs C.
**These must be re-measured on `4f477f3` before any claim** —
main has moved (PR #546 emitter-fuzz CI merged since).

## Safety tests — designed + harness-validated, NOT run on Nirmal

`lowres_safe.py --safety` feeds 40 hostile inputs (empty, NUL flood,
invalid UTF-8, 1 MiB single token, 100k-deep nesting, unterminated
string, truncated seed, 32 deterministic seed mutations) to the
compiler and classifies accepted / rejected / CRASH (signal) /
HANG (timeout) / OUTPUT-FLOOD (>1 MiB diagnostics). Expectation:
clean accept-or-reject only, bounded time, bounded output, bounded
RSS. Harness validation against clang `-fsyntax-only` (comparator,
not Nirmal): NUL flood = OUTPUT-FLOOD (8,419,325 B diagnostics in
5 s, RSS 80,988 KiB), 1 MiB token = HANG at 5 s (RSS 87,296 KiB),
deep nesting / invalid UTF-8 / unterminated string = clean reject.
Lesson recorded: diagnostic output must be capped — a compiler
that floods stderr on hostile input is a resource-exhaustion bug
even if it never crashes.

Runtime/checker fixtures still to run on fresh main (expected
behaviour; none executed here):

| Area | Case | Expected |
|---|---|---|
| Overflow | i32 max + 1, i32 min - 1, mul overflow | trap, never wrap |
| Overflow | INT_MIN / -1, x / 0, x % 0 | trap |
| Bounds | index == len, index < 0, slice past end | trap/reject |
| Alias | two live mutable borrows, borrow outlives owner | checker reject |
| Move | use after move, double free of owned block | checker reject / exactly-once drop |
| Unsafe | raw-pointer deref outside unsafe block | checker reject |
| Unsafe | null/unaligned/OOB deref inside unsafe | trap where checked; documented contract where not |
| Hostile | the 40 `--safety` inputs vs `nirmal check`/`build` | reject, no crash/hang/flood |
| Fuzz | deterministic mutations, seed corpus, minimized regressions | NIR-QA-01 gate (PR #546 landed emitter fuzz CI) |

## Optimize winner only (A/B) — no new optimization in this PR

Known losing workloads vs C (stale-SHA data): call, array, branch.
Draft PRs #461–#466 already cover divmod/loop-registers/inlining/
branch-fusion/array-hoisting slices; duplicating them here would
overwrite other workers' scope. Winner-only rule for the next step:
re-measure on fresh main, pick the single worst ratio, A/B that one
change (same harness, same samples, exit checks), keep it only if
CPU and RSS both improve without a safety regression.

## Next step (owner decision)

1. Approve executing fresh-main (`4f477f3`) code in this VM, or run
   `benchmarks/lowres_safe.py` in CI with `NIRMAL_BIN` set; and
2. provide/install Zig, or accept a missing-Zig column.
Then: full 7-workload table on one SHA, safety fixtures above,
winner-only A/B. Until then: INCOMPLETE, no speed/memory/safety
claim for fresh main.
