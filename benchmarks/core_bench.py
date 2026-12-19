#!/usr/bin/env python3
"""lib/core benchmark smoke: build core_bench with the Nirmal
compiler, run it N times, print median wall time. Numbers are
recorded in CI logs; no speed claim is made from one workload.
Exit code of the workload must be 42 every run."""
import os, statistics, subprocess, sys, tempfile, time
from pathlib import Path

root = Path(__file__).resolve().parent.parent
nirmal = os.environ.get("NIRMAL_BIN", str(root / "compiler/target/release/nirmal"))
runs = int(os.environ.get("CORE_BENCH_RUNS", "5"))
with tempfile.TemporaryDirectory() as td:
    prog = Path(td) / "core_bench"
    subprocess.run([nirmal, "build", str(root / "lib/core/core_bench.nirmal"),
                    str(root / "lib/core/core.nirmal"),
                    "--single-core", "-O2", "-o", str(prog)], check=True)
    times = []
    for _ in range(runs):
        start = time.perf_counter()
        r = subprocess.run([str(prog)])
        times.append(time.perf_counter() - start)
        if r.returncode != 42:
            print(f"core_bench exit {r.returncode}, expected 42", file=sys.stderr)
            sys.exit(1)
print(f"core_bench_runs={runs} core_bench_median_s={statistics.median(times):.4f} "
      f"core_bench_min_s={min(times):.4f} workload=sort1024x200+binary-search")
