#!/usr/bin/env python3
"""lib/alloc benchmark smoke: numbers recorded in CI logs;
no speed claim is made from one workload. Exit must be 42."""
import os, statistics, subprocess, sys, tempfile, time
from pathlib import Path
root = Path(__file__).resolve().parent.parent
nirmal = os.environ.get("NIRMAL_BIN", str(root / "compiler/target/release/nirmal"))
runs = int(os.environ.get("ALLOC_BENCH_RUNS", "5"))
with tempfile.TemporaryDirectory() as td:
    prog = Path(td) / "alloc_bench"
    subprocess.run([nirmal, "build", str(root / "lib/alloc/alloc_bench.nirmal"),
                    str(root / "lib/alloc/alloc.nirmal"),
                    "--single-core", "-O2", "-o", str(prog)], check=True)
    times = []
    for _ in range(runs):
        start = time.perf_counter()
        r = subprocess.run([str(prog)])
        times.append(time.perf_counter() - start)
        if r.returncode != 42:
            print(f"alloc_bench exit {r.returncode}, expected 42", file=sys.stderr)
            sys.exit(1)
print(f"alloc_bench_runs={runs} alloc_bench_median_s={statistics.median(times):.4f} "
      f"alloc_bench_min_s={min(times):.4f} workload=vec10000+map5000")
