#!/usr/bin/env python3
"""Checker scaling regression gate (NIR-QA-01 F1, PR #482 audit).

`nirmal check` on N trivial declarations was O(N^2): 20k took
~19 s, 50k > 60 s (hostile-source DoS). Root cause was
module_is_threaded() rescanning every body per function; it is
now computed once. This gate times median-of-5 `check` at
5k/20k/50k declarations, requires exit 0, an absolute bound at
50k, and a growth ratio far below quadratic (10x declarations
must cost < 25x time; quadratic would be ~100x). Bounds are
generous for shared-CPU CI; the measured medians are printed
so regressions stay visible. Usage:
  python3 compiler/tests/check_scaling.py compiler/target/release/nirmal
"""
import pathlib
import statistics
import subprocess
import sys
import tempfile
import time

SIZES = (5000, 20000, 50000)
REPS = 5
MAX_50K_S = 10.0
MAX_RATIO_50K_5K = 25.0


def main():
    binary = pathlib.Path(sys.argv[1])
    medians = {}
    with tempfile.TemporaryDirectory() as td:
        src = pathlib.Path(td) / "many.nirmal"
        for n in SIZES:
            src.write_text("\n".join(
                f"ਕੰਮ f{i}() -> ਪੂਰਨ੩੨ {{ ਵਾਪਸ {i % 100}; }}"
                for i in range(n)))
            times = []
            for _ in range(REPS):
                t0 = time.perf_counter()
                proc = subprocess.run([str(binary), "check", str(src)],
                                      capture_output=True, timeout=60)
                times.append(time.perf_counter() - t0)
                if proc.returncode != 0:
                    print(proc.stderr.decode(errors="replace"),
                          file=sys.stderr)
                    return 1
            medians[n] = statistics.median(times)
            print(f"decls={n} check_median_s={medians[n]:.3f} "
                  f"min={min(times):.3f} max={max(times):.3f}")
    ratio = medians[50000] / max(medians[5000], 1e-9)
    print(f"growth_5k_to_50k={ratio:.1f}x "
          f"(quadratic would be ~100x, bound {MAX_RATIO_50K_5K}x)")
    if medians[50000] > MAX_50K_S or ratio > MAX_RATIO_50K_5K:
        print("CHECK_SCALING_FAIL", file=sys.stderr)
        return 1
    print("CHECK_SCALING_PASS")
    return 0


if __name__ == "__main__":
    sys.exit(main())
