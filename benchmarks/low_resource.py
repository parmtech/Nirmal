#!/usr/bin/env python3
# SPDX-License-Identifier: Apache-2.0
"""Low-resource profiles + scaling: Nirmal vs C/Rust/Zig, fair and measured.

Owner rule: bina number de koi speed claim nahi. This harness measures, it
does not claim. Missing toolchains are reported "missing", never guessed.

Profiles (Linux; enforced in the child before exec):
  tiny     1 CPU (sched_setaffinity) + 64 MiB RLIMIT_AS address-space cap
  small    1 CPU + 256 MiB RLIMIT_AS cap
  standard no affinity, no cap
RLIMIT_AS caps virtual address space, not resident RAM; peak RSS is reported
separately from wait4 ru_maxrss. A compile/run that fails under a profile is
a result, not an error to hide.

A/B variants per tool (safety preserved: no variant disables a check the
baseline had; Nirmal i32 overflow traps stay ON, C overflow stays UB,
Rust -O overflow checks stay off exactly as in benchmarks/bench.py):
  Nirmal  pure driver build            (only variant; --single-core for array)
  C       -O2  vs  -Os  vs  -O2 -march=native   (native = big-hardware arm)
  Rust    -O   vs  -O -C opt-level=s -C strip=symbols
  Zig     -O ReleaseFast               (reported missing when absent)
Winner per tool+profile = variant that compiles AND runs correctly under the
profile with the lowest median run CPU time (size breaks ties). Only the
winner is recommended; losers are listed for evidence, not adopted.

Scaling:
  input   workload/call/array sources with the loop literal scaled
          0.1x / 1x / 2x (5x overflows the i32 total: Nirmal traps, C wraps UB); every tool must agree on the exit code per scale.
  workers 1/2/4 parallel processes of the 1x binary (process-level
          throughput; these binaries are single-threaded, so this is NOT
          thread scaling and is labelled as such).

Usage:
  NIRMAL_BIN=/path/to/kit/nirmal-self python3 benchmarks/low_resource.py
  ... --json --runs 5 --compile-runs 3 --workloads workload,call,array
Env: NIRMAL_BIN, CLANG, RUSTC, ZIG (same names as bench.py).
"""
import argparse, json, os, platform, resource, shutil, statistics, sys
import tempfile, time
from pathlib import Path

ROOT = Path(__file__).resolve().parent
SRC = ROOT / "src"
EXPECTED_EXIT = {"workload": 226, "call": 175, "branch": 94,
                 "divmod": 154, "array": 8, "float": 107}
# Loop literal scaled for input-scaling (first occurrence only).
SCALE_LITERAL = {"workload": "10000000", "call": "20000000", "array": "10000"}
PROFILES = {
    "tiny": {"cpus": 1, "as_mib": 64},
    "small": {"cpus": 1, "as_mib": 256},
    "standard": {"cpus": None, "as_mib": None},
}
CAP_GRID_MIB = [32, 44, 64, 96, 128, 192, 256, 384, 512, 768, 1024]


def run_once(cmd, profile, expected=None):
    """Fork/exec under profile; return dict(wall_s, cpu_s, rss_kib, exit)."""
    start = time.perf_counter()
    pid = os.fork()
    if pid == 0:
        try:
            if profile.get("as_mib"):
                cap = profile["as_mib"] * 1048576
                resource.setrlimit(resource.RLIMIT_AS, (cap, cap))
            if profile.get("cpus"):
                os.sched_setaffinity(0, set(range(profile["cpus"])))
            devnull = os.open(os.devnull, os.O_WRONLY)
            os.dup2(devnull, 1)
            os.dup2(devnull, 2)
            os.execvp(cmd[0], cmd)
        except OSError:
            os._exit(127)
    _, status, ru = os.wait4(pid, 0)
    code = os.waitstatus_to_exitcode(status)
    return {"wall_s": time.perf_counter() - start,
            "cpu_s": ru.ru_utime + ru.ru_stime,
            "rss_kib": ru.ru_maxrss, "exit": code,
            "ok": expected is None or code == expected}


def run_parallel(cmd, workers, expected):
    """workers copies at once; wall for the batch, summed CPU, max RSS."""
    start = time.perf_counter()
    pids = []
    for _ in range(workers):
        pid = os.fork()
        if pid == 0:
            try:
                devnull = os.open(os.devnull, os.O_WRONLY)
                os.dup2(devnull, 1)
                os.dup2(devnull, 2)
                os.execvp(cmd[0], cmd)
            except OSError:
                os._exit(127)
        pids.append(pid)
    cpu, rss, ok = 0.0, 0, True
    for pid in pids:
        _, status, ru = os.wait4(pid, 0)
        cpu += ru.ru_utime + ru.ru_stime
        rss = max(rss, ru.ru_maxrss)
        ok = ok and os.waitstatus_to_exitcode(status) == expected
    return {"wall_s": time.perf_counter() - start, "cpu_s": cpu,
            "rss_kib": rss, "ok": ok}


