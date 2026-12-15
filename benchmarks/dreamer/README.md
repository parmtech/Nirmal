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
artifacts. Its reconstruction instructions are in [the archive](../../research/dreamer-archive/README.md).
