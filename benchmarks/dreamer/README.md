# Matched Dreamer benchmark

This suite runs current Dreamer, the previous Dreamer, stock GCC, Clang,
Rust and Zig serially on one Linux machine. All six programs receive the
same fixture bytes and must match independently calculated stdout. It
records individual completed-process wall times, stripped artifact sizes
and separate Linux exit high-water RSS probes. It exercises ordinary files
and sealed file descriptors. Stock executables are compiled before timing.

GitHub Actions builds Dreamer from the checked Nirmal bootstrap, verifies
that two builds match byte for byte, and publishes the raw results. The
known baseline commit is recorded in the workflow. GitHub runner timings
are comparable within one job. The archived Cloud measurements describe
a different host and should be analyzed within their own rounds.

For a local replay, supply built Dreamer executables and the stock tools.

`python3 benchmarks/dreamer/compare.py --dreamer ./dreamer --baseline ./dreamer-before --clang clang-18 --zig zig --out matched-linux.json`

The local smoke evidence uses two launches per fixture. The default run
in CI uses 21 launches per fixture. Peak probing is separate from timing.
The suite covers ordinary and sealed rule and packed-chain workloads. The historical archive includes experimental
artifacts. Its reconstruction instructions are in [the archive](https://github.com/parmtech/Nirmal/blob/96a14fa6aa402397db774ebd89c0008948d917f4/research/dreamer-archive/README.md).

## Protect gains while testing a candidate

The candidate workflow builds the previously verified Dreamer revision as
its baseline and runs both binaries with GCC, Clang, Rust and Zig. It
repeats the matched suite with a different randomized launch order.
The step summary and downloadable raw reports show runtime and peak RSS
for each workload alongside artifact sizes. Ordinary and sealed rule
models and packed chains stay in the suite together.

A repeated slowdown of more than 5%, a repeated peak-RSS increase, or a
repeated loss of a stock-peer lead flags the candidate. Individual
observations remain available in the raw files. The report also holds
a candidate that grows the executable or misses the strict limits for
the 8,000 ordinary model case. A GitHub job passing its build and output
checks is separate from the performance decision. No candidate is
merged by this workflow.
