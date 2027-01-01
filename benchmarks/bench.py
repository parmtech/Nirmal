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


# ---------------------------------------------------------------------------
# Runtime-bound A/B algorithms (--ab): branch/array/divmod/call.
#
# Why runtime-bound: the constant fixtures in src/ let a compiler replace
# the whole loop with a closed form / loop summary (Nirmal call summary,
# GCC/Clang/Rust/Zig vectorized closed forms), so constant-fixture times
# measure process startup, not the loop. Here the bound arrives via argv,
# identical for every arm, so every arm runs the loop. Exit codes are
# computed by an independent Python oracle and checked on every sample.
#
# A = canonical algorithm (same as src/). B/C = algorithm variants,
# written identically in all four languages:
#   branch B: odd step fused with the forced halving ((3n+1)/2, count += 2)
#   branch C: mod-4 lookahead (n%4==0: n>>2,+2; n%4==2: n>>1,+1;
#             n%4==1: (3n+1)>>2,+3; n%4==3: (3n+1)>>1,+2), fewer
#             inner iterations (2.24M vs B 3.36M at bound 50000,
#             same total step count and exit; the 1e9 guard never
#             fires at this bound, total steps 5025114)
#   array  B: 4 accumulators, unroll by 4, guard once per pass
#   divmod B: incremental quotient/remainder counters, no div/mod in loop
#   divmod C: B with the remainder while as a single if (invariant
#             r < 13 before r += 7, so at most one subtraction);
#             identical per-iteration increments and guard timing
#   branch D: mod-16 lookahead, frequency-ordered decision tree
#             (odd residues first: 5 -> (3n+1)>>4,+5; 13 -> >>3,+4;
#             1/9 -> >>2,+3; 3/7/11/15 -> >>1,+2; even: 0 -> n>>4,+4;
#             8 -> n>>3,+3; 4/12 -> n>>2,+2; else n>>1,+1). Inner
#             iterations 1.78M vs C 2.24M vs mod-8 1.95M at bound
#             50000 (Python simulation), same step total/exit 94;
#             checked 3n+1 trap point unchanged
#   divmod D: 13-wide counters. Over 13 steps r returns to itself
#             (13*7 = 7*13), q += 7, and the summed increment is
#             13*q + 43 + r + sm(m) where sm(m) = 13*m + 91 minus
#             97*(m-83) when m > 83 (the m = i%97 wrap inside the
#             block); 43 + r is sum_k floor((r+7k)/13), k=1..13.
#             A block runs only when t + inc <= 1e9, so the guard
#             cannot fire inside it and per-iteration guard timing
#             is preserved exactly; otherwise one C-form step runs.
#             inc <= 70001220 and t <= 1e9, so t + inc cannot trap.
#   branch E: mod-32 lookahead, frequency-ordered tree (s==5 -> >>4
#             first, then (s&3)==3 odd >>1, 13/29 -> >>3, 21 -> >>5,
#             else odd >>2; even (s&3)==2 -> >>1, 0 -> >>5,
#             16 -> >>4, 8/24 -> >>3, else >>2). Inner iterations
#             1.723M vs D 1.775M at bound 50000 (Python simulation,
#             residue step verified against canonical steps for
#             n < 200000), same step total/exit 94; checked 3n+1
#             trap point unchanged. (s&1)/(s&3) forms, no srem.
#   divmod E: 65-wide counters with 13-wide fallback, then single
#             C-form steps. Over 65 steps r returns to itself,
#             q += 35, summed inc = 65q + 5r + 65m + 3270 minus
#             97(m-31) when m > 31; the 13-wide fallback is D's
#             block. A block runs only when t + inc <= 1e9, so
#             guard timing is preserved exactly. At bound
#             10000000: 140443 blocks of 65 + 52479 of 13 + 188978
#             singles (Python simulation, formulas verified for
#             every r/m against step simulation), exit 154.
#             inc65 <= 350012270 and t <= 1e9, so t + inc cannot
#             trap at this bound.
#   call   B: inlined add + incremental remainder counter, no call/mod
#   branch F: mod-64 lookahead, frequency-ordered tree
#             ((s&31)==5 -> (3n+1)>>4,+5 first, then (s&3)==3 -> >>1,
#             (s&15)==13 -> >>3, s==53 -> >>5,+6, s==21 -> >>6,+7,
#             else odd >>2; even (s&3)==2 -> >>1, 0 -> >>6,
#             32 -> >>5, (s&15)==0 -> >>4, (s&15)==8 -> >>3, else
#             >>2). Inner iterations 1,705,719 vs E 1,722,575 at
#             bound 50000 (Python simulation, residue step verified
#             against canonical steps for n < 500000), same step
#             total/exit 94; checked 3n+1 trap point unchanged.
#   divmod F: 130-wide counters with 65/13 fallback plus a
#             guard-region singles loop. Over 130 steps r returns
#             to itself, q += 70, m += 33 (mod 97), summed inc =
#             130q + 10r + 33m + 9742 minus 97(m-63) when m > 63
#             (verified for every r/m against step simulation).
#             Main loop runs while i <= lim-129 so every block
#             fits; the tail (<=129 steps) is single steps. When
#             t + 13q + 1225 > 1e9 no block can fit (inc13 <=
#             13q + 1225, its maximum extra over 13q), so single
#             steps run in an inner loop until t crosses 1e9 and
#             wraps, instead of recomputing inc65/inc13 per
#             single as E does; otherwise the 13 fallback is
#             guaranteed to fit and needs no guard test. Guard
#             timing is preserved exactly. At bound 10000000:
#             62,278 blocks of 130 + 15,886 of 65 + 52,473 of 13
#             + 189,121 singles in 26,885 guard-region entries
#             (Python simulation), exit 154. inc130 <= 700011941
#             and t <= 1e9 at this bound, so t + inc cannot trap;
#             at far larger bounds the wider inc can trap where
#             E's 65-wide inc would not.
#   branch G: mod-128 lookahead: F tree plus s==85 -> (3n+1)>>7,+8
#             (85 is the only new odd residue: 3*85+1 = 256, and
#             (s&63)==53/21 keep F's >>5/>>6), even s==0 -> >>7,+7,
#             s==64 -> >>6,+6, (s&63)==32 -> >>5,+5, rest as F.
#             Inner iterations 1,698,101 vs F 1,705,719 at bound
#             50000 (Python simulation, residue step verified
#             against canonical steps for n < 500000), same total
#             steps/exit 94; checked 3n+1 trap point unchanged.
#   divmod G: 195-wide counters with 65/13 fallback plus F's
#             guard-region singles loop. Over 195 steps r returns
#             to itself, q += 105, m += 1 (mod 97), summed
#             inc = 195q + 15r + m + 19513 minus 97 when m > 95
#             (verified for every r/m against step simulation;
#             195 = 2*97+1 makes the m coefficient 1, so the inc
#             needs one fewer multiply than F's 130-wide form).
#             Main loop while i <= lim-194 so every block fits;
#             tail (<=194 steps) single steps; guard region and
#             guaranteed-fit 13 fallback exactly as F. At bound
#             10000000: 40,096 blocks of 195 + 20,154 of 65 +
#             52,472 of 13 + 188,995 singles in 26,885
#             guard-region entries, 301,856 iterations vs F
#             319,758 and 237,820 inc attempts vs F 251,469
#             (Python simulation), exit 154. Wider chains
#             (260/390/520 with more fallbacks) cut iterations
#             further but add failed inc attempts and were not
#             taken. inc195 <= 1050019714 and t <= 1e9 at this
#             bound, so t + inc cannot trap; at far larger bounds
#             the wider inc can trap where F's would not.
#   branch H: F's mod-64 outcomes in a cheaper test tree (greedy
#             purity split on the measured residue frequencies):
#             (s&3)==1 first, then (s&7)==1 -> odd >>2, (s&15)==5
#             splits >>4 / s==21 >>6 / s==53 >>5, else >>3; the
#             (s&3)==3 half (48.9% of iterations) is one test from
#             the root via (s&1)==0, and the even subtree splits
#             (s&3)/(s&7)/(s&15)/(s&31)/s==0. Same outcomes for
#             every residue, same 1,705,719 iterations and exit 94,
#             but 4,241,761 mask tests vs F's 5,499,907 at bound
#             50000 (Python simulation, -23%); checked 3n+1 trap
#             point unchanged.
#   divmod H: G's 195-wide blocks with the m update in the
#             single-if form the singles already use (m += 1;
#             if m == 97 { m = 0; } instead of m<96 ? m+1 : m-96;
#             identical on the reachable m in 0..96 invariant).
#             Same blocks, iterations, inc attempts and exit 154
#             as G; only the update's code shape changes.
# Every variant must produce the same exit code (asserted from the
# oracle); a variant is kept only where it measurably wins, per the
# verdict lines.
#
# Nirmal pure driver takes no -O2 flag (its backend is the optimizer).
# Safety arms are labelled, never mixed silently: Nirmal always traps on
# i32 overflow; gcc-trapv / rust-checked / zig-safe are the safety-matched
# peers; gcc/clang/rust/zig-fast run with overflow checks off (C overflow
# is UB there). Missing toolchains are reported missing, never guessed.
AB_BOUNDS = {"branch": 50000, "array": 10000, "divmod": 10000000,
             "call": 20000000}
AB_SAFETY_ARMS = {"nirmal", "gcc-trapv", "rust-checked", "zig-safe"}

_NIRMAL_PARSE = """
ਕੰਮ ਸੰਖਿਆਪੜ੍ਹੋ(s: ਲਿਖਤ) -> ਪੂਰਨ੩੨ {
    ਬਦਲ v = 0;
    ਬਦਲ i = 0;
    ਜਦਤੱਕ i < ਲੰਬਾਈ(s) {
        ਰੱਖ b = ਬਾਈਟ(s, i);
        ਜੇ b < 48 || b > 57 { ਵਾਪਸ -1; }
        v = v * 10 + (b - 48);
        i = i + 1;
    }
    ਵਾਪਸ v;
}
"""

