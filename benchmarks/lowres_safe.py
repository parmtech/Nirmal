#!/usr/bin/env python3
"""Low-resource + safety measurement harness (NIR-PERF-01 / NIR-CORE-05 / NIR-QA-01).

Measures, per workload and toolchain: compile CPU+wall time, compile peak RSS,
run CPU+wall time, run peak RSS (wait4 ru_maxrss), binary size raw+stripped,
and checks the exit-code checksum on EVERY sample. Round-robin sampling,
medians reported. Missing toolchain = "missing", never guessed.

Fairness notes (recorded, not hidden):
- Nirmal i32 overflow traps are always on; C overflow is UB, Rust -O and
  Zig ReleaseFast disable checks. Same algorithm, different safety cost.
- ru_maxrss has a floor (~10.8 MiB on the Muse VM) for tiny processes;
  run-RSS differences below the floor are not measurable. The `alloc`
  workload (64 MiB touched) exists to measure RSS above that floor.
- Rust binary size is reported raw AND stripped; same for C/Zig/Nirmal.

Usage:
  NIRMAL_BIN=/path/to/nirmal-self python3 benchmarks/lowres_safe.py \
      [--workloads workload,call,branch,divmod,array,float,alloc] \
      [--compile-samples 5] [--run-samples 15] [--json out.json]
  python3 benchmarks/lowres_safe.py --safety --seed benchmarks/src/workload.nirmal
      # hostile-input classification against $NIRMAL_BIN (or --safety-bin CMD)
      # expectation: clean accept/reject, never crash (signal) or hang.

Nirmal sources are the existing benchmarks/src/<w>.nirmal fixtures
(--nirmal-src-dir). C/Rust/Zig sources are generated here from the same
algorithms so the comparison is algorithm-matched. `alloc` has no Nirmal
fixture yet and is reported missing for Nirmal until one lands.
"""
import argparse, json, os, random, shutil, statistics, subprocess, sys, tempfile, time

EXPECTED = {"workload": 226, "call": 175, "branch": 94, "divmod": 154,
            "array": 8, "float": 107, "alloc": None}  # alloc: cross-check only

