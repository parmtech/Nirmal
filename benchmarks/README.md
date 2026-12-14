# Nirmal benchmarks — speed / memory / size vs C, Rust, Zig

Owner rule: **bina number de koi speed claim nahi.** Eh file number dindi hai,
claim nahi kardi. Ik chhota workload hai; wadda suite baad vich.

## Chalao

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