AB_SOURCES = {
    "branch": {
        "A": {
            "nirmal": _NIRMAL_PARSE + """
ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {
    ਬਦਲ ਸੀਮਾ = ਸੰਖਿਆਪੜ੍ਹੋ(ਦਲੀਲ(1));
    ਬਦਲ ਗਿਣਤੀ: ਪੂਰਨ੩੨ = 1;
    ਬਦਲ ਕੁੱਲ: ਪੂਰਨ੩੨ = 0;
    ਜਦਤੱਕ ਗਿਣਤੀ <= ਸੀਮਾ {
        ਬਦਲ ਅ: ਪੂਰਨ੩੨ = ਗਿਣਤੀ;
        ਜਦਤੱਕ ਅ > 1 {
            ਜੇ ਅ % 2 == 0 { ਅ = ਅ / 2; } ਨਹੀਂਤਾਂ { ਅ = ਅ * 3 + 1; }
            ਕੁੱਲ = ਕੁੱਲ + 1;
            ਜੇ ਕੁੱਲ > 1000000000 { ਕੁੱਲ = ਕੁੱਲ % 1000003; }
        }
        ਗਿਣਤੀ = ਗਿਣਤੀ + 1;
    }
    ਵਾਪਸ ਕੁੱਲ % 251;
}
""",
            "c": """
#include <stdint.h>
#include <stdlib.h>
int main(int argc, char **argv) { int32_t lim = atoi(argv[1]); int32_t t = 0;
  for (int32_t i = 1; i <= lim; i++) { int32_t n = i;
    while (n > 1) { n = (n % 2 == 0) ? n / 2 : n * 3 + 1; t++;
      if (t > 1000000000) t %= 1000003; } }
  return t % 251; }
""",
            "rs": """
fn main() { let lim: i32 = std::env::args().nth(1).unwrap().parse().unwrap();
  let mut t: i32 = 0; let mut i: i32 = 1;
  while i <= lim { let mut n = i;
    while n > 1 { n = if n % 2 == 0 { n / 2 } else { n * 3 + 1 }; t += 1;
      if t > 1_000_000_000 { t %= 1_000_003; } }
    i += 1; }
  std::process::exit(t % 251); }
""",
            "zig": """
const std = @import("std");
pub fn main() u8 { var it = std.process.args(); _ = it.next();
  const lim = std.fmt.parseInt(i32, it.next() orelse return 2, 10) catch return 2;
  var t: i32 = 0; var i: i32 = 1;
  while (i <= lim) : (i += 1) { var n = i;
    while (n > 1) { n = if (@mod(n, 2) == 0) @divTrunc(n, 2) else n * 3 + 1; t += 1;
      if (t > 1_000_000_000) t = @mod(t, 1_000_003); } }
  return @intCast(@mod(t, 251)); }
""",
        },
        "B": {
            "nirmal": _NIRMAL_PARSE + """
ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {
    ਬਦਲ ਸੀਮਾ = ਸੰਖਿਆਪੜ੍ਹੋ(ਦਲੀਲ(1));
    ਬਦਲ ਗਿਣਤੀ: ਪੂਰਨ੩੨ = 1;
    ਬਦਲ ਕੁੱਲ: ਪੂਰਨ੩੨ = 0;
    ਜਦਤੱਕ ਗਿਣਤੀ <= ਸੀਮਾ {
        ਬਦਲ ਅ: ਪੂਰਨ੩੨ = ਗਿਣਤੀ;
        ਜਦਤੱਕ ਅ > 1 {
            ਜੇ ਅ % 2 == 0 { ਅ = ਅ / 2; ਕੁੱਲ = ਕੁੱਲ + 1; }
            ਨਹੀਂਤਾਂ { ਅ = (ਅ * 3 + 1) / 2; ਕੁੱਲ = ਕੁੱਲ + 2; }
            ਜੇ ਕੁੱਲ > 1000000000 { ਕੁੱਲ = ਕੁੱਲ % 1000003; }
        }
        ਗਿਣਤੀ = ਗਿਣਤੀ + 1;
    }
    ਵਾਪਸ ਕੁੱਲ % 251;
}
""",
            "c": """
#include <stdint.h>
#include <stdlib.h>
int main(int argc, char **argv) { int32_t lim = atoi(argv[1]); int32_t t = 0;
  for (int32_t i = 1; i <= lim; i++) { int32_t n = i;
    while (n > 1) { if (n % 2 == 0) { n /= 2; t += 1; }
      else { n = (n * 3 + 1) / 2; t += 2; }
      if (t > 1000000000) t %= 1000003; } }
  return t % 251; }
""",
            "rs": """
fn main() { let lim: i32 = std::env::args().nth(1).unwrap().parse().unwrap();
  let mut t: i32 = 0; let mut i: i32 = 1;
  while i <= lim { let mut n = i;
    while n > 1 { if n % 2 == 0 { n /= 2; t += 1; }
      else { n = (n * 3 + 1) / 2; t += 2; }
      if t > 1_000_000_000 { t %= 1_000_003; } }
    i += 1; }
  std::process::exit(t % 251); }
""",
            "zig": """
const std = @import("std");
pub fn main() u8 { var it = std.process.args(); _ = it.next();
  const lim = std.fmt.parseInt(i32, it.next() orelse return 2, 10) catch return 2;
  var t: i32 = 0; var i: i32 = 1;
  while (i <= lim) : (i += 1) { var n = i;
    while (n > 1) { if (@mod(n, 2) == 0) { n = @divTrunc(n, 2); t += 1; }
      else { n = @divTrunc(n * 3 + 1, 2); t += 2; }
      if (t > 1_000_000_000) t = @mod(t, 1_000_003); } }
  return @intCast(@mod(t, 251)); }
""",
        },
        "C": {
            "nirmal": _NIRMAL_PARSE + """
ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {
    ਬਦਲ ਸੀਮਾ = ਸੰਖਿਆਪੜ੍ਹੋ(ਦਲੀਲ(1));
    ਬਦਲ ਗਿਣਤੀ: ਪੂਰਨ੩੨ = 1;
    ਬਦਲ ਕੁੱਲ: ਪੂਰਨ੩੨ = 0;
    ਜਦਤੱਕ ਗਿਣਤੀ <= ਸੀਮਾ {
        ਬਦਲ ਅ: ਪੂਰਨ੩੨ = ਗਿਣਤੀ;
        ਜਦਤੱਕ ਅ > 1 {
            ਬਦਲ s: ਪੂਰਨ੩੨ = ਅ & 3;
            ਜੇ s == 0 { ਅ = ਅ >> 2; ਕੁੱਲ = ਕੁੱਲ + 2; }
            ਨਹੀਂਤਾਂ ਜੇ s == 2 { ਅ = ਅ >> 1; ਕੁੱਲ = ਕੁੱਲ + 1; }
            ਨਹੀਂਤਾਂ ਜੇ s == 1 { ਅ = (ਅ * 3 + 1) >> 2; ਕੁੱਲ = ਕੁੱਲ + 3; }
            ਨਹੀਂਤਾਂ { ਅ = (ਅ * 3 + 1) >> 1; ਕੁੱਲ = ਕੁੱਲ + 2; }
            ਜੇ ਕੁੱਲ > 1000000000 { ਕੁੱਲ = ਕੁੱਲ % 1000003; }
        }
        ਗਿਣਤੀ = ਗਿਣਤੀ + 1;
    }
    ਵਾਪਸ ਕੁੱਲ % 251;
}
""",
            "c": """
#include <stdint.h>
#include <stdlib.h>
int main(int argc, char **argv) { int32_t lim = atoi(argv[1]); int32_t t = 0;
  for (int32_t i = 1; i <= lim; i++) { int32_t n = i;
    while (n > 1) { int32_t s = n & 3;
      if (s == 0) { n >>= 2; t += 2; }
      else if (s == 2) { n >>= 1; t += 1; }
      else if (s == 1) { n = (n * 3 + 1) >> 2; t += 3; }
      else { n = (n * 3 + 1) >> 1; t += 2; }
      if (t > 1000000000) t %= 1000003; } }
  return t % 251; }
""",
            "rs": """
fn main() { let lim: i32 = std::env::args().nth(1).unwrap().parse().unwrap();
  let mut t: i32 = 0; let mut i: i32 = 1;
  while i <= lim { let mut n = i;
    while n > 1 { let s = n & 3;
      if s == 0 { n >>= 2; t += 2; }
      else if s == 2 { n >>= 1; t += 1; }
      else if s == 1 { n = (n * 3 + 1) >> 2; t += 3; }
      else { n = (n * 3 + 1) >> 1; t += 2; }
      if t > 1_000_000_000 { t %= 1_000_003; } }
    i += 1; }
  std::process::exit(t % 251); }
""",
            "zig": """
const std = @import("std");
pub fn main() u8 { var it = std.process.args(); _ = it.next();
  const lim = std.fmt.parseInt(i32, it.next() orelse return 2, 10) catch return 2;
  var t: i32 = 0; var i: i32 = 1;
  while (i <= lim) : (i += 1) { var n = i;
    while (n > 1) { const s = n & 3;
      if (s == 0) { n >>= 2; t += 2; }
      else if (s == 2) { n >>= 1; t += 1; }
      else if (s == 1) { n = (n * 3 + 1) >> 2; t += 3; }
      else { n = (n * 3 + 1) >> 1; t += 2; }
      if (t > 1_000_000_000) t = @mod(t, 1_000_003); } }
  return @intCast(@mod(t, 251)); }
""",
        },
        "D": {
            "nirmal": _NIRMAL_PARSE + """
ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {
    ਬਦਲ ਸੀਮਾ = ਸੰਖਿਆਪੜ੍ਹੋ(ਦਲੀਲ(1));
    ਬਦਲ ਗਿਣਤੀ: ਪੂਰਨ੩੨ = 1;
    ਬਦਲ ਕੁੱਲ: ਪੂਰਨ੩੨ = 0;
    ਜਦਤੱਕ ਗਿਣਤੀ <= ਸੀਮਾ {
        ਬਦਲ ਅ: ਪੂਰਨ੩੨ = ਗਿਣਤੀ;
        ਜਦਤੱਕ ਅ > 1 {
            ਬਦਲ s: ਪੂਰਨ੩੨ = ਅ & 15;
            ਜੇ s % 2 == 1 {
                ਜੇ s == 5 { ਅ = (ਅ * 3 + 1) >> 4; ਕੁੱਲ = ਕੁੱਲ + 5; }
                ਨਹੀਂਤਾਂ ਜੇ s == 13 { ਅ = (ਅ * 3 + 1) >> 3; ਕੁੱਲ = ਕੁੱਲ + 4; }
                ਨਹੀਂਤਾਂ ਜੇ (s & 7) == 1 { ਅ = (ਅ * 3 + 1) >> 2; ਕੁੱਲ = ਕੁੱਲ + 3; }
                ਨਹੀਂਤਾਂ { ਅ = (ਅ * 3 + 1) >> 1; ਕੁੱਲ = ਕੁੱਲ + 2; }
            } ਨਹੀਂਤਾਂ {
                ਜੇ s == 0 { ਅ = ਅ >> 4; ਕੁੱਲ = ਕੁੱਲ + 4; }
                ਨਹੀਂਤਾਂ ਜੇ s == 8 { ਅ = ਅ >> 3; ਕੁੱਲ = ਕੁੱਲ + 3; }
                ਨਹੀਂਤਾਂ ਜੇ (s & 3) == 0 { ਅ = ਅ >> 2; ਕੁੱਲ = ਕੁੱਲ + 2; }
                ਨਹੀਂਤਾਂ { ਅ = ਅ >> 1; ਕੁੱਲ = ਕੁੱਲ + 1; }
            }
            ਜੇ ਕੁੱਲ > 1000000000 { ਕੁੱਲ = ਕੁੱਲ % 1000003; }
        }
        ਗਿਣਤੀ = ਗਿਣਤੀ + 1;
    }
    ਵਾਪਸ ਕੁੱਲ % 251;
}
""",
            "c": """
#include <stdint.h>
#include <stdlib.h>
int main(int argc, char **argv) { int32_t lim = atoi(argv[1]); int32_t t = 0;
  for (int32_t i = 1; i <= lim; i++) { int32_t n = i;
    while (n > 1) { int32_t s = n & 15;
      if (s % 2 == 1) {
        if (s == 5) { n = (n * 3 + 1) >> 4; t += 5; }
        else if (s == 13) { n = (n * 3 + 1) >> 3; t += 4; }
        else if ((s & 7) == 1) { n = (n * 3 + 1) >> 2; t += 3; }
        else { n = (n * 3 + 1) >> 1; t += 2; } }
      else {
        if (s == 0) { n >>= 4; t += 4; }
        else if (s == 8) { n >>= 3; t += 3; }
        else if ((s & 3) == 0) { n >>= 2; t += 2; }
        else { n >>= 1; t += 1; } }
      if (t > 1000000000) t %= 1000003; } }
  return t % 251; }
""",
            "rs": """
fn main() { let lim: i32 = std::env::args().nth(1).unwrap().parse().unwrap();
  let mut t: i32 = 0; let mut i: i32 = 1;
  while i <= lim { let mut n = i;
    while n > 1 { let s = n & 15;
      if s % 2 == 1 {
        if s == 5 { n = (n * 3 + 1) >> 4; t += 5; }
        else if s == 13 { n = (n * 3 + 1) >> 3; t += 4; }
        else if (s & 7) == 1 { n = (n * 3 + 1) >> 2; t += 3; }
        else { n = (n * 3 + 1) >> 1; t += 2; } }
      else {
        if s == 0 { n >>= 4; t += 4; }
        else if s == 8 { n >>= 3; t += 3; }
        else if (s & 3) == 0 { n >>= 2; t += 2; }
        else { n >>= 1; t += 1; } }
      if t > 1_000_000_000 { t %= 1_000_003; } }
    i += 1; }
  std::process::exit(t % 251); }
""",
            "zig": """
const std = @import("std");
pub fn main() u8 { var it = std.process.args(); _ = it.next();
  const lim = std.fmt.parseInt(i32, it.next() orelse return 2, 10) catch return 2;
  var t: i32 = 0; var i: i32 = 1;
  while (i <= lim) : (i += 1) { var n = i;
    while (n > 1) { const s = n & 15;
      if (@mod(s, 2) == 1) {
        if (s == 5) { n = (n * 3 + 1) >> 4; t += 5; }
        else if (s == 13) { n = (n * 3 + 1) >> 3; t += 4; }
        else if ((s & 7) == 1) { n = (n * 3 + 1) >> 2; t += 3; }
        else { n = (n * 3 + 1) >> 1; t += 2; } }
      else {
        if (s == 0) { n >>= 4; t += 4; }
        else if (s == 8) { n >>= 3; t += 3; }
        else if ((s & 3) == 0) { n >>= 2; t += 2; }
        else { n >>= 1; t += 1; } }
      if (t > 1_000_000_000) t = @mod(t, 1_000_003); } }
  return @intCast(@mod(t, 251)); }
""",
        },
        "E": {
            "nirmal": _NIRMAL_PARSE + """
ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {
    ਬਦਲ ਸੀਮਾ = ਸੰਖਿਆਪੜ੍ਹੋ(ਦਲੀਲ(1));
    ਬਦਲ ਗਿਣਤੀ: ਪੂਰਨ੩੨ = 1;
    ਬਦਲ ਕੁੱਲ: ਪੂਰਨ੩੨ = 0;
    ਜਦਤੱਕ ਗਿਣਤੀ <= ਸੀਮਾ {
        ਬਦਲ ਅ: ਪੂਰਨ੩੨ = ਗਿਣਤੀ;
        ਜਦਤੱਕ ਅ > 1 {
            ਬਦਲ s: ਪੂਰਨ੩੨ = ਅ & 31;
            ਜੇ s == 5 { ਅ = (ਅ * 3 + 1) >> 4; ਕੁੱਲ = ਕੁੱਲ + 5; }
            ਨਹੀਂਤਾਂ ਜੇ (s & 3) == 3 { ਅ = (ਅ * 3 + 1) >> 1; ਕੁੱਲ = ਕੁੱਲ + 2; }
            ਨਹੀਂਤਾਂ ਜੇ (s & 15) == 13 { ਅ = (ਅ * 3 + 1) >> 3; ਕੁੱਲ = ਕੁੱਲ + 4; }
            ਨਹੀਂਤਾਂ ਜੇ s == 21 { ਅ = (ਅ * 3 + 1) >> 5; ਕੁੱਲ = ਕੁੱਲ + 6; }
            ਨਹੀਂਤਾਂ ਜੇ (s & 1) != 0 { ਅ = (ਅ * 3 + 1) >> 2; ਕੁੱਲ = ਕੁੱਲ + 3; }
            ਨਹੀਂਤਾਂ {
                ਜੇ (s & 3) == 2 { ਅ = ਅ >> 1; ਕੁੱਲ = ਕੁੱਲ + 1; }
                ਨਹੀਂਤਾਂ ਜੇ s == 0 { ਅ = ਅ >> 5; ਕੁੱਲ = ਕੁੱਲ + 5; }
                ਨਹੀਂਤਾਂ ਜੇ s == 16 { ਅ = ਅ >> 4; ਕੁੱਲ = ਕੁੱਲ + 4; }
                ਨਹੀਂਤਾਂ ਜੇ (s & 15) == 8 { ਅ = ਅ >> 3; ਕੁੱਲ = ਕੁੱਲ + 3; }
                ਨਹੀਂਤਾਂ { ਅ = ਅ >> 2; ਕੁੱਲ = ਕੁੱਲ + 2; }
            }
            ਜੇ ਕੁੱਲ > 1000000000 { ਕੁੱਲ = ਕੁੱਲ % 1000003; }
        }
        ਗਿਣਤੀ = ਗਿਣਤੀ + 1;
    }
    ਵਾਪਸ ਕੁੱਲ % 251;
}
""",
            "c": """
#include <stdint.h>
#include <stdlib.h>
int main(int argc, char **argv) { int32_t lim = atoi(argv[1]); int32_t t = 0;
  for (int32_t i = 1; i <= lim; i++) { int32_t n = i;
    while (n > 1) { int32_t s = n & 31;
      if (s == 5) { n = (n * 3 + 1) >> 4; t += 5; }
      else if ((s & 3) == 3) { n = (n * 3 + 1) >> 1; t += 2; }
      else if ((s & 15) == 13) { n = (n * 3 + 1) >> 3; t += 4; }
      else if (s == 21) { n = (n * 3 + 1) >> 5; t += 6; }
      else if ((s & 1) != 0) { n = (n * 3 + 1) >> 2; t += 3; }
      else {
        if ((s & 3) == 2) { n >>= 1; t += 1; }
        else if (s == 0) { n >>= 5; t += 5; }
        else if (s == 16) { n >>= 4; t += 4; }
        else if ((s & 15) == 8) { n >>= 3; t += 3; }
        else { n >>= 2; t += 2; } }
      if (t > 1000000000) t %= 1000003; } }
  return t % 251; }
""",
            "rs": """
fn main() { let lim: i32 = std::env::args().nth(1).unwrap().parse().unwrap();
  let mut t: i32 = 0; let mut i: i32 = 1;
  while i <= lim { let mut n = i;
    while n > 1 { let s = n & 31;
      if s == 5 { n = (n * 3 + 1) >> 4; t += 5; }
      else if (s & 3) == 3 { n = (n * 3 + 1) >> 1; t += 2; }
      else if (s & 15) == 13 { n = (n * 3 + 1) >> 3; t += 4; }
      else if s == 21 { n = (n * 3 + 1) >> 5; t += 6; }
      else if (s & 1) != 0 { n = (n * 3 + 1) >> 2; t += 3; }
      else {
        if (s & 3) == 2 { n >>= 1; t += 1; }
        else if s == 0 { n >>= 5; t += 5; }
        else if s == 16 { n >>= 4; t += 4; }
        else if (s & 15) == 8 { n >>= 3; t += 3; }
        else { n >>= 2; t += 2; } }
      if t > 1_000_000_000 { t %= 1_000_003; } }
    i += 1; }
  std::process::exit(t % 251); }
""",
            "zig": """
const std = @import("std");
pub fn main() u8 { var it = std.process.args(); _ = it.next();
  const lim = std.fmt.parseInt(i32, it.next() orelse return 2, 10) catch return 2;
  var t: i32 = 0; var i: i32 = 1;
  while (i <= lim) : (i += 1) { var n = i;
    while (n > 1) { const s = n & 31;
      if (s == 5) { n = (n * 3 + 1) >> 4; t += 5; }
      else if ((s & 3) == 3) { n = (n * 3 + 1) >> 1; t += 2; }
      else if ((s & 15) == 13) { n = (n * 3 + 1) >> 3; t += 4; }
      else if (s == 21) { n = (n * 3 + 1) >> 5; t += 6; }
      else if ((s & 1) != 0) { n = (n * 3 + 1) >> 2; t += 3; }
      else {
        if ((s & 3) == 2) { n >>= 1; t += 1; }
        else if (s == 0) { n >>= 5; t += 5; }
        else if (s == 16) { n >>= 4; t += 4; }
        else if ((s & 15) == 8) { n >>= 3; t += 3; }
        else { n >>= 2; t += 2; } }
      if (t > 1_000_000_000) t = @mod(t, 1_000_003); } }
  return @intCast(@mod(t, 251)); }
""",
        },
        "F": {
            "nirmal": _NIRMAL_PARSE + """
ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {
    ਬਦਲ ਸੀਮਾ = ਸੰਖਿਆਪੜ੍ਹੋ(ਦਲੀਲ(1));
    ਬਦਲ ਗਿਣਤੀ: ਪੂਰਨ੩੨ = 1;
    ਬਦਲ ਕੁੱਲ: ਪੂਰਨ੩੨ = 0;
    ਜਦਤੱਕ ਗਿਣਤੀ <= ਸੀਮਾ {
        ਬਦਲ ਅ: ਪੂਰਨ੩੨ = ਗਿਣਤੀ;
        ਜਦਤੱਕ ਅ > 1 {
            ਬਦਲ s: ਪੂਰਨ੩੨ = ਅ & 63;
            ਜੇ (s & 31) == 5 { ਅ = (ਅ * 3 + 1) >> 4; ਕੁੱਲ = ਕੁੱਲ + 5; }
            ਨਹੀਂਤਾਂ ਜੇ (s & 3) == 3 { ਅ = (ਅ * 3 + 1) >> 1; ਕੁੱਲ = ਕੁੱਲ + 2; }
            ਨਹੀਂਤਾਂ ਜੇ (s & 15) == 13 { ਅ = (ਅ * 3 + 1) >> 3; ਕੁੱਲ = ਕੁੱਲ + 4; }
            ਨਹੀਂਤਾਂ ਜੇ s == 53 { ਅ = (ਅ * 3 + 1) >> 5; ਕੁੱਲ = ਕੁੱਲ + 6; }
            ਨਹੀਂਤਾਂ ਜੇ s == 21 { ਅ = (ਅ * 3 + 1) >> 6; ਕੁੱਲ = ਕੁੱਲ + 7; }
            ਨਹੀਂਤਾਂ ਜੇ (s & 1) != 0 { ਅ = (ਅ * 3 + 1) >> 2; ਕੁੱਲ = ਕੁੱਲ + 3; }
            ਨਹੀਂਤਾਂ {
                ਜੇ (s & 3) == 2 { ਅ = ਅ >> 1; ਕੁੱਲ = ਕੁੱਲ + 1; }
                ਨਹੀਂਤਾਂ ਜੇ s == 0 { ਅ = ਅ >> 6; ਕੁੱਲ = ਕੁੱਲ + 6; }
                ਨਹੀਂਤਾਂ ਜੇ s == 32 { ਅ = ਅ >> 5; ਕੁੱਲ = ਕੁੱਲ + 5; }
                ਨਹੀਂਤਾਂ ਜੇ (s & 15) == 0 { ਅ = ਅ >> 4; ਕੁੱਲ = ਕੁੱਲ + 4; }
                ਨਹੀਂਤਾਂ ਜੇ (s & 15) == 8 { ਅ = ਅ >> 3; ਕੁੱਲ = ਕੁੱਲ + 3; }
                ਨਹੀਂਤਾਂ { ਅ = ਅ >> 2; ਕੁੱਲ = ਕੁੱਲ + 2; }
            }
            ਜੇ ਕੁੱਲ > 1000000000 { ਕੁੱਲ = ਕੁੱਲ % 1000003; }
        }
        ਗਿਣਤੀ = ਗਿਣਤੀ + 1;
    }
    ਵਾਪਸ ਕੁੱਲ % 251;
}
""",
            "c": """
#include <stdint.h>
#include <stdlib.h>
int main(int argc, char **argv) { int32_t lim = atoi(argv[1]); int32_t t = 0;
  for (int32_t i = 1; i <= lim; i++) { int32_t n = i;
    while (n > 1) { int32_t s = n & 63;
      if ((s & 31) == 5) { n = (n * 3 + 1) >> 4; t += 5; }
      else if ((s & 3) == 3) { n = (n * 3 + 1) >> 1; t += 2; }
      else if ((s & 15) == 13) { n = (n * 3 + 1) >> 3; t += 4; }
      else if (s == 53) { n = (n * 3 + 1) >> 5; t += 6; }
      else if (s == 21) { n = (n * 3 + 1) >> 6; t += 7; }
      else if ((s & 1) != 0) { n = (n * 3 + 1) >> 2; t += 3; }
      else {
        if ((s & 3) == 2) { n >>= 1; t += 1; }
        else if (s == 0) { n >>= 6; t += 6; }
        else if (s == 32) { n >>= 5; t += 5; }
        else if ((s & 15) == 0) { n >>= 4; t += 4; }
        else if ((s & 15) == 8) { n >>= 3; t += 3; }
        else { n >>= 2; t += 2; } }
      if (t > 1000000000) t %= 1000003; } }
  return t % 251; }
""",
            "rs": """
fn main() { let lim: i32 = std::env::args().nth(1).unwrap().parse().unwrap();
  let mut t: i32 = 0; let mut i: i32 = 1;
  while i <= lim { let mut n = i;
    while n > 1 { let s = n & 63;
      if (s & 31) == 5 { n = (n * 3 + 1) >> 4; t += 5; }
      else if (s & 3) == 3 { n = (n * 3 + 1) >> 1; t += 2; }
      else if (s & 15) == 13 { n = (n * 3 + 1) >> 3; t += 4; }
      else if s == 53 { n = (n * 3 + 1) >> 5; t += 6; }
      else if s == 21 { n = (n * 3 + 1) >> 6; t += 7; }
      else if (s & 1) != 0 { n = (n * 3 + 1) >> 2; t += 3; }
      else {
        if (s & 3) == 2 { n >>= 1; t += 1; }
        else if s == 0 { n >>= 6; t += 6; }
        else if s == 32 { n >>= 5; t += 5; }
        else if (s & 15) == 0 { n >>= 4; t += 4; }
        else if (s & 15) == 8 { n >>= 3; t += 3; }
        else { n >>= 2; t += 2; } }
      if t > 1_000_000_000 { t %= 1_000_003; } }
    i += 1; }
  std::process::exit(t % 251); }
""",
            "zig": """
const std = @import("std");
pub fn main() u8 { var it = std.process.args(); _ = it.next();
  const lim = std.fmt.parseInt(i32, it.next() orelse return 2, 10) catch return 2;
  var t: i32 = 0; var i: i32 = 1;
  while (i <= lim) : (i += 1) { var n = i;
    while (n > 1) { const s = n & 63;
      if ((s & 31) == 5) { n = (n * 3 + 1) >> 4; t += 5; }
      else if ((s & 3) == 3) { n = (n * 3 + 1) >> 1; t += 2; }
      else if ((s & 15) == 13) { n = (n * 3 + 1) >> 3; t += 4; }
      else if (s == 53) { n = (n * 3 + 1) >> 5; t += 6; }
      else if (s == 21) { n = (n * 3 + 1) >> 6; t += 7; }
      else if ((s & 1) != 0) { n = (n * 3 + 1) >> 2; t += 3; }
      else {
        if ((s & 3) == 2) { n >>= 1; t += 1; }
        else if (s == 0) { n >>= 6; t += 6; }
        else if (s == 32) { n >>= 5; t += 5; }
        else if ((s & 15) == 0) { n >>= 4; t += 4; }
        else if ((s & 15) == 8) { n >>= 3; t += 3; }
        else { n >>= 2; t += 2; } }
      if (t > 1_000_000_000) t = @mod(t, 1_000_003); } }
  return @intCast(@mod(t, 251)); }
""",
        },
        "G": {
            "nirmal": _NIRMAL_PARSE + """
ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {
    ਬਦਲ ਸੀਮਾ = ਸੰਖਿਆਪੜ੍ਹੋ(ਦਲੀਲ(1));
    ਬਦਲ ਗਿਣਤੀ: ਪੂਰਨ੩੨ = 1;
    ਬਦਲ ਕੁੱਲ: ਪੂਰਨ੩੨ = 0;
    ਜਦਤੱਕ ਗਿਣਤੀ <= ਸੀਮਾ {
        ਬਦਲ ਅ: ਪੂਰਨ੩੨ = ਗਿਣਤੀ;
        ਜਦਤੱਕ ਅ > 1 {
            ਬਦਲ s: ਪੂਰਨ੩੨ = ਅ & 127;
            ਜੇ (s & 31) == 5 { ਅ = (ਅ * 3 + 1) >> 4; ਕੁੱਲ = ਕੁੱਲ + 5; }
            ਨਹੀਂਤਾਂ ਜੇ (s & 3) == 3 { ਅ = (ਅ * 3 + 1) >> 1; ਕੁੱਲ = ਕੁੱਲ + 2; }
            ਨਹੀਂਤਾਂ ਜੇ (s & 15) == 13 { ਅ = (ਅ * 3 + 1) >> 3; ਕੁੱਲ = ਕੁੱਲ + 4; }
            ਨਹੀਂਤਾਂ ਜੇ s == 85 { ਅ = (ਅ * 3 + 1) >> 7; ਕੁੱਲ = ਕੁੱਲ + 8; }
            ਨਹੀਂਤਾਂ ਜੇ (s & 63) == 53 { ਅ = (ਅ * 3 + 1) >> 5; ਕੁੱਲ = ਕੁੱਲ + 6; }
            ਨਹੀਂਤਾਂ ਜੇ (s & 63) == 21 { ਅ = (ਅ * 3 + 1) >> 6; ਕੁੱਲ = ਕੁੱਲ + 7; }
            ਨਹੀਂਤਾਂ ਜੇ (s & 1) != 0 { ਅ = (ਅ * 3 + 1) >> 2; ਕੁੱਲ = ਕੁੱਲ + 3; }
            ਨਹੀਂਤਾਂ {
                ਜੇ (s & 3) == 2 { ਅ = ਅ >> 1; ਕੁੱਲ = ਕੁੱਲ + 1; }
                ਨਹੀਂਤਾਂ ਜੇ s == 0 { ਅ = ਅ >> 7; ਕੁੱਲ = ਕੁੱਲ + 7; }
                ਨਹੀਂਤਾਂ ਜੇ s == 64 { ਅ = ਅ >> 6; ਕੁੱਲ = ਕੁੱਲ + 6; }
                ਨਹੀਂਤਾਂ ਜੇ (s & 63) == 32 { ਅ = ਅ >> 5; ਕੁੱਲ = ਕੁੱਲ + 5; }
                ਨਹੀਂਤਾਂ ਜੇ (s & 15) == 0 { ਅ = ਅ >> 4; ਕੁੱਲ = ਕੁੱਲ + 4; }
                ਨਹੀਂਤਾਂ ਜੇ (s & 15) == 8 { ਅ = ਅ >> 3; ਕੁੱਲ = ਕੁੱਲ + 3; }
                ਨਹੀਂਤਾਂ { ਅ = ਅ >> 2; ਕੁੱਲ = ਕੁੱਲ + 2; }
            }
            ਜੇ ਕੁੱਲ > 1000000000 { ਕੁੱਲ = ਕੁੱਲ % 1000003; }
        }
        ਗਿਣਤੀ = ਗਿਣਤੀ + 1;
    }
    ਵਾਪਸ ਕੁੱਲ % 251;
}
""",
            "c": """
#include <stdint.h>
#include <stdlib.h>
int main(int argc, char **argv) { int32_t lim = atoi(argv[1]); int32_t t = 0;
  for (int32_t i = 1; i <= lim; i++) { int32_t n = i;
    while (n > 1) { int32_t s = n & 127;
      if ((s & 31) == 5) { n = (n * 3 + 1) >> 4; t += 5; }
      else if ((s & 3) == 3) { n = (n * 3 + 1) >> 1; t += 2; }
      else if ((s & 15) == 13) { n = (n * 3 + 1) >> 3; t += 4; }
      else if (s == 85) { n = (n * 3 + 1) >> 7; t += 8; }
      else if ((s & 63) == 53) { n = (n * 3 + 1) >> 5; t += 6; }
      else if ((s & 63) == 21) { n = (n * 3 + 1) >> 6; t += 7; }
      else if (s & 1) { n = (n * 3 + 1) >> 2; t += 3; }
      else {
        if ((s & 3) == 2) { n >>= 1; t += 1; }
        else if (s == 0) { n >>= 7; t += 7; }
        else if (s == 64) { n >>= 6; t += 6; }
        else if ((s & 63) == 32) { n >>= 5; t += 5; }
        else if ((s & 15) == 0) { n >>= 4; t += 4; }
        else if ((s & 15) == 8) { n >>= 3; t += 3; }
        else { n >>= 2; t += 2; } }
      if (t > 1000000000) t %= 1000003; } }
  return t % 251; }
""",
            "rs": """
fn main() { let lim: i32 = std::env::args().nth(1).unwrap().parse().unwrap();
  let mut t: i32 = 0; let mut i: i32 = 1;
  while i <= lim { let mut n = i;
    while n > 1 { let s = n & 127;
      if (s & 31) == 5 { n = (n * 3 + 1) >> 4; t += 5; }
      else if (s & 3) == 3 { n = (n * 3 + 1) >> 1; t += 2; }
      else if (s & 15) == 13 { n = (n * 3 + 1) >> 3; t += 4; }
      else if s == 85 { n = (n * 3 + 1) >> 7; t += 8; }
      else if (s & 63) == 53 { n = (n * 3 + 1) >> 5; t += 6; }
      else if (s & 63) == 21 { n = (n * 3 + 1) >> 6; t += 7; }
      else if (s & 1) != 0 { n = (n * 3 + 1) >> 2; t += 3; }
      else {
        if (s & 3) == 2 { n >>= 1; t += 1; }
        else if s == 0 { n >>= 7; t += 7; }
        else if s == 64 { n >>= 6; t += 6; }
        else if (s & 63) == 32 { n >>= 5; t += 5; }
        else if (s & 15) == 0 { n >>= 4; t += 4; }
        else if (s & 15) == 8 { n >>= 3; t += 3; }
        else { n >>= 2; t += 2; } }
      if t > 1_000_000_000 { t %= 1_000_003; } }
    i += 1; }
  std::process::exit(t % 251); }
""",
            "zig": """
const std = @import("std");
pub fn main() u8 { var it = std.process.args(); _ = it.next();
  const lim = std.fmt.parseInt(i32, it.next() orelse return 2, 10) catch return 2;
  var t: i32 = 0; var i: i32 = 1;
  while (i <= lim) : (i += 1) { var n = i;
    while (n > 1) { const s = n & 127;
      if ((s & 31) == 5) { n = (n * 3 + 1) >> 4; t += 5; }
      else if ((s & 3) == 3) { n = (n * 3 + 1) >> 1; t += 2; }
      else if ((s & 15) == 13) { n = (n * 3 + 1) >> 3; t += 4; }
      else if (s == 85) { n = (n * 3 + 1) >> 7; t += 8; }
      else if ((s & 63) == 53) { n = (n * 3 + 1) >> 5; t += 6; }
      else if ((s & 63) == 21) { n = (n * 3 + 1) >> 6; t += 7; }
      else if ((s & 1) != 0) { n = (n * 3 + 1) >> 2; t += 3; }
      else {
        if ((s & 3) == 2) { n >>= 1; t += 1; }
        else if (s == 0) { n >>= 7; t += 7; }
        else if (s == 64) { n >>= 6; t += 6; }
        else if ((s & 63) == 32) { n >>= 5; t += 5; }
        else if ((s & 15) == 0) { n >>= 4; t += 4; }
        else if ((s & 15) == 8) { n >>= 3; t += 3; }
        else { n >>= 2; t += 2; } }
      if (t > 1_000_000_000) t = @mod(t, 1_000_003); } }
  return @intCast(@mod(t, 251)); }
""",
        },
        "H": {
            "nirmal": _NIRMAL_PARSE + """
ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {
    ਬਦਲ ਸੀਮਾ = ਸੰਖਿਆਪੜ੍ਹੋ(ਦਲੀਲ(1));
    ਬਦਲ ਗਿਣਤੀ: ਪੂਰਨ੩੨ = 1;
    ਬਦਲ ਕੁੱਲ: ਪੂਰਨ੩੨ = 0;
    ਜਦਤੱਕ ਗਿਣਤੀ <= ਸੀਮਾ {
        ਬਦਲ ਅ: ਪੂਰਨ੩੨ = ਗਿਣਤੀ;
        ਜਦਤੱਕ ਅ > 1 {
            ਬਦਲ s: ਪੂਰਨ੩੨ = ਅ & 63;
            ਜੇ (s & 3) == 1 {
                ਜੇ (s & 7) == 1 { ਅ = (ਅ * 3 + 1) >> 2; ਕੁੱਲ = ਕੁੱਲ + 3; }
                ਨਹੀਂਤਾਂ ਜੇ (s & 15) == 5 {
                    ਜੇ (s & 31) == 5 { ਅ = (ਅ * 3 + 1) >> 4; ਕੁੱਲ = ਕੁੱਲ + 5; }
                    ਨਹੀਂਤਾਂ ਜੇ s == 21 { ਅ = (ਅ * 3 + 1) >> 6; ਕੁੱਲ = ਕੁੱਲ + 7; }
                    ਨਹੀਂਤਾਂ { ਅ = (ਅ * 3 + 1) >> 5; ਕੁੱਲ = ਕੁੱਲ + 6; }
                }
                ਨਹੀਂਤਾਂ { ਅ = (ਅ * 3 + 1) >> 3; ਕੁੱਲ = ਕੁੱਲ + 4; }
            } ਨਹੀਂਤਾਂ ਜੇ (s & 1) == 0 {
                ਜੇ (s & 3) == 0 {
                    ਜੇ (s & 7) == 0 {
                        ਜੇ (s & 15) == 0 {
                            ਜੇ (s & 31) == 0 {
                                ਜੇ s == 0 { ਅ = ਅ >> 6; ਕੁੱਲ = ਕੁੱਲ + 6; }
                                ਨਹੀਂਤਾਂ { ਅ = ਅ >> 5; ਕੁੱਲ = ਕੁੱਲ + 5; }
                            } ਨਹੀਂਤਾਂ { ਅ = ਅ >> 4; ਕੁੱਲ = ਕੁੱਲ + 4; }
                        } ਨਹੀਂਤਾਂ { ਅ = ਅ >> 3; ਕੁੱਲ = ਕੁੱਲ + 3; }
                    } ਨਹੀਂਤਾਂ { ਅ = ਅ >> 2; ਕੁੱਲ = ਕੁੱਲ + 2; }
                } ਨਹੀਂਤਾਂ { ਅ = ਅ >> 1; ਕੁੱਲ = ਕੁੱਲ + 1; }
            } ਨਹੀਂਤਾਂ { ਅ = (ਅ * 3 + 1) >> 1; ਕੁੱਲ = ਕੁੱਲ + 2; }
            ਜੇ ਕੁੱਲ > 1000000000 { ਕੁੱਲ = ਕੁੱਲ % 1000003; }
        }
        ਗਿਣਤੀ = ਗਿਣਤੀ + 1;
    }
    ਵਾਪਸ ਕੁੱਲ % 251;
}
""",
            "c": """
#include <stdint.h>
#include <stdlib.h>
int main(int argc, char **argv) { int32_t lim = atoi(argv[1]); int32_t t = 0;
  for (int32_t i = 1; i <= lim; i++) { int32_t n = i;
    while (n > 1) { int32_t s = n & 63;
      if ((s & 3) == 1) {
        if ((s & 7) == 1) { n = (n * 3 + 1) >> 2; t += 3; }
        else if ((s & 15) == 5) {
          if ((s & 31) == 5) { n = (n * 3 + 1) >> 4; t += 5; }
          else if (s == 21) { n = (n * 3 + 1) >> 6; t += 7; }
          else { n = (n * 3 + 1) >> 5; t += 6; } }
        else { n = (n * 3 + 1) >> 3; t += 4; } }
      else if ((s & 1) == 0) {
        if ((s & 3) == 0) {
          if ((s & 7) == 0) {
            if ((s & 15) == 0) {
              if ((s & 31) == 0) {
                if (s == 0) { n >>= 6; t += 6; }
                else { n >>= 5; t += 5; } }
              else { n >>= 4; t += 4; } }
            else { n >>= 3; t += 3; } }
          else { n >>= 2; t += 2; } }
        else { n >>= 1; t += 1; } }
      else { n = (n * 3 + 1) >> 1; t += 2; }
      if (t > 1000000000) t %= 1000003; } }
  return t % 251; }
""",
            "rs": """
fn main() { let lim: i32 = std::env::args().nth(1).unwrap().parse().unwrap();
  let mut t: i32 = 0; let mut i: i32 = 1;
  while i <= lim { let mut n = i;
    while n > 1 { let s = n & 63;
      if (s & 3) == 1 {
        if (s & 7) == 1 { n = (n * 3 + 1) >> 2; t += 3; }
        else if (s & 15) == 5 {
          if (s & 31) == 5 { n = (n * 3 + 1) >> 4; t += 5; }
          else if s == 21 { n = (n * 3 + 1) >> 6; t += 7; }
          else { n = (n * 3 + 1) >> 5; t += 6; } }
        else { n = (n * 3 + 1) >> 3; t += 4; } }
      else if (s & 1) == 0 {
        if (s & 3) == 0 {
          if (s & 7) == 0 {
            if (s & 15) == 0 {
              if (s & 31) == 0 {
                if s == 0 { n >>= 6; t += 6; }
                else { n >>= 5; t += 5; } }
              else { n >>= 4; t += 4; } }
            else { n >>= 3; t += 3; } }
          else { n >>= 2; t += 2; } }
        else { n >>= 1; t += 1; } }
      else { n = (n * 3 + 1) >> 1; t += 2; }
      if t > 1_000_000_000 { t %= 1_000_003; } }
    i += 1; }
  std::process::exit(t % 251); }
""",
            "zig": """
const std = @import("std");
pub fn main() u8 { var it = std.process.args(); _ = it.next();
  const lim = std.fmt.parseInt(i32, it.next() orelse return 2, 10) catch return 2;
  var t: i32 = 0; var i: i32 = 1;
  while (i <= lim) : (i += 1) { var n = i;
    while (n > 1) { const s = n & 63;
      if ((s & 3) == 1) {
        if ((s & 7) == 1) { n = (n * 3 + 1) >> 2; t += 3; }
        else if ((s & 15) == 5) {
          if ((s & 31) == 5) { n = (n * 3 + 1) >> 4; t += 5; }
          else if (s == 21) { n = (n * 3 + 1) >> 6; t += 7; }
          else { n = (n * 3 + 1) >> 5; t += 6; } }
        else { n = (n * 3 + 1) >> 3; t += 4; } }
      else if ((s & 1) == 0) {
        if ((s & 3) == 0) {
          if ((s & 7) == 0) {
            if ((s & 15) == 0) {
              if ((s & 31) == 0) {
                if (s == 0) { n >>= 6; t += 6; }
                else { n >>= 5; t += 5; } }
              else { n >>= 4; t += 4; } }
            else { n >>= 3; t += 3; } }
          else { n >>= 2; t += 2; } }
        else { n >>= 1; t += 1; } }
      else { n = (n * 3 + 1) >> 1; t += 2; }
      if (t > 1_000_000_000) t = @mod(t, 1_000_003); } }
  return @intCast(@mod(t, 251)); }
""",
        },
    },
    "array": {
        "A": {
            "nirmal": "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਖਾਨੇ: [ਪੂਰਨ੩੨; 1024];\n" + _NIRMAL_PARSE + """
ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {
    ਬਦਲ ਪਾਸਸੀਮਾ = ਸੰਖਿਆਪੜ੍ਹੋ(ਦਲੀਲ(1));
    ਬਦਲ i: ਪੂਰਨ੩੨ = 0;
    ਜਦਤੱਕ 0 <= i && i < 1024 { ਖਾਨੇ[i] = i % 97; i = i + 1; }
    ਬਦਲ ਕੁੱਲ: ਪੂਰਨ੩੨ = 0;
    ਬਦਲ ਪਾਸ: ਪੂਰਨ੩੨ = 0;
    ਜਦਤੱਕ ਪਾਸ < ਪਾਸਸੀਮਾ {
        ਬਦਲ j: ਪੂਰਨ੩੨ = 0;
        ਜਦਤੱਕ 0 <= j && j < 1024 {
            ਕੁੱਲ = ਕੁੱਲ + ਖਾਨੇ[j];
            ਜੇ ਕੁੱਲ > 1000000000 { ਕੁੱਲ = ਕੁੱਲ % 1000003; }
            j = j + 1;
        }
        ਪਾਸ = ਪਾਸ + 1;
    }
    ਵਾਪਸ ਕੁੱਲ % 251;
}
""",
            "c": """
#include <stdint.h>
#include <stdlib.h>
static int32_t cells[1024];
int main(int argc, char **argv) { int32_t passes = atoi(argv[1]);
  for (int32_t i = 0; i < 1024; i++) cells[i] = i % 97;
  int32_t total = 0;
  for (int32_t pass = 0; pass < passes; pass++)
    for (int32_t j = 0; j < 1024; j++) { total += cells[j];
      if (total > 1000000000) total %= 1000003; }
  return total % 251; }
""",
            "rs": """
static mut CELLS: [i32; 1024] = [0; 1024];
fn main() { let passes: i32 = std::env::args().nth(1).unwrap().parse().unwrap();
  unsafe { for i in 0..1024 { CELLS[i] = (i % 97) as i32; }
    let mut total: i32 = 0;
    for _ in 0..passes { for j in 0..1024 { total += CELLS[j];
      if total > 1_000_000_000 { total %= 1_000_003; } } }
    std::process::exit(total % 251); } }
""",
            "zig": """
const std = @import("std");
var cells: [1024]i32 = undefined;
pub fn main() u8 { var it = std.process.args(); _ = it.next();
  const passes = std.fmt.parseInt(i32, it.next() orelse return 2, 10) catch return 2;
  for (0..1024) |i| cells[i] = @intCast(i % 97);
  var total: i32 = 0; var pass: i32 = 0;
  while (pass < passes) : (pass += 1) { var j: usize = 0;
    while (j < 1024) : (j += 1) { total += cells[j];
      if (total > 1000000000) total = @mod(total, 1000003); } }
  return @intCast(@mod(total, 251)); }
""",
        },
        "B": {
            "nirmal": "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਖਾਨੇ: [ਪੂਰਨ੩੨; 1024];\n" + _NIRMAL_PARSE + """
ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {
    ਬਦਲ ਪਾਸਸੀਮਾ = ਸੰਖਿਆਪੜ੍ਹੋ(ਦਲੀਲ(1));
    ਬਦਲ i: ਪੂਰਨ੩੨ = 0;
    ਜਦਤੱਕ 0 <= i && i < 1024 { ਖਾਨੇ[i] = i % 97; i = i + 1; }
    ਬਦਲ t0: ਪੂਰਨ੩੨ = 0;
    ਬਦਲ t1: ਪੂਰਨ੩੨ = 0;
    ਬਦਲ t2: ਪੂਰਨ੩੨ = 0;
    ਬਦਲ t3: ਪੂਰਨ੩੨ = 0;
    ਬਦਲ ਪਾਸ: ਪੂਰਨ੩੨ = 0;
    ਜਦਤੱਕ ਪਾਸ < ਪਾਸਸੀਮਾ {
        ਬਦਲ j: ਪੂਰਨ੩੨ = 0;
        ਜਦਤੱਕ 0 <= j && j < 1024 {
            t0 = t0 + ਖਾਨੇ[j];
            t1 = t1 + ਖਾਨੇ[j + 1];
            t2 = t2 + ਖਾਨੇ[j + 2];
            t3 = t3 + ਖਾਨੇ[j + 3];
            j = j + 4;
        }
        ਜੇ t0 > 1000000000 { t0 = t0 % 1000003; }
        ਜੇ t1 > 1000000000 { t1 = t1 % 1000003; }
        ਜੇ t2 > 1000000000 { t2 = t2 % 1000003; }
        ਜੇ t3 > 1000000000 { t3 = t3 % 1000003; }
        ਪਾਸ = ਪਾਸ + 1;
    }
    ਵਾਪਸ (t0 + t1 + t2 + t3) % 251;
}
""",
            "c": """
#include <stdint.h>
#include <stdlib.h>
static int32_t cells[1024];
int main(int argc, char **argv) { int32_t passes = atoi(argv[1]);
  for (int32_t i = 0; i < 1024; i++) cells[i] = i % 97;
  int32_t t0 = 0, t1 = 0, t2 = 0, t3 = 0;
  for (int32_t pass = 0; pass < passes; pass++) {
    for (int32_t j = 0; j < 1024; j += 4) {
      t0 += cells[j]; t1 += cells[j + 1]; t2 += cells[j + 2]; t3 += cells[j + 3]; }
    if (t0 > 1000000000) t0 %= 1000003;
    if (t1 > 1000000000) t1 %= 1000003;
    if (t2 > 1000000000) t2 %= 1000003;
    if (t3 > 1000000000) t3 %= 1000003; }
  return (t0 + t1 + t2 + t3) % 251; }
""",
            "rs": """
static mut CELLS: [i32; 1024] = [0; 1024];
fn main() { let passes: i32 = std::env::args().nth(1).unwrap().parse().unwrap();
  unsafe { for i in 0..1024 { CELLS[i] = (i % 97) as i32; }
    let (mut t0, mut t1, mut t2, mut t3): (i32, i32, i32, i32) = (0, 0, 0, 0);
    for _ in 0..passes { let mut j = 0;
      while j < 1024 { t0 += CELLS[j]; t1 += CELLS[j + 1];
        t2 += CELLS[j + 2]; t3 += CELLS[j + 3]; j += 4; }
      if t0 > 1_000_000_000 { t0 %= 1_000_003; }
      if t1 > 1_000_000_000 { t1 %= 1_000_003; }
      if t2 > 1_000_000_000 { t2 %= 1_000_003; }
      if t3 > 1_000_000_000 { t3 %= 1_000_003; } }
    std::process::exit((t0 + t1 + t2 + t3) % 251); } }
""",
            "zig": """
const std = @import("std");
var cells: [1024]i32 = undefined;
pub fn main() u8 { var it = std.process.args(); _ = it.next();
  const passes = std.fmt.parseInt(i32, it.next() orelse return 2, 10) catch return 2;
  for (0..1024) |i| cells[i] = @intCast(i % 97);
  var t0: i32 = 0; var t1: i32 = 0; var t2: i32 = 0; var t3: i32 = 0;
  var pass: i32 = 0;
  while (pass < passes) : (pass += 1) { var j: usize = 0;
    while (j < 1024) : (j += 4) { t0 += cells[j]; t1 += cells[j + 1];
      t2 += cells[j + 2]; t3 += cells[j + 3]; }
    if (t0 > 1000000000) t0 = @mod(t0, 1000003);
    if (t1 > 1000000000) t1 = @mod(t1, 1000003);
    if (t2 > 1000000000) t2 = @mod(t2, 1000003);
    if (t3 > 1000000000) t3 = @mod(t3, 1000003); }
  return @intCast(@mod(t0 + t1 + t2 + t3, 251)); }
""",
        },
    },
    "divmod": {
        "A": {
            "nirmal": _NIRMAL_PARSE + """
ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {
    ਬਦਲ ਸੀਮਾ = ਸੰਖਿਆਪੜ੍ਹੋ(ਦਲੀਲ(1));
    ਬਦਲ ਗਿਣਤੀ: ਪੂਰਨ੩੨ = 1;
    ਬਦਲ ਕੁੱਲ: ਪੂਰਨ੩੨ = 0;
    ਜਦਤੱਕ ਗਿਣਤੀ <= ਸੀਮਾ {
        ਕੁੱਲ = ਕੁੱਲ + (ਗਿਣਤੀ * 7) / 13 + ਗਿਣਤੀ % 97;
        ਜੇ ਕੁੱਲ > 1000000000 { ਕੁੱਲ = ਕੁੱਲ % 1000003; }
        ਗਿਣਤੀ = ਗਿਣਤੀ + 1;
    }
    ਵਾਪਸ ਕੁੱਲ % 251;
}
""",
            "c": """
#include <stdint.h>
#include <stdlib.h>
int main(int argc, char **argv) { int32_t lim = atoi(argv[1]); int32_t t = 0;
  for (int32_t i = 1; i <= lim; i++) { t += (i * 7) / 13 + i % 97;
    if (t > 1000000000) t %= 1000003; }
  return t % 251; }
""",
            "rs": """
fn main() { let lim: i32 = std::env::args().nth(1).unwrap().parse().unwrap();
  let mut t: i32 = 0; let mut i: i32 = 1;
  while i <= lim { t += (i * 7) / 13 + i % 97;
    if t > 1_000_000_000 { t %= 1_000_003; } i += 1; }
  std::process::exit(t % 251); }
""",
            "zig": """
const std = @import("std");
pub fn main() u8 { var it = std.process.args(); _ = it.next();
  const lim = std.fmt.parseInt(i32, it.next() orelse return 2, 10) catch return 2;
  var t: i32 = 0; var i: i32 = 1;
  while (i <= lim) : (i += 1) { t += @divTrunc(i * 7, 13) + @mod(i, 97);
    if (t > 1_000_000_000) t = @mod(t, 1_000_003); }
  return @intCast(@mod(t, 251)); }
""",
        },
        "B": {
            "nirmal": _NIRMAL_PARSE + """
ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {
    ਬਦਲ ਸੀਮਾ = ਸੰਖਿਆਪੜ੍ਹੋ(ਦਲੀਲ(1));
    ਬਦਲ ਗਿਣਤੀ: ਪੂਰਨ੩੨ = 1;
    ਬਦਲ ਕੁੱਲ: ਪੂਰਨ੩੨ = 0;
    ਬਦਲ q: ਪੂਰਨ੩੨ = 0;
    ਬਦਲ r: ਪੂਰਨ੩੨ = 0;
    ਬਦਲ m: ਪੂਰਨ੩੨ = 0;
    ਜਦਤੱਕ ਗਿਣਤੀ <= ਸੀਮਾ {
        r = r + 7;
        ਜਦਤੱਕ r >= 13 { r = r - 13; q = q + 1; }
        m = m + 1;
        ਜੇ m == 97 { m = 0; }
        ਕੁੱਲ = ਕੁੱਲ + q + m;
        ਜੇ ਕੁੱਲ > 1000000000 { ਕੁੱਲ = ਕੁੱਲ % 1000003; }
        ਗਿਣਤੀ = ਗਿਣਤੀ + 1;
    }
    ਵਾਪਸ ਕੁੱਲ % 251;
}
""",
            "c": """
#include <stdint.h>
#include <stdlib.h>
int main(int argc, char **argv) { int32_t lim = atoi(argv[1]); int32_t t = 0;
  int32_t q = 0, r = 0, m = 0;
  for (int32_t i = 1; i <= lim; i++) { r += 7;
    while (r >= 13) { r -= 13; q++; }
    if (++m == 97) m = 0;
    t += q + m; if (t > 1000000000) t %= 1000003; }
  return t % 251; }
""",
            "rs": """
fn main() { let lim: i32 = std::env::args().nth(1).unwrap().parse().unwrap();
  let mut t: i32 = 0; let mut i: i32 = 1;
  let (mut q, mut r, mut m): (i32, i32, i32) = (0, 0, 0);
  while i <= lim { r += 7;
    while r >= 13 { r -= 13; q += 1; }
    m += 1; if m == 97 { m = 0; }
    t += q + m; if t > 1_000_000_000 { t %= 1_000_003; } i += 1; }
  std::process::exit(t % 251); }
""",
            "zig": """
const std = @import("std");
pub fn main() u8 { var it = std.process.args(); _ = it.next();
  const lim = std.fmt.parseInt(i32, it.next() orelse return 2, 10) catch return 2;
  var t: i32 = 0; var i: i32 = 1;
  var q: i32 = 0; var r: i32 = 0; var m: i32 = 0;
  while (i <= lim) : (i += 1) { r += 7;
    while (r >= 13) { r -= 13; q += 1; }
    m += 1; if (m == 97) m = 0;
    t += q + m; if (t > 1_000_000_000) t = @mod(t, 1_000_003); }
  return @intCast(@mod(t, 251)); }
""",
        },
        "C": {
            "nirmal": _NIRMAL_PARSE + """
ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {
    ਬਦਲ ਸੀਮਾ = ਸੰਖਿਆਪੜ੍ਹੋ(ਦਲੀਲ(1));
    ਬਦਲ ਗਿਣਤੀ: ਪੂਰਨ੩੨ = 1;
    ਬਦਲ ਕੁੱਲ: ਪੂਰਨ੩੨ = 0;
    ਬਦਲ q: ਪੂਰਨ੩੨ = 0;
    ਬਦਲ r: ਪੂਰਨ੩੨ = 0;
    ਬਦਲ m: ਪੂਰਨ੩੨ = 0;
    ਜਦਤੱਕ ਗਿਣਤੀ <= ਸੀਮਾ {
        r = r + 7;
        ਜੇ r >= 13 { r = r - 13; q = q + 1; }
        m = m + 1;
        ਜੇ m == 97 { m = 0; }
        ਕੁੱਲ = ਕੁੱਲ + q + m;
        ਜੇ ਕੁੱਲ > 1000000000 { ਕੁੱਲ = ਕੁੱਲ % 1000003; }
        ਗਿਣਤੀ = ਗਿਣਤੀ + 1;
    }
    ਵਾਪਸ ਕੁੱਲ % 251;
}
""",
            "c": """
#include <stdint.h>
#include <stdlib.h>
int main(int argc, char **argv) { int32_t lim = atoi(argv[1]); int32_t t = 0;
  int32_t q = 0, r = 0, m = 0;
  for (int32_t i = 1; i <= lim; i++) { r += 7;
    if (r >= 13) { r -= 13; q++; }
    if (++m == 97) m = 0;
    t += q + m; if (t > 1000000000) t %= 1000003; }
  return t % 251; }
""",
            "rs": """
fn main() { let lim: i32 = std::env::args().nth(1).unwrap().parse().unwrap();
  let mut t: i32 = 0; let mut i: i32 = 1;
  let (mut q, mut r, mut m): (i32, i32, i32) = (0, 0, 0);
  while i <= lim { r += 7;
    if r >= 13 { r -= 13; q += 1; }
    m += 1; if m == 97 { m = 0; }
    t += q + m; if t > 1_000_000_000 { t %= 1_000_003; } i += 1; }
  std::process::exit(t % 251); }
""",
            "zig": """
const std = @import("std");
pub fn main() u8 { var it = std.process.args(); _ = it.next();
  const lim = std.fmt.parseInt(i32, it.next() orelse return 2, 10) catch return 2;
  var t: i32 = 0; var i: i32 = 1;
  var q: i32 = 0; var r: i32 = 0; var m: i32 = 0;
  while (i <= lim) : (i += 1) { r += 7;
    if (r >= 13) { r -= 13; q += 1; }
    m += 1; if (m == 97) m = 0;
    t += q + m; if (t > 1_000_000_000) t = @mod(t, 1_000_003); }
  return @intCast(@mod(t, 251)); }
""",
        },
        "D": {
            "nirmal": _NIRMAL_PARSE + """
ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {
    ਬਦਲ ਸੀਮਾ = ਸੰਖਿਆਪੜ੍ਹੋ(ਦਲੀਲ(1));
    ਬਦਲ ਗਿਣਤੀ: ਪੂਰਨ੩੨ = 1;
    ਬਦਲ ਕੁੱਲ: ਪੂਰਨ੩੨ = 0;
    ਬਦਲ q: ਪੂਰਨ੩੨ = 0;
    ਬਦਲ r: ਪੂਰਨ੩੨ = 0;
    ਬਦਲ m: ਪੂਰਨ੩੨ = 0;
    ਬਦਲ inc: ਪੂਰਨ੩੨ = 0;
    ਜਦਤੱਕ ਗਿਣਤੀ <= ਸੀਮਾ {
        ਜੇ ਗਿਣਤੀ + 12 <= ਸੀਮਾ {
            inc = 13 * q + 43 + r + 13 * m + 91;
            ਜੇ m > 83 { inc = inc - 97 * (m - 83); }
            ਜੇ ਕੁੱਲ + inc <= 1000000000 {
                ਕੁੱਲ = ਕੁੱਲ + inc;
                q = q + 7;
                m = m + 13;
                ਜੇ m >= 97 { m = m - 97; }
                ਗਿਣਤੀ = ਗਿਣਤੀ + 13;
            } ਨਹੀਂਤਾਂ {
                r = r + 7;
                ਜੇ r >= 13 { r = r - 13; q = q + 1; }
                m = m + 1;
                ਜੇ m == 97 { m = 0; }
                ਕੁੱਲ = ਕੁੱਲ + q + m;
                ਜੇ ਕੁੱਲ > 1000000000 { ਕੁੱਲ = ਕੁੱਲ % 1000003; }
                ਗਿਣਤੀ = ਗਿਣਤੀ + 1;
            }
        } ਨਹੀਂਤਾਂ {
            r = r + 7;
            ਜੇ r >= 13 { r = r - 13; q = q + 1; }
            m = m + 1;
            ਜੇ m == 97 { m = 0; }
            ਕੁੱਲ = ਕੁੱਲ + q + m;
            ਜੇ ਕੁੱਲ > 1000000000 { ਕੁੱਲ = ਕੁੱਲ % 1000003; }
            ਗਿਣਤੀ = ਗਿਣਤੀ + 1;
        }
    }
    ਵਾਪਸ ਕੁੱਲ % 251;
}
""",
            "c": """
#include <stdint.h>
#include <stdlib.h>
int main(int argc, char **argv) { int32_t lim = atoi(argv[1]); int32_t t = 0;
  int32_t q = 0, r = 0, m = 0, inc = 0;
  for (int32_t i = 1; i <= lim; ) {
    if (i + 12 <= lim) {
      inc = 13 * q + 43 + r + 13 * m + 91;
      if (m > 83) inc -= 97 * (m - 83);
      if (t + inc <= 1000000000) { t += inc; q += 7; m += 13;
        if (m >= 97) m -= 97; i += 13; }
      else { r += 7; if (r >= 13) { r -= 13; q++; }
        if (++m == 97) m = 0;
        t += q + m; if (t > 1000000000) t %= 1000003; i++; } }
    else { r += 7; if (r >= 13) { r -= 13; q++; }
      if (++m == 97) m = 0;
      t += q + m; if (t > 1000000000) t %= 1000003; i++; } }
  return t % 251; }
""",
            "rs": """
fn main() { let lim: i32 = std::env::args().nth(1).unwrap().parse().unwrap();
  let mut t: i32 = 0; let mut i: i32 = 1;
  let (mut q, mut r, mut m, mut inc): (i32, i32, i32, i32) = (0, 0, 0, 0);
  while i <= lim {
    if i + 12 <= lim {
      inc = 13 * q + 43 + r + 13 * m + 91;
      if m > 83 { inc -= 97 * (m - 83); }
      if t + inc <= 1_000_000_000 { t += inc; q += 7; m += 13;
        if m >= 97 { m -= 97; } i += 13; }
      else { r += 7; if r >= 13 { r -= 13; q += 1; }
        m += 1; if m == 97 { m = 0; }
        t += q + m; if t > 1_000_000_000 { t %= 1_000_003; } i += 1; } }
    else { r += 7; if r >= 13 { r -= 13; q += 1; }
      m += 1; if m == 97 { m = 0; }
      t += q + m; if t > 1_000_000_000 { t %= 1_000_003; } i += 1; } }
  std::process::exit(t % 251); }
""",
            "zig": """
const std = @import("std");
pub fn main() u8 { var it = std.process.args(); _ = it.next();
  const lim = std.fmt.parseInt(i32, it.next() orelse return 2, 10) catch return 2;
  var t: i32 = 0; var i: i32 = 1;
  var q: i32 = 0; var r: i32 = 0; var m: i32 = 0; var inc: i32 = 0;
  while (i <= lim) {
    if (i + 12 <= lim) {
      inc = 13 * q + 43 + r + 13 * m + 91;
      if (m > 83) inc -= 97 * (m - 83);
      if (t + inc <= 1_000_000_000) { t += inc; q += 7; m += 13;
        if (m >= 97) m -= 97; i += 13; }
      else { r += 7; if (r >= 13) { r -= 13; q += 1; }
        m += 1; if (m == 97) m = 0;
        t += q + m; if (t > 1_000_000_000) t = @mod(t, 1_000_003); i += 1; } }
    else { r += 7; if (r >= 13) { r -= 13; q += 1; }
      m += 1; if (m == 97) m = 0;
      t += q + m; if (t > 1_000_000_000) t = @mod(t, 1_000_003); i += 1; } }
  return @intCast(@mod(t, 251)); }
""",
        },
        "E": {
            "nirmal": _NIRMAL_PARSE + """
ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {
    ਬਦਲ ਸੀਮਾ = ਸੰਖਿਆਪੜ੍ਹੋ(ਦਲੀਲ(1));
    ਬਦਲ ਗਿਣਤੀ: ਪੂਰਨ੩੨ = 1;
    ਬਦਲ ਕੁੱਲ: ਪੂਰਨ੩੨ = 0;
    ਬਦਲ q: ਪੂਰਨ੩੨ = 0;
    ਬਦਲ r: ਪੂਰਨ੩੨ = 0;
    ਬਦਲ m: ਪੂਰਨ੩੨ = 0;
    ਬਦਲ inc: ਪੂਰਨ੩੨ = 0;
    ਜਦਤੱਕ ਗਿਣਤੀ <= ਸੀਮਾ {
        ਜੇ ਗਿਣਤੀ + 64 <= ਸੀਮਾ {
            inc = 65 * q + 5 * r + 65 * m + 3270;
            ਜੇ m > 31 { inc = inc - 97 * (m - 31); }
            ਜੇ ਕੁੱਲ + inc <= 1000000000 {
                ਕੁੱਲ = ਕੁੱਲ + inc;
                q = q + 35;
                m = m + 65;
                ਜੇ m >= 97 { m = m - 97; }
                ਗਿਣਤੀ = ਗਿਣਤੀ + 65;
            } ਨਹੀਂਤਾਂ ਜੇ ਗਿਣਤੀ + 12 <= ਸੀਮਾ {
                inc = 13 * q + 43 + r + 13 * m + 91;
                ਜੇ m > 83 { inc = inc - 97 * (m - 83); }
                ਜੇ ਕੁੱਲ + inc <= 1000000000 {
                    ਕੁੱਲ = ਕੁੱਲ + inc;
                    q = q + 7;
                    m = m + 13;
                    ਜੇ m >= 97 { m = m - 97; }
                    ਗਿਣਤੀ = ਗਿਣਤੀ + 13;
                } ਨਹੀਂਤਾਂ {
                    r = r + 7;
                    ਜੇ r >= 13 { r = r - 13; q = q + 1; }
                    m = m + 1;
                    ਜੇ m == 97 { m = 0; }
                    ਕੁੱਲ = ਕੁੱਲ + q + m;
                    ਜੇ ਕੁੱਲ > 1000000000 { ਕੁੱਲ = ਕੁੱਲ % 1000003; }
                    ਗਿਣਤੀ = ਗਿਣਤੀ + 1;
                }
            } ਨਹੀਂਤਾਂ {
                r = r + 7;
                ਜੇ r >= 13 { r = r - 13; q = q + 1; }
                m = m + 1;
                ਜੇ m == 97 { m = 0; }
                ਕੁੱਲ = ਕੁੱਲ + q + m;
                ਜੇ ਕੁੱਲ > 1000000000 { ਕੁੱਲ = ਕੁੱਲ % 1000003; }
                ਗਿਣਤੀ = ਗਿਣਤੀ + 1;
            }
        } ਨਹੀਂਤਾਂ {
            r = r + 7;
            ਜੇ r >= 13 { r = r - 13; q = q + 1; }
            m = m + 1;
            ਜੇ m == 97 { m = 0; }
            ਕੁੱਲ = ਕੁੱਲ + q + m;
            ਜੇ ਕੁੱਲ > 1000000000 { ਕੁੱਲ = ਕੁੱਲ % 1000003; }
            ਗਿਣਤੀ = ਗਿਣਤੀ + 1;
        }
    }
    ਵਾਪਸ ਕੁੱਲ % 251;
}
""",
            "c": """
#include <stdint.h>
#include <stdlib.h>
int main(int argc, char **argv) { int32_t lim = atoi(argv[1]); int32_t t = 0;
  int32_t q = 0, r = 0, m = 0, inc = 0;
  for (int32_t i = 1; i <= lim; ) {
    if (i + 64 <= lim) {
      inc = 65 * q + 5 * r + 65 * m + 3270;
      if (m > 31) inc -= 97 * (m - 31);
      if (t + inc <= 1000000000) { t += inc; q += 35; m += 65;
        if (m >= 97) m -= 97; i += 65; }
      else if (i + 12 <= lim) {
        inc = 13 * q + 43 + r + 13 * m + 91;
        if (m > 83) inc -= 97 * (m - 83);
        if (t + inc <= 1000000000) { t += inc; q += 7; m += 13;
          if (m >= 97) m -= 97; i += 13; }
        else { r += 7; if (r >= 13) { r -= 13; q++; }
          if (++m == 97) m = 0;
          t += q + m; if (t > 1000000000) t %= 1000003; i++; } }
      else { r += 7; if (r >= 13) { r -= 13; q++; }
        if (++m == 97) m = 0;
        t += q + m; if (t > 1000000000) t %= 1000003; i++; } }
    else { r += 7; if (r >= 13) { r -= 13; q++; }
      if (++m == 97) m = 0;
      t += q + m; if (t > 1000000000) t %= 1000003; i++; } }
  return t % 251; }
""",
            "rs": """
fn main() { let lim: i32 = std::env::args().nth(1).unwrap().parse().unwrap();
  let mut t: i32 = 0; let mut i: i32 = 1;
  let (mut q, mut r, mut m, mut inc): (i32, i32, i32, i32) = (0, 0, 0, 0);
  while i <= lim {
    if i + 64 <= lim {
      inc = 65 * q + 5 * r + 65 * m + 3270;
      if m > 31 { inc -= 97 * (m - 31); }
      if t + inc <= 1_000_000_000 { t += inc; q += 35; m += 65;
        if m >= 97 { m -= 97; } i += 65; }
      else if i + 12 <= lim {
        inc = 13 * q + 43 + r + 13 * m + 91;
        if m > 83 { inc -= 97 * (m - 83); }
        if t + inc <= 1_000_000_000 { t += inc; q += 7; m += 13;
          if m >= 97 { m -= 97; } i += 13; }
        else { r += 7; if r >= 13 { r -= 13; q += 1; }
          m += 1; if m == 97 { m = 0; }
          t += q + m; if t > 1_000_000_000 { t %= 1_000_003; } i += 1; } }
      else { r += 7; if r >= 13 { r -= 13; q += 1; }
        m += 1; if m == 97 { m = 0; }
        t += q + m; if t > 1_000_000_000 { t %= 1_000_003; } i += 1; } }
    else { r += 7; if r >= 13 { r -= 13; q += 1; }
      m += 1; if m == 97 { m = 0; }
      t += q + m; if t > 1_000_000_000 { t %= 1_000_003; } i += 1; } }
  std::process::exit(t % 251); }
""",
            "zig": """
const std = @import("std");
pub fn main() u8 { var it = std.process.args(); _ = it.next();
  const lim = std.fmt.parseInt(i32, it.next() orelse return 2, 10) catch return 2;
  var t: i32 = 0; var i: i32 = 1;
  var q: i32 = 0; var r: i32 = 0; var m: i32 = 0; var inc: i32 = 0;
  while (i <= lim) {
    if (i + 64 <= lim) {
      inc = 65 * q + 5 * r + 65 * m + 3270;
      if (m > 31) inc -= 97 * (m - 31);
      if (t + inc <= 1_000_000_000) { t += inc; q += 35; m += 65;
        if (m >= 97) m -= 97; i += 65; }
      else if (i + 12 <= lim) {
        inc = 13 * q + 43 + r + 13 * m + 91;
        if (m > 83) inc -= 97 * (m - 83);
        if (t + inc <= 1_000_000_000) { t += inc; q += 7; m += 13;
          if (m >= 97) m -= 97; i += 13; }
        else { r += 7; if (r >= 13) { r -= 13; q += 1; }
          m += 1; if (m == 97) m = 0;
          t += q + m; if (t > 1_000_000_000) t = @mod(t, 1_000_003); i += 1; } }
      else { r += 7; if (r >= 13) { r -= 13; q += 1; }
        m += 1; if (m == 97) m = 0;
        t += q + m; if (t > 1_000_000_000) t = @mod(t, 1_000_003); i += 1; } }
    else { r += 7; if (r >= 13) { r -= 13; q += 1; }
      m += 1; if (m == 97) m = 0;
      t += q + m; if (t > 1_000_000_000) t = @mod(t, 1_000_003); i += 1; } }
  return @intCast(@mod(t, 251)); }
""",
        },
        "F": {
            "nirmal": _NIRMAL_PARSE + """
ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {
    ਬਦਲ ਸੀਮਾ = ਸੰਖਿਆਪੜ੍ਹੋ(ਦਲੀਲ(1));
    ਬਦਲ lim129: ਪੂਰਨ੩੨ = -1;
    ਜੇ ਸੀਮਾ >= 129 { lim129 = ਸੀਮਾ - 129; }
    ਬਦਲ ਗਿਣਤੀ: ਪੂਰਨ੩੨ = 1;
    ਬਦਲ ਕੁੱਲ: ਪੂਰਨ੩੨ = 0;
    ਬਦਲ q: ਪੂਰਨ੩੨ = 0;
    ਬਦਲ r: ਪੂਰਨ੩੨ = 0;
    ਬਦਲ m: ਪੂਰਨ੩੨ = 0;
    ਬਦਲ inc: ਪੂਰਨ੩੨ = 0;
    ਜਦਤੱਕ ਗਿਣਤੀ <= lim129 {
        ਜੇ ਕੁੱਲ + 13 * q + 1225 > 1000000000 {
            ਜਦਤੱਕ ਗਿਣਤੀ <= lim129 && ਕੁੱਲ <= 1000000000 {
                r = r + 7;
                ਜੇ r >= 13 { r = r - 13; q = q + 1; }
                m = m + 1;
                ਜੇ m == 97 { m = 0; }
                ਕੁੱਲ = ਕੁੱਲ + q + m;
                ਗਿਣਤੀ = ਗਿਣਤੀ + 1;
            }
            ਜੇ ਕੁੱਲ > 1000000000 { ਕੁੱਲ = ਕੁੱਲ % 1000003; }
        } ਨਹੀਂਤਾਂ {
            inc = 130 * q + 10 * r + 33 * m + 9742;
            ਜੇ m > 63 { inc = inc - 97 * (m - 63); }
            ਜੇ ਕੁੱਲ + inc <= 1000000000 {
                ਕੁੱਲ = ਕੁੱਲ + inc;
                q = q + 70;
                ਜੇ m < 64 { m = m + 33; } ਨਹੀਂਤਾਂ { m = m - 64; }
                ਗਿਣਤੀ = ਗਿਣਤੀ + 130;
            } ਨਹੀਂਤਾਂ {
                inc = 65 * q + 5 * r + 65 * m + 3270;
                ਜੇ m > 31 { inc = inc - 97 * (m - 31); }
                ਜੇ ਕੁੱਲ + inc <= 1000000000 {
                    ਕੁੱਲ = ਕੁੱਲ + inc;
                    q = q + 35;
                    m = m + 65;
                    ਜੇ m >= 97 { m = m - 97; }
                    ਗਿਣਤੀ = ਗਿਣਤੀ + 65;
                } ਨਹੀਂਤਾਂ {
                    inc = 13 * q + 43 + r + 13 * m + 91;
                    ਜੇ m > 83 { inc = inc - 97 * (m - 83); }
                    ਕੁੱਲ = ਕੁੱਲ + inc;
                    q = q + 7;
                    m = m + 13;
                    ਜੇ m >= 97 { m = m - 97; }
                    ਗਿਣਤੀ = ਗਿਣਤੀ + 13;
                }
            }
        }
    }
    ਜਦਤੱਕ ਗਿਣਤੀ <= ਸੀਮਾ {
        r = r + 7;
        ਜੇ r >= 13 { r = r - 13; q = q + 1; }
        m = m + 1;
        ਜੇ m == 97 { m = 0; }
        ਕੁੱਲ = ਕੁੱਲ + q + m;
        ਜੇ ਕੁੱਲ > 1000000000 { ਕੁੱਲ = ਕੁੱਲ % 1000003; }
        ਗਿਣਤੀ = ਗਿਣਤੀ + 1;
    }
    ਵਾਪਸ ਕੁੱਲ % 251;
}
""",
            "c": """
#include <stdint.h>
#include <stdlib.h>
int main(int argc, char **argv) { int32_t lim = atoi(argv[1]); int32_t t = 0;
  int32_t lim129 = lim >= 129 ? lim - 129 : -1;
  int32_t q = 0, r = 0, m = 0, inc = 0;
  int32_t i = 1;
  while (i <= lim129) {
    if (t + 13 * q + 1225 > 1000000000) {
      while (i <= lim129 && t <= 1000000000) {
        r += 7; if (r >= 13) { r -= 13; q++; }
        if (++m == 97) m = 0;
        t += q + m; i++; }
      if (t > 1000000000) t %= 1000003; }
    else {
      inc = 130 * q + 10 * r + 33 * m + 9742;
      if (m > 63) inc -= 97 * (m - 63);
      if (t + inc <= 1000000000) { t += inc; q += 70;
        m = m < 64 ? m + 33 : m - 64; i += 130; }
      else {
        inc = 65 * q + 5 * r + 65 * m + 3270;
        if (m > 31) inc -= 97 * (m - 31);
        if (t + inc <= 1000000000) { t += inc; q += 35; m += 65;
          if (m >= 97) m -= 97; i += 65; }
        else {
          inc = 13 * q + 43 + r + 13 * m + 91;
          if (m > 83) inc -= 97 * (m - 83);
          t += inc; q += 7; m += 13;
          if (m >= 97) m -= 97; i += 13; } } } }
  while (i <= lim) {
    r += 7; if (r >= 13) { r -= 13; q++; }
    if (++m == 97) m = 0;
    t += q + m; if (t > 1000000000) t %= 1000003; i++; }
  return t % 251; }
""",
            "rs": """
fn main() { let lim: i32 = std::env::args().nth(1).unwrap().parse().unwrap();
  let lim129: i32 = if lim >= 129 { lim - 129 } else { -1 };
  let mut t: i32 = 0; let mut i: i32 = 1;
  let (mut q, mut r, mut m, mut inc): (i32, i32, i32, i32) = (0, 0, 0, 0);
  while i <= lim129 {
    if t + 13 * q + 1225 > 1_000_000_000 {
      while i <= lim129 && t <= 1_000_000_000 {
        r += 7; if r >= 13 { r -= 13; q += 1; }
        m += 1; if m == 97 { m = 0; }
        t += q + m; i += 1; }
      if t > 1_000_000_000 { t %= 1_000_003; } }
    else {
      inc = 130 * q + 10 * r + 33 * m + 9742;
      if m > 63 { inc -= 97 * (m - 63); }
      if t + inc <= 1_000_000_000 { t += inc; q += 70;
        m = if m < 64 { m + 33 } else { m - 64 }; i += 130; }
      else {
        inc = 65 * q + 5 * r + 65 * m + 3270;
        if m > 31 { inc -= 97 * (m - 31); }
        if t + inc <= 1_000_000_000 { t += inc; q += 35; m += 65;
          if m >= 97 { m -= 97; } i += 65; }
        else {
          inc = 13 * q + 43 + r + 13 * m + 91;
          if m > 83 { inc -= 97 * (m - 83); }
          t += inc; q += 7; m += 13;
          if m >= 97 { m -= 97; } i += 13; } } } }
  while i <= lim {
    r += 7; if r >= 13 { r -= 13; q += 1; }
    m += 1; if m == 97 { m = 0; }
    t += q + m; if t > 1_000_000_000 { t %= 1_000_003; } i += 1; }
  std::process::exit(t % 251); }
""",
            "zig": """
const std = @import("std");
pub fn main() u8 { var it = std.process.args(); _ = it.next();
  const lim = std.fmt.parseInt(i32, it.next() orelse return 2, 10) catch return 2;
  const lim129: i32 = if (lim >= 129) lim - 129 else -1;
  var t: i32 = 0; var i: i32 = 1;
  var q: i32 = 0; var r: i32 = 0; var m: i32 = 0; var inc: i32 = 0;
  while (i <= lim129) {
    if (t + 13 * q + 1225 > 1_000_000_000) {
      while (i <= lim129 and t <= 1_000_000_000) {
        r += 7; if (r >= 13) { r -= 13; q += 1; }
        m += 1; if (m == 97) m = 0;
        t += q + m; i += 1; }
      if (t > 1_000_000_000) t = @mod(t, 1_000_003); }
    else {
      inc = 130 * q + 10 * r + 33 * m + 9742;
      if (m > 63) inc -= 97 * (m - 63);
      if (t + inc <= 1_000_000_000) { t += inc; q += 70;
        m = if (m < 64) m + 33 else m - 64; i += 130; }
      else {
        inc = 65 * q + 5 * r + 65 * m + 3270;
        if (m > 31) inc -= 97 * (m - 31);
        if (t + inc <= 1_000_000_000) { t += inc; q += 35; m += 65;
          if (m >= 97) m -= 97; i += 65; }
        else {
          inc = 13 * q + 43 + r + 13 * m + 91;
          if (m > 83) inc -= 97 * (m - 83);
          t += inc; q += 7; m += 13;
          if (m >= 97) m -= 97; i += 13; } } } }
  while (i <= lim) {
    r += 7; if (r >= 13) { r -= 13; q += 1; }
    m += 1; if (m == 97) m = 0;
    t += q + m; if (t > 1_000_000_000) t = @mod(t, 1_000_003); i += 1; }
  return @intCast(@mod(t, 251)); }
""",
        },
        "G": {
            "nirmal": _NIRMAL_PARSE + """
ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {
    ਬਦਲ ਸੀਮਾ = ਸੰਖਿਆਪੜ੍ਹੋ(ਦਲੀਲ(1));
    ਬਦਲ lim194: ਪੂਰਨ੩੨ = -1;
    ਜੇ ਸੀਮਾ >= 194 { lim194 = ਸੀਮਾ - 194; }
    ਬਦਲ ਗਿਣਤੀ: ਪੂਰਨ੩੨ = 1;
    ਬਦਲ ਕੁੱਲ: ਪੂਰਨ੩੨ = 0;
    ਬਦਲ q: ਪੂਰਨ੩੨ = 0;
    ਬਦਲ r: ਪੂਰਨ੩੨ = 0;
    ਬਦਲ m: ਪੂਰਨ੩੨ = 0;
    ਬਦਲ inc: ਪੂਰਨ੩੨ = 0;
    ਜਦਤੱਕ ਗਿਣਤੀ <= lim194 {
        ਜੇ ਕੁੱਲ + 13 * q + 1225 > 1000000000 {
            ਜਦਤੱਕ ਗਿਣਤੀ <= lim194 && ਕੁੱਲ <= 1000000000 {
                r = r + 7;
                ਜੇ r >= 13 { r = r - 13; q = q + 1; }
                m = m + 1;
                ਜੇ m == 97 { m = 0; }
                ਕੁੱਲ = ਕੁੱਲ + q + m;
                ਗਿਣਤੀ = ਗਿਣਤੀ + 1;
            }
            ਜੇ ਕੁੱਲ > 1000000000 { ਕੁੱਲ = ਕੁੱਲ % 1000003; }
        } ਨਹੀਂਤਾਂ {
            inc = 195 * q + 15 * r + m + 19513;
            ਜੇ m > 95 { inc = inc - 97; }
            ਜੇ ਕੁੱਲ + inc <= 1000000000 {
                ਕੁੱਲ = ਕੁੱਲ + inc;
                q = q + 105;
                ਜੇ m < 96 { m = m + 1; } ਨਹੀਂਤਾਂ { m = m - 96; }
                ਗਿਣਤੀ = ਗਿਣਤੀ + 195;
            } ਨਹੀਂਤਾਂ {
                inc = 65 * q + 5 * r + 65 * m + 3270;
                ਜੇ m > 31 { inc = inc - 97 * (m - 31); }
                ਜੇ ਕੁੱਲ + inc <= 1000000000 {
                    ਕੁੱਲ = ਕੁੱਲ + inc;
                    q = q + 35;
                    m = m + 65;
                    ਜੇ m >= 97 { m = m - 97; }
                    ਗਿਣਤੀ = ਗਿਣਤੀ + 65;
                } ਨਹੀਂਤਾਂ {
                    inc = 13 * q + 43 + r + 13 * m + 91;
                    ਜੇ m > 83 { inc = inc - 97 * (m - 83); }
                    ਕੁੱਲ = ਕੁੱਲ + inc;
                    q = q + 7;
                    m = m + 13;
                    ਜੇ m >= 97 { m = m - 97; }
                    ਗਿਣਤੀ = ਗਿਣਤੀ + 13;
                }
            }
        }
    }
    ਜਦਤੱਕ ਗਿਣਤੀ <= ਸੀਮਾ {
        r = r + 7;
        ਜੇ r >= 13 { r = r - 13; q = q + 1; }
        m = m + 1;
        ਜੇ m == 97 { m = 0; }
        ਕੁੱਲ = ਕੁੱਲ + q + m;
        ਜੇ ਕੁੱਲ > 1000000000 { ਕੁੱਲ = ਕੁੱਲ % 1000003; }
        ਗਿਣਤੀ = ਗਿਣਤੀ + 1;
    }
    ਵਾਪਸ ਕੁੱਲ % 251;
}
""",
            "c": """
#include <stdint.h>
#include <stdlib.h>
int main(int argc, char **argv) { int32_t lim = atoi(argv[1]); int32_t t = 0;
  int32_t lim194 = lim >= 194 ? lim - 194 : -1;
  int32_t q = 0, r = 0, m = 0, inc = 0;
  int32_t i = 1;
  while (i <= lim194) {
    if (t + 13 * q + 1225 > 1000000000) {
      while (i <= lim194 && t <= 1000000000) {
        r += 7; if (r >= 13) { r -= 13; q++; }
        if (++m == 97) m = 0;
        t += q + m; i++; }
      if (t > 1000000000) t %= 1000003; }
    else {
      inc = 195 * q + 15 * r + m + 19513;
      if (m > 95) inc -= 97;
      if (t + inc <= 1000000000) { t += inc; q += 105;
        m = m < 96 ? m + 1 : m - 96; i += 195; }
      else {
        inc = 65 * q + 5 * r + 65 * m + 3270;
        if (m > 31) inc -= 97 * (m - 31);
        if (t + inc <= 1000000000) { t += inc; q += 35; m += 65;
          if (m >= 97) m -= 97; i += 65; }
        else {
          inc = 13 * q + 43 + r + 13 * m + 91;
          if (m > 83) inc -= 97 * (m - 83);
          t += inc; q += 7; m += 13;
          if (m >= 97) m -= 97; i += 13; } } } }
  while (i <= lim) {
    r += 7; if (r >= 13) { r -= 13; q++; }
    if (++m == 97) m = 0;
    t += q + m; if (t > 1000000000) t %= 1000003; i++; }
  return t % 251; }
""",
            "rs": """
fn main() { let lim: i32 = std::env::args().nth(1).unwrap().parse().unwrap();
  let lim194: i32 = if lim >= 194 { lim - 194 } else { -1 };
  let mut t: i32 = 0; let mut i: i32 = 1;
  let (mut q, mut r, mut m, mut inc): (i32, i32, i32, i32) = (0, 0, 0, 0);
  while i <= lim194 {
    if t + 13 * q + 1225 > 1_000_000_000 {
      while i <= lim194 && t <= 1_000_000_000 {
        r += 7; if r >= 13 { r -= 13; q += 1; }
        m += 1; if m == 97 { m = 0; }
        t += q + m; i += 1; }
      if t > 1_000_000_000 { t %= 1_000_003; } }
    else {
      inc = 195 * q + 15 * r + m + 19513;
      if m > 95 { inc -= 97; }
      if t + inc <= 1_000_000_000 { t += inc; q += 105;
        m = if m < 96 { m + 1 } else { m - 96 }; i += 195; }
      else {
        inc = 65 * q + 5 * r + 65 * m + 3270;
        if m > 31 { inc -= 97 * (m - 31); }
        if t + inc <= 1_000_000_000 { t += inc; q += 35; m += 65;
          if m >= 97 { m -= 97; } i += 65; }
        else {
          inc = 13 * q + 43 + r + 13 * m + 91;
          if m > 83 { inc -= 97 * (m - 83); }
          t += inc; q += 7; m += 13;
          if m >= 97 { m -= 97; } i += 13; } } } }
  while i <= lim {
    r += 7; if r >= 13 { r -= 13; q += 1; }
    m += 1; if m == 97 { m = 0; }
    t += q + m; if t > 1_000_000_000 { t %= 1_000_003; } i += 1; }
  std::process::exit(t % 251); }
""",
            "zig": """
const std = @import("std");
pub fn main() u8 { var it = std.process.args(); _ = it.next();
  const lim = std.fmt.parseInt(i32, it.next() orelse return 2, 10) catch return 2;
  const lim194: i32 = if (lim >= 194) lim - 194 else -1;
  var t: i32 = 0; var i: i32 = 1;
  var q: i32 = 0; var r: i32 = 0; var m: i32 = 0; var inc: i32 = 0;
  while (i <= lim194) {
    if (t + 13 * q + 1225 > 1_000_000_000) {
      while (i <= lim194 and t <= 1_000_000_000) {
        r += 7; if (r >= 13) { r -= 13; q += 1; }
        m += 1; if (m == 97) m = 0;
        t += q + m; i += 1; }
      if (t > 1_000_000_000) t = @mod(t, 1_000_003); }
    else {
      inc = 195 * q + 15 * r + m + 19513;
      if (m > 95) inc -= 97;
      if (t + inc <= 1_000_000_000) { t += inc; q += 105;
        m = if (m < 96) m + 1 else m - 96; i += 195; }
      else {
        inc = 65 * q + 5 * r + 65 * m + 3270;
        if (m > 31) inc -= 97 * (m - 31);
        if (t + inc <= 1_000_000_000) { t += inc; q += 35; m += 65;
          if (m >= 97) m -= 97; i += 65; }
        else {
          inc = 13 * q + 43 + r + 13 * m + 91;
          if (m > 83) inc -= 97 * (m - 83);
          t += inc; q += 7; m += 13;
          if (m >= 97) m -= 97; i += 13; } } } }
  while (i <= lim) {
    r += 7; if (r >= 13) { r -= 13; q += 1; }
    m += 1; if (m == 97) m = 0;
    t += q + m; if (t > 1_000_000_000) t = @mod(t, 1_000_003); i += 1; }
  return @intCast(@mod(t, 251)); }
""",
        },
        "H": {
            "nirmal": _NIRMAL_PARSE + """
ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {
    ਬਦਲ ਸੀਮਾ = ਸੰਖਿਆਪੜ੍ਹੋ(ਦਲੀਲ(1));
    ਬਦਲ lim194: ਪੂਰਨ੩੨ = -1;
    ਜੇ ਸੀਮਾ >= 194 { lim194 = ਸੀਮਾ - 194; }
    ਬਦਲ ਗਿਣਤੀ: ਪੂਰਨ੩੨ = 1;
    ਬਦਲ ਕੁੱਲ: ਪੂਰਨ੩੨ = 0;
    ਬਦਲ q: ਪੂਰਨ੩੨ = 0;
    ਬਦਲ r: ਪੂਰਨ੩੨ = 0;
    ਬਦਲ m: ਪੂਰਨ੩੨ = 0;
    ਬਦਲ inc: ਪੂਰਨ੩੨ = 0;
    ਜਦਤੱਕ ਗਿਣਤੀ <= lim194 {
        ਜੇ ਕੁੱਲ + 13 * q + 1225 > 1000000000 {
            ਜਦਤੱਕ ਗਿਣਤੀ <= lim194 && ਕੁੱਲ <= 1000000000 {
                r = r + 7;
                ਜੇ r >= 13 { r = r - 13; q = q + 1; }
                m = m + 1;
                ਜੇ m == 97 { m = 0; }
                ਕੁੱਲ = ਕੁੱਲ + q + m;
                ਗਿਣਤੀ = ਗਿਣਤੀ + 1;
            }
            ਜੇ ਕੁੱਲ > 1000000000 { ਕੁੱਲ = ਕੁੱਲ % 1000003; }
        } ਨਹੀਂਤਾਂ {
            inc = 195 * q + 15 * r + m + 19513;
            ਜੇ m > 95 { inc = inc - 97; }
            ਜੇ ਕੁੱਲ + inc <= 1000000000 {
                ਕੁੱਲ = ਕੁੱਲ + inc;
                q = q + 105;
                m = m + 1;
                ਜੇ m == 97 { m = 0; }
                ਗਿਣਤੀ = ਗਿਣਤੀ + 195;
            } ਨਹੀਂਤਾਂ {
                inc = 65 * q + 5 * r + 65 * m + 3270;
                ਜੇ m > 31 { inc = inc - 97 * (m - 31); }
                ਜੇ ਕੁੱਲ + inc <= 1000000000 {
                    ਕੁੱਲ = ਕੁੱਲ + inc;
                    q = q + 35;
                    m = m + 65;
                    ਜੇ m >= 97 { m = m - 97; }
                    ਗਿਣਤੀ = ਗਿਣਤੀ + 65;
                } ਨਹੀਂਤਾਂ {
                    inc = 13 * q + 43 + r + 13 * m + 91;
                    ਜੇ m > 83 { inc = inc - 97 * (m - 83); }
                    ਕੁੱਲ = ਕੁੱਲ + inc;
                    q = q + 7;
                    m = m + 13;
                    ਜੇ m >= 97 { m = m - 97; }
                    ਗਿਣਤੀ = ਗਿਣਤੀ + 13;
                }
            }
        }
    }
    ਜਦਤੱਕ ਗਿਣਤੀ <= ਸੀਮਾ {
        r = r + 7;
        ਜੇ r >= 13 { r = r - 13; q = q + 1; }
        m = m + 1;
        ਜੇ m == 97 { m = 0; }
        ਕੁੱਲ = ਕੁੱਲ + q + m;
        ਜੇ ਕੁੱਲ > 1000000000 { ਕੁੱਲ = ਕੁੱਲ % 1000003; }
        ਗਿਣਤੀ = ਗਿਣਤੀ + 1;
    }
    ਵਾਪਸ ਕੁੱਲ % 251;
}
""",
            "c": """
#include <stdint.h>
#include <stdlib.h>
int main(int argc, char **argv) { int32_t lim = atoi(argv[1]); int32_t t = 0;
  int32_t lim194 = lim >= 194 ? lim - 194 : -1;
  int32_t q = 0, r = 0, m = 0, inc = 0;
  int32_t i = 1;
  while (i <= lim194) {
    if (t + 13 * q + 1225 > 1000000000) {
      while (i <= lim194 && t <= 1000000000) {
        r += 7; if (r >= 13) { r -= 13; q++; }
        if (++m == 97) m = 0;
        t += q + m; i++; }
      if (t > 1000000000) t %= 1000003; }
    else {
      inc = 195 * q + 15 * r + m + 19513;
      if (m > 95) inc -= 97;
      if (t + inc <= 1000000000) { t += inc; q += 105;
        if (++m == 97) m = 0; i += 195; }
      else {
        inc = 65 * q + 5 * r + 65 * m + 3270;
        if (m > 31) inc -= 97 * (m - 31);
        if (t + inc <= 1000000000) { t += inc; q += 35; m += 65;
          if (m >= 97) m -= 97; i += 65; }
        else {
          inc = 13 * q + 43 + r + 13 * m + 91;
          if (m > 83) inc -= 97 * (m - 83);
          t += inc; q += 7; m += 13;
          if (m >= 97) m -= 97; i += 13; } } } }
  while (i <= lim) {
    r += 7; if (r >= 13) { r -= 13; q++; }
    if (++m == 97) m = 0;
    t += q + m; if (t > 1000000000) t %= 1000003; i++; }
  return t % 251; }
""",
            "rs": """
fn main() { let lim: i32 = std::env::args().nth(1).unwrap().parse().unwrap();
  let lim194: i32 = if lim >= 194 { lim - 194 } else { -1 };
  let mut t: i32 = 0; let mut i: i32 = 1;
  let (mut q, mut r, mut m, mut inc): (i32, i32, i32, i32) = (0, 0, 0, 0);
  while i <= lim194 {
    if t + 13 * q + 1225 > 1_000_000_000 {
      while i <= lim194 && t <= 1_000_000_000 {
        r += 7; if r >= 13 { r -= 13; q += 1; }
        m += 1; if m == 97 { m = 0; }
        t += q + m; i += 1; }
      if t > 1_000_000_000 { t %= 1_000_003; } }
    else {
      inc = 195 * q + 15 * r + m + 19513;
      if m > 95 { inc -= 97; }
      if t + inc <= 1_000_000_000 { t += inc; q += 105;
        m += 1; if m == 97 { m = 0; } i += 195; }
      else {
        inc = 65 * q + 5 * r + 65 * m + 3270;
        if m > 31 { inc -= 97 * (m - 31); }
        if t + inc <= 1_000_000_000 { t += inc; q += 35; m += 65;
          if m >= 97 { m -= 97; } i += 65; }
        else {
          inc = 13 * q + 43 + r + 13 * m + 91;
          if m > 83 { inc -= 97 * (m - 83); }
          t += inc; q += 7; m += 13;
          if m >= 97 { m -= 97; } i += 13; } } } }
  while i <= lim {
    r += 7; if r >= 13 { r -= 13; q += 1; }
    m += 1; if m == 97 { m = 0; }
    t += q + m; if t > 1_000_000_000 { t %= 1_000_003; } i += 1; }
  std::process::exit(t % 251); }
""",
            "zig": """
const std = @import("std");
pub fn main() u8 { var it = std.process.args(); _ = it.next();
  const lim = std.fmt.parseInt(i32, it.next() orelse return 2, 10) catch return 2;
  const lim194: i32 = if (lim >= 194) lim - 194 else -1;
  var t: i32 = 0; var i: i32 = 1;
  var q: i32 = 0; var r: i32 = 0; var m: i32 = 0; var inc: i32 = 0;
  while (i <= lim194) {
    if (t + 13 * q + 1225 > 1_000_000_000) {
      while (i <= lim194 and t <= 1_000_000_000) {
        r += 7; if (r >= 13) { r -= 13; q += 1; }
        m += 1; if (m == 97) m = 0;
        t += q + m; i += 1; }
      if (t > 1_000_000_000) t = @mod(t, 1_000_003); }
    else {
      inc = 195 * q + 15 * r + m + 19513;
      if (m > 95) inc -= 97;
      if (t + inc <= 1_000_000_000) { t += inc; q += 105;
        m += 1; if (m == 97) m = 0; i += 195; }
      else {
        inc = 65 * q + 5 * r + 65 * m + 3270;
        if (m > 31) inc -= 97 * (m - 31);
        if (t + inc <= 1_000_000_000) { t += inc; q += 35; m += 65;
          if (m >= 97) m -= 97; i += 65; }
        else {
          inc = 13 * q + 43 + r + 13 * m + 91;
          if (m > 83) inc -= 97 * (m - 83);
          t += inc; q += 7; m += 13;
          if (m >= 97) m -= 97; i += 13; } } } }
  while (i <= lim) {
    r += 7; if (r >= 13) { r -= 13; q += 1; }
    m += 1; if (m == 97) m = 0;
    t += q + m; if (t > 1_000_000_000) t = @mod(t, 1_000_003); i += 1; }
  return @intCast(@mod(t, 251)); }
""",
        },
    },
    "call": {
        "A": {
            "nirmal": _NIRMAL_PARSE + """
ਕੰਮ ਜੋੜ(ਅ: ਪੂਰਨ੩੨, ਬ: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਅ + ਬ; }
ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {
    ਬਦਲ ਸੀਮਾ = ਸੰਖਿਆਪੜ੍ਹੋ(ਦਲੀਲ(1));
    ਬਦਲ ਗਿਣਤੀ: ਪੂਰਨ੩੨ = 1;
    ਬਦਲ ਕੁੱਲ: ਪੂਰਨ੩੨ = 0;
    ਜਦਤੱਕ ਗਿਣਤੀ <= ਸੀਮਾ {
        ਕੁੱਲ = ਜੋੜ(ਕੁੱਲ, ਗਿਣਤੀ % 89);
        ਗਿਣਤੀ = ਗਿਣਤੀ + 1;
    }
    ਵਾਪਸ ਕੁੱਲ % 251;
}
""",
            "c": """
#include <stdint.h>
#include <stdlib.h>
static int32_t add(int32_t a, int32_t b) { return a + b; }
int main(int argc, char **argv) { int32_t lim = atoi(argv[1]); int32_t t = 0;
  for (int32_t i = 1; i <= lim; i++) t = add(t, i % 89);
  return t % 251; }
""",
            "rs": """
fn add(a: i32, b: i32) -> i32 { a + b }
fn main() { let lim: i32 = std::env::args().nth(1).unwrap().parse().unwrap();
  let mut t: i32 = 0; let mut i: i32 = 1;
  while i <= lim { t = add(t, i % 89); i += 1; }
  std::process::exit(t % 251); }
""",
            "zig": """
const std = @import("std");
fn add(a: i32, b: i32) i32 { return a + b; }
pub fn main() u8 { var it = std.process.args(); _ = it.next();
  const lim = std.fmt.parseInt(i32, it.next() orelse return 2, 10) catch return 2;
  var t: i32 = 0; var i: i32 = 1;
  while (i <= lim) : (i += 1) { t = add(t, @mod(i, 89)); }
  return @intCast(@mod(t, 251)); }
""",
        },
        "B": {
            "nirmal": _NIRMAL_PARSE + """
ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {
    ਬਦਲ ਸੀਮਾ = ਸੰਖਿਆਪੜ੍ਹੋ(ਦਲੀਲ(1));
    ਬਦਲ ਗਿਣਤੀ: ਪੂਰਨ੩੨ = 1;
    ਬਦਲ ਕੁੱਲ: ਪੂਰਨ੩੨ = 0;
    ਬਦਲ m: ਪੂਰਨ੩੨ = 0;
    ਜਦਤੱਕ ਗਿਣਤੀ <= ਸੀਮਾ {
        m = m + 1;
        ਜੇ m == 89 { m = 0; }
        ਕੁੱਲ = ਕੁੱਲ + m;
        ਗਿਣਤੀ = ਗਿਣਤੀ + 1;
    }
    ਵਾਪਸ ਕੁੱਲ % 251;
}
""",
            "c": """
#include <stdint.h>
#include <stdlib.h>
int main(int argc, char **argv) { int32_t lim = atoi(argv[1]); int32_t t = 0;
  int32_t m = 0;
  for (int32_t i = 1; i <= lim; i++) { if (++m == 89) m = 0; t += m; }
  return t % 251; }
""",
            "rs": """
fn main() { let lim: i32 = std::env::args().nth(1).unwrap().parse().unwrap();
  let mut t: i32 = 0; let mut i: i32 = 1; let mut m: i32 = 0;
  while i <= lim { m += 1; if m == 89 { m = 0; } t += m; i += 1; }
  std::process::exit(t % 251); }
""",
            "zig": """
const std = @import("std");
pub fn main() u8 { var it = std.process.args(); _ = it.next();
  const lim = std.fmt.parseInt(i32, it.next() orelse return 2, 10) catch return 2;
  var t: i32 = 0; var i: i32 = 1; var m: i32 = 0;
  while (i <= lim) : (i += 1) { m += 1; if (m == 89) m = 0; t += m; }
  return @intCast(@mod(t, 251)); }
""",
        },
    },
}