C_SRC = {
 "workload": "static int fib(int a){return a<2?a:fib(a-1)+fib(a-2);}"
   "int main(void){int t=0;for(int i=1;i<=10000000;i++)t+=i%97;"
   "return (t%251+fib(28)%251)%251;}",
 "call": "static int add(int a,int b){return a+b;}"
   "int main(void){int t=0;for(int i=1;i<=20000000;i++)t=add(t,i%89);return t%251;}",
 "branch": "int main(void){int t=0;for(int n=1;n<=50000;n++){int a=n;"
   "while(a>1){a=(a%2==0)?a/2:a*3+1;t++;if(t>1000000000)t%=1000003;}}return t%251;}",
 "divmod": "int main(void){int t=0;for(int i=1;i<=10000000;i++){"
   "t+=(i*7)/13+i%97;if(t>1000000000)t%=1000003;}return t%251;}",
 "array": "static int cells[1024];int main(void){for(int i=0;i<1024;i++)cells[i]=i%97;"
   "int t=0;for(int p=0;p<10000;p++)for(int j=0;j<1024;j++){t+=cells[j];"
   "if(t>1000000000)t%=1000003;}return t%251;}",
 "float": "int main(void){double x=1.0;for(int i=0;i<50000000;i++){"
   "x=x*1.0000001+0.5;if(x>1000000.0)x-=999999.0;}return (int)x%251;}",
 "alloc": "#include <stdlib.h>\n#include <string.h>\n"
   "int main(void){size_t n=64u*1024*1024;unsigned char*p=malloc(n);"
   "if(!p)return 1;memset(p,1,n);long s=0;for(size_t i=0;i<n;i+=4096)s+=p[i];"
   "free(p);return (int)(s%251);}",
}
RS_SRC = {
 "workload": "fn fib(a:i32)->i32{if a<2{a}else{fib(a-1)+fib(a-2)}}"
   "fn main(){let mut t=0i32;for i in 1..=10000000{t+=i%97;}"
   "std::process::exit((t%251+fib(28)%251)%251);}",
 "call": "fn add(a:i32,b:i32)->i32{a+b}fn main(){let mut t=0i32;"
   "for i in 1..=20000000{t=add(t,i%89);}std::process::exit(t%251);}",
 "branch": "fn main(){let mut t=0i32;for n in 1..=50000{let mut a=n;"
   "while a>1{a=if a%2==0{a/2}else{a*3+1};t+=1;if t>1000000000{t%=1000003;}}}"
   "std::process::exit(t%251);}",
 "divmod": "fn main(){let mut t=0i32;for i in 1..=10000000{"
   "t+=(i*7)/13+i%97;if t>1000000000{t%=1000003;}}std::process::exit(t%251);}",
 "array": "fn main(){let mut c=[0i32;1024];for i in 0..1024{c[i]=(i as i32)%97;}"
   "let mut t=0i32;for _ in 0..10000{for j in 0..1024{t+=c[j];"
   "if t>1000000000{t%=1000003;}}}std::process::exit(t%251);}",
 "float": "fn main(){let mut x=1.0f64;for _ in 0..50000000{"
   "x=x*1.0000001+0.5;if x>1000000.0{x-=999999.0;}}"
   "std::process::exit((x as i32)%251);}",
 "alloc": "fn main(){let v=vec![1u8;64*1024*1024];"
   "let s:i64=v.iter().step_by(4096).map(|&b|b as i64).sum();"
   "std::process::exit((s%251) as i32);}",
}
ZIG_SRC = {  # same algorithms; used only when zig is present
 "workload": "fn fib(a:i32)i32{return if(a<2)a else fib(a-1)+fib(a-2);}"
   "pub fn main()u8{var t:i32=0;var i:i32=1;while(i<=10000000):(i+=1){t+=@mod(i,97);}"
   "return @intCast(@mod(@mod(t,251)+@mod(fib(28),251),251));}",
 "call": "fn add(a:i32,b:i32)i32{return a+b;}pub fn main()u8{var t:i32=0;"
   "var i:i32=1;while(i<=20000000):(i+=1){t=add(t,@mod(i,89));}"
   "return @intCast(@mod(t,251));}",
 "branch": "pub fn main()u8{var t:i32=0;var n:i32=1;while(n<=50000):(n+=1){"
   "var a=n;while(a>1){a=if(@mod(a,2)==0)@divTrunc(a,2)else a*3+1;t+=1;"
   "if(t>1000000000)t=@mod(t,1000003);}}return @intCast(@mod(t,251));}",
 "divmod": "pub fn main()u8{var t:i32=0;var i:i32=1;"
   "while(i<=10000000):(i+=1){t+=@divTrunc(i*7,13)+@mod(i,97);"
   "if(t>1000000000)t=@mod(t,1000003);}return @intCast(@mod(t,251));}",
 "array": "var cells:[1024]i32=undefined;pub fn main()u8{"
   "for(&cells,0..)|*c,i|c.*=@mod(@as(i32,@intCast(i)),97);var t:i32=0;"
   "var p:i32=0;while(p<10000):(p+=1){for(cells)|c|{t+=c;"
   "if(t>1000000000)t=@mod(t,1000003);}}return @intCast(@mod(t,251));}",
 "float": "pub fn main()u8{var x:f64=1.0;var i:i32=0;"
   "while(i<50000000):(i+=1){x=x*1.0000001+0.5;if(x>1000000.0)x-=999999.0;}"
   "return @intCast(@mod(@as(i32,@intFromFloat(x)),251));}",
 "alloc": "const std=@import(\"std\");pub fn main()u8{"
   "const p=std.heap.page_allocator.alloc(u8,64*1024*1024)catch return 1;"
   "defer std.heap.page_allocator.free(p);@memset(p,1);var s:i64=0;"
   "var i:usize=0;while(i<p.len):(i+=4096){s+=p[i];}"
   "return @intCast(@mod(s,251));}",
}

def run_timed(argv, timeout=120, out_path=None):
    """Return dict(wall_s, cpu_s, rss_kib, exit) via fork/wait4 accounting."""
    t0 = time.perf_counter()
    pid = os.fork()
    if pid == 0:
        fd = os.open(out_path, os.O_WRONLY|os.O_CREAT|os.O_TRUNC) if out_path \
            else os.open(os.devnull, os.O_WRONLY)
        os.dup2(fd, 1); os.dup2(fd, 2)
        try: os.execvp(argv[0], argv)
        except Exception: os._exit(127)
    deadline = t0 + timeout
    while True:
        wpid, status, ru = os.wait4(pid, os.WNOHANG)
        if wpid == pid: break
        if time.perf_counter() > deadline:
            os.kill(pid, 9); _, status, ru = os.wait4(pid, 0)
            return {"wall_s": timeout, "cpu_s": None, "rss_kib": ru.ru_maxrss,
                    "exit": None, "timeout": True}
        time.sleep(0.001)
    code = os.waitstatus_to_exitcode(status)
    return {"wall_s": time.perf_counter() - t0,
            "cpu_s": ru.ru_utime + ru.ru_stime,
            "rss_kib": ru.ru_maxrss, "exit": code}