def median_of(samples, key):
    return round(statistics.median(s[key] for s in samples), 4)


def variants(stem, src_override=None):
    """tool -> {variant: build-command-template(out)->cmd or None if missing}"""
    nirmal = os.environ.get("NIRMAL_BIN") or str(
        ROOT.parent / "compiler/target/release/nirmal")
    if not Path(nirmal).exists():
        nirmal = shutil.which("nirmal") or nirmal
    clang = os.environ.get("CLANG", "clang")
    rustc = os.environ.get("RUSTC", "rustc")
    zig = os.environ.get("ZIG", "zig").split()
    src = src_override or {}
    extra = ["--single-core"] if stem == "array" else []

    def have(exe):
        return Path(exe).exists() or shutil.which(exe)

    tools = {
        "Nirmal": (nirmal, {"pure": lambda out: [nirmal, "build",
                    str(src.get("nirmal", SRC / f"{stem}.nirmal")),
                    "-o", str(out)] + extra}),
        "C (clang)": (clang, {
            "-O2": lambda out: [clang, "-O2",
                    str(src.get("c", SRC / f"{stem}.c")), "-o", str(out)],
            "-Os": lambda out: [clang, "-Os",
                    str(src.get("c", SRC / f"{stem}.c")), "-o", str(out)],
            "-O2 -march=native": lambda out: [clang, "-O2", "-march=native",
                    str(src.get("c", SRC / f"{stem}.c")), "-o", str(out)],
        }),
        "Rust": (rustc, {
            "-O": lambda out: [rustc, "-O",
                    str(src.get("rs", SRC / f"{stem}.rs")), "-o", str(out)],
            "-O opt-s+strip": lambda out: [rustc, "-O", "-C", "opt-level=s",
                    "-C", "strip=symbols",
                    str(src.get("rs", SRC / f"{stem}.rs")), "-o", str(out)],
        }),
        "Zig": (zig[0], {"ReleaseFast": lambda out: [*zig, "build-exe",
                    "-O", "ReleaseFast",
                    str(src.get("zig", SRC / f"{stem}.zig")),
                    f"-femit-bin={out}"]}),
    }
    return {name: (vars_ if have(probe) else None)
            for name, (probe, vars_) in tools.items()}


def measure_variant(build, profile, expected, args, td, tag):
    out = Path(td) / tag
    compiles = []
    for _ in range(args.compile_runs):
        out.unlink(missing_ok=True)
        r = run_once(build(out), profile, expected=0)
        if not r["ok"] or not out.is_file():
            return {"compile_ok": False, "compile_exit": r["exit"]}
        compiles.append(r)
    runs = [run_once([str(out)], profile, expected)
            for _ in range(args.runs)]
    if not all(r["ok"] for r in runs):
        return {"compile_ok": True, "run_ok": False,
                "run_exit": runs[0]["exit"], "size_bytes": out.stat().st_size}
    return {"compile_ok": True, "run_ok": True,
            "compile_wall_s": median_of(compiles, "wall_s"),
            "compile_cpu_s": median_of(compiles, "cpu_s"),
            "compile_rss_kib": int(statistics.median(
                c["rss_kib"] for c in compiles)),
            "run_wall_s": median_of(runs, "wall_s"),
            "run_cpu_s": median_of(runs, "cpu_s"),
            "run_rss_kib": int(statistics.median(r["rss_kib"] for r in runs)),
            "size_bytes": out.stat().st_size, "exit": expected,
            "_bin": str(out)}


def profile_matrix(stem, args, td):
    expected = EXPECTED_EXIT[stem]
    result = {}
    for pname, profile in PROFILES.items():
        result[pname] = {}
        for tool, vars_ in variants(stem).items():
            if vars_ is None:
                result[pname][tool] = {"missing": True}
                continue
            rows = {}
            for vname, build in vars_.items():
                tag = f"{stem}-{pname}-{tool}-{vname}".replace(" ", "_") \
                    .replace("(", "").replace(")", "").replace("/", "_")
                rows[vname] = measure_variant(build, profile, expected,
                                              args, td, tag)
            ok = {v: r for v, r in rows.items()
                  if r.get("compile_ok") and r.get("run_ok")}
            winner = min(ok, key=lambda v: (ok[v]["run_cpu_s"],
                                            ok[v]["size_bytes"])) if ok else None
            result[pname][tool] = {"variants": rows, "winner": winner}
    return result


