# Nirmal benchmarks — speed / memory / size vs C, Rust, Zig

> **100% Nirmal conversion (slice D, 2027-01-01):** the C/Rust/Zig/
> Python competitor files and Python runners were removed from this
> repo by owner order; exact bytes are pinned in
> [PROOF-MANIFEST.md](PROOF-MANIFEST.md) at commit `6e4d6da`, with a
> separate-benchmark-repo proposal flagged for the owner. The
> commands and numbers below are historical and only run on a
> restored checkout of that commit. Nirmal benchmark programs
> (`*.nirmal`) remain here.

Owner rule: **bina number de koi speed claim nahi.** Eh file number dindi hai,
claim nahi kardi. Ik chhota workload hai; wadda suite baad vich.

## Current Linux x86-64 runner

After the [bootstrap](../README.md#run-the-example), use fresh output paths.

```sh
N="$PWD/results/gen2/nirmal-self"
"$N" build benchmarks/bench_runner.nirmal --single-core -o ./runner
"$N" build benchmarks/src/call.nirmal --single-core -o ./call
./runner "$PWD/call" 21 175
```

The CI smoke test checks the six original exit codes (workload 226, call 175,
branch 94, divmod 154, array 8, float 107), plus the wrong-result path.
These process timings include startup and are unsuitable for ranking languages.
The following legacy instructions refer to historical tools. Restore the pinned
comparators into a separate directory for independent comparisons.

## Historical runs

```sh
cargo build --release --manifest-path compiler/Cargo.toml
python3 benchmarks/bench.py            # median run 7, compile 3
python3 benchmarks/bench.py --json
ZIG="python3 -m ziglang" python3 benchmarks/bench.py   # je zig PATH te nahi
```

Env: `NIRMAL_BIN`, `CLANG`, `RUSTC`, `ZIG`. Missing toolchain = "missing"
likheya janda hai, andaza nahi lagda.

## Workload

`src/workload.*` — ikko kam chaaran bhashavaan vich: 10,000,000 loop
(`total += i % 97`, i32) + recursive `fib(28)`, jawab exit code vich.
Saare exit code ikko (226) hon te hi tulna sahi hai; script eh check karda hai.

Each fixture has a fixed expected exit code. The runner checks every timed
execution and the separate RSS execution against that code, including
when only Nirmal is available. It also checks that each compile sample
produces a fresh executable. A failed sample exits the runner nonzero and
omits that tool's timing row. Missing optional compilers are reported.
`--workload all --json` emits one JSON document with a `workloads` map.

| Workload | Expected exit |
|---|---:|
| Loop and Fibonacci | 226 |
| Function calls | 175 |
| Collatz branches | 94 |
| Integer division and remainder | 154 |
| Array traversal | 8 |
| Floating point | 107 |

These values check the fixtures' small exit-code checksums. Use full
results and separate trap tests for claims about semantic equivalence.

## Method / caveats

- Nirmal `build -O2` (LLVM IR → clang), C `clang -O2`, Rust `rustc -O`,
  Zig `build-exe -O ReleaseFast`.
- Nirmal vich i32 overflow trap hamesha on hai; C vich overflow UB hai,
  Rust `-O` te Zig ReleaseFast vich check band ne. Matlab Nirmal zyada
  surakhya naal daud reha hai — eh farak yaad rakho.
- Compile time vich Nirmal da clang link shaamil hai; front-end alag
  `check` / `emit-ir` line vich hai.
- Peak RSS `wait4` `ru_maxrss` to hai; chhote binary layi eh kernel
  accounting vadda number dinda hai — sirf relative tulna layi hai.
- Ik machine, ik workload, garam cache. Faisla lain to pehla apni
  machine te dubara chalao.

## Results — 2026-12-12, Linux x86_64 (Muse VM), run median 9, compile median 3

| Tool | Compile s | Compile RSS KiB | Run s | Run RSS KiB | Size B | Exit ok |
|---|---|---|---|---|---|---|
| Nirmal | 0.0978 | 90580 | 0.0122 | 10980 | 15920 | True |
| C (clang) | 0.0968 | 102560 | 0.0111 | 10984 | 15968 | True |
| Rust | 0.2126 | 87884 | 0.0112 | 10992 | 3667760 | True |
| Zig | 0.3439 | 119152 | 0.0165 | 10992 | 1020448 | True |
| Nirmal check | - | - | 0.0016 | 10996 | - | True |
| Nirmal emit-ir | - | - | 0.0016 | 10996 | - | True |

- Nirmal: nirmal 0.0.1; C: clang 23.1.8; Rust: rustc 1.88.0; Zig: 0.17.1.
- Padhna: is ik workload te Nirmal da run C/Rust to lagbhag 10% pichhe hai
  (overflow trap samet), binary sab to chhota hai (15,920 B), compile
  clang jinna hi hai kyunki link clang karda hai, front-end ~1.6 ms hai.
  Eh "C/Rust/Zig jinna tez" da saboot nahi — sirf pehla number hai.

## Agla

- Wadda suite: text, storage/array, function-call-heavy, kernel boot time.
- CI vich benchmark job, regression te number badle taan report.
- Memory: asal RSS `/proc` VmHWM naal lambe workload te.

## Suite v2 (E5) — call / branch / divmod, 2026-12-12, run median 9

`python3 benchmarks/bench.py --workload all` — chaar workload, ikko jawab
har bhasha vich (exit match check script karda hai).

| Workload | Nirmal | C | Rust | Zig | Exit |
|---|---|---|---|---|---|
| workload (loop+fib) | 0.0125 | 0.0111 | 0.0115 | 0.0164 | 226 |
| call (20M chhote call) | 0.0184 | 0.0165 | 0.0175 | 0.0189 | 175 |
| branch (Collatz 50k) | 0.0161 | 0.0106 | 0.0111 | 0.0185 | 94 |
| divmod (10M div/mod) | 0.0179 | 0.0932 | 0.1131 | 0.1200 | 154 |

Padhna (teacher note, `docs/PERFORMANCE.md` E5):
- **Low:** branch/collatz vich Nirmal C to ~50% pichhe — har kadam te
  overflow/divide trap check branch-heavy code vich mehnga hai. E4
  (trap hoist/range analysis) da sab to wadda fayda ethe milega.
- **Best:** divmod vich Nirmal ~5x tez dikheya, do vaar repeat hoya,
  jawab ikko. Hypothesis: trap/range jaankari LLVM nu loop zyada
  optimize karan dindi hai. Eh ik workload da number hai, aam dawa nahi —
  wajah pakki karna E4/E5 agla experiment hai.
- Call-heavy vich Nirmal C/Rust de ~10% andar hai; chhota function
  inline ho janda hai, call kharcha rukawat nahi.

## Low-resource profiles + scaling (NIR-PERF-01, 2026-12-31)

`benchmarks/low_resource.py` — profiles tiny (1 CPU + 64 MiB `RLIMIT_AS`),
small (1 CPU + 256 MiB), standard (no cap); A/B variants C `-O2`/`-Os`/
`-O2 -march=native`, Rust `-O`/`-O opt-s+strip`, Nirmal pure driver
(traps ON; no variant disables a baseline check); input scaling
0.1x/1x/2x and 1/2/4 parallel-process workers (process throughput, NOT
threads). `RLIMIT_AS` caps virtual address space, not RSS; RSS is
`wait4 ru_maxrss` and sits at a ~11.8 MB accounting floor for every tiny
binary here, so run-RAM differences below that floor are not measurable.
Machine: 4-core Linux x86_64 VM, loaded by parallel workers (CPU-time
medians, run 7 / compile 3). Zig: **missing** on this VM, not guessed.
rustc 1.75.0 (old), clang 23.1.8.

Key numbers (workload/call/array, same pattern each):

- **Tiny/small compile: only Nirmal compiles.** At 64 MiB and 256 MiB
  caps clang and rustc fail to compile in every variant; Nirmal pure
  compiles in ~5-8 ms CPU and runs correctly. Minimum compile cap on
  the probe grid: **Nirmal 44 MiB, clang 384 MiB, rustc 512 MiB**.
  This needed the source-read fallback ladder in
  `compiler/native/{emitter,backend}-linux.nirmal`: the old fixed
  256 MiB reservation failed above a 256 MiB cap; the ladder
  (256→64→16→4→1 MiB, reject-never-truncate) is the A/B winner and the
  only optimization adopted. Output binary byte-identical to pre-fix.
- **Standard run CPU (s):** workload Nirmal 0.0044 / C -O2 0.0143 /
  C native 0.0051 / Rust 0.0134; call Nirmal 0.0457 / C -O2 0.0171 /
  C native 0.0038 / Rust 0.0159; array Nirmal 0.0189 / C -O2 0.0099 /
  C native 0.0082 / Rust 0.0106. Winners: C `-march=native` (big-
  hardware arm; Nirmal has no native-CPU variant yet — honest gap),
  Rust `-O` (opt-s+strip is 35x smaller, 371,096 B, but slower).
  `-Os` never won. Nirmal ahead on workload, behind on call/array.
- **Binary size:** Nirmal 413-621 B, C ~15,936-15,968 B, Rust
  13,243,400+ B (371,096 B stripped variant).
- **Compile CPU/RSS standard:** Nirmal ~0.005 s / ~11.8 MB floor;
  clang ~0.10 s / ~104 MB; rustc ~0.30-0.35 s / ~125-131 MB.
- **Input scaling:** exit codes agree across Nirmal/C/Rust at
  0.1x/1x/2x for all three workloads. At 5x the i32 total overflows:
  Nirmal traps (SIGILL, safety preserved, same before this change),
  C wraps (UB) — so 5x is a safety difference, not a speed row.
- **Worker scaling:** 2/4 parallel processes gave only ~1.1-2.4x
  throughput on this loaded 4-core VM for every tool; numbers are
  noise-dominated and must be rerun on a quiet machine before any
  scaling claim. INCOMPLETE: Zig column, quiet-machine scaling,
  real run-RAM below the RSS floor, thread scaling (binaries are
  single-threaded), Nirmal `-march=native` equivalent.