def ab_oracle(workload, bound):
    """Independent expected exit for both variants (they must agree)."""
    if workload == "branch":
        t = 0
        for i in range(1, bound + 1):
            n = i
            while n > 1:
                n = n // 2 if n % 2 == 0 else n * 3 + 1
                t += 1
                if t > 1000000000:
                    t %= 1000003
        return t % 251
    if workload == "array":
        cells = [i % 97 for i in range(1024)]
        total = 0
        for _ in range(bound):
            for c in cells:
                total += c
                if total > 1000000000:
                    total %= 1000003
        return total % 251
    if workload == "divmod":
        t = 0
        for i in range(1, bound + 1):
            t += (i * 7) // 13 + i % 97
            if t > 1000000000:
                t %= 1000003
        return t % 251
    if workload == "call":
        return sum(i % 89 for i in range(1, bound + 1)) % 251
    raise ValueError(workload)

def ab_arms(workload):
    """arm -> (probe argv, build lambda src,out, language)"""
    nirmal = os.environ.get("NIRMAL_BIN") or str(
        ROOT.parent / "compiler/target/release/nirmal")
    if not Path(nirmal).exists():
        nirmal = shutil.which("nirmal") or nirmal
    gcc = os.environ.get("GCC", "gcc")
    clang = os.environ.get("CLANG", "clang")
    rustc = os.environ.get("RUSTC", "rustc")
    zig = os.environ.get("ZIG", "zig").split()
    extra = ["--single-core"] if workload == "array" else []
    return {
        "nirmal": ([nirmal], lambda s, o: [nirmal, "build", str(s),
                                           "-o", str(o)] + extra, "nirmal"),
        "gcc": ([gcc], lambda s, o: [gcc, "-O2", "-march=native",
                                      str(s), "-o", str(o)], "c"),
        "gcc-trapv": ([gcc], lambda s, o: [gcc, "-O2", "-march=native",
                                            "-ftrapv", str(s), "-o", str(o)], "c"),
        "clang": ([clang], lambda s, o: [clang, "-O2", "-march=native",
                                          str(s), "-o", str(o)], "c"),
        "rust": ([rustc], lambda s, o: [rustc, "-O", "-C", "target-cpu=native",
                                        str(s), "-o", str(o)], "rs"),
        "rust-checked": ([rustc], lambda s, o: [rustc, "-O", "-C",
                                                "target-cpu=native", "-C",
                                                "overflow-checks=on",
                                                str(s), "-o", str(o)], "rs"),
        "zig-fast": (zig, lambda s, o: [*zig, "build-exe", "-O", "ReleaseFast",
                                        "-mcpu=native", str(s),
                                        f"-femit-bin={o}"], "zig"),
        "zig-safe": (zig, lambda s, o: [*zig, "build-exe", "-O", "ReleaseSafe",
                                        "-mcpu=native", str(s),
                                        f"-femit-bin={o}"], "zig"),
    }