def min_compile_cap(stem, td):
    """Smallest grid RLIMIT_AS (MiB, 1 CPU) at which the baseline variant
    compiles; None if even the largest grid cap fails."""
    result = {}
    for tool, vars_ in variants(stem).items():
        if vars_ is None:
            result[tool] = {"missing": True}
            continue
        build = next(iter(vars_.values()))
        found = None
        for cap in CAP_GRID_MIB:
            out = Path(td) / f"cap-{stem}-{tool}".replace(" ", "_")
            out.unlink(missing_ok=True)
            r = run_once(build(out), {"cpus": 1, "as_mib": cap}, expected=0)
            if r["ok"] and out.is_file():
                found = cap
                break
        result[tool] = {"min_as_mib_grid": found}
    return result


def scaled_sources(stem, factor, td):
    literal = SCALE_LITERAL[stem]
    scaled = str(int(int(literal) * factor))
    out = {}
    for ext in ("nirmal", "c", "rs", "zig"):
        text = (SRC / f"{stem}.{ext}").read_text(encoding="utf-8")
        # Rust/Zig sources write 10_000_000 with digit separators.
        underscored = f"{int(literal):_}"
        if literal in text:
            text = text.replace(literal, scaled, 1)
        elif underscored in text:
            text = text.replace(underscored, scaled, 1)
        else:
            return None
        tag = str(factor).replace(".", "_")  # rustc crate name rejects '.'
        path = Path(td) / f"{stem}-x{tag}.{ext}"
        path.write_text(text, encoding="utf-8")
        out[ext] = path
    return out


def input_scaling(stem, args, td):
    result = {}
    for factor in (0.1, 1.0, 2.0):  # 5x overflows i32 total: Nirmal traps (SIGILL), C UB wraps; see README
        src = None if factor == 1.0 else scaled_sources(stem, factor, td)
        if factor != 1.0 and src is None:
            result[str(factor)] = {"error": "scale literal not found"}
            continue
        rows, exits = {}, {}
        for tool, vars_ in variants(stem, src).items():
            if vars_ is None:
                rows[tool] = {"missing": True}
                continue
            build = next(iter(vars_.values()))
            out = Path(td) / f"scale-{stem}-{factor}-{tool}".replace(" ", "_")
            out.unlink(missing_ok=True)
            c = run_once(build(out), PROFILES["standard"], expected=0)
            if not c["ok"] or not out.is_file():
                rows[tool] = {"compile_ok": False, "compile_exit": c["exit"]}
                continue
            samples = [run_once([str(out)], PROFILES["standard"])
                       for _ in range(args.runs)]
            exits[tool] = samples[0]["exit"]
            rows[tool] = {"compile_ok": True,
                          "run_cpu_s": median_of(samples, "cpu_s"),
                          "run_wall_s": median_of(samples, "wall_s"),
                          "run_rss_kib": int(statistics.median(
                              s["rss_kib"] for s in samples)),
                          "size_bytes": out.stat().st_size,
                          "exit": samples[0]["exit"]}
        agree = len(set(exits.values())) == 1 and exits
        result[str(factor)] = {"tools": rows, "exit_agree": bool(agree),
                               "exits": exits}
    return result


