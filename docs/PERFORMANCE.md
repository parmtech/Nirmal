# Nirmal — Performance experiments

Owner rule (2026-12-12): benchmark bar sirf **C, Rust, Zig** ne. Har experiment
vich same kam, same optimization level, time + binary size + memory number
naal. Haar vi sach likho. **Bina number de koi speed claim nahi.** Ik
microbenchmark general speed da saboot nahi hunda.

## Experiment 1 (2026-12-12): raw-pointer counter + recursive fib(32)

**Tareeka/strategy:** v0.4 raw pointer (`*ਬਦਲ ਪੂਰਨ੬੪`) plain native LLVM `ptr`
te lower hunda hai — reference wangu hi, koi runtime borrow/pointer
bookkeeping, koi allocation nahi. Unsafe block sirf checker boundary hai,
codegen vich zero cost. Checked add har jagah (Nirmal semantics): C vich
`__builtin_add_overflow` + trap, Rust vich `checked_add().unwrap()`
(panic=abort), taan ke semantics matched hon.

**Benchmark:** `fib(32)` recursion, har call te raw pointer through counter
increment (7,049,155 calls), result + count verify karke exit 42. Sab -O2.
Machine: x86_64 shared VM (4 vCPU, noisy), 9 runs, min + median.
**Zig compare nahi hoya:** is machine te zig toolchain available nahi si —
eh gap hai, agle experiment vich zig shamil karna hai.

| Program | min (s) | median (s) | binary size (bytes) | max RSS (KB) |
|---|---|---|---|---|
| Nirmal (raw pointer, -O2 clang backend) | 0.018 | 0.019 | 15,920 | 7,328 |
| C (clang 23.1.8 -O2) | 0.018 | 0.019 | 15,960 | 7,340 |
| C (gcc 13.3.0 -O2) | 0.018 | 0.019 | 16,032 | 7,340 |
| Rust (rustc 1.88 -O, panic=abort) | 0.018 | 0.028 | 3,659,752 | 7,340 |
| Zig | — not measured (toolchain unavailable) | | | |

RSS loader/libc dominated hai, program memory da farak is scale te nahi
disda — eh number sirf eh dasda hai ke koi wadda runtime nahi hai.

**Jeet/haar:** Time vich C naal barabar (min/median ikko), Rust median to
agge par min barabar — noisy shared VM te eh jeet da claim nahi, sirf
"is microbench te C/Rust de barabar" keh sakde haan. Binary size vich
Nirmal sab to chhota (Rust to ~230x chhota, C to vi thoda chhota).
**Haar/limitation:** ohi benchmark `&ਬਦਲ` reference naal likhna hale mumkin
nahi — exclusive reference parameter do vaar pass karna move ho janda hai,
reborrow hale implemented nahi (v0.5-07 wala kam). Raw pointer ne eh kam
kitta, par safe reference nu vi eh karna chahida hai.

**Lesson:** pehla loop benchmark (200M increment) sab languages vich
optimizer ne collapse kar ditta (sab ~0.001s) — oh number bekaar si, is
layi recursion wala benchmark vartya jo collapse nahi hunda. Har benchmark
vich result verify karna lazmi hai.

**Faisla:** plain native `ptr` representation jaari rakho (reference + raw
dono). Agla experiment: reborrow implement karke reference vs raw dobara,
te zig toolchain naal same benchmark.

## Research techniques queue (owner order 2026-12-12)

Proven techniques ik ik karke experiment + C/Rust/Zig benchmark naal test
karniyaan ne, jo jeete oh adopt: SIMD/vectorization (LLVM auto-vectorizer
pehlan verify karo), cache-aware layout, branchless codegen, LTO/PGO,
arena allocation (jadon allocator aave), work-stealing/lock-free (jadon
concurrency aave), incremental/parallel compilation.

**Quantum — saaf sach:** quantum algorithms classical hardware te quantum
speedup nahi dinde; Nirmal compiler/runtime vich ohna da koi asal fayda
hale nahi hai, is layi koi quantum claim nahi. Quantum-inspired classical
optimization (e.g. simulated annealing register allocation/layout search
vich) sirf tado test hovegi jado oh classical tareeke to benchmark vich
jeete — bina number de adopt nahi.