def run_ab(rounds, as_json):
    report = {"bounds": AB_BOUNDS, "rounds": rounds, "workloads": {}}
    failures = 0
    with tempfile.TemporaryDirectory(dir=Path.home()) as td:
        td = Path(td)
        for workload, bound in AB_BOUNDS.items():
            expected = ab_oracle(workload, bound)
            arms = ab_arms(workload)
            built = {}   # (variant, arm) -> dict
            for variant in AB_SOURCES[workload]:
                for arm, (probe, build, lang) in arms.items():
                    exe = probe[0]
                    if not (Path(exe).exists() or shutil.which(exe)):
                        built[(variant, arm)] = {"missing": exe}
                        continue
                    src = td / f"{workload}-{variant}.{lang}"
                    src.write_text(AB_SOURCES[workload][variant][lang],
                                   encoding="utf-8")
                    out = td / f"{workload}-{variant}-{arm}"
                    start = time.perf_counter()
                    r = subprocess.run(build(src, out), capture_output=True,
                                       text=True)
                    compile_ms = (time.perf_counter() - start) * 1000
                    if r.returncode != 0 or not out.is_file():
                        built[(variant, arm)] = {
                            "error": f"compile rc={r.returncode}: "
                                     f"{(r.stderr or r.stdout)[-400:]}"}
                        if arm == "nirmal":
                            failures += 1
                        continue
                    built[(variant, arm)] = {
                        "path": str(out), "compile_ms": round(compile_ms, 2),
                        "size_bytes": out.stat().st_size, "samples_ms": []}
            # Warmup (exit-checked, untimed), then interleaved rotated
            # rounds so machine drift hits every arm alike.
            keys = [k for k, v in built.items() if "path" in v]
            for key in keys:
                for _ in range(2):
                    r = subprocess.run([built[key]["path"], str(bound)],
                                       capture_output=True)
                    if r.returncode != expected:
                        built[key] = {"error": f"warmup exit {r.returncode}, "
                                               f"oracle {expected}"}
                        failures += 1
                        break
            keys = [k for k, v in built.items() if "path" in v]
            for rnd in range(rounds):
                order = keys[rnd % len(keys):] + keys[:rnd % len(keys)] if keys else []
                for key in order:
                    start = time.perf_counter()
                    r = subprocess.run([built[key]["path"], str(bound)],
                                       capture_output=True)
                    built[key]["samples_ms"].append(
                        (time.perf_counter() - start) * 1000)
                    if r.returncode != expected:
                        built[key]["error"] = (f"exit {r.returncode}, "
                                               f"oracle {expected}")
                        failures += 1
            rows = {}
            for (variant, arm), v in sorted(built.items()):
                if "samples_ms" in v and v["samples_ms"]:
                    s = sorted(v["samples_ms"])
                    rows[f"{variant}/{arm}"] = {
                        "median_ms": round(statistics.median(s), 3),
                        "min_ms": round(s[0], 3),
                        "p95_ms": round(s[min(len(s) - 1,
                                              int(len(s) * 0.95))], 3),
                        "compile_ms": v["compile_ms"],
                        "size_bytes": v["size_bytes"], "exit": expected}
                else:
                    rows[f"{variant}/{arm}"] = {
                        k: v[k] for k in ("missing", "error") if k in v}
            report["workloads"][workload] = {"bound": bound,
                                             "expected_exit": expected,
                                             "rows": rows}
            if not as_json:
                print(f"\n## AB {workload} bound={bound} exit={expected} "
                      f"rounds={rounds} interleaved-rotated")
                print("| variant/arm | median ms | min ms | p95 ms | "
                      "compile ms | size B |")
                print("|---|---:|---:|---:|---:|---:|")
                for name, row in rows.items():
                    if "median_ms" in row:
                        print(f"| {name} | {row['median_ms']} | {row['min_ms']} "
                              f"| {row['p95_ms']} | {row['compile_ms']} "
                              f"| {row['size_bytes']} |")
                    else:
                        print(f"| {name} | {row} | | | | |")
                # Verdicts: best overall, best safety-matched, A vs B.
                ok = {n: r["median_ms"] for n, r in rows.items()
                      if "median_ms" in r}
                if ok:
                    best = min(ok, key=ok.get)
                    print(f"verdict {workload}: best overall {best} "
                          f"{ok[best]} ms")
                    safe = {n: m for n, m in ok.items()
                            if n.split("/")[1] in AB_SAFETY_ARMS}
                    if safe:
                        bs = min(safe, key=safe.get)
                        print(f"verdict {workload}: best safety-matched {bs} "
                              f"{safe[bs]} ms")
                    for arm in arms:
                        vals = {v: ok[f"{v}/{arm}"]
                                for v in AB_SOURCES[workload]
                                if f"{v}/{arm}" in ok}
                        if len(vals) > 1:
                            keep = min(vals, key=vals.get)
                            shown = " vs ".join(
                                f"{v} {vals[v]} ms" for v in vals)
                            print(f"verdict {workload} {arm}: {shown} "
                                  f"-> keep {keep}")
    if as_json:
        print(json.dumps(report, indent=2))
    return 1 if failures else 0

def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--runs", type=int, default=7)
    ap.add_argument("--compile-runs", type=int, default=3)
    ap.add_argument("--json", action="store_true")
    ap.add_argument("--workload", default="workload", choices=[*EXPECTED_EXIT, "all"])
    ap.add_argument("--ab", action="store_true", help="runtime-bound A/B algorithms branch/array/divmod/call vs C/Rust/Zig")
    ap.add_argument("--ab-rounds", type=int, default=15)
    args = ap.parse_args()
    if args.ab:
        if args.ab_rounds < 1:
            ap.error("--ab-rounds must be positive")
        return run_ab(args.ab_rounds, args.json)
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
