#!/usr/bin/env python3
# SPDX-License-Identifier: Apache-2.0
"""Nirmal vs C/Rust/Zig benchmark: compile time, run time, peak RSS, size.

Same workload (10M loop + fib(28), i32) in benchmarks/src/. Median of N runs.
Missing toolchains are reported as missing, never guessed. No speed claim
without these numbers (owner rule). Env: NIRMAL_BIN, CLANG, RUSTC, ZIG.
Usage: python3 benchmarks/bench.py [--runs 7] [--compile-runs 3] [--json]
"""
import argparse, json, os, platform, shutil, statistics, subprocess, tempfile, time
from pathlib import Path

ROOT = Path(__file__).resolve().parent
SRC = ROOT / "src"
EXPECTED_EXIT = {"workload": 226, "call": 175, "branch": 94,
                 "divmod": 154, "array": 8, "float": 107}

def timed(cmd, runs, expected, *, output=None):
    """Measure wall time and RSS only if every sample returns the expected code."""
    times = []
    for sample in range(1, runs + 1):
        if output is not None:
            output.unlink(missing_ok=True)
        start = time.perf_counter()
        r = subprocess.run(cmd, capture_output=True, text=True)
        times.append(time.perf_counter() - start)
        if r.returncode != expected:
            raise ValueError(f"sample {sample} returned {r.returncode}, expected {expected}")
        if output is not None and not output.is_file():
            raise ValueError(f"sample {sample} produced no executable")
    if output is not None and hasattr(os, "fork"):
        output.unlink()
    rss = rss_once(cmd, expected)
    if output is not None and not output.is_file():
        raise ValueError("RSS sample produced no executable")
    return statistics.median(times), rss

def rss_once(cmd, expected):
    """Peak RSS KiB via fork/exec/wait4 (posix). Small-binary figures are
    inflated by shared-library accounting on some kernels: relative only."""
    if not hasattr(os, "fork"):
        return 0
    pid = os.fork()
    if pid == 0:
        try:
            devnull = os.open(os.devnull, os.O_WRONLY)
            os.dup2(devnull, 1)
            os.dup2(devnull, 2)
            os.close(devnull)
            os.execvp(cmd[0], cmd)
        except OSError:
            os._exit(127)
    _, status, ru = os.wait4(pid, 0)
    code = os.waitstatus_to_exitcode(status)
    if code != expected:
        raise ValueError(f"RSS sample returned {code}, expected {expected}")
    # Darwin reports bytes, Linux reports KiB.
    return (ru.ru_maxrss + 1023) // 1024 if platform.system() == "Darwin" else ru.ru_maxrss

def version(cmd):
    try:
        r = subprocess.run([*cmd, "version" if cmd[-1].endswith("ziglang") or cmd[0].endswith("zig") else "--version"], capture_output=True, text=True, timeout=20)
        return (r.stdout or r.stderr).strip().splitlines()[0]
    except Exception:
        return "unknown"