def median(xs): return statistics.median(xs) if xs else None

def toolchains(nirmal_src_dir):
    tc = {}
    nb = os.environ.get("NIRMAL_BIN")
    tc["nirmal"] = (lambda w, src, out: [nb, "build", src, "-o", out]) if nb else None
    clang = os.environ.get("CLANG", "clang")
    tc["c"] = (lambda w, src, out: [clang, "-O2", src, "-o", out]) \
        if shutil.which(clang) else None
    rustc = os.environ.get("RUSTC", "rustc")
    tc["rust"] = (lambda w, src, out: [rustc, "-O", src, "-o", out]) \
        if shutil.which(rustc) else None
    zig = os.environ.get("ZIG", "zig")
    tc["zig"] = (lambda w, src, out: zig.split() + ["build-exe", "-O",
                 "ReleaseFast", src, "-femit-bin=" + out]) \
        if shutil.which(zig.split()[0]) else None
    return tc

def bench(workloads, compile_samples, run_samples, nirmal_src_dir):
    tc = toolchains(nirmal_src_dir)
    results = {}
    with tempfile.TemporaryDirectory(prefix="lowres-") as td:
        srcs = {}
        for w in workloads:
            srcs[w] = {}
            for lang, table, ext in (("c", C_SRC, "c"), ("rust", RS_SRC, "rs"),
                                     ("zig", ZIG_SRC, "zig")):
                p = os.path.join(td, f"{w}.{ext}")
                open(p, "w").write(table[w]); srcs[w][lang] = p
            cand = os.path.join(nirmal_src_dir, w + ".nirmal")
            srcs[w]["nirmal"] = cand if os.path.exists(cand) else None
        for w in workloads:
            results[w] = {}
            built = {}
            # compile: round-robin across toolchains
            comp = {k: [] for k in tc}
            for _ in range(compile_samples):
                for lang, cmd in tc.items():
                    if cmd is None or srcs[w][lang] is None: continue
                    out = os.path.join(td, f"{w}-{lang}")
                    if os.path.exists(out): os.remove(out)
                    r = run_timed(cmd(w, srcs[w][lang], out))
                    ok = r["exit"] == 0 and os.path.exists(out)
                    comp[lang].append({**r, "ok": ok})
                    if ok: built[lang] = out
            runs = {k: [] for k in tc}
            for _ in range(run_samples):
                for lang in tc:
                    if lang in built:
                        runs[lang].append(run_timed([built[lang]]))
            for lang in tc:
                if tc[lang] is None or srcs[w][lang] is None:
                    results[w][lang] = {"status": "missing"}
                    continue
                cs = [c for c in comp[lang] if c["ok"]]
                rs = runs[lang]
                exp = EXPECTED[w]
                exits = sorted({r["exit"] for r in rs})
                size = os.path.getsize(built[lang]) if lang in built else None
                stripped = None
                if lang in built and shutil.which("strip"):
                    sp = built[lang] + ".stripped"
                    shutil.copy(built[lang], sp)
                    subprocess.run(["strip", sp], capture_output=True)
                    stripped = os.path.getsize(sp)
                results[w][lang] = {
                    "status": "ok" if cs and rs else "failed",
                    "compile_cpu_ms": None if not cs else round(1000*median([c["cpu_s"] for c in cs]), 2),
                    "compile_wall_ms": None if not cs else round(1000*median([c["wall_s"] for c in cs]), 2),
                    "compile_rss_kib": median([c["rss_kib"] for c in cs]),
                    "run_cpu_ms": None if not rs else round(1000*median([r["cpu_s"] for r in rs]), 2),
                    "run_wall_ms": None if not rs else round(1000*median([r["wall_s"] for r in rs]), 2),
                    "run_rss_kib": median([r["rss_kib"] for r in rs]),
                    "size_b": size, "stripped_b": stripped,
                    "exits": exits,
                    "exit_ok": (exp is None or exits == [exp]),
                    "samples": {"compile": len(cs), "run": len(rs)},
                }
    return results

