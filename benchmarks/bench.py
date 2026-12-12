#!/usr/bin/env python3
# SPDX-License-Identifier: Apache-2.0
"""Nirmal vs C/Rust/Zig benchmark: compile time, run time, peak RSS, size.

Same workload (10M loop + fib(28), i32) in benchmarks/src/. Median of N runs.
Missing toolchains are reported as missing, never guessed. No speed claim
without these numbers (owner rule). Env: NIRMAL_BIN, CLANG, RUSTC, ZIG.
Usage: python3 benchmarks/bench.py [--runs 7] [--compile-runs 3] [--json]
"""
import argparse, json, os, platform, shutil, statistics, subprocess, sys, tempfile, time
from pathlib import Path

ROOT = Path(__file__).resolve().parent
SRC = ROOT / "src"
WRAPPER = ("import resource,subprocess,sys;"
           "r=subprocess.run(sys.argv[1:]);"
           "print(resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss, file=sys.stderr);"
           "sys.exit(r.returncode)")

def timed(cmd, runs):
    """Median wall seconds (direct, no wrapper), peak RSS from one wrapped
    run (KiB, Linux), last exit code. Wrapper startup would swamp ms timings."""
    times, code = [], None
    for _ in range(runs):
        start = time.perf_counter()
        r = subprocess.run(cmd, capture_output=True, text=True)
        times.append(time.perf_counter() - start)
        code = r.returncode
    return statistics.median(times), rss_once(cmd), code

def rss_once(cmd):
    """Peak RSS KiB via fork/exec/wait4 (posix). Small-binary figures are
    inflated by shared-library accounting on some kernels: relative only."""
    if not hasattr(os, "fork"):
        return 0
    pid = os.fork()
    if pid == 0:
        devnull = os.open(os.devnull, os.O_WRONLY)
        os.dup2(devnull, 1); os.dup2(devnull, 2)
        os.execvp(cmd[0], cmd)
    _, _, ru = os.wait4(pid, 0)
    return ru.ru_maxrss

def version(cmd):
    try:
        r = subprocess.run([*cmd, "version" if cmd[-1].endswith("ziglang") or cmd[0].endswith("zig") else "--version"], capture_output=True, text=True, timeout=20)
        return (r.stdout or r.stderr).strip().splitlines()[0]
    except Exception:
        return "unknown"

def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--runs", type=int, default=7)
    ap.add_argument("--compile-runs", type=int, default=3)
    ap.add_argument("--json", action="store_true")
    ap.add_argument("--workload", default="workload",
                    choices=["workload", "call", "branch", "divmod", "array", "float", "all"])
    args = ap.parse_args()
    if args.workload == "all":
        for stem in ["workload", "call", "branch", "divmod", "array", "float"]:
            print(f"\n## {stem}", flush=True)
            subprocess.run([sys.executable, __file__, "--runs", str(args.runs),
                            "--compile-runs", str(args.compile_runs),
                            "--workload", stem] + (["--json"] if args.json else []),
                           check=False)
        return
    stem = args.workload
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
    results, expected = {}, None
    with tempfile.TemporaryDirectory(dir=Path.home()) as td:
        for name, (probe, build) in tools.items():
            exe = probe[0]
            if not (Path(exe).exists() or shutil.which(exe)):
                results[name] = {"missing": exe}
                continue
            out = Path(td) / name.split()[0].lower()
            ctime, crss, code = timed(build(out), args.compile_runs)
            if code != 0 or not out.exists():
                results[name] = {"error": f"compile exit {code}"}
                continue
            rtime, rrss, code = timed([str(out)], args.runs)
            if expected is None:
                expected = code
            results[name] = {
                "version": version(probe), "compile_s": round(ctime, 4),
                "compile_rss_kib": crss, "run_s": round(rtime, 4),
                "run_rss_kib": rrss, "size_bytes": out.stat().st_size,
                "exit": code, "exit_matches": code == expected,
            }
        # Nirmal front-end only: check + emit-ir (no clang link).
        if "missing" not in results.get("Nirmal", {}):
            extra = ["--single-core"] if stem == "array" else []
            for label, cmd in [("check", [nirmal, "check", str(SRC / f"{stem}.nirmal")] + extra),
                               ("emit-ir", [nirmal, "emit-ir", str(SRC / f"{stem}.nirmal")] + extra)]:
                t, rss, code = timed(cmd, args.runs)
                results[f"Nirmal {label}"] = {"run_s": round(t, 4), "run_rss_kib": rss,
                                              "exit": code}
    meta = {"machine": platform.machine(), "system": platform.system(),
            "python": platform.python_version(), "runs": args.runs,
            "compile_runs": args.compile_runs, "expected_exit": expected}
    if args.json:
        print(json.dumps({"meta": meta, "results": results}, indent=2))
        return
    print(f"# Benchmark — {meta['system']} {meta['machine']}, "
          f"run median of {args.runs}, compile median of {args.compile_runs}, "
          f"expected exit {expected}")
    print("| Tool | Compile s | Compile RSS KiB | Run s | Run RSS KiB | Size B | Exit ok |")
    print("|---|---|---|---|---|---|---|")
    for name, r in results.items():
        if "missing" in r:
            print(f"| {name} | missing ({r['missing']}) | | | | | |")
        elif "error" in r:
            print(f"| {name} | {r['error']} | | | | | |")
        else:
            print(f"| {name} | {r.get('compile_s','-')} | {r.get('compile_rss_kib','-')} "
                  f"| {r['run_s']} | {r['run_rss_kib']} | {r.get('size_bytes','-')} "
                  f"| {r.get('exit_matches', r['exit'] == 0)} |")
    for name, r in results.items():
        if "version" in r:
            print(f"- {name}: {r['version']}")

if __name__ == "__main__":
    main()