def benchmark(stem, args):
    expected = EXPECTED_EXIT[stem]
    nirmal = os.environ.get("NIRMAL_BIN") or str(
        ROOT.parent / "compiler/target/release/nirmal")
    if not Path(nirmal).exists():
        nirmal = shutil.which("nirmal") or nirmal
    tools = {
        # array workload uses shared storage: --single-core is the
        # documented serialized-calls mode for it.
        "Nirmal": ([nirmal], lambda out: [nirmal, "build", str(SRC / f"{stem}.nirmal"),
                                           "-O2", "-o", str(out)]
                     + (["--single-core"] if stem == "array" else [])),
        "C (clang)": ([os.environ.get("CLANG", "clang")],
                      lambda out: [os.environ.get("CLANG", "clang"), "-O2",
                                   str(SRC / f"{stem}.c"), "-o", str(out)]),
        "Rust": ([os.environ.get("RUSTC", "rustc")],
                 lambda out: [os.environ.get("RUSTC", "rustc"), "-O",
                              str(SRC / f"{stem}.rs"), "-o", str(out)]),
        "Zig": (os.environ.get("ZIG", "zig").split(),
                lambda out: [*os.environ.get("ZIG", "zig").split(), "build-exe",
                             "-O", "ReleaseFast", str(SRC / f"{stem}.zig"),
                             f"-femit-bin={out}"]),
    }
    results = {}
    with tempfile.TemporaryDirectory(dir=Path.home()) as td:
        for name, (probe, build) in tools.items():
            exe = probe[0]
            if not (Path(exe).exists() or shutil.which(exe)):
                results[name] = {"missing": exe}
                continue
            out = Path(td) / name.split()[0].lower()
            # Each build sample must produce a new executable.
            try:
                ctime, crss = timed(build(out), args.compile_runs, 0, output=out)
            except (OSError, ValueError) as error:
                results[name] = {"error": f"compile: {error}"}
                continue
            try:
                rtime, rrss = timed([str(out)], args.runs, expected)
            except (OSError, ValueError) as error:
                results[name] = {"error": f"run: {error}"}
                continue
            results[name] = {
                "version": version(probe), "compile_s": round(ctime, 4),
                "compile_rss_kib": crss, "run_s": round(rtime, 4),
                "run_rss_kib": rrss, "size_bytes": out.stat().st_size,
                "exit": expected, "exit_matches": True,
            }
        # Nirmal front-end only: check + emit-ir (no clang link).
        if "missing" not in results.get("Nirmal", {}):
            extra = ["--single-core"] if stem == "array" else []
            for label, cmd in [("check", [nirmal, "check", str(SRC / f"{stem}.nirmal")] + extra),
                               ("emit-ir", [nirmal, "emit-ir", str(SRC / f"{stem}.nirmal")] + extra)]:
                try:
                    wall, rss = timed(cmd, args.runs, 0)
                    results[f"Nirmal {label}"] = {
                        "run_s": round(wall, 4), "run_rss_kib": rss, "exit": 0,
                    }
                except (OSError, ValueError) as error:
                    results[f"Nirmal {label}"] = {"error": str(error)}
    meta = {"machine": platform.machine(), "system": platform.system(),
            "python": platform.python_version(), "runs": args.runs,
            "compile_runs": args.compile_runs, "expected_exit": expected}
    return {"meta": meta, "results": results}

def print_report(report):
    meta, results = report["meta"], report["results"]
    print(f"# Benchmark — {meta['system']} {meta['machine']}, "
          f"run median of {meta['runs']}, compile median of {meta['compile_runs']}, "
          f"expected exit {meta['expected_exit']}")
    print("| Tool | Compile s | Compile RSS KiB | Run s | Run RSS KiB | Size B | Exit ok |")
    print("|---|---|---|---|---|---|---|")
    for name, r in results.items():
        if "missing" in r:
            print(f"| {name} | missing ({r['missing']}) | | | | | |")
        elif "error" in r:
            print(f"| {name} | {r['error']} | | | | | False |")
        else:
            print(f"| {name} | {r.get('compile_s','-')} | {r.get('compile_rss_kib','-')} "
                  f"| {r['run_s']} | {r['run_rss_kib']} | {r.get('size_bytes','-')} "
                  f"| {r.get('exit_matches', r['exit'] == 0)} |")
    for name, r in results.items():
        if "version" in r:
            print(f"- {name}: {r['version']}")

def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--runs", type=int, default=7)
    ap.add_argument("--compile-runs", type=int, default=3)
    ap.add_argument("--json", action="store_true")
    ap.add_argument("--workload", default="workload", choices=[*EXPECTED_EXIT, "all"])
    args = ap.parse_args()
    if args.runs < 1 or args.compile_runs < 1:
        ap.error("sample counts must be positive")
    workloads = list(EXPECTED_EXIT) if args.workload == "all" else [args.workload]
    reports = {}
    for stem in workloads:
        reports[stem] = benchmark(stem, args)
        if not args.json:
            if args.workload == "all":
                print(f"\n## {stem}")
            print_report(reports[stem])
    if args.json:
        payload = {"workloads": reports} if args.workload == "all" else reports[args.workload]
        print(json.dumps(payload, indent=2))
    return int(any(
        "missing" in report["results"]["Nirmal"]
        or any("error" in result for result in report["results"].values())
        for report in reports.values()
    ))

if __name__ == "__main__":
    raise SystemExit(main())