# --- safety: hostile input must be cleanly accepted/rejected, never crash/hang
def hostile_cases(seed_bytes):
    rng = random.Random(20261231)
    cases = {
        "empty": b"", "nul_bytes": b"\x00" * 4096,
        "invalid_utf8": bytes(rng.randrange(256) for _ in range(8192)),
        "huge_token": b"a" * (1024 * 1024),
        "deep_nesting": b"(" * 100000 + b"1" + b")" * 100000,
        "unterminated_string": b'"' + b"x" * 100000,
        "seed_truncated_half": seed_bytes[:len(seed_bytes)//2],
        "seed_truncated_1": seed_bytes[:1],
    }
    for i in range(32):  # deterministic mutations of the seed
        b = bytearray(seed_bytes)
        for _ in range(rng.randrange(1, 16)):
            if b: b[rng.randrange(len(b))] = rng.randrange(256)
        cases[f"mutation_{i:02d}"] = bytes(b)
    return cases

def safety(bin_argv, seed_path, timeout=10):
    seed = open(seed_path, "rb").read() if seed_path and os.path.exists(seed_path) else b""
    out = {}
    with tempfile.TemporaryDirectory(prefix="lowres-safe-") as td:
        for name, data in hostile_cases(seed).items():
            p = os.path.join(td, name + ".nirmal")
            open(p, "wb").write(data)
            op = p + ".out"
            r = run_timed(bin_argv + [p], timeout=timeout, out_path=op)
            out_b = os.path.getsize(op) if os.path.exists(op) else 0
            if out_b > 1024*1024: verdict = "OUTPUT-FLOOD"
            elif r.get("timeout"): verdict = "HANG"
            elif r["exit"] is not None and r["exit"] < 0: verdict = f"CRASH signal {-r['exit']}"
            elif r["exit"] == 0: verdict = "accepted"
            else: verdict = "rejected"
            out[name] = {"verdict": verdict, "exit": r["exit"],
                         "wall_ms": round(1000*r["wall_s"], 1),
                         "rss_kib": r["rss_kib"], "output_b": out_b}
    return out

def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--workloads", default="workload,call,branch,divmod,array,float,alloc")
    ap.add_argument("--compile-samples", type=int, default=5)
    ap.add_argument("--run-samples", type=int, default=15)
    ap.add_argument("--nirmal-src-dir", default="benchmarks/src")
    ap.add_argument("--json")
    ap.add_argument("--safety", action="store_true")
    ap.add_argument("--seed", default="benchmarks/src/workload.nirmal")
    ap.add_argument("--safety-bin", help="command prefix; file path appended")
    a = ap.parse_args()
    payload = {"toolchains": {
        "clang": subprocess.run(["clang", "--version"], capture_output=True,
                                text=True).stdout.splitlines()[:1],
        "rustc": subprocess.run(["rustc", "--version"], capture_output=True,
                                text=True).stdout.splitlines()[:1],
        "zig": shutil.which(os.environ.get("ZIG", "zig")) or "missing",
        "nirmal_bin": os.environ.get("NIRMAL_BIN") or "missing"}}
    if a.safety:
        cmd = (a.safety_bin.split() if a.safety_bin else
               [os.environ["NIRMAL_BIN"], "check"] if os.environ.get("NIRMAL_BIN") else None)
        if not cmd:
            print("safety: no --safety-bin and no NIRMAL_BIN; not run", file=sys.stderr)
            payload["safety"] = {"status": "not-run"}
        else:
            payload["safety"] = safety(cmd, a.seed)
            bad = {k: v for k, v in payload["safety"].items()
                   if v["verdict"].startswith(("CRASH", "HANG", "OUTPUT"))}
            payload["safety_summary"] = {"cases": len(payload["safety"]),
                                         "crash_or_hang": bad}
    else:
        payload["results"] = bench(a.workloads.split(","), a.compile_samples,
                                   a.run_samples, a.nirmal_src_dir)
    text = json.dumps(payload, indent=1, ensure_ascii=False)
    print(text)
    if a.json: open(a.json, "w").write(text + "\n")
    # nonzero if any measured exit checksum is wrong or safety crashed
    bad = False
    for w in payload.get("results", {}).values():
        for r in w.values():
            if r.get("status") == "ok" and not r.get("exit_ok"): bad = True
    if payload.get("safety_summary", {}).get("crash_or_hang"): bad = True
    return 1 if bad else 0

if __name__ == "__main__":
    sys.exit(main())