def worker_scaling(stem, args, td):
    expected = EXPECTED_EXIT[stem]
    result = {}
    for tool, vars_ in variants(stem).items():
        if vars_ is None:
            result[tool] = {"missing": True}
            continue
        build = next(iter(vars_.values()))
        out = Path(td) / f"workers-{stem}-{tool}".replace(" ", "_")
        out.unlink(missing_ok=True)
        c = run_once(build(out), PROFILES["standard"], expected=0)
        if not c["ok"] or not out.is_file():
            result[tool] = {"compile_ok": False}
            continue
        # Each worker runs the binary 20x so the batch is long enough to
        # time; the shell loop is identical for every tool and every
        # iteration's exit code is checked.
        loop = (f'i=0; while [ $i -lt 20 ]; do "$1"; '
                f'[ $? -eq {expected} ] || exit 1; i=$((i+1)); done')
        rows = {}
        for workers in (1, 2, 4):
            samples = [run_parallel(["/bin/sh", "-c", loop, "sh", str(out)],
                                    workers, 0)
                       for _ in range(max(3, args.runs // 2))]
            rows[str(workers)] = {
                "batch_wall_s": median_of(samples, "wall_s"),
                "total_cpu_s": median_of(samples, "cpu_s"),
                "max_rss_kib": int(statistics.median(
                    s["rss_kib"] for s in samples)),
                "ok": all(s["ok"] for s in samples)}
        base = rows["1"]["batch_wall_s"]
        for workers, row in rows.items():
            row["throughput_vs_1"] = round(
                int(workers) * base / row["batch_wall_s"], 2) \
                if row["batch_wall_s"] else None
        result[tool] = rows
    return result


def strip_private(obj):
    if isinstance(obj, dict):
        return {k: strip_private(v) for k, v in obj.items()
                if not k.startswith("_")}
    return obj


def print_report(report):
    for stem, data in report["workloads"].items():
        print(f"\n## {stem} (expected exit {EXPECTED_EXIT[stem]})")
        for pname, tools in data["profiles"].items():
            prof = PROFILES[pname]
            print(f"\n### profile {pname} (cpus={prof['cpus']}, "
                  f"RLIMIT_AS={prof['as_mib']} MiB)")
            print("| Tool | Variant | Compile CPU s | Compile RSS KiB | "
                  "Run CPU s | Run RSS KiB | Size B | Winner |")
            print("|---|---|---|---|---|---|---|---|")
            for tool, entry in tools.items():
                if entry.get("missing"):
                    print(f"| {tool} | missing | | | | | | |")
                    continue
                for vname, r in entry["variants"].items():
                    win = "WINNER" if entry["winner"] == vname else ""
                    if not r.get("compile_ok"):
                        print(f"| {tool} | {vname} | compile FAIL "
                              f"(exit {r.get('compile_exit')}) | | | | | |")
                    elif not r.get("run_ok"):
                        print(f"| {tool} | {vname} | ok | | run FAIL "
                              f"(exit {r.get('run_exit')}) | | "
                              f"{r['size_bytes']} | |")
                    else:
                        print(f"| {tool} | {vname} | {r['compile_cpu_s']} | "
                              f"{r['compile_rss_kib']} | {r['run_cpu_s']} | "
                              f"{r['run_rss_kib']} | {r['size_bytes']} | "
                              f"{win} |")
        caps = data["min_compile_cap"]
        print("\nMin compile RLIMIT_AS grid (MiB, 1 CPU): " + ", ".join(
            f"{t}={'missing' if e.get('missing') else e['min_as_mib_grid']}"
            for t, e in caps.items()))
        if "input_scaling" in data:
            print("\nInput scaling (run CPU s median, exit agreement):")
            for factor, entry in data["input_scaling"].items():
                cells = []
                for tool, r in entry.get("tools", {}).items():
                    cells.append(f"{tool}=" + ("missing" if r.get("missing")
                                 else str(r.get("run_cpu_s", "FAIL"))))
                print(f"- {factor}x agree={entry.get('exit_agree')} "
                      f"exits={entry.get('exits')} " + " ".join(cells))
        if "worker_scaling" in data:
            print("\nWorker scaling (parallel processes, NOT threads; "
                  "throughput vs 1):")
            for tool, rows in data["worker_scaling"].items():
                if rows.get("missing") or rows.get("compile_ok") is False:
                    print(f"- {tool}: missing/compile FAIL")
                    continue
                print(f"- {tool}: " + " ".join(
                    f"{w}w={r['throughput_vs_1']}x"
                    f"(wall {r['batch_wall_s']}s,rss {r['max_rss_kib']}KiB)"
                    for w, r in rows.items()))


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--runs", type=int, default=5)
    ap.add_argument("--compile-runs", type=int, default=3)
    ap.add_argument("--json", action="store_true")
    ap.add_argument("--workloads", default="workload,call,array")
    ap.add_argument("--skip-scaling", action="store_true")
    args = ap.parse_args()
    if args.runs < 1 or args.compile_runs < 1:
        ap.error("sample counts must be positive")
    stems = [s.strip() for s in args.workloads.split(",") if s.strip()]
    for stem in stems:
        if stem not in EXPECTED_EXIT:
            ap.error(f"unknown workload {stem}")
    report = {"meta": {"machine": platform.machine(),
                       "system": platform.system(),
                       "cpus": os.cpu_count(), "runs": args.runs,
                       "compile_runs": args.compile_runs,
                       "profiles": PROFILES,
                       "note": "RLIMIT_AS caps virtual address space, not "
                               "RSS; worker scaling is parallel processes, "
                               "not threads; Nirmal traps ON, C overflow "
                               "UB, Rust -O checks off"},
              "workloads": {}}
    with tempfile.TemporaryDirectory(dir=Path.home()) as td:
        for stem in stems:
            data = {"profiles": profile_matrix(stem, args, td),
                    "min_compile_cap": min_compile_cap(stem, td)}
            if not args.skip_scaling and stem in SCALE_LITERAL:
                data["input_scaling"] = input_scaling(stem, args, td)
                data["worker_scaling"] = worker_scaling(stem, args, td)
            report["workloads"][stem] = strip_private(data)
    if args.json:
        print(json.dumps(report, indent=2))
    else:
        print_report(report)
    nirmal_missing = all(
        w["profiles"]["standard"]["Nirmal"].get("missing")
        for w in report["workloads"].values())
    return 1 if nirmal_missing else 0


if __name__ == "__main__":
    raise SystemExit(main())
