# Nirmal performance — teacher log: best, low, experiments

Owner rule: **bina number de koi speed claim nahi.** Eh file teacher wangu
har strategy/algorithm experiment likhdi hai — ki try kitta, number ki
aaya, faisla ki hoya — taan ke best-of-best hi agge vartiye, andaza nahi.
Speed, memory, power, reliability pehle ne (owner focus); har experiment
ehna chaaran te parkheya janda hai.

ਪੰਜਾਬੀ ਵਿੱਚ: ਜਿਹੜੀ ਚਾਲ ਸਭ ਤੋਂ ਤੇਜ਼ ਤੇ ਸੁਰੱਖਿਅਤ ਸਾਬਤ ਹੋਵੇ, ਉਹੀ ਰੱਖੋ;
ਜਿਹੜੀ ਹੌਲੀ ਪਵੇ, ਉਹਦਾ ਕਾਰਨ ਲਿਖ ਕੇ ਛੱਡੋ — ਮੁੜ ਉਹੀ ਗ਼ਲਤੀ ਨਾ ਹੋਵੇ।

## Hun tak de number (sach, caveat naal)

### E1. Hosted workload vs C/Rust/Zig (2026-12-12, `benchmarks/README.md`)
10M loop + fib(28), ikko jawab exit 226, median run 9:
Nirmal **0.0122s** / C 0.0111 / Rust 0.0112 / Zig 0.0165.
Binary Nirmal **15,920 B** sab to chhota (C 15,968, Rust 3.67 MB, Zig 1.02 MB).
Front-end `check`/`emit-ir` ~**1.6 ms**; compile kul 0.098s (clang link samet).
- **Best:** binary size, front-end speed, overflow trap ON hoke vi C de
  ~10% andar (C/Rust/Zig de check band si).
- **Low:** run C/Rust to ~10% pichhe — wajah zyadatar har i32 operation te
  overflow trap check hai. Eh surakhya di keemat hai, lukao nahi.
- Caveat: ik workload, ik machine, garam cache. Wadda claim nahi.

### E2. Scheduler policy Nirmal vs C (2026-12-12, N3 smoke run)
Policy median **Nirmal 4.311 ns/tick vs C 4.543 ns/tick** (9×200k ticks,
checksum identical). Hosted policy only; context-switch/IRQ shamil nahi.
- **Best:** saf policy code vich Nirmal C to pichhe nahi — LLVM codegen
  apna kam karda hai.
- **Low:** asal kernel tick (switch+IRQ+IPI) hale measure nahi hoya.

### E3. Kernel size (2026-12-12, N3)
memory-O2 text **5.8 KB**, console-ram-O2 **33.9 KB**. Shell user image
1 page (4096 B) vich 4067 B tak bhar gaya si — lexicon vadhan te 2-page
image karna peya (PR #14).
- **Best:** chhota text = cache vich fit, boot tez.
- **Low:** fixed-size image/frame budget har feature naal takraunda hai;
  size budget pehla likho, feature baad vich.

## Strategy faisle (best-of-best chune hoye)

| Faisla | Kyun best hai | Keemat / low side |
| --- | --- | --- |
| LLVM backend, apna codegen nahi | C/Rust/Zig wali optimization muft; takkar language design vich hai | clang link compile time vich; LLVM version pin lazmi |
| Overflow/divide trap hamesha ON | galti chup-chaap jawab nahi bigad di; reliability | ~10% run cost (E1); hot loop vich check hoist karna agla experiment |
| Zero-cost abstraction rule | jo vartya nahi, kharcha nahi; borrow = native pointer (design) | compiler complexity; galat design = chhupa kharcha |
| No GC, no runtime, no AI raste vich | deterministic, memory control, hardware seedha | ownership checker banana painda hai (v0.4) |
| Immutable ਲਿਖਤ, `{ptr,i32}` view | copy bina pass, sasta | 2GB hadd, length i32 — usize karna ABI to pehla |
| Exports sirf i32→i32 (hun) | simple ABI, test saukha | aggregate pass/return nahi; mangling provisional |
| `--single-core` unsafe storage | kernel islands hun chal peye | concurrency model nahi; SMP layi badalna pavega |
| Round-robin scheduler | simple, parkheya, policy alag file vich | priority/deadline nahi; asal load te kamzor |
| W^X + IPI/TLB shootdown, lock-free handler | surakhya + bounded wait, zero-alloc | handler vich lock banned — design sakht |
| Dialect alias table (data, code nahi) | navi boli = nava data, compiler nahi chhedna | table vaddi hoyi taan lookup cost measure karna pavega |

## Low-performance jagah (lukao nahi, theek karo)

1. **Trap check har operation te** — loop-invariant check bahar kaddho
   (hoist), range analysis naal pakke-safe check hatao. Target: E1 gap
   10% → 3% andar, surakhya ghate bina. Experiment E4.
2. **Compile time clang-bound hai** — front-end 1.6 ms hai, baaki link.
   Incremental/object cache experiment; dawa sirf number naal.
3. **RSS number dhokha dinda hai** — chhote binary te `ru_maxrss`
   kernel accounting hai. Lambe workload te VmHWM naal asal memory napo.
4. **Text length i32, exports i32** — waddi data te ABI todna pavega;
   modules to pehla freeze karo, baad vich mehnga hai.
5. **Fixed budgets** (shell image, frames/process) — har feature to
   pehla size hisaab; budget tode taan design badlo, chup na raho.
6. **Benchmark suite chhota hai** — text, array/storage, call-heavy,
   boot time, dialect lookup; CI vich regression report.

## Experiment protocol (har vaar ehna hi)

1. Hypothesis ik line: "eh badlav X nu Y% tez / Z byte chhota karega."
2. Ikko workload, ikko machine, median (run ≥7), jawab/checksum ikko —
   galat jawab wali speed speed nahi.
3. Chaar number lazmi: runtime, memory (RSS/VmHWM), binary size,
   compile time. Reliability: test suite pass, trap behaviour ohi.
4. C/Rust/Zig naal tulna jithe mumkin; ohna de check/flags saaf likho.
5. Faisla likho: rakheya / chhaddeya + wajah. Chhaddeya experiment vi
   is file vich rahe — teacher ohi hai jo galti dobara na karave.
6. Number is file + `benchmarks/README.md` vich; STATUS vich sirf
   pakka number, ik line.

## Agle experiments (queue)

- E4: trap-check hoist/range-analysis — E1 dubara, gap napo.
- E5: wadda suite (text/array/call/boot) + CI regression job.
- E6: dialect alias lookup cost (table size vs ns/lookup, clarification
  path samet) — boli samajh speed di keemat na bane.
- E7: kernel tick asal cost (switch+IRQ+IPI ack) vs policy-only E2.
- E8: formatter/LSP diagnostics da kharcha — sahi program te zero,
  galti wale te kinna (owner focus: sahi raste te bojh nahi).

### E5. Suite v2: call / branch / divmod (2026-12-12, N2)
`benchmarks/bench.py --workload all`, run median 9, jawab har bhasha
vich ikko: workload Nirmal 0.0125/C 0.0111/Rust 0.0115/Zig 0.0164;
call 0.0184/0.0165/0.0175/0.0189; branch (Collatz) 0.0161/0.0106/
0.0111/0.0185; divmod 0.0179/0.0932/0.1131/0.1200.
- **Best:** divmod ~5x tez (do vaar repeat, ikko jawab, koi idiv nahi
  dono binary vich). Hypothesis: overflow-trap/range jaankari LLVM
  loop optimization nu madad kardi hai — pakka karna bacha hai, aam
  speed dawa nahi.
- **Low:** branch-heavy Collatz vich ~50% pichhe C to — trap check har
  kadam te. E4 da pehla target eh hai.
- Call-heavy C/Rust de ~10% andar; inline kam karda hai.
- Faisla: suite v2 rakheya; E4 trap-hoist to baad branch/divmod dubara
  napo — je divmod fayda trap jaankari to hai, hoist naal oh na ghate.

### E4. Trap-check strategies (2026-12-12, N2)
Hypothesis: trap check ghataya taan branch gap (E5, ~50%) ghatega.
- **Constant divisor:** `/2`, `%97` warge pakke nonzero/non -1 divisor
  te check emit hi na karo. Branch 0.0161 → 0.0158s (noise andar),
  jawab/trap behaviour ohi. **Rakheya** — saaf IR, koi keemat nahi.
- **Widening (REJECTED):** i32 add/sub/mul nu i64 vich karke range
  check. Branch 0.0156s (koi fayda nahi), par workload 0.0125→0.0278,
  divmod 0.0179→0.1052, call 0.0184→0.0745 — overflow intrinsic di
  range jaankari LLVM optimization di jaan hai. **Chhaddeya**, dobara
  na try karo.
- Asal wajah asm vich dikhi: C Collatz loop branchless `cmove` hai,
  Nirmal vich trap `jo` branch if-conversion rokda hai. Agla try:
  range analysis naal pakke-safe check hatauna (compiler proof), jaan
  trap nu cold/select roop dena — number naal hi faisla.

### E9. Researched strategies: O3 / march=native / PGO / quantum-sim (2026-12-12, N2)
Hypothesis: mashhoor optimization strategies Nirmal nu C/Rust/Zig to
uppar lai jaangiyaan. Ikko IR, clang flags badal ke, run median 9:
- **O3:** workload 0.0122→0.0124, call 0.0193→0.0210, branch
  0.0156→0.0165, divmod 0.0173→0.0169. Koi pakka fayda nahi.
  **Chhaddeya** — O2 hi default rakho.
- **-march=native:** divmod 0.0173→0.0152 (~12% tez), par workload/
  call/branch holi hoye. **Opt-in rakho** (target machine pakki hove
  taan), default nahi — binary portability jaandi hai.
- **PGO:** is VM te profile runtime link fail hoya, number nahi aaya.
  Dawa nahi; toolchain theek hoye taan dubara.
- **Quantum (Grover) simulation, sach:** statevector nakal classical
  te 140x–1600x holi hai (N=2^12: scan 0.1ms vs sim 14ms; 2^16:
  2.4 vs 941ms; 2^20: 38 vs 61,219ms), jawab sahi (p=1.0) par speed
  nahi. Quantum algorithm da fayda quantum hardware te hai; classical
  nakal sirf sikhan/parkhan layi hai, performance layi **nahi lagu**.
  Nirmal vich statevector hale ban vi nahi sakda (array/module
  deferred) — jhootha claim nahi karna.
- Lagu hon wale researched tareeke jo queue vich ne: SIMD/vectorization
  (LLVM aap karda hai, divmod saboot), cache-blocking (array aaye
  taan), branchless select (E4 agla), BOLT/PGO (toolchain), mimalloc
  wargi allocation strategy (allocator aaye taan).

### Q-sim. Quantum nakal classical te (2026-12-12, N2, `benchmarks/quantum_sim.py`)
- **Grover statevector nakal: speed layi REJECTED.** Jawab sahi
  (p=1.000) par scan to 140x-1600x holi (E9 number). Quantum fayda
  quantum hardware da hai; nakal sikhan/parkhan layi hai.
- **MPS/tensor-network nakal: low-entanglement layi RAKHEYA.**
  GHZ wargi halat chi=2 naal exact hai: n=100 te MPS 6,400 B vs
  statevector 2e22 GB. Memory O(n*chi^2), O(2^n) nahi. Par
  volume-law entanglement te chi exponential vadhega te eh vi haar
  javega — oh hadd saaf hai.
- Nirmal vich hale array/module nahi, taan eh simulation language
  vich hale nahi ban sakdi; pehla array + float array ops, phir MPS
  library experiment. Hardware best-use da asal rasta hun LLVM
  vectorization + branchless + cache hai (E4/E5/E9), quantum nakal
  nahi.
---

## E4. Raw-pointer counter + recursive fib(32) (2026-12-12, N1 v0.4)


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
**Haar/limitation (C05 naal band):** ohi benchmark hun `&ਬਦਲ` reference
naal vi likhya janda hai — reborrow (`&ਬਦਲ *c`, syntax PROPOSED)
implemented hai, exclusive parameter move hoye bina dobara pass hunda
hai, parent child de jeevan tak suspended rehnda hai. Ohi fib(32)
workload, result+count verify, exit 42 dono: binary size dono 15,920 B
(barabar), min time reborrow 0.0202s vs raw 0.0234s (31 interleaved
runs, shared VM bahut noisy — median 0.106/0.125s load karke bekaar,
jeet da koi dawa nahi; sirf eh ke reborrow da koi runtime cost nahi
disda, codegen plain native ptr load hai).

**Lesson:** pehla loop benchmark (200M increment) sab languages vich
optimizer ne collapse kar ditta (sab ~0.001s) — oh number bekaar si, is
layi recursion wala benchmark vartya jo collapse nahi hunda. Har benchmark
vich result verify karna lazmi hai.

**Faisla:** plain native `ptr` representation jaari rakho (reference + raw
dono). Reborrow C05 vich ho gaya; agla experiment: zig toolchain naal
same benchmark, te selfhost emitter vich reborrow parity.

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

## E5. Struct by-value fib(32) (2026-12-12, N1 v0.5)

**Tareeka:** ਬਣਤਰ native LLVM struct type (`%nirmal_struct_N`), scalar
fields declaration order vich, pass/return by value, insertvalue/
extractvalue — koi allocation/boxing nahi. Benchmark: struct {n, ਗਿਣਤੀ}
recursion fib(32), har call count increment, result verify exit 42,
checked add sab vich, -O2, 9 runs, x86_64 shared VM. Zig toolchain
available nahi — compare nahi hoya, gap hai.

| Program | min (s) | median (s) | binary size (bytes) | max RSS (KB) |
|---|---|---|---|---|
| Nirmal struct | 0.018 | 0.018 | 15,920 | 9,092 |
| C clang -O2 | 0.018 | 0.019 | 15,960 | 9,116 |
| C gcc -O2 | 0.018 | 0.020 | 15,832 | 9,116 |
| Rust -O panic=abort | 0.019 | 0.019 | 3,659,736 | 9,116 |
| Zig | — not measured (toolchain unavailable) | | | |

**Faisla:** is microbench te Nirmal struct C/Rust de barabar time, sab to
chhota binary Rust to ~230x chhota; noisy VM te jeet da claim nahi.
Native struct representation jaari rakho. Quantum-simulation is slice
vich lagu nahi hoyi — struct layout ik deterministic classical masla
hai, simulation da koi fayda nahi diseya, is layi koi quantum claim nahi.

## E6. Enum/match fib(32) (2026-12-12, N1 v0.5)

**Tareeka:** ਚੋਣ native LLVM tagged struct `{ i8, iN }` (N = widest
scalar payload rounded to 8/16/32/64), ਮੇਲ plain switch dispatch,
payload extractvalue — koi allocation/boxing/runtime bookkeeping nahi.
Benchmark: fib(32) har call ਨਤੀਜਾ (ਸਫਲ/ਅਸਫਲ ਪੂਰਨ੩੨) return + ਮੇਲ,
checked add sab vich, result verify exit 42, -O2, 9 runs, x86_64
shared VM. Zig toolchain available nahi — compare nahi hoya, gap hai.

| Program | min (s) | median (s) | binary size (bytes) |
|---|---|---|---|
| Nirmal enum/match | 0.018 | 0.018 | 15,920 |
| C clang -O2 | 0.022 | 0.022 | 15,968 |
| C gcc -O2 | 0.020 | 0.020 | 15,808 |
| Rust -O panic=abort | 0.018 | 0.019 | 3,659,768 |
| Zig | — not measured (toolchain unavailable) | | |

**Faisla:** is microbench te Nirmal enum/match C to tez min/median,
Rust de barabar min, binary Rust to ~230x chhota; noisy shared VM te
wadda jeet claim nahi, ik workload hai. Native tagged representation
jaari rakho. Quantum-simulation is slice vich lagu nahi hoyi — tag
dispatch deterministic classical masla hai, simulation da koi fayda
nahi diseya, is layi koi quantum claim nahi.

**E6b generic ਨਤੀਜਾ<T,E>:** same fib(32) program generic form vich
min/median 0.018/0.018s, 15,920 B, exit 42 — monomorphization da
koi runtime cost nahi, E6 numbers hi lagu ne. Zig hale vi not measured.

## E7. Modules fib(32) cross-module call (2026-12-12, N1 v0.5)

**Tareeka:** whole-program linking — functions `ਮੋਡੀਊਲ::ਕੰਮ` naam naal
rename, qualified calls rewrite, phir ohi native codegen. Koi runtime
dispatch/allocation/module bookkeeping nahi; module boundary compile
time te khatam ho jandi hai. Benchmark: fib(32) ਗਣਿਤ module vich,
ਪਰਖ module to qualified call, result verify exit 42, -O2, 9 runs,
x86_64 shared VM. C/Rust equivalents plain fib (unchecked add);
Nirmal checked add (overflow trap) — eh farak number vich shamil hai.
Zig toolchain available nahi — compare nahi hoya, gap hai.

| Program | min (s) | median (s) | binary size (bytes) |
|---|---|---|---|
| Nirmal modules | 0.018 | 0.018 | 15,920 |
| C clang -O2 | 0.011 | 0.011 | 15,960 |
| C gcc -O2 | 0.006 | 0.006 | 15,800 |
| Rust -O | 0.011 | 0.013 | 3,663,648 |
| Zig | — not measured (toolchain unavailable) | | |

**Faisla (haar sach likhi):** is run vich Nirmal C/Rust to slow hai.
Module linking da apna cost zero hai (binary size E6 barabar, ohi
codegen), farak checked arithmetic + noisy shared VM da lagda hai —
E6 vich ohi checked add C to tez si, is layi ik run to koi general
claim nahi. Agla experiment: checked-add trap placement optimize
karke dobara measure karna. Quantum-simulation lagu nahi hoyi —
module linking deterministic classical masla hai, koi quantum claim nahi.

## E8. Move/borrow across calls (2026-12-12, N1 v0.5)

**Tareeka:** checker-only change — argument borrows call tak live,
move sequential left-to-right. Codegen bilkul ohi: E7 fib(32) program
dobara build karke binary 15,920 B (E7 barabar), min/median
0.018/0.018s, exit 42; ohi run C clang 0.011/0.011s, Rust
0.011/0.011s. Zig not measured (toolchain unavailable).
**Faisla:** borrow checking da runtime cost zero hai (compile time
te hai); E7 wala checked-arithmetic farak hale khulla experiment hai,
koi navi speed claim nahi. Quantum-simulation lagu nahi hoyi.

### E10. Trap branch_weights metadata (2026-12-12, N2) — REJECTED
Hypothesis: trap branch nu cold (!prof branch_weights 1:1000000)
dassan naal LLVM layout/if-conversion sudhrega te branch gap ghatega.
Number: branch 0.0157 → 0.0159s (noise), workload/divmod ohi.
**Chhaddeya.** Agla asal try compiler range proof hai: je operand
di hadd pakki hove (literal, loop counter, pehla check) taan oh
check emit hi na karo — proof bina check hataya taan trap semantics
tuttange, oh manzoor nahi.

## E9. Checked arithmetic cost — fair compare (2026-12-12, N1 v0.6)

**Hypothesis:** E7/E8 gap (Nirmal 0.018 vs C/Rust 0.011) trap
placement da hai; branchless/widen strategy naal ghatega.
**Tareeka:** fib(32) recursive, -O2, 15 runs, exit 42 verify,
x86_64 shared VM. Checked semantics saareyaan te ikko jehe:
Nirmal overflow trap, C `__builtin_add_overflow`+trap, C widen
i64+range-check+trap, Rust `checked_add().unwrap()` panic=abort.
Unchecked C/Rust sirf ceiling layi.

| Program | min (s) | median (s) | binary (bytes) |
|---|---|---|---|
| Nirmal checked | 0.0178 | 0.0181 | 15,920 |
| C clang checked (intrinsic) | 0.0178 | 0.0182 | 15,968 |
| C clang checked (widen) | 0.0177 | 0.0183 | — |
| Rust checked | 0.0181 | 0.0184 | 3,659,768 |
| C clang unchecked (ceiling) | 0.0105 | 0.0107 | 15,960 |
| Rust unchecked (ceiling) | 0.0117 | 0.0121 | 3,659,744 |
| Zig | — not measured (toolchain unavailable) | | |

**Faisla (sach):** gap trap placement da nahi, checked semantics
di keemat hai — tinn checked strategies (intrinsic/widen/Rust)
barabar ne, Nirmal ohna vich sab to tez median te hai par farak
noise andar hai, jeet claim nahi. Unchecked ceiling ~40% tez hai;
oh speed surakhya chhad ke hi mildi hai, manzoor nahi. Asal agla
try range proof hai (N2 E10 conclusion ohi): je operand di hadd
pakki hove taan check emit hi na karo. Quantum-simulation lagu
nahi hoyi — overflow check deterministic classical masla hai.

## E11. Function pointer indirect call (2026-12-12, N1 v0.5-16)

fib(32) entry call through ਕੰਮਪਤਾ vs direct, -O2, 15 runs, exit 42:
Nirmal fnptr 0.0184/0.0193s, 15,920 B · Nirmal direct
0.0182/0.0188s · C clang fnptr (unchecked) 0.0106/0.0111s,
15,968 B. Indirect entry call da cost noise andar hai (ik call);
checked-arithmetic farak E9 wala hi hai. Zig not measured
(toolchain unavailable). Quantum-simulation lagu nahi hoyi.

## E12. Target feature avx2 — scalar checked loop (2026-12-12, N1 v0.6-03)

100M i64 checked-add loop, -O2, 15 runs, exit 42 verify, shared VM.
Nirmal baseline 0.0549/0.0813s 15,880 B · Nirmal `--target-feature avx2`
0.0552/0.0818s 15,880 B · C clang checked 0.0550/0.0813s 15,936 B ·
C clang avx2 0.0547/0.0769s · Rust checked 0.0553/0.0825s 4,479,672 B.
Zig not measured (toolchain unavailable).

**Faisla (sach):** avx2 scalar checked loop te koi fayda nahi dinda
(loop vectorizable nahi, overflow trap har iteration) — feature flag
sahi pass hunda hai par speed claim nahi. Checked semantics vich
Nirmal C/Rust barabar hai (E9 conclusion kayam). Vector fayda layi
array/SIMD slice chahida hai, oh agla experiment hai.

## E13. Interrupt handler codegen (2026-12-12, N1 v0.6-15)

`ਰੁਕਾਵਟ ਕੰਮ` handler `x86_intrcc` naal emit hunda hai; objdump vich
empty handler sirf `iretq` hai (2 bytes, koi prologue/bookkeeping
nahi). Runtime benchmark lagu nahi — handler nu ordinary call naal
chalana hi mana hai, te emulator interrupt-entry proof (v0.6-16)
hale deferred hai. Koi performance claim nahi; Zig not measured
(toolchain unavailable).

## E14. C-layout query cost (2026-12-12, N1 v0.3-19/v0.6-13)

ਸੀਬਣਤਰ ਆਕਾਰ/ਸਥਿਤੀ compile-time constants ne — runtime cost zero.
Fixture binary (exit 42, -O2, 9 runs): Nirmal min/median
0.0008/0.0010s, 15,880 B · C gcc fixture 0.0008/0.0011s, 15,968 B.
Layout C fixture naal exact match (sizeof=40, offsets 0/8/16/24/32,
gcc + clang dono). Trivial program hai, speed claim nahi; Zig not
measured (toolchain unavailable). Quantum-sim lagu nahi — layout
deterministic ABI rule hai, koi quantum claim nahi.

## E15. Destructor cost (2026-12-12, N1 v0.4-16)

10M loop, har iteration ik ਸਫਾਈ owner bind + scope-exit destroy
(destructor count = (count*31 + i) % 1000003), -O2, 9 runs, exit 19
sab te verify, shared VM. Nirmal min/median 0.0878/0.0885s, 15,920 B ·
C clang manual drop() 0.0879/0.0894s, 15,960 B · C gcc 0.0820/0.0827s,
15,808 B · Rust Drop 0.0880/0.0885s, 3,663,656 B. Zig not measured
(toolchain unavailable).

**Faisla (sach):** i1 live-flag + direct call da cost noise andar hai —
Nirmal C-clang/Rust barabar, gcc thoda tez. Binary Rust to ~230x
chhota. Ik microbench hai, wadda speed claim nahi. Quantum-sim lagu
nahi — destruction deterministic order hai, koi quantum claim nahi.

## E16. Separate compilation cost (2026-12-12, N1 v0.5-20)

Module-math + separate-main fixture, -O2: math.o 656 B, main.o
904 B, separately linked program 16,184 B (C host samet) vs
whole-program build 16,040 B; dono exit 42, -O0/-O2 dono. Runtime
code ikko hai (direct call, stable symbol sirf naam hai) — koi
dispatch/indirection nahi, speed claim nahi. Zig not measured
(toolchain unavailable). Quantum-sim lagu nahi — linking
deterministic hai, koi quantum claim nahi.

## Owner target — best languages to bahut zyada better (2026-12-12)

**Jinni der Nirmal best languages (C/Rust/Zig) to bahut zyada better
nahi ho jandi, experiments/tests/changes jaari rehan ge.** Rukna nahi,
"lagbhag barabar" te khush nahi hona. Best-of-best har vaar document
hovega is file vich — jo jeeteya oh rakho, jo haareya ohda kaaran likho.

"Bahut zyada better" da matlab number vich (target, claim nahi):
- Har core workload te sab to best rival to **agge**, koi metric
  5% to zyada pichhe nahi.
- Binary size te memory vich **saaf jeet** (hun size jeet hai, rakho).
- Reliability vich uppar: trap/safety ON hoke vi tez, galti Punjabi
  vich samajh aave, dialect clarification naal galat execution zero.
- Compile/front-end tez, kernel boot tez, ghatt resources te wadh result.

Jado tak eh target pura nahi, har round ik experiment: hypothesis,
measure C/Rust/Zig bar naal, faisla document. Ik jeet te rukna nahi;
ik haar te chhadna nahi — kaaran labho, strategy badlo, dubara parkho.

### E11. Array workload + bounds proof (2026-12-12, N2)
Nava workload `array`: 1024-cell storage, 10000 pass, 10M read.
Pehla: Nirmal 0.0771s vs C 0.0076. Bounds proof (`0 <= j && j < 1024`
+ increment proof) baad: Nirmal **0.0072s**, C 0.0067, Rust 0.0070,
Zig 0.0066 (median 9, exit sab da 8) — 10x tez, barabar, safety ohi.

## E17. Allocation cost (2026-12-12, N1 v0.4-17)

1M loop: ਯਾਦਵੰਡ(64+(i%7)) + volatile write/read + ਯਾਦਛੱਡੋ, -O2,
9 runs, exit 42 sab te verify, shared VM (noisy). Nirmal
min/median 0.0121/0.0164s, 16,056 B · C clang malloc/free
0.0121/0.0345s, 16,112 B · C gcc 0.0268/0.0906s, 16,008 B ·
Rust vec![0u8; n] 0.1180/0.2040s, 3,663,608 B (vec zero-init
karda hai, malloc nahi — apples-to-apples nahi, sach likheya).
Zig not measured (toolchain unavailable).

**Faisla (sach):** bina volatile de clang dono (Nirmal + C)
alloc/free pair hi eliminate kar dinda si (0.0008s) — explicit
failure check optimizer nu rokda nahi. Volatile naal Nirmal
C-clang de barabar min. Ik microbench, wadda claim nahi.
Quantum-sim lagu nahi — allocation deterministic hai, koi
quantum claim nahi.

## E18. Strategy sweep, array workload (2026-12-12, N1, owner bar raised)

Hypothesis: -O3 / -march=native / LTO / PGO Nirmal nu C/Rust to
agge le jaange. Array workload (10M read, exit 8), 15 runs,
shared VM. Nirmal -O2 min/median 0.0068/0.0072s, 15,912 B ·
-O3 0.0068/0.0071 · -O3 -march=native 0.0067/0.0069 ·
-O2 -flto 0.0070/0.0072, 15,872 B (size -40 B, speed nahi) ·
C clang -O2 0.0067/0.0069, 15,960 B · C -O3 native
0.0063/0.0066 · Rust -O 0.0067/0.0069, 3,667,752 B · Rust
native+LTO 0.0066/0.0069, 1,630,640 B. PGO try kitta:
llvm-profdata machine te nahi, measure nahi hoya (sach).
Zig not measured (toolchain unavailable is VM te).

**Faisla (sach):** native flag chhota fayda (~4% median),
LTO sirf size, -O3 lagbhag same. C-native hale sab to tez
min — barabar te rukna nahi, agli strategy codegen/layout
vich hai (bounds/trap placement N2 naal), flag naal jeet
nahi mili. Binary size vich Nirmal saaf agge (15.9 KB vs
Rust 1.63 MB best). Quantum-sim lagu nahi.

### E12. Float workload (2026-12-12, N2)
50M f64 `x = x*1.0000001 + 0.5`, median 9, exit sab da 107:
Nirmal **0.5286s**, C 0.5438, Rust 0.5314, Zig **0.4164**.
Nirmal C/Rust barabar; Zig agge — sambhav FMA contraction.
Nirmal vich fast-math/contraction jaan-bujh ke nahi (IEEE exact),
FMA layi pehla semantics faisla, chup-chaap nahi.

## E19. Threaded atomic counter (2026-12-12, N1, v0.4-19)

4 threads x 2.5M seq_cst fetch-add on one shared cell, -O2,
9 runs, shared VM, exit 42 sab da (10M exact, koi lost update
nahi). Nirmal min/median 0.2970/0.3918s, 16,176 B · C clang
0.3244/0.3898, 16,184 B · C gcc 0.3011/0.3913, 16,128 B ·
Rust AtomicI32 0.3066/0.3840, 3,710,280 B. Contention-bound
workload: sab barabar noise andar, jeet claim nahi. Zig not
measured (toolchain unavailable is VM te).

Strategy experiment (layout): har thread da apna cache-line
cell (stride 16) — Nirmal 0.0365/0.0931s, 16,280 B · C clang
0.0291/0.0892, 16,184 B. False-sharing khatam karan naal
median ~4x tez dono passe; C min hale tez (sach). Faisla:
padded per-thread cells hi best tareeka hai shared counter
layi; aage library vich eh pattern default rakho. Quantum-sim
lagu nahi (deterministic synchronization hai).

## E20. DMA ownership round trip (2026-12-12, N1, v0.6-19)

10M x transfer (release fence) + completion (acquire fence) +
checked increment, -O2, 9 runs, shared VM, exit 42 sab da.
Nirmal min/median 0.0180/0.0186s, 15,920 B · C clang
0.0014/0.0015, 15,928 B · C gcc 0.0061/0.0063, 15,776 B ·
Rust fence pair 0.0018/0.0020, 3,663,592 B. **Haar sach:**
C/Rust single-thread local loop vich fence pair optimize ho
janda hai te loop collapse ho janda hai; Nirmal token pointer
escape + checked arithmetic + fence optimization barrier loop
collapse rokde ne. Semantics kamzor karke jeet nahi laini —
fence device synchronization layi lazmi hai. Agli strategy:
range-proof naal checked-add trap hatana (N2 naal), fence
rakh ke. Zig not measured (toolchain unavailable).
Quantum-sim lagu nahi (deterministic ownership hai).

## E21. Accumulator overflow proof (2026-12-12, N1, safe+fast)

Source idea (cross-domain): nadi da talchhat (sediment) jama hona —
har saal kinna jama hovega pehlan hi bound ho sakda hai je
srot (source) te samay (iterations) dono bound hon. Compiler
mapping: `a = a + k` / `a = a + i` accumulator, `0 <= i < bound`
loop, proven counter increment, literal init, `a` hor kitte touch
nahi — max = init + bound*k (ya init + bound*(bound-1)/2) fit
hove taan checked-add trap branch provably dead, hata ditta.
Proof na hove (init max de nede, borrow, hor assignment) taan
check bilkul pehlan wangu rehnda hai; proof.nirmal overflow
entry hale SIGILL trap karda hai, safety suite pass.

100M x `s = s + 1`, -O2, 9 runs, shared VM, exit 42 sab da:
Nirmal old (checked) 0.2574/0.2920s, 15,920 B · Nirmal proof
**0.2076/0.2224s**, 15,920 B (~19% min / ~24% median tez) ·
C clang 0.0009/0.0013 · C gcc 0.0008/0.0012 · Rust checked_add
0.0016/0.0023, 3,663,592 B. **Haar sach:** C/Rust loop nu
constant vich collapse kar dinde ne; Nirmal loop hale collapse
nahi hunda (alloca slots + trap structure SCEV rokda hai).
Faisla: proof rakho (asal fayda, safety ghatti nahi), agli
strategy loop-collapse/SCEV-friendly IR (photon mapping:
zero-rest-mass data flow = value bina slot/store de seedha
register vich; mind mapping: compiler prediction = proof).
Zig not measured (toolchain unavailable). Light-speed ton tez
koi claim nahi — inspiration sirf measurable test bani.

## E22. Per-part combination matrix + artificial-limit removal (2026-12-12, N1)

Owner bar: limitation sirf hardware di; best algorithm per part,
phir combined. Benchmark bar C/Rust/Zig ton agge fastest-known
(optimized C/asm, seL4-style, io_uring/DPDK zero-copy jithe lagu) —
is slice vich lagu hisse optimized C + Rust; kernel hisse N3 scope.
Zig toolchain unavailable, not measured. Koi light-speed/quantum/
entanglement claim nahi: paired-update sirf classical simulation
hai (shared state, ik update dono consistent rakhe).

### Artificial limits hataye (safety proof naal)
- Struct/enum declarations 16 -> 256 (u8 type index representation).
- Struct fields 16 -> koi cap nahi (LLVM struct, memory bound).
- Enum variants 16 -> 256 (i8 tag representation).
- FnPtr params 4 -> 6 (u32 packing: 3-bit count + 4 bits/scalar).
- Storage cells 65536 -> i32::MAX (i32 index bounds test; asal
  bound hardware memory/static object size).
- Nesting depth 64 -> 256, CLI 256 MiB stack thread te chalda hai
  (bound hun memory hai, default stack nahi; diagnostic hale hai
  taan jo pathological input crash na kare — reliability).
Bachi limits representation/hardware diyaan ne, artificial nahi.

### Proof extension (safe+fast, SCEV)
Accumulator proof hun plain `i < bound` shape te vi lagda hai je
counter literal start >= 0 known hove; proven adds `add nsw`
carry karde ne. 100M accumulator loop (1000x100000, plain shape)
collapse ho gaya: **0.0008/0.0010s, 15,880 B** — E21 di haar
(loop collapse nahi si hunda) is shape te khatam. Safety: init
near-max / unknown start te check bilkul pehlan wangu, trap suite
pass, cargo 113 pass debug+release.

### Matrix: array sum 1M cells x 200 passes, checked add, -O2, 9 runs
| combination | min/median s | size B |
|---|---|---|
| Nirmal bounds-proof shape | 0.1487/0.1803 | 15,912 |
| Nirmal bounds-proof + avx2 | 0.1849/0.2192 | 15,912 |
| Nirmal plain shape | 0.1446/0.2037 | 15,912 |
| Nirmal plain + avx2 | 0.1428/0.1724 | 15,912 |
| C clang checked | 0.1406/0.1693 | 15,952 |
| C clang checked + avx2 | 0.1433/0.1711 | 15,952 |
| Rust checked_add | 0.1401/0.1735 | 3,667,712 |

Faisla per part: checked-add trap branch vectorization rokda hai
(avx2 fayda nahi, kadey nuksan) — best combination proof-elimination
jithe proof mile + sequential cache layout; SIMD sirf unchecked/
proven reduction te. Nirmal C/Rust de barabar (noise andar), binary
Rust ton ~230x chhota. **Kaafi zyada farak wala result hale nahi**
— haar sach; agli strategy proven-reduction vectorization
(accumulator proof nu array reduction tak vadhana) taan jo trap
branch hate te SIMD khule.

### Entanglement-simulation paired update (classical simulation)
100M paired `a=a+1; b=a`: Nirmal **0.0008/0.0010s** (collapse),
unpaired `a=a+1; b=b+1`: 0.0009/0.0010s, C paired 0.0020/0.0038s.
Paired model consistency bina extra cost dinda hai jado compiler
proof/collapse kar sake; asal entanglement nahi, simulation hai,
saaf likheya. Twin-buffer/shared-cache-line hisse kernel (N3) te
lagu hon ge jithe hardware asal hai.

## E23. Proven-reduction vectorization (2026-12-12, N1)

E22 di haar da jawab: checked-add trap branch vectorization rokda
si. Hun storage element range whole-module proof naal milda hai —
storage zero-init + module-private hai, har store da value range
known hove (literal arithmetic / bounded remainder) taan element
range union hai; koi unsafe block ya hardware/atomic/thread/DMA/
alloc intrinsic module vich hove taan saare range void (scan to
bahar memory likhi ja sakdi hai). Accumulator `a = a + arr[i]`
proven counter naal, init + iterations*range ਪੂਰਨ੩੨ vich fit hove
taan trap branch dead hai te add plain (nsw nahi) rehnda hai taan
jo vectorizer reduction reassociate kar sake. Bounded remainder
`a = a + (x % k)` vi proof vich hai. Proof na hove taan checked
add bilkul pehlan wangu; safety: element 3000000 wala variant
hale SIGILL trap karda hai, cargo 114 pass debug+release, clippy 0.

### Array sum 1M cells x 200 passes, -O2 + avx2, 9 runs
| combination | min/median s | size B |
|---|---|---|
| **Nirmal proven reduction** | **0.0207/0.0214** | 15,912 |
| Nirmal proven, sse2 only | 0.0247/0.0251 | 15,912 |
| Nirmal unproven (checked) | 0.1114/0.1134 | 15,912 |
| C clang checked (__builtin_add_overflow) | 0.1115/0.1128 | 16,080 |
| Rust checked_add | 0.1115/0.1126 | 3,663,656 |

Faisla: proof-elimination + plain-add reduction + avx2 is part da
best combination hai — C/Rust checked ton **~5.4x tez min** is
workload te, binary Rust ton ~230x chhota. Eh ik workload hai,
general claim nahi; C/Rust unchecked reduction vi vectorize
karda hai, farak eh hai ke Nirmal safety check rakheya vi proof
naal hata dinda hai. Zig toolchain unavailable, not measured.
Koi quantum/light-speed claim nahi.
## Combination try — alag-alag jod, best chuno (owner)

Ik-ik strategy alag parkhna kaafi nahi; **alag-alag combination try karo**
te best jod rakho. Kai vaar do kamzor cheezan jud ke tez bandiyaan ne,
kai vaar do tez cheezan jud ke holi ho jandiyaan ne (interaction).
Target ohi hai: **C/Rust/Zig nede-tede na laggan** — farak saaf dikhe,
number naal. Jinni der farak saaf nahi, combination badal-badal ke
try jaari rakho.

### Combination axes (har ik on/off ya choice)

| Axis | Options |
| --- | --- |
| Trap check | hamesha / static-proof te hatao / hoist / fused ik check |
| Optimization | O2 / O3 / march=native (opt-in) / LTO / PGO / BOLT |
| Data layout | AoS / SoA / cache-line padded / bitset / sparse |
| Allocator | explicit / arena / pool / free-list |
| Parallel | single / per-CPU / work-stealing / lock-free ring |
| Precision | float32 / float64 / fixed-point (galti hadd naal) |
| Khoj | greedy / annealing / population / tensor-MPS |
| Dialect lookup | linear / binary / hash (size hisaab) |

### Tareeka

1. Pehla ik-ik axis da best labho (main effect).
2. Phir bestan de jod try karo; har jod da number alag likho —
   jod da fayda = jod number − ikalle bestan da andaza. Interaction
   positive hai taan rakho, negative hai taan wajah labho.
3. Poora factorial mehnga hove taan fractional design / annealing
   naal khoj karo, par aakhri faisla asal benchmark naal hi hovega.
4. Har combination te chaar number: runtime, memory, size, compile;
   reliability test (trap, conformance, 48 boots) pass lazmi.
   Safety ghata ke jeet nahi laini.
5. Best combination is file vich "current best jod" likho; nava jod
   us nu harave taan hi badlo. Purana jod record vich rahe.

### Current best jod (sach, hun tak)

LLVM O2 + trap static-proof te hatao (bounds/range/overflow proof hove
taan hi) + chhota binary layout + binary/hash dialect lookup size
hisaab + annealing offline khoj. Gap hale hai: branch workload C to
pichhe, fence loop collapse nahi hunda. Agle jod: range-proof +
fence rakho, PGO/BOLT toolchain theek karke, SoA + SIMD sabit karke.
Har jod da result ithe number naal aavega; bina number de "best" nahi.

## Combined beast — har hissa best of best (owner)

Nirmal ik **combined beast** hai: har hisse vich duniya da best-of-best
tareeka, sab jud ke ikko system. Koi hissa kamzor nahi rehna, koi
limitation software di nahi — sirf hardware di hadd hai. Reliability
speed to vi zyada pakki: tez hoke galat jawab dena haar hai.

| Hissa | Best-of-best roop | Reliability rakhi |
| --- | --- | --- |
| Compiler front-end | tez check (1.6 ms), Punjabi diagnostics span/caret | stable codes, sujhaav, guess nahi |
| Codegen | LLVM O2+, static-proof te check hatao | proof na hove taan trap rakho |
| Memory | ownership/borrow zero-cost, explicit allocator | use-after-free compile te roko |
| Kernel | W^X, IPI/TLB, per-CPU, capability MMIO/DMA | misuse reject, 48 boots pass |
| Scheduler | policy alag, nap ke best (WRR hun) | fairness test, bounded wait |
| Dialect | saari boliyaan, canonical matlab, alias data | clarification, galat execution zero |
| Tooling | highlighting baneya, formatter/LSP queue | idempotent fmt, diagnostics ikko source |
| Khoj | annealing/tensor/combination try | jawab classical test naal parkho |

Rule: nava hissa judda hai taan oh apne khetar de best naal napya
javega; kamzor nikle taan strategy badlo, hadd na banao. Har hisse da
number is file vich, faisla RESEARCH.md vich. Beast da matlab hai
sab takat ikko jagah — par har takat saboot naal, naam naal nahi.

## Fastest kernel/language target — kaafi farak uppar (owner)

Target sirf jeetna nahi hai: **sab to tez kernel/language banna hai,
kaafi farak uppar** — farak aina saaf ke nap vich shak na rahe.
Eh target hai, claim nahi; har kadam number naal sabit hovega.

| Hissa | Hun number (sach) | Target farak |
| --- | --- | --- |
| Language run (core workload) | C de ~10% andar, divmod 5× agge, branch pichhe | har core workload best rival to agge, koi 5% to zyada pichhe nahi |
| Binary size | 15,920 B sab to chhota | jeet rakho, vadhan na deo |
| Scheduler tick | Nirmal ~4.28–4.31 vs C ~4.51–4.54 ns/tick | farak vadhao, asal tick (switch+IRQ) napo |
| Frame alloc | free-list 2.90–3.01 ns/op | memory keemat ghatt karke ohi speed |
| Boot to prompt | O2 182–189 ms (QEMU) | har boot hisse da time alag napo, sab to hola pehla theek karo |
| Shell/dialect lookup | binary 19 ns @53, hash 57 ns @530 | lexicon vadhe taan vi lookup na vadhe |
| Compile/front-end | check ~1.6 ms | LSP/formatter is te, sahi program te bojh zero |
| Reliability | 48 boots, conformance guard, trap ON | tez hoke vi galat jawab zero |

Tareeka: sab to hola hisse pehla labho (profile), combination try
karo, C/Rust/Zig bar naal napo, best rakho, document karo. Jinni der
farak kaafi saaf nahi, experiments jaari — rukna nahi, hadd sirf
hardware di hai.

### E13. FMA experiment (2026-12-12, N2)
Baseline mul+add 0.5816s, native 0.4458s, llvm.fma+native
0.3736s (median 9, exit 107). Baseline x86-64 te FMA nahi,
rounding ik vaari. APPROVED: explicit FMA intrinsic + target
opt-in, chup-chaap contraction nahi.

### E14. Safe + tez (2026-12-12, N2)
SIMD hai (C barabar asm), unroll/O3/native noise. Wadda array
Nirmal 0.1144 vs C 0.0578 vs i64 accumulator 0.0311s.
APPROVED: checked-once wide accumulator / slice-sum, ik proof
+ ik check. MPK/hardware bounds hosted te lagu nahi.

### E15. Best techniques (2026-12-12, N2)
8-accumulator 0.0334s best, sequential i64 0.0383, pairwise
0.0781 holi, restrict 0.0427 no gain, Kahan exact 1000000
(plain 999999.99983897537). Jhootha pairwise number pakdeya:
loop-invariant hoist si.

### E19. Combination matrix, array sum (2026-12-12, N2)
65536 cell, 1600 pass, median 9. **Caveat:** seed/reset shape
har variant vich thoda alag hai, taan eh ranking hai, exact
barabari da dawa nahi; jawab check kita gaya hai.
- Nirmal current (har add trap): **0.1163s**
- C i32 (overflow UB): 0.0586s
- Rust iterator sum i64: 0.0465s
- C 8-accumulator i64: 0.0381s
- Zig loop i64 ReleaseFast: **0.0342s — is matrix vich best**
Best combination: Nirmal slice-sum = wide accumulator +
8-accumulator + SIMD + ik ant check. Eh Zig/Rust/C teeno to
agge ja sakda hai kyunki proof compiler kol hai, library kol
nahi. Implement agla kadam hai; number aaye bina dawa nahi.

### E16-E18 combined (2026-12-12, N2, PR 72/74/77 conflict fix)
- E16 inspiration: SoA 0.0422 vs AoS 0.0588s (1.4x), bandwidth
  hadd ~9.9 GB/s, galat blocking number radd.
- E17 principles: branchless 0.0505 vs branch 0.0695, arena
  0.0017 vs malloc 0.0022, fusion/strength-reduction holi.
- E18 workloads: scheduler bitmap 0.0015 vs heap 0.0202 (13x),
  Collatz memo 0.0101 vs plain 0.1092 (10.8x), branchless
  Collatz holi 0.1858 vs 0.1081.

### E24. Dialect resolver per-part (2026-12-12, N1)
200k resolve (6 variant mix, 2 referent), rustc -O, 5 trial,
shared VM noisy: pehla Vec-intent/explicit + eager question
**0.1489s min** -> bitmask intent + allocation-free explicit +
lazy question **0.1297s min** (~13% tez, ~650ns/resolve).
Lookup-only compare (1.2M): Rust HashMap 0.0252s, C linear
strcmp table (clang -O2) 0.0466s — eh sirf alias lookup hai,
poora resolver nahi, barabari da dawa nahi. Faisla: chhoti
static table + bitmask best hai is size te; hashmap di lod nahi,
koi runtime guess nahi. Zig not measured (toolchain nahi).
### E20-E21 combined (2026-12-12, N2, PR 86/87 conflict fix)
- E20 entanglement: Bell correlation 1.0 vs classical 0.501;
  alias/ownership proof asal sikhya; restrict 0.0156 vs alias
  0.0124 no gain.
- E21 fastest: divmod ~5x agge, float FMA 0.2531 agge, array
  0.1163 pichhe, branch 0.0154 pichhe. Sach wali tasveer.

### E25. Float <0.1s koshish + negation single-pass (2026-12-12, N1, N2 help)
Workload E12 wala: 50M f64 serial `x = x*1.0000001 + 0.5`,
exit 107 sab da, 9 runs, shared VM (AMD EPYC), min/median:
- Nirmal mul+add exact: **0.1620/0.1637s** (C clang mul+add
  0.1616/0.1623 — barabar; pehla 0.215 wala number noisy si)
- Nirmal `--fma-contract --target-feature fma` (nava opt-in,
  default exact IEEE, rounding ik vaari saaf document):
  **0.1083/0.1088s**; explicit ਫਮਾ/ਗੁਣਾਜੋੜ 0.1083/0.1102;
  C fma() 0.1086/0.1112. Binary 15,880 B.
- **<0.1s hale nahi:** eh serial dependency chain hai, har
  iteration pichli te nirbhar — FMA latency hi hadd hai,
  C vi 0.108 te atkeya hai. Exact semantics naal is hardware
  te 0.1 ton neeche jaana mumkin nahi disda; closed-form/
  reassociation rounding badal dinda hai, chup-chaap nahi
  karange. Agla rasta: float array reduction (vector FMA,
  order/proof naal) jaan hor independent chains wala workload.
  Zig not measured (toolchain nahi).
- Resolver negation single-pass (v0.10-07 joined/hyphen/ZWNJ
  forms samet): 200k mix 0.1687 -> 0.1397/0.1414s do trial,
  noisy VM, ~17% tez da ishara, pakka dawa nahi.

### E26. Float reduction <0.1s: reassoc + independent chains (2026-12-12, N1, N2 help)
Workload: 200M f64 `s = s + 0.5`, exit 42 sab da, 9 runs,
shared VM, min/median:
- Nirmal serial exact (default IEEE order): **0.2149/0.2178s**,
  15,880 B. C clang 0.2165/0.2203, Rust 0.2168/0.2179
  (3,663,600 B) — barabar.
- Nava opt-in `--float-reassoc --target-feature avx2`
  (sirf `reassoc` flag fadd/fmul te; nnan/ninf nahi, NaN/Inf
  semantics barkarar, sirf rounding order badal sakda;
  default exact): **0.0150/0.0156s** — **<0.1s mil gaya**,
  vector reduction. C `-ffast-math` 0.0009/0.0011 (loop
  closed-form collapse, reassoc ton agge flags) — is shape
  te C agge, haar sach.
- 8 independent chains (programmer-chosen order, exact
  semantics, koi flag nahi): Nirmal **0.0305/0.0323s**,
  C 0.0297/0.0305 — barabar, <0.1s bina semantics badle.
- Matlab: serial chain (E25) latency-bound si; reduction
  shape vich opt-in reassoc jaan independent chains dono
  0.1s ton bahut neeche ne. Zig not measured (toolchain nahi).

### E22. Float 0.1s to thalle (2026-12-12, N2, owner order)
Single chain FMA latency-bound hai: har FMA pichle jawab te
nirbhar, 0.2531s. Ilaaj dependency chain todna hai — parallel
accumulator chains, ohi kul 50M FMA kam, median 9:
- Nirmal 1 chain: **0.2531s**, exit 107
- Nirmal 8 chains: **0.0343s**, exit 64
- Nirmal 16 chains: **0.0194s**, exit 138
- C fma() 16 chains: 0.0752s (libm call, intrinsic nahi)
Sach: jawab badal janda hai kyunki kam 16 hisseyaan vich
vandeya gaya hai — eh throughput hai, ikko chain da exact
jawab nahi. Jithe exact ik-chain jawab chahida hai, latency
hadd hai; jithe kul kam chahida hai, chains + SIMD 13x tez.
0.1s to thalle: **ho gaya, 0.0194s.**

### E27. Volatile observable-effect cost + v0.6-20 sync (2026-12-12, N1)
Workload: 200M volatile i32 writes, final read-back check,
exit 42 sab da, -O2, 9 runs, shared VM, min/median:
- Nirmal ਅਸਥਿਰਲਿਖੋ: **0.0676/0.0681s**, 15,880 B
- C clang volatile: 0.0676/0.0677s, 15,928 B
- Rust write_volatile: 0.0676/0.0683s, 3,663,592 B
Barabar — volatile effect di cost hardware store hi hai,
compiler overhead nahi disda; kaafi farak da dawa nahi.
Zig not measured (toolchain nahi). Naal sync.nirmal fixture:
seq_cst fetch-add 2 threads + fence + acquire load + read-back
volatile writes, -O0/-O2 dono te 5-5 vaar exit 42 (v0.6-20
partial evidence majboot; asal device MMIO hale pending).

### E28. Bitwise/shift + mask-index bounds proof (2026-12-12, N1)
Nave `& | ^ << >>` (integer-only, PROPOSED precedence: `& ^ |`
comparisons ton tight, shifts addition ton tight — C ton alag;
shift count width ton bahar/negative trap). Bounds proof vadhaya:
constant index, proven counter `j % M`, te `x & MASK` storage
andar hon te guard nahi; baki sab te guard barkarar (unit test).
Workload: 50M ring sum `a[i & 1023]`, checked add, -O2, 9 runs,
shared VM, min/median, exit 55 sab da:
- Nirmal mask: **0.0278/0.0281s**, 15,912 B
- Nirmal modulo `i % 1024`: 0.0277/0.0284s (LLVM strength-reduce
  karda hai, mask da alag fayda is shape te nahi disda)
- C clang mask checked: 0.0281/0.0287s, 15,960 B
- Rust mask checked_add: 0.0280/0.0282s, 3,663,648 B
Barabar — kaafi farak da dawa nahi; fayda eh hai ke mask/modulo/
constant index hun bina runtime guard de safe ne. Zig not
measured (toolchain nahi).

### E29. Branchless min/max ਘੱਟੋਘੱਟ/ਵੱਧੋਵੱਧ (2026-12-12, N1)
Nave intrinsics (aliases ਛੋਟਾ/ਵੱਡਾ, PROPOSED): type context ya
pehle argument to, width/signedness guess nahi, declared user
function jeetda hai. Integer native `llvm.smin/smax/umin/umax`,
float IEEE `llvm.minimum/maximum` (NaN propagate, signed zero
barkarar) — ik intrinsic, koi branch/allocation nahi.
Combination matrix (9 runs, shared VM, min/median):
- Scalar clamp, 100M xorshift + clamp, -O2, exit 42 sab da:
  Nirmal intrinsic **0.5868/0.6125s, 15,880 B** · Nirmal branchy
  ਜੇ **0.5161/0.5820s, 15,880 B** · C clang ternary
  0.5219/0.5692s, 15,928 B · Rust clamp 0.5402/0.5512s,
  3,663,592 B. Intrinsic te branchy da asm ikko hai (LLVM dono
  nu ikko shape vich fold karda) — farak noise hai, speed jeet
  da dawa nahi; C/Rust median tez, haar sach.
- Array min-reduction 1M i32 x200, -O2+avx2: intrinsic
  **0.0221/0.0261s** · branchy **0.0220/0.0234s**, dono 15,912 B,
  dono `vpminsd` vectorize hunde ne — barabar.
Faisla: best default intrinsic hai semantics layi (signedness
type vich pakki, float NaN pakka, clamp composition), speed
layi nahi — LLVM branchy nu vi ohhi bana dinda hai. Agli
combination: proof-elimination naal checked-add cost (scalar
haar da asal karan) ghatauna. Zig not measured (toolchain nahi).
## Har part bahut zyada numberaan naal maat — best labh ke hi agge (owner)

Har hisse (array, divmod, branch, scheduler, float, dialect, kernel)
vich alag-alag combinations try karo. Maqsad **bahut zyada numberaan
naal maat dena** hai — thodi jeet kaafi nahi. Jeet vi sirf odo jad
number saaf dikhe; barabar hove taan sach "barabar" likho, dawa na karo.

Rule agge vadhan da: **best labh ke hi agge vado.** Ik hisse vich best
combination sabit ho jave taan oh current best ban janda hai, phir hi
agla hissa/queue. Best da saboot: C/Rust/Zig bar naal runtime, memory,
size, safety — chaar number. Nava combination current best nu harave
taan hi badlo; haarne wala wajah samet record rahe taan ke dobara ohna
raah na turiye.

Sach hun tak: divmod ~5× agge, array reduction ~5.4× agge, SoA jod
~8× agge, bitmap scheduler ~13× agge, memo ~10.8× agge; branch/mask/
volatile barabar, fence loop pichhe. Jithe barabar/pichhe hai, othe
combination badal ke try jaari hai — best labhe bina agge nahi.

### E24. Resources (2026-12-12, N2, PR 103 conflict fix)
Compiler 1,151,520 B, check 1.8ms, build 105.3ms vs clang
94.3ms, binary ~15.9 KB, safety proof-elimination naal,
test 121 pass.

### E30. Accumulator proof asal code vich (2026-12-12, N1)
E21/E22 docs accumulator proof da dawa karde si par code vich oh
merge vich gum gaya si (proof.nirmal dono entry checked si).
Hun asal implement: `s = s + i` / `s = s + k` direct statement,
top-level `i < bound` loop, s/i ikko literal-init bind, s da hor
koi write/borrow nahi, i da ikko write increment, closed-form
total fit hove taan `add nsw`, trap branch hate; koi shak hove
(init near-max, dooja write, nested loop) check bilkul pehlan
wangu. proof.nirmal hun sirf overflow entry checked hai.
Workload: f() s=s+i i<40000, main 25000 vaar xor-call, -O2, 9 runs:
Nirmal proven **0.0006/0.0007s, 15,880 B** (loop collapse) ·
Nirmal unproven checked 0.5366/0.5386s · C clang checked
0.0008/0.0008s, 15,960 B (C SCEV vi collapse karda hai — barabar,
jeet da dawa nahi) · Rust checked_add 0.5388/0.5502s, 3,663,656 B.
Faisla: proof checked-add cost + collapse dono kholda hai, safety
ghatti nahi (near-max hale SIGILL). Zig not measured (toolchain
nahi). Cargo 125 pass debug+release, clippy 0 error.

### E31. Out-of-box: reversible/time-travel execution (2026-12-12, N1)
Purana assumption toda: state badlo te bhool jao. Nava model:
har update apna ulta (undo) naal rakhe, kise vi pal te pichhe
ja sakiye. Prototype program-level (language feature nahi hale):
1024 cells, xorshift index, rollback har round.
Dense (1000 update/round, 10000 round): Nirmal undo-log
0.0389/0.0397s, 15,976 B · Nirmal snapshot-copy 0.0350/0.0353s ·
C undo 0.0380/0.0383 · C snapshot 0.0349/0.0355 — undo haar gaya
(log 2 write/update, snapshot memcpy sasta is size te).
Sparse (100 update/round, 100000 round): Nirmal undo
**0.0377/0.0381s** · Nirmal snapshot 0.0493/0.0509 · C undo
0.0372/0.0387 · C snapshot 0.0487/0.0508 — undo ~1.3x tez
snapshot ton, Nirmal C barabar. Faisla: reversible model sirf
sparse-update workload te rakho (kernel/shell state, dialect
clarification undo); dense te snapshot hi best. Language-level
`ਉਲਟਾ` block agla kadam je asal use-case mile, hale nahi.
Safety: rollback baad kul 0 verify, exit 42 sab da. Zig nahi.

### E32. Brain/sparse event-driven dataflow (2026-12-12, N1)
Brain serial speed te nahi jeetda (neuron ~ms slow); jeet
massive parallelism + sparse/event-driven activation +
prediction + memory-compute collocation vich hai. Nirmal test:
128 chain x 1024 node graph, har round sirf ik chain active
(changed), baki 127 chain chhoohna hi nahi. Dense model har
round pura graph recompute karda hai.
Sparse tile shape `((round & 127) << 10) + j` layi nava bounds
proof: masked tile base + proven counter fit hove taan storage
guard hate (compiler feature, safety barkarar — proof na hove
guard pehlan wangu). Fixture sparse-tile.nirmal exit 42.
Numbers -O2, 9 runs, 10000 round: Nirmal sparse tile
**0.0021/0.0023s, 15,912 B** · C sparse 0.0021/0.0022s ·
Rust sparse 0.0030/0.0032s, 3,663,648 B · Nirmal dense
0.5467/0.5632s · C dense 0.3998/0.4093s. Sparse dense ton
~260x tez is workload te (kam hi 128x ghatt + cache locality);
eh brain di raw latency jeet nahi, sparsity jeet hai — sach.
Energy/resource proxy: sparse 10M node-write vs dense 1280M,
bytes touched ~40MB vs ~5GB. Predictive precomputation hale
nahi laayi (agla experiment: agla tile pehlan cache vich);
approximate kite nahi vartya, exact lazmi si. Zig nahi.

### E33. Hardware targets + perfect combination (2026-12-12, N1)
Machine: AMD EPYC 9D25, 4 core available (126-core host, VM
limit), AVX2/AVX512F/FMA/BMI2 hai, L1d 96KiB L2 2MiB L3 32MiB.
GPU/accelerator: **available nahi** (/dev/dri nahi, nvidia-smi
nahi) — sach, number nahi. NIC sirf host0/lo, DMA device nahi;
DMA/NIC offload kernel scope (N3), is machine te test nahi hoya.
Combination matrix (sparse tile graph, 1M round kul kam):
- C 1 thread shared tiles: 0.1241/0.1704s
- C 4 thread shared tiles: 0.2088/0.2875s (false sharing, haar)
- C 1 thread disjoint tiles: 0.2367/0.2919s
- C 2 thread disjoint: 0.1304/0.1896s
- C 4 thread disjoint: **0.1088/0.1263s** (~2.2x min 1-thread ton)
- Nirmal 1 core sparse tile+proof (E32 shape x100): 0.1800s min
  (median noisy VM 0.3857) — C 1-thread de nede, jeet dawa nahi.
- SIMD: proven reduction avx2 E23 0.0207s vs checked 0.1114s;
  cache sweep avx2 n=32768 0.0009s vs scalar 0.0024s.
**Perfect combination (default):** brain/sparse event-driven
(sirf active tile) + proof guard-elision + disjoint tile per
core (shared tile bilkul nahi) + tile 1024 cell/4KiB L1-local +
SIMD sirf proven reduction te + scalar latency chain core te.
Gap sach: Nirmal threaded module vich plain storage reject hai,
is layi disjoint-tile parallel hale C vich sabit hai, Nirmal
vich nahi — agla feature partitioned storage ownership per
thread. Predictive prefetch agla experiment. Zig nahi.

### Targets: apne best results, agla experiment ohna ton uppar
| target | best number | beat karna hai |
|---|---|---|
| E23 proven reduction | 0.0207s (C/Rust checked 0.1114) | avx512/proof hor |
| E26 float reassoc | 0.0150s (<0.1 mil gaya) | exact-semantics nede |
| E30 accumulator collapse | 0.0006s | floor, shape vadhana |
| E32 sparse tile | 0.0021s | E34 thalle beat kitta |
| E33 disjoint 4-core (C) | 0.1088s | Nirmal partitioned storage |
| binary size | ~15,880 B | hor ghatt |
| E35 sparse prefetch tile | 0.0016s | 0.0016 ton thalle |
| E35 partition 4-thread | 0.0132s (C 0.0127 agge sach) | checked-add proof naal C beat |
| E36 quota cold start | 0.0006s, 15,880 B | hor ghatt |
| conformance | 122/4/4 of 130 | partial/deferred ghatt |

### E34. Apna target beat: sparse tile + avx2 (2026-12-12, N1)
E32 target 0.0021/0.0023s si. Same sparse-tile fixture
--target-feature avx2 naal: **0.0017/0.0021s** (15 runs) —
target beat, C tile 0.0018/0.0020 barabar, Rust 0.0028/0.0030.
Nava target: 0.0017s. Agla beat try: predictive prefetch
agla tile + partitioned storage parallel. Zig nahi.

### E35. Partitioned ownership + predictive prefetch (2026-12-12, N1)
ਵੰਡਚਲਾਓ(ਕੰਮ, id) literal partition id, distinct ids checked,
direct call reject. Worker vich plain storage sirf masked form
`(ਹਿੱਸਾ << SHIFT) + (x & MASK)`, MASK < 2^SHIFT — disjoint by
construction, atomics nahi, false sharing nahi. Compiler har id
layi clone specialize karda hai (param literal), bounds proof
constant-base masked form te vi. ਅਗਾਊਂਲਿਆਓ(cell) predictive
prefetch hint (llvm.prefetch, value nahi padhda, race nahi).
- Partition fill 1M cells x200, 4 thread, -O2 avx2, 15 runs:
  Nirmal **0.0132/0.0180s, 16,280 B** · C pthread disjoint
  0.0127/0.0168s, 16,176 B · Rust AtomicI32 0.1096/0.1876s,
  3,710,280 B. C ton thoda pichhe (checked add), Rust ton ~8x tez.
- Sparse tile prefetch: tile-once ਅਗਾਊਂਲਿਆਓ agla tile
  **0.0016/0.0016s** — apna 0.0017s target beat. Har-iteration
  prefetch 0.0055/0.0069 haar, stride-64 0.0066 haar — chhadde.
  Nava target: 0.0016s.
- Unique design scorecard: docs/UNIQUE-DESIGN.md (code size
  shortcut hale C/Rust ton haar sach document).
Zig/GPU available nahi, sach. Koi quantum/light claim nahi.

## Hardware targets — har hardware da pura fayda (owner)

Sirf limitation hardware di hai, is layi har hardware nu ohdi puri
takat naal varton. Ikko source, har target layi best roop; jo feature
hardware vich hai oh software vich dobara na banao.

| Target | Speed-up varton | Dhyaan |
| --- | --- | --- |
| x86-64 (hun) | AVX2/AVX-512, FMA, BMI, march=native opt-in, huge pages | portable default rakho, native opt-in sabit karke |
| ARM64 | NEON, SVE, MTE tagging safety, LSE atomics | MTE naal safety+speed dono parkho |
| RISC-V | vector extension, custom instruction future | capability model pehla, claim baad vich |
| GPU | vadda parallel kam (reduction, search) offload | transfer keemat napo, chhota kam CPU te hi |
| FPGA/ASIC future | garam hisse hardware vich | pehla profile sabit kare ke hissa garam hai |
| Embedded/chhota | chhota binary, arena, no-alloc raah | size/memory hadd hardware di, software di nahi |
| Multi-core | per-CPU data, work-stealing, NUMA placement | false-sharing bachao, lock-free jithe sabit |

Rule: nava target = pehla sahi chale (conformance), phir napo, phir
target-specific speed-up. Portable roop hamesha rakho taan ke koi
hardware band na hove; speed da dawa sirf usi target de number naal.

## Perfect combination — khoj jaari (owner)

Perfect combination ikko vaar nahi milda; oh khoj da nateeja hai.
Har hisse da best, phir sab da best jod, phir ohnu haran wala nava jod —
eh chakkar rukna nahi. "Perfect" da matlab hai: is vele da sab to best
sabit jod, jis nu haran di koshish jaari hai.

Perfect combination di pehchaan:
- Har hisse vich C/Rust/Zig to kaafi farak agge, number naal.
- Ghatt resources vich wadh results: runtime, memory, size teeno jeet.
- Fast + reliable + secure + safe ikko vaar; safety ghata ke jeet nahi.
- Sirf hardware limitation; software di koi hadd nahi.
- Dialect saari boliyaan samjhe, sure na hove taan clarification.
- Har jod da record: ki try kita, number ki aaya, ki rakheya/chhaddeya.

Hun da best jod is file de "current best jod" vich hai. Nava jod ohnu
chaar number (runtime/memory/size/safety) naal harave taan oh nava
perfect combination ban janda hai; na harave taan purana hi perfect hai
te khoj agle combination val jaari rehndi hai.

## Apne hi targets beat karo (owner)

Best results da target sirf C/Rust/Zig nahi — **apne hi purane best
nu beat karna** hai. Har nava result purane best number naal tulna
karo; je purana best na hareya, taan oh sudhaar nahi hai, chahe rival
to agge hi kyon na hove.

Rule:
- Har hisse da current best number is file vich likheya hai; nava kam
  ohi number haran layi hai.
- Best hare taan nava best likho, purana record vich rakho (tarih naal).
- Best na hare taan wajah likho te agla combination try karo — rukna nahi.
- Target vadhaunde raho: ik vaar beat hoya taan nava target osto uppar.
- Safety/reliability number vi target ne: conformance, boots, galat
  execution zero — ehna vich pichhe jaana manzoor nahi.

Aiven Nirmal apne aap naal race karda hai; rival sirf bahar wala nap hai,
asal takkar apne kal de best naal hai.

### E36. Cloud quota + cold start (2026-12-12, N1)
ਹੱਦਵੰਡ(size, limit) deterministic tenant memory quota: over-limit
explicit ਕੁਝਨਹੀਂ malloc ton pehlan, within-limit normal alloc.
quota.nirmal exit 42, binary 15,880 B, cold run min 0.0006 /
median 0.0007s (21 runs). Cloud roadmap: docs/CLOUD-OS.md.
Unique design scorecard: docs/UNIQUE-DESIGN.md.

---
### Perfect combination (2026-12-12, N2)
Har part da best, parkheya hoya, ikko system vich:
- Divmod: range-info + overflow intrinsic (5x agge)
- Array: bounds proof + proven reduction + SIMD (5.4x checked to)
- Float: explicit FMA + parallel chains (0.0194s)
- Branch: guarded proof + memoization (10.8x algorithm star)
- Scheduler: bitmap priority (13x heap to)
- Allocator: bitmap+hint, ghatt memory
- Layout: SoA + cache locality (1.4x)
- Safety: proof-elimination, check othe jithe proof nahi
- Dialect: canonical intent + clarification, guess banned
- Hardware: sahi instruction (popcnt 20x), feature opt-in
Eh combination hi Nirmal hai. Jithe hale pichhe haan (branch,
call) othe proof vadhana baki hai — perfect da dawa odo
hovega jado har part jeetega, number naal.

### E26-E27 combined (2026-12-12, N2, PR 118/122 conflict fix)
- Brain: sparse 0.0413 vs dense 0.4592 approximate, parallel
  chains 0.0194, locality, memoization.
- Hardware: popcnt 0.247 vs software 5.0972 (20x), avx512f
  opt-in feature, is machine te holi taan default nahi.

### Unique design: structured shortcut (2026-12-12, N2)
Nirmal di vakhri pehchaan: **matlab pehla, raah compiler labhe.**
- User intent likhda hai (kisey boli vich), compiler canonical
  intent + proof naal sab ton tez safe raah chunda hai.
- Shortcut structured hai: har shortcut da proof hai (bounds,
  range, guarded, reduction, FMA explicit, chains), bina proof
  shortcut nahi — safety shortcut di keemat nahi bandi.
- Ghatt resources: compiler 1.1 MB, binary 15.9 KB, check 1.8ms.
- Reliable: deterministic resolver, ambiguity te clarification,
  guess banned, 123 test pass.
- Secure: ownership/borrow proof, destructive confirm, unknown
  abstain, zero side effect bina confirmation.
Eh design kise hor language vich ikko jagah nahi milda:
Punjabi intent + proof-based speed + safety, ikko system.

### E37. Branch/call concepts + world-best gap (2026-12-12, N1)
- Tail call: return-position call identical signature + koi live
  ਸਫਾਈ owner na hove taan `musttail` — guaranteed TCO
  (Erlang/BEAM deep-recursion idea, sudhaar: checker proof naal
  sirf safe jagah). 5M tail recursion: Nirmal -O2 0.0007/0.0008s,
  15,880 B · C 0.0007/0.0008, 15,936 B · Rust 0.0012/0.0013,
  3,663,592 B. -O0 vi exit 42 (pehlan stack risk si).
- Branchless: E29 min/max intrinsic (speed jeet nahi, semantics
  jeet sach). Jump table: ਮਿਲਾਨ LLVM switch (E6). Predication/
  speculation/PGO layout: hale experiment queue, daava nahi.
- Call: inlining LLVM -O2, devirtualization = function pointer
  exact signature (v0.5-16), trampoline nahi (partition id
  register vich E35), coroutine/continuation queue.
- World-best gap sach: seL4 formal proof nahi, io_uring ring
  nahi, DPDK zero-copy NIC nahi, BEAM preemption/hot-code nahi,
  Go runtime GC/scheduler nahi — roadmap docs/CLOUD-OS.md +
  UNIQUE-DESIGN self-hosting. Jo hai: proof-elision, partition
  ownership, quota, sparse dataflow — number naal.
- Creative inspiration measurable: music rhythm = periodic
  tile scheduling (E32 sparse), art composition = cache layout
  (E33 disjoint tile), nature swarm = partition threads (E35),
  fractal = recursive tile split (queue), photon zero-overhead
  = value register vich (E21), quantum superposition/entanglement
  = classical simulation paired update (E22), mind = predictive
  prefetch (E35 0.0016s). Har ik number naal, jhootha claim nahi.

### E38. Self-hosting stage1 subset (2026-12-12, N1)
Lexer Nirmal vich 1,856 B source, binary 15,920 B, compile
0.135s, 12-token case exit 42. Parser/evaluator 2,831 B,
binary 15,992 B, compile 0.152s, 3 expression cases exit 42.
Stage0 Rust compiler 1,229,112 B. Complete compiler da daava
nahi — bootstrap proof rasta docs/SELF-HOSTING.md vich.

### E39. Self-hosting gaps: else-if, argv, checker hash map (2026-12-12, N1)
Else-if ਨਹੀਂਤਾਂ ਜੇ chain (nested-brace AST barabar, test proof),
hosted argv ਦਲੀਲਗਿਣਤੀ/ਦਲੀਲ (out-of-range/invalid UTF-8 = empty
text, trap nahi), checker symbol table Nirmal vich (open-addressing
hash map, duplicate reject, unknown -1), driver argv echo.
Compile (stage0 debug, 5 runs min/med): lexer 0.104/0.109s
binary 15,920 B · parser 0.148/0.160s 15,992 B · checker
0.155/0.160s 16,048 B source 4,274 B · driver 0.180/0.184s
17,024 B. Saare exit 42 (driver bina arg exit 1). Weak-odr argv
stub clang -O2 te haar gaya — argv wrapper sirf argv programs
layi, sach document. Complete compiler da daava hale nahi:
IR emitter + file read + bootstrap proof baaki.

### E40. Self-hosting file read + IR emitter (2026-12-12, N1)
ਫਾਈਲਪੜ੍ਹੋ (alias ਫਾਈਲਪੜ੍ਹ) whole-file builtin: missing/invalid
UTF-8/oversize = empty text explicit, malloc-backed immutable
view, 256 MiB hardware-bound cap. IR emitter Nirmal vich
(3,608 B source): file read karke ਵਾਪਸ literal (ASCII/Gurmukhi
digits, negative samet) labhda hai, LLVM IR emit karda hai.
Bootstrap slice proof: stage1 emitter di IR clang naal build,
exit 42 — stage0 build da observable behavior barabar (native
test). Compile stage0 debug 5 runs min/med 0.247/0.250s,
binary 17,368 B. Subset sach: ik literal return hi, poora
emitter/bootstrap (stage1 apne aap nu compile) hale baaki —
complete compiler da daava nahi.

### E41. Self-hosting expression IR emitter (2026-12-12, N1)
Emitter hun return expression emit karda hai: literals
(ASCII/Gurmukhi, negative), + - *, parentheses, recursive
descent %tN temps (7,086 B source). Proof: (2+3)*4+28 di IR
clang build exit 48, stage0 build vi 48 — observable behavior
barabar (native test). Compile stage0 debug 5 runs min/med
0.279/0.281s, binary 21,680 B (--single-core storage).
Subset sach: ik function ik return expression; variables,
calls, statements, bootstrap (stage1 apne aap nu compile)
hale baaki — complete compiler da daava nahi.

### E42. Self-hosting variables/calls/statements emitter (2026-12-12, N1)
Emitter hun function-table pre-scan karke i32 functions, params,
ਰੱਖ/ਬਦਲ locals (%vN alloca load/store), assignment, call
statement/expression, ਵਾਪਸ emit karda hai (22,998 B source).
Proof: ਜੋੜ(10,11) + assignment program di IR clang build exit 42,
stage0 build vi 42 (native test); unknown variable/call te
redeclaration explicit exit 1, guess IR nahi. Compile stage0
release 9 runs min/med 0.607/0.612s, binary 30,384 B
(--single-core). Subset sach: i32 only, control flow (ਜੇ/ਜਦਤੱਕ),
strings, bootstrap (stage1 apne aap nu compile) hale baaki —
complete compiler da daava nahi. Agla target: control-flow
emitter, phir bootstrap proof.

### E43. Self-hosting control-flow emitter (2026-12-12, N1)
Emitter hun ਜੇ/ਨਹੀਂਤਾਂ ਜੇ/ਨਹੀਂਤਾਂ, ਜਦਤੱਕ, ਰੋਕ/ਜਾਰੀ, comparisons
(== != < <= > >=), short-circuit &&/|| (phi i1 merge), !,
ਸੱਚ/ਝੂਠ, parenthesized condition emit karda hai (37,712 B
source, block-local scope pop, unique %vN alloca per slot).
Proof: classification + loop break/continue + &&/|| program
IR clang -O0/-O2 build exit 42, stage0 build vi 42; nested
loop inner-ਰੋਕ exit 42 (native test). Error cases explicit
exit 1: integer condition, ਰੋਕ outside loop, missing-return
fallthrough, unreachable after ਵਾਪਸ, block-local bahar use,
unknown in condition — guess IR nahi. Compile stage0 release
9 runs min/med 0.671/0.677s, binary 39,152 B (--single-core).
Subset sach: i32 only, strings/types/bootstrap (stage1 apne
aap nu compile) hale baaki — complete compiler da daava nahi.
Agla target: bootstrap proof (emitter apne source da subset
compile kare), phir types/strings emitter.

### E44. Self-hosting storage/strings/division + bootstrap subset (2026-12-12, N1)
Emitter hun storage globals (ਅਸੁਰੱਖਿਅਤ ਬਦਲ [ਪੂਰਨ੩੨; N]) index
read/write bounds-trap naal, string literal ਲਿਖੋ("...")
nirmal_write naal, division/modulo zero + INT_MIN/-1 trap
naal emit karda hai (54,459 B source).
Bootstrap subset proof: emitter compiler/selfhost/bootstrap.nirmal
(storage, index, division/modulo, string, control flow, calls —
emitter de apne constructs da subset) compile karda hai;
clang+host_io build exit 42 + stdout stage0 barabar (native
test). Division-by-zero te storage out-of-bounds SIGILL trap,
unknown storage explicit exit 1. Bootstrap emit 9 runs
min/med 0.0036/0.0042s; emitter compile stage0 release
1.219/1.320s, binary 43,744 B. Cargo 127 pass debug+release,
clippy 0 error, conformance 122/4/4 unchanged.
Subset sach: poora emitter apne aap nu hale compile nahi
karda (text/bool value types, builtins ਲੰਬਾਈ/ਬਾਈਟ/ਫਾਈਲਪੜ੍ਹੋ
baaki) — complete compiler da daava nahi.
Agla target: text/bool value types emitter, phir poora
bootstrap (stage1 apne source nu compile, stage2 output
byte-identical).

### E45. Typed emitter + bootstrap byte-identical (2026-12-12, N1)
Emitter hun typed value types emit karda hai: ਪੂਰਨ੩੨ i32,
ਤਰਕ i1, ਲਿਖਤ { ptr, i32 }, ਖਾਲੀ void — function params/return,
locals annotation/infer mismatch explicit error, string literal
value, ਲਿਖੋ(text), builtins ਲੰਬਾਈ/ਬਾਈਟ (out-of-range -1)/
ਫਾਈਲਪੜ੍ਹੋ/ਦਲੀਲ/ਦਲੀਲਗਿਣਤੀ, nested-call arg stack, main wrapper
weak nirmal_set_args naal. Typed program exit 42 + stdout
stage0 barabar (native test), type mismatch exit 1.
Bootstrap proof: stage1 emitter (stage0 Rust naal built,
52,288 B) apne source (75,533 B) nu compile karda hai;
clang+host_io stage2 (60,432 B) bananda hai; stage2 da IR
stage1 IR naal byte-identical (sha256
2c907806635cdabd4a3c3510dcad2848397960d4aa1f0090de6bb4c7bbe28d15,
297,922 B IR). Self-emit 9 runs min/med stage1 0.2488/0.2532s,
stage2 0.2487/0.2562s — barabar, jeet claim nahi.
Subset sach: self-hosted compiler oh subset cover karda hai jo
ohde apne source vich vartya hai; stage0 di poori feature
parity (widths, float, struct/enum, borrow, modules) hale
baaki — complete compiler da daava nahi.
Agla target: feature parity hisse ik-ik (widths/float/struct),
har hissa bootstrap byte-identical barkarar rakh ke.

### E46. Selfhost width parity (2026-12-12, N1)
Emitter hun ਪੂਰਨ੮/੧੬/੬੪ + ਕੁਦਰਤੀ੮/੧੬/੩੨/੬੪ emit karda hai:
params/return/locals, context-typed range-checked literals
(annotation/assignment/return/arg/binary/comparison context),
signed/unsigned division/comparison, mixed signed/unsigned
reject, out-of-range (i8 128, u8 -1) explicit exit 1.
Literal magnitude hale i32-bounded hai — sach, i64/u64 vadda
literal agla gap hai. Widths program stage1 IR clang build
exit 42, stage0 vi 42 (native test).
Bootstrap barkarar: stage1 (56,416 B) apne source (81,061 B)
nu compile, stage2 (64,640 B) IR byte-identical (sha256
8b22ba262f706f462c0123be70d87573c1235f780287948379a655ef8f846756,
323,514 B IR). Self-emit 9 runs min/med stage1 0.2833/0.2874s,
stage2 0.2836/0.2885s — barabar, jeet claim nahi.
Agla target: float parity, bootstrap barkarar rakh ke.

### E47. Selfhost float parity (2026-12-12, N1)
Emitter ਦਸ਼ਮਲਵ੩੨/੬੪ f32/f64 emit karda hai: params/return/
locals, context float literal (default f64), fadd/fsub/fmul/
fdiv, fcmp ordered (NaN equality false), unary minus.
Float program stage1 exit 42, stage0 vi 42 (native test).
Bootstrap barkarar byte-identical sha256
19fdf796e1c923921eea9d664127a459b0eb1f8c00ef164e8d865cbaed1310d6,
348,140 B IR, source 86,135 B. Self-emit 9 runs min/med
stage1 0.3098/0.3236s, stage2 0.3002/0.3108s.
Agla target: struct/enum/match parity.

### E48. Selfhost struct parity (2026-12-12, N1)
Emitter ਬਣਤਰ/ਢਾਂਚਾ declaration, construction (field order
kise vi, exactly once), field access/assign, pass/return by
value emit karda hai. Struct fixture stage1 exit 42, stage0
vi 42 (native test); missing/duplicate field exit 1.
Bootstrap barkarar byte-identical sha256
13cb177541699f51c03ed1b786ea43c6c1542fedab2d3268164345057348f5e4,
393,570 B IR, source 97,513 B, stage1 64,952 B stage2 73,136 B.
Agla target: enum/match parity.

### E49. Selfhost enum/match parity (2026-12-12, N1)
Emitter ਚੋਣ/ਚੁਣਾਅ tagged union {i8,payload}, ਨਾਂ::ਰੂਪ
construction, ਮਿਲਾਨ/ਚੁਣੋ exhaustive arms payload binding
naal emit karda hai; mixed payload types hale reject.
Enum fixture stage1 exit 42, stage0 vi 42 (native test);
non-exhaustive match exit 1. Bootstrap barkarar
byte-identical sha256
13c75c1774a91a6b0b01fc688588dfc2ad170f2e7d581ecada868babfa209148,
447,134 B IR, source 111,671 B, stage1 73,488 B stage2 81,584 B.
PR #146 MERGED main 5d1a499, PR CI + main CI success,
conformance recount 122/4/4 of 130.
Agla target: borrow parity.

### E50. Selfhost borrow parity (2026-12-12, N1)
PR #150 MERGED main 8c0e57a, CI success, recount 122/4/4.
Emitter &T/&ਬਦਲ T params/locals, deref read/write,
shared copyable, exclusive move-only, lexical conflict
reject (exclusive live + owner/shared access). Borrow
fixture stage1 exit 42 stage0 barabar; conflict exit 1.
Bootstrap byte-identical sha256
402b9fa63872023fa46a83899973e7dd6f6e4172f4716777fb0a6cb850172bb7,
480,581 B IR, source 118,338 B, stage1 73,552 B stage2 85,736 B.
Agla target: modules parity.

### E51. Selfhost modules parity (2026-12-12, N1)
Emitter ਮੋਡੀਊਲ/ਇਕਾਈ, ਵਰਤ/ਲਿਆਓ, ਜਨਤਕ prefix, qualified
ਮੋਡ::ਕੰਮ call (single-file concatenation model; multi-file
driver loading + private visibility hale stage0). Module
fixture combined stage1 exit 42. Bootstrap byte-identical
sha256 c7c8a8893a2357ab58c984ffbec6da95d6e3ef11aad6309615bf30b59d289abb,
491,464 B IR, source 120,097 B.
Agla target: generics parity.

### E52. Selfhost generics parity (2026-12-12, N1)
Emitter ਨਤੀਜਾ<T,E>/ਚੋਣਵਾਂ<T> monomorphized tagged union
(T==E subset, ik instantiation per name; mixed payload
hale reject). Result fixture stage1 exit 42 stage0 barabar.
Bootstrap byte-identical sha256
f2b17ba025283f7626b20abf30842f1f747e82829f44f13b1ffd616bc7c415e5,
508,782 B IR, source 123,792 B, stage1 73,624 B stage2 89,864 B.
Agla target: threads/atomics parity.

### E53. Selfhost threads/atomics parity (2026-12-12, N1)
Emitter ਧਾਗਾਚਲਾਓ/ਕੰਮਚਲਾਓ pthread_create, ਧਾਗਾਉਡੀਕੋ/
ਧਾਗਾਉਡੀਕ pthread_join, ਪਰਮਾਣੂਵਧਾਓ atomicrmw add,
ਪਰਮਾਣੂਪੜ੍ਹੋ load atomic (ਕ੍ਰਮਬੱਧ/ਗ੍ਰਹਿਣ/ਛੱਡੋ/ਢਿੱਲਾ).
Thread fixture 4x10000=40000 stage1 exit 42 stage0 barabar.
Bootstrap byte-identical sha256
706abefc299de648c69c6d2690ee45f3569fc57eb5749550c1362b65fe1a6fd3,
530,546 B IR, source 129,875 B, stage1 77,720 B stage2 89,864 B.
Agla target: unsafe/raw pointers parity.

### E54. Selfhost unsafe/raw-pointer parity (2026-12-12, N1)
PR #152 MERGED main da2f309, main CI success, recount 122/4/4.
Emitter *T/*ਬਦਲ T, ਖਾਲੀਪਤਾ, ਅਸੁਰੱਖਿਅਤ block, pointer
arithmetic gep, raw-to-reference conversion. Raw-pointer
fixture stage1 exit 42 stage0 barabar. Bootstrap
byte-identical sha256
3cfe450f9c25ceb0c5e79a5f63c5ea4a052ecd381bca355eceba3a508c0d161f,
549,452 B IR, source 133,737 B, stage1 77,720 B stage2 93,960 B.
Blueprint parity hisse mukammal: widths/float/struct/enum/
match/borrow/modules/generics/threads/atomics/unsafe.
Agla: bache stage0 hisse (checked overflow, i64 literals,
storage types, destructor, DMA, interrupt, C-layout,
function pointers, separate compilation, dialect resolver).

### E55. Selfhost checked arithmetic (2026-12-12, N1)
Emitter add/sub/mul hun llvm.s/uadd/sub/mul.with.overflow
naal checked, overflow te trap (2147483647+1 SIGILL exit
132 measured; normal 20+22=42). Proof-based elimination
hale stage0 (emitter hamesha check = safe, slow-er).
Bootstrap byte-identical sha256
ae1d1d141d41cb0b1ffd6cadad5a0d85869c0370b1694c711abc1dcfc53de4e2,
644,945 B IR, source 137,622 B.
Agla: i64/u64 wadde literals.

### E56. Selfhost i64/u64 literals (2026-12-12, N1)
Emitter full-range ਪੂਰਨ੬੪/ਕੁਦਰਤੀ੬੪ literals (9223372036854775807,
18446744073709551615) text-emit + lexicographic bound check;
overflow literal reject exit 1. Stage1 exit 42 stage0 barabar.
Bootstrap byte-identical sha256
8d9d95ab0ed35dda5125fa13c6db7762c39d65d64f8dd2ed1931138f5fa2c8d1,
665,248 B IR, source 140,605 B.
Agla: storage element types.

### E57. Selfhost storage element types (2026-12-12, N1)
Emitter typed storage [ਪੂਰਨ੬੪;N]/[ਕੁਦਰਤੀ੮;N] read/write/
atomic, sahi align. Stage1 exit 42. Note: stage0 hale
storage sirf ਪੂਰਨ੩੨ elements allow karda hai (reject
measured) — emitter is hisse vich agge hai, documented.
Bootstrap byte-identical sha256
3fded3e4d4511cb1b712cf200e5a8bc4f2c9b573e05d2d0c247233ebdf07c27a,
674,759 B IR, source 142,642 B.
Agla: destructor parity.

### E58. Selfhost destructor parity (2026-12-12, N1)
Emitter ਸਫਾਈ/ਛੱਡੋ: scope exit reverse order, early return,
move, overwrite, break/continue, parameter — har live
owner exactly once. Drop fixture stage1 exit 42 stage0
barabar (log order 2,1,3,4,5,6,7,8 verified).
Bootstrap byte-identical sha256
b8f7f2a0ed292ede0a7c2c4fc64314da9737f1a3865207cdac83a34bf2bae58d,
696,501 B IR, source 146,653 B.
Agla: function pointers parity.

### E59. Selfhost function-pointer parity (2026-12-12, N1)
Emitter ਕੰਮਪਤਾ(params)->ret exact signature intern,
indirect call, pass-as-argument, signature mismatch reject.
Fnptr fixture stage1 exit 42 stage0 barabar.
Bootstrap byte-identical sha256
815d1024b4c1124eb5165bb3eeeae34133c8f1869f1d0c90f42f77ee2a77e210,
731,619 B IR, source 153,285 B.
Agla: C-layout queries parity.

### E60. Selfhost C-layout parity (2026-12-12, N1)
Emitter ਸੀਬਣਤਰ/ਸੀਢਾਂਚਾ decl + ਆਕਾਰ/ਮਾਪ sizeof, ਸਥਿਤੀ/ਥਾਂ
offsetof (x86-64 SysV padding; nested struct align 8
subset). C-layout fixture stage1 exit 42 stage0 barabar
(sizeof 40, offsets 0/8/16/24/32).
Bootstrap byte-identical sha256
bad1659bdc24e7cea8e8be02844df8f3ac5063f753972a9a3681782b11281f86,
764,062 B IR, source 157,620 B.
Agla: interrupt ABI parity.

### E61. Selfhost interrupt ABI parity (2026-12-12, N1)
Emitter ਰੁਕਾਵਟ/ਵਿਘਨ ਕੰਮ x86_intrcc calling convention.
Interrupt fixture stage1 exit 42 stage0 barabar, 2 intrcc.
Bootstrap byte-identical sha256
f5aacfc993443d346405f5ea704c395b0eb72a2b9f27b20f1aabe6fba532f6a8,
767,107 B IR, source 158,277 B.
Agla: DMA ownership parity.

### E62. Selfhost DMA ownership parity (2026-12-12, N1)
Emitter ਡੀਐਮਏ<T> move-only token, ਡੀਐਮਏਸੌਂਪੋ(&ਬਦਲ T),
ਡੀਐਮਏਮੁਕੰਮਲ -> &ਬਦਲ T. DMA fixture stage1 exit 42
stage0 barabar. Bootstrap byte-identical sha256
a745bdf1d72f2a28f3bfb68d3878072ae0db8ba461f03aac1ec970203dbb615a,
781,239 B IR, source 160,188 B.
Agla: separate compilation parity.

### E63. Selfhost separate compilation (2026-12-12, N1)
PR #156 MERGED main fa19f2b, main CI success, recount 122/4/4.
Emitter ਬਾਹਰੀ/ਬਾਹਰਲਾ interface decl, ਜਨਤਕ definition
name-hash symbol (@pub<hash>) dono modules vich ikko,
library module vich main wrapper nahi. Separate-main +
module-math emitter-compiled link exit 42.
Bootstrap byte-identical sha256
9b69ad64bf80363123146c8bd90d90e8ed08af5ac8317595c489c92c582ca114,
804,234 B IR, source 164,084 B.
Bache hisse: dialect intent resolver selfhost, proof
check elimination, mixed-payload enum, multi-file module
loading driver, private visibility, register read,
volatile, allocation, partitioned/prefetch/quota,
musttail, checked conversion, char type.

### E64. User generic functions (2026-12-12, C11)
ਕੰਮ ਨਾਂ<T, U>(...) -> ... explicit type arguments
ਨਾਂ<ਕਿਸਮ>(args) naal parse-time monomorphize: har
instantiation ik ordinary concrete function, checker
concrete types naal, LLVM vich koi boxing/dispatch/
runtime bookkeeping nahi. generics.nirmal fixture
(ਪਛਾਣ/ਵੱਡਾ/ਦੋਵਾਰ, ਪੂਰਨ੩੨+ਤਰਕ+ਦਸ਼ਮਲਵ੬੪ instantiations)
native exit 42, binary 16,096 B. Cargo 127 pass
(lib 96 + native 21 + conformance guard), conformance
123/4/4 of 131 (v0.5-21). Bacha: generic ਬਣਤਰ/ਚੋਣ,
type-argument inference, cross-module generic calls,
selfhost emitter parity. Note: nested call in return
position (ਵਾਪਸ f(f(x));) musttail IR bug pre-existing
hai (ordinary functions vich vi reproduce hunda hai),
C11 fixture us to bachi hai; fix codegen hisse da hai.
### C09. Selfhost mixed-payload struct/enum/match (2026-12-12, C09)
Emitter ਚੋਣ mixed scalar payloads: ik widest-iN slot
(stage0 barabar { i8, iN }), encode sext/zext/bitcast/
ptrtoint, ਮਿਲਾਨ binding decode trunc/bitcast/inttoptr.
Generic ਨਤੀਜਾ<T,E> T != E vi chalda; ਲਿਖਤ/ਬਣਤਰ/&T payload
reject stage0 barabar. Fixture i8/i64/f32/bool/u8/ptr/unit
+ ਨਤੀਜਾ<ਪੂਰਨ੬੪,ਪੂਰਨ੮> + mixed-field ਬਣਤਰ exit 42
stage0 barabar; native selfhost test pass (bootstrap
byte-identical sha256
e8a000bd9f500c49f8e2c0aa605f30fec28d9436fa092b6ee22a70efd57bf829,
819,394 B IR, source 169,461 B). Bacha: ik instantiation
per generic name (dooji instantiation reject, guess nahi).
### C10. Selfhost modules visibility parity (2026-12-12, C10)
Emitter module/import tables: qualified call sirf imported
module de ਜਨਤਕ (ya ਬਾਹਰੀ) function nu; private (v0.5-12),
missing import (v0.5-13), unknown module, cyclic import
(v0.5-15), duplicate module, bare cross-module call reject
exit 1. Same function name do modules vich chalda hai
(module-hashed @pub symbol), public + same-name fixture
exit 42. Bootstrap byte-identical sha256
ee6db093c46240cbcdd510dc10d49437e09dd88ef15a8f76449922cde11e03f6,
917,949 B IR, source 192,092 B. Duplicate-normalized
(v0.5-14) nukta compare + multi-file driver loading
(several INPUT files, virtual concatenated source,
1 MiB cap explicit reject) emitter vich.
### C17. Linker choice + one-command bootstrap (2026-12-12)
Driver `build --linker NAME|PATH` (ya `NIRMAL_LINKER`) clang
`-fuse-ld=` naal linker chunda hai; `--link-arg ARG` repeatable
link step nu janda hai. Dono build-only: emit-obj/check vich
diagnosed, chup-chaap ignore nahi. Galat linker naam (khaali,
`-` naal shuru, space) pehle hi reject; na-maujood linker te
build fail, purana output publish nahi hunda (native test).
`compiler/selfhost/bootstrap.sh [stage0] [outdir]`: stage0 ->
stage1 -> stage2, dono self-emit exit 42, IR byte-identical
na hove taan FAIL. Measured (is VM, ik run har, C09 ton pehle wale emitter te): default
linker stage1 86,536 B stage2 94,552 B; lld stage1 82,104 B
(-4,432 B) stage2 89,464 B (-5,088 B); IR 810,407 B sha256
f4a73c40, source 164,919 B. Link time is VM te
noisy si, speed da dawa nahi — sirf size farak pakka hai.
### E66. Selfhost min/max parity (2026-12-12, C06)
Emitter vich branchless ਘੱਟੋਘੱਟ/ਵੱਧੋਵੱਧ (aliases ਛੋਟਾ/ਵੱਡਾ):
integer native-width llvm.smin/smax/umin/umax signedness
mutabik, float IEEE llvm.minimum/maximum (NaN propagate),
type context ya pehle argument ton, dooja argument ohi type
adopt karda hai, user-declared function jeetda hai. Fixture
(minmax.nirmal + ਮੁੱਖ) emitter IR clang exit 42, stage0 vi 42;
f32 maximum, u64 umin, context i8 smin sahi; galat arity /
type mismatch 4 case exit 1. Note: int-narrowing ਜਾਂਚਬਦਲੀ
stage0 vich allowed nahi (conversion_allowed int->int nahi),
quota alloc (E64, N1 local) te nirbhar hai, is layi C06 da
agla independent gap min/max leya.
Bootstrap byte-identical sha256
4bd422e73d86121d51af81f1907a816497d097a707d460ba3d81fe3efd051f6f,
820,277 B IR, source 168,390 B, stage2 98,648 B.

### E67. Selfhost FMA parity (2026-12-12, C06)
Emitter vich explicit ਫਮਾ (aliases ਗੁਣਾਜੋੜ/ਗੁਣਾਜੋੜੋ):
stage0 signature f64 x3 -> f64, llvm.fma.f64, rounding
ik vaari, chup-chaap contraction nahi, user-declared
function jeetda hai. Fixture emitter IR clang exit 42,
stage0 vi 42, 3 fma call; galat arity / non-f64
argument 4 case exit 1.
Bootstrap byte-identical sha256
f7a9cdd397f7e5b9593baf3cdf7f77c2de8050822fb8112e0037f0a4f136ab88,
854,016 B IR, source 177,277 B, stage2 99,264 B.
Note: float exponent literal emitter vich hale nahi
(E64 unmerged), native float fixture main te vi fail
hai — C06 ton bahar, pehlan da.

### C16. Optimizer/proof: non-negative counter, offset index, subtraction accumulator (2026-12-12)
Proof elimination sirf jithe static proof pakka; doubt = check barkarar.
1. Non-negative counter: ikko bind, init >= 0 literal, har assign
   `x = x + 1`, borrow/param nahi — plain `j < N` loop nu ohi bounds
   proof jo pehlan `0 <= j && j < N` likhna painda si.
2. Offset index `ਖਾਨੇ[j + C]` / `[C + j]` (bound + C <= len):
   bounds guard + checked add dono gaye, `add nsw` reh gaya.
   `(x & MASK) + j` / `j + (x & MASK)` (MASK + bound <= len):
   bounds guard gaya.
3. Subtraction accumulator `s = s - i` / `s = s - k`: E30 add
   proof da mirror, closed-form total, `sub nsw`; total type range
   ton bahar = ssub check barkarar.
Fixture (storage 1024, j<1000, ਖਾਨੇ[j]+ਖਾਨੇ[j+24], ਘਟ=ਘਟ-j):
IR 3714 -> 3214 B, `icmp uge` 2 -> 0, overflow calls 5 -> 3
(bache 3 asal checked adds ne), native -O2 exit 212 expected barabar.
Tests: lib 97 -> 98 pass (nava c16 test: proven + oversized +
second-write-kill + underflow-range cases).

### E68. Selfhost atomic store + fence parity (2026-12-12, C06)
Stage0 builtins di systematic list docs/C06-BUILTIN-PARITY.md
vich save kiti. Emitter vich ਪਰਮਾਣੂਲਿਖੋ (alias ਪਰਮਾਣੂਲਿਖ)
store atomic, ਅੜਿੱਕਾ (alias ਰੁਕਾਵਟ) fence seq_cst
ਅਸੁਰੱਖਿਅਤ boundary lazmi (unsafe depth track), atomic
aliases (ਪਰਮਾਣੂਪੜ੍ਹ/ਵਧਾ), order aliases (ਨਰਮ/ਫੜ/ਮੁਕਤ/
ਪੱਕਾ) te validity stage0 v0.6-09/10: load release/acq_rel
reject, store acquire/acq_rel reject, unknown order reject.
Fixture emitter IR clang -O2 exit 42, stage0 vi 42; 2 store
atomic, 2 fence; galat order/fence 5 case exit 1. Cargo lib
102 + bin 10 + conformance/dialect/text 9 pass; native 20/21
(float-exponent pre-existing fail, E64 unmerged).
Bootstrap byte-identical sha256
46b924df40bbdc6c9c14a5b787517def8b78471c3a376f48684c6b7ebf5e614b,
938,991 B IR, source 194,213 B, stage2 108,120 B.
Rebase union vich duplicate declare block (llvm.trap do
vaari, clang reject) vi dedup kita — main te pehlan da bug si.
Note: 6-operand || condition emitter subset vich parse nahi
hunda — flag-variable form vartya, bootstrap proof naal.
Bache C06 gaps: ਟੁਕੜਾ slice, ਅੱਖਰਗਿਣਤੀ, ਫਾਈਲਲਿਖੋ,
atomic raw-pointer operand, string alias verification.
### C16 slice 2. Step/decrement counter proof + compile-speed baseline (2026-12-12)
`j = j + k` (k>=1, bound-1+k <= i32::MAX) te reverse `k = k - k`
(lower-bound cond, min-k >= i32::MIN) proven step, checked
add/sub gaya. Reverse index: cond `k >= 0` + init <= len-1 +
sirf decrement writes = range 0..=init, bounds guard gaya.
Counter analysis ikko walk vich dono direction (compile time
vadhda nahi). Fixture step4+reverse: icmp uge 2 -> 0, native
-O2 exit 255 expected barabar, lib tests 104 pass.
Compile-speed baseline (owner bar): 3000 function, 506 KB
source emit-ir ~1.0-1.2 s user time, max RSS 22.7 MB
(shared CPU throttling karke real time vadh; user time asal).

### E69. Out of box (originally N2 E25; renumbered at C20 integration, E25 taken by float) (2026-12-12, N2, owner order)
Saariyaan cheezaan side te rakh ke sochya, har idea parkhan
jog hai jaan sach naal radd:
- **Compile-time execution / partial evaluation:** kam compile
  time te kar do, runtime te sirf jawab. Collatz table compile
  time te banan vich Python 1.347s lagya, runtime memo 0.0101s
  — table binary vich paana size vadhaunda hai. Jithe input
  compile time te pata hai, othe jeet hai; jithe nahi, nahi.
- **Program as data / self-modifying proof:** proof certificate
  binary naal rakho, loader verify kare — safety bina runtime
  check. Parkhan jog hai.
- **Energy-aware scheduling:** tez hamesha changa nahi, watt
  per jawab asal metric hai. Parkhan jog, meter chahida hai.
- **Reversible computing:** theoretically ghatt heat, ajj de
  hardware te koi fayda nahi. Sach: radd hun layi.
- **Neuromorphic/analog/DNA:** hardware hi nahi hai is machine
  te; simulation holi hovegi. Sach: dawa nahi.
- **Intent-first programming:** code di jagah matlab likho,
  compiler raah labhe — dialect resolver isse disha vich pehla
  kadam hai. Eh sab ton wadda out-of-box mauqa hai Nirmal layi.

### E70. Selfhost file-write + char-count parity (2026-12-12, C06)
Emitter vich ਫਾਈਲਲਿਖੋ (alias ਫਾਈਲਲਿਖ) (path, text) -> i32
bytes ja -1, @nirmal_write_file call stage0 barabar;
ਅੱਖਰਗਿਣਤੀ (alias ਅੱਖਰਾਂਦੀਗਿਣਤੀ) codepoint count internal
@text_chars (continuation-byte skip, stage0 helper barabar).
User-declared function jeetda hai (idx<0 branch).
Fixture: write+readback length barabar, bad-dir -1, empty 0,
ਅੱਖਰਗਿਣਤੀ("abcਪੰਜਾਬੀ")=9 — emitter IR clang -O2 exit 42,
stage0 vi 42; galat arity/type 5 case exit 1. Cargo lib 104
+ bin 11 + 4 + 1 pass; native 21/22 (float-exponent
pre-existing fail, E64 unmerged, is tabdeeli ton pehlan da).
Bootstrap byte-identical sha256
d9e056661826646b081a93f1b0d0c0a9bd232ae3bd7221d54ba8b6deb3dfad5b,
950,383 B IR, source 200,364 B, stage2 100,016 B.
Bache C06 gaps: ਟੁਕੜਾ slice, atomic raw-pointer operand,
string alias verification (ਖੋਜੋ/ਸ਼ੁਰੂਆਤ/ਅੰਤਵਿੱਚ).
### E71. Checked conversion parity (2026-12-12, N1)
E70 C06 file-write entry main te hai, is layi eh E71. Stage0 vich int->int jaanch-badli allowed nahi si
(check.rs pairs vich int->float/char hi si), is layi parity
layi dono side vadhaaye: stage0 conversion_allowed +
llvm convert, selfhost emitter, checker.nirmal badli-theek.
Pairs: int->int narrowing/widening (width + signedness),
float->int, int->float, float->float; int<->akhar stage0
vich hai, emitter subset vich akhar type hale nahi, oh
pair emitter reject karda hai (sach). Target context ton
(annotation/assignment/return/argument/operand), bina
context exit 1, guess nahi; alias parkh-badli vi.
Int->int range check i128 round-trip: source nu apni
signedness naal i128, target width te trunc/sext/zext,
target signedness naal i128 vapas, icmp ne te trap branch.
Ikko form saare width/sign pair cover karda hai, same-width
sign change te 64-bit edge samet, bound table nahi, wrap
kadey nahi. Cost: 2 extend + 1 trunc/extend + icmp i128 +
branch, koi libcall/helper nahi. Float->int stage0 bounds
formula mirror (lo < x < hi, NaN/inf/out-of-range trap,
trunc toward zero; 64-bit lo float vich -2^63 te round
hunda hai, stage0 barabar). f64->f32 finite check trap.
Fixture emitter IR clang -O2 exit 42, stage0 build vi 42;
out-of-range (i64 1000 -> i8, i32 -1 -> u32, f64 1.0e30
-> i32) dono SIGILL; bina-context/arity/bad-pair 7 case
exit 1. Native test float block ton pehlan rakheya taan jo
pre-existing float-emit fail de bawajood run hove.
Cargo debug+release: lib 106 + bin 11 + 4 + 1 pass,
native 21/22 (float-emit pre-existing fail, nava nahi);
clippy 0 error (15 warning pre-existing).
Bootstrap byte-identical sha256
7169e135d60a77149ffa707da25e7c2dc9ea97c899f165f1f9f1948e11979280,
966,656 B IR, source 208,951 B, stage2 104,144 B.
Compile time (emitter self-emit, user time, 3 run):
pehlan 0.641-0.688 s (source 196,631 B, IR 935,789 B),
baad 0.669-0.673 s (source 208,951 B, IR 966,656 B) —
source vadhya, user time noise band vich barabar, koi
speed dawa nahi. Wall time shared CPU throttling karke
nahi vartya.
### E72. Proof check-elimination emitter parity (2026-12-12, N1)
Audit: multi-file modules + private visibility C10 done
(multi-file driver, private/missing/cyclic/duplicate reject),
dialect intent sirf stage0 intent.rs vich hai (selfhost port
bacha), per-boli verification deferred hai (native boli
verification chahidi, fixture coverage da daava nahi), proof
check-elimination sirf stage0 llvm.rs vich si — emitter har
check emit karda si. Eh gap chukeya.
Emitter vich constant-temp tracking: <=9-digit literal (exact
i32 value) te ਆਕਾਰ/ਸਥਿਤੀ result temp naal mark hunde han,
temp 65536 ton uppar jaave taan proof band te check barkarar
(fail-safe). Proof sirf pakka-safe case vich check hataunda
hai: identity x+0/0+x/x-0/x*1/1*x/x*0/0*x (stage0 checked
mirror, x*-1 check barkarar), dono-constant arithmetic/div/
mod fold sirf jado result width vich fit hove (fit na hove
taan checked path runtime trap, wrap/guess kadey nahi; mul
guard emitter de apne i32 hisaab layi), known-safe constant
divisor (0/-1 nahi, stage0 E4 mirror) te division trap dead,
constant index storage andar (stage0 bounds proof mirror)
te bounds trap dead — atomic/storage read/write tino site.
Unproven trap barkarar: divisor 0, MIN/-1, index size te ja
negative, i8 100+100, u8 x+100, vadda mul — emitter te
stage0 dono SIGILL; proof type/name rejection bypass nahi
karda, 3 case exit 1. Fixture emitter IR vich overflow call,
bounds icmp, trap call zero; clang -O2 exit 42, stage0 vi 42.
Bootstrap byte-identical sha256
674829e30549f5880ca6b7db0680a0cf9e82b177fd20570cbe4dca6ddd841e5f.
Asar apne source te (source 212,684 -> 219,072 B vadhya,
phir vi): IR 981,243 -> 921,715 B (-59,528, -6.1%), lines
31,149 -> 28,319, trap site 1,469 -> 887 (-582), bounds
icmp 931 -> 363 (-568). Overflow intrinsic call 533 -> 538
(+5, nave helper code de apne checked add; sach). Stage1
100,568 -> 108,864 B, stage2 108,456 -> 112,752 B (const
tracking storage). Speed dawa nahi: self-emit wall time
shared CPU te noise hai, IR/check ginti hi measured number
hai. Cargo debug+release: lib 106 + bin 11 + 4 + 1 pass,
native 22/22 (float-emit fix main te hai, pre-existing fail
hun nahi); clippy 0 error (15 warning pre-existing, llvm.rs).
Bacha proof gap: loop-counter/accumulator/offset/mask/tile
proof stage0 vich han, emitter single-pass hai — counter
proof layi body pre-scan chahida, agla kadam.

### E74. Dialect intent selfhost + emitter bitwise parity (2026-12-12)

`compiler/selfhost/intent.nirmal` (20,482 B): stage0 intent
resolver core Nirmal vich — verb alias table (Gurmukhi/Roman/
Shahmukhi/Devanagari), negation block (alag/joined/hyphen/
orphan), clause-scoped negation, ambiguity clarify, unknown
abstain, destructive confirm, reported/question/conditional/
deferred abstain, self-correction, byte-exact referent,
canonical number (dialect word + Gurmukhi/ASCII/Shahmukhi
digits), clarification script choice. 35 fixture case, exit 42
stage0 te stage1 dono; stage1 emitter intent.nirmal compile
karda hai (IR clang+host_io exit 42). Per-boli native
verification hale pending, coverage da daava nahi.
Naal emitter bitwise gap mileya te bhareya: `& | ^ << >> ~`
pehlan emitter vich si hi nahi; hun stage0 precedence
(| ^ & comparisons ton tight, shifts addition ton tight),
integer sirf, shift count width ton bahar/negative SIGILL
trap (wrap nahi), signed `>>` ashr. Fixture stage0 = stage1
exit 42. Bootstrap byte-identical barkarar: IR 946,836 B,
sha256 fdd3d4264656e0e5..., self-emit ~0.023s wall (shared
CPU, speed dawa nahi). Intent binary stage0 30,696 B,
stage1-built 35,032 B.

### E75. Loop-counter/accumulator proof emitter parity (2026-12-12, N1)

Self-hosted emitter hun function body token pre-scan karda hai
(stage0 `proven_accumulators` + `proven_loop_increment`
mirror): proven `s = s +/- i` ja `s = s +/- k` (direct
top-level, nested nahi, `i < bound` loop; s/i ikko literal
bind; hor koi write/borrow/field/index/deref/match-binding
nahi; i da ikko write `i = i + 1`; closed-form total i64
hisaab naal type vich fit) te counter `i = i + 1`
(`i < bound`) ja `i = i - 1` (`i > bound`, ikko write) da
checked-overflow trap dead, `add/sub nsw` emit hunda hai.
Koi vi doubt (token/var overflow, 9-digit ton vadda literal,
shadow bind, borrow, second write, nested loop, total
overflow) taan proof band, checked trap barkarar — galat
elision kadey nahi. Fixture: proven 5 case exit 42 stage0 =
stage1, IR vich nsw, checked call nahi; overflow 2 case
SIGILL dono; nested/second-write accumulator checked barkarar
(counter proof phir vi sound). Bootstrap byte-identical
barkarar: IR 1,119,133 B, sha256 48706a9c..., stage1 binary
122,352 B, stage2 116,960 B, self-emit ~0.038s wall (shared
CPU). 100M i64 accumulator `s = s + 3`, clang -O0, 9 run:
proven 0.1309/0.1502s min/med, checked (second write naal
proof band) 0.1849/0.2090s — ~29% tez min; -O2 dono SCEV
naal constant collapse, koi farak nahi (sach document).
### E73. Selfhost dead-helper elimination (2026-12-12, C06)
Preamble unconditional si: har program vich 53 declares
(45 LLVM intrinsic) + 5 text helpers, chahe use hon ja na.
Hun usage flags emission vele set hunde ne, declares/helpers
akhir vich sirf used hon te emit hunde ne; LLVM intrinsic
declares bilkul drop (clang bina declare accept karda,
fma pehlan ton bina declare si, self IR te verify).
Measured: chhota exit42 program IR 7,798 -> 382 B (-95.1%),
declares 53 -> 1 (sirf nirmal_set_args). Self-emit IR
1,021,161 -> 1,018,453 B (-2,708, -0.27%), declares 53 -> 5.
Self-emit time median 16 ms pehlan, 16-17 ms baad (noise,
koi speed dawa nahi). Behavior barabar: small clang exit 42,
cargo lib 106 + bin 11 + 4 + 1 pass, native 22/22.
Bootstrap byte-identical sha256
9f6bccebb59cf985164ccea27b9fede3018bdcc8610e01648df5ae2fd939c829,
1,018,453 B IR, source 221,671 B, stage2 108,840 B.

### E74. Selfhost unused user-function elimination (2026-12-12, C06)
Roots ਮੁੱਖ/ਜਨਤਕ/ਬਾਹਰੀ/ਰੁਕਾਵਟ/ਸਫਾਈ; baaki function sirf
je root ton token-edge (call, fn-pointer, qualified naam)
naal pahunche, transitive. Ikko naam wale saare edge
target (module surakhya), string/comment token edge nahi,
ਮੁੱਖ na hove taan library mode sab rakho, edge cap paar
hove taan vi sab rakho (fail-safe). Nukta-variant naam
normalized hash naal match hunde ne.
Measured: unused-chain fixture (3 unused + 1 used +
1 ਜਨਤਕ) IR 2,832 -> 1,175 B (-58.5%), defines 7 -> 4,
clang exit 42 barabar. Fn-pointer fixture 1,973 ->
1,200 B, exit 42; no-main library dono function rakhe.
Self-emit IR 1,018,453 -> 1,064,905 B (+4.6%, emitter
vich koi dead function nahi si, nava scan code + globals),
self-emit median 16 -> 20 ms (+4 ms token scan; chhote
program te IR/clang bachat is ton waddi, par speed dawa
nahi). Dropped body sirf brace-balance check hunda hai,
type-check nahi (stage0 ton farak, note kita).
Cargo lib 106 + bin 11 + 4 + 1 pass, native 22/22.
Bootstrap byte-identical sha256
cc3d41ccba7f09cb2fa020740d9915c57aabd570fdedddd6cea68c5f0b0bbcec,
1,064,905 B IR, source 230,719 B, stage2 113,184 B.

### E75. Selfhost reachability scan hash-bucket index (2026-12-12, C06)
Profile: E74 scan har identifier token (~20.4k self-source
vich) layi saare function (~78) hash compare karda si,
naal nukta byte dobara scan. Hun 1024-bucket chain index
(exact + normalized hash alag table), token sirf apni
balti vekhda hai; nukta flag token scan vich hi fold.
Behavior barabar proof: purana ate nava emitter ikko
source te byte-identical IR dinde ne (self-source,
unused fixture 1,175 B, no-main 802 B, nukta-variant
dono direction reject barabar). Edge-cap/roots/fn-pointer
logic ohi, exact+normalized duplicate edge dedup kita.
Measured self-emit (30 run interleaved, ikko source):
median 19.89 -> 18.39 ms (-1.50 ms, -7.5%), min
18.21 -> 17.17 ms. Machine noise wadda hai, is ton
wadda dawa nahi. Self-emit IR 1,064,905 -> 1,074,774 B
(+0.93%, bucket globals + chain code).
Cargo lib 106 + bin 11 + 4 + 1 pass, native 22/22.
Bootstrap byte-identical sha256
3976a18dcbc02b3ba35446ddbfec455d655d7810510f1b312515eb5f55fc517b,
1,074,774 B IR, source 232,904 B, stage2 113,296 B.

### E76. Selfhost string-constant dedup (2026-12-12, C06)
Parity list dobara check: volatile/prefetch/partition/
register/alloc-quota hale main vich nahi (dooja worker),
list badli nahi. Waste: har string literal occurrence da
alag @str global banda si. Hun 1024-bucket hash chain
naal canonical (sab ton pehla ikko raw bytes+length)
index; sirf canonical global emit, reference canonical
nu jande ne. Escape-variant alag rehnde ne.
Measured: 10-duplicate fixture IR 8,857 -> 6,418 B
(-27.5%), @str 11 -> 2, clang/stage0 exit 9 barabar.
Self-emit @str 914 -> 390, IR 1,074,774 -> 1,046,687 B
(-2.61%, dedup code samet). Self-emit time 30 run
interleaved median 17.28 -> 17.29 ms, barabar, speed
dawa nahi.
Cargo lib 106 + bin 11 + 4 + 1 pass, native 22/22
(E76 dedup assert add).
Bootstrap byte-identical sha256
bc18701f6aa352cb4e92bc64eff43783e56ad240a4600e13810acc29ae1d1b09,
1,046,687 B IR, source 235,615 B, stage2 113,376 B.

### E77. Selfhost shared trap block (2026-12-12, C06)
Waste analysis self-emit IR 1,046,687 B: call lines
18.0%, br 15.7%, load 13.6%, @str 10.1%, icmp 9.0%;
named temps 273,061 B (26.1%), align attrs 14,103 B,
leading spaces 52,110 B. Sab ton wadda safe pattern:
trap+unreachable pair 1,676 vaar (~63.7 KB, 6.1%),
har check da alag trap block si. Hun per-function ikko
shared trap label/block akhir vich; check sirf branch
karda hai, match-default vi ohi block.
Measured: self-emit IR 1,046,687 -> 973,669 B
(-73,018, -6.98%), trap sites 1,676 -> 58 (per
function). Fixture IR 2,983 -> 2,709 B (-9.2%),
exit 42 barabar; OOB trap behavior barabar (exit 132
dono). Self-emit time 30 run interleaved median
18.02 -> 18.95 ms, noise/worse, speed dawa nahi —
eh size slice hai.
Cargo lib 106 + bin 11 + 4 + 1 pass, native 22/22
(E77 shared-trap assert add).
Bootstrap byte-identical sha256
f275aef9521a1505869f111f2aa986a0aaa52b61db98ee98c7e1eb51bc5068ae,
973,669 B IR, source 236,012 B, stage2 117,536 B.
Agla waste: named temps 26.1% (temp naam lambai),
leading spaces 52,110 B, align 14,103 B.

### E78. Selfhost base36 temp/label naam (2026-12-12, C06)
Naam bytes measure (self-emit IR 973,669 B): %tN
190,325 B (30,278 vaar, max 15,310), %vN 30,770 B,
%LN 51,231 B, label-def 31,992 B; baaki naam
(%pN/%entry/%argc) sirf 898 B, readability layi
barkarar. Internal temp/alloca/label counter hun
base36 vich chhapde ne (%tz = 35, %t10 = 36);
function/param naam nahi badle, debug info emitter
emit hi nahi karda si, is layi kuchh tutya nahi.
Measured: self-emit IR 973,669 -> 916,295 B
(-57,374, -5.89% net helper code samet; gross
projection 62,901 B si). Fixture IR 1,436 -> 1,411 B
exit 42 barabar dono. Self-emit time 30 run
interleaved median 17.53 -> 17.48 ms, barabar,
speed dawa nahi.
Cargo lib 106 + bin 11 + 4 + 1 pass, native 22/22
(E78 base36 assert add).
Bootstrap byte-identical sha256
75a1903df80be995c44eb581899f1092367066877544a396606dd68cc2cb3915,
916,295 B IR, source 236,806 B, stage2 117,592 B.
Note: branch main ton pichhe hai (#199 proof-elim
merged), rebase E74 te conflict; merge vele
coordinator resolve kare.
Agla waste: leading spaces 52,110 B, align 14,103 B,
@str 10.1%.

### E79. Selfhost leading-space compaction (2026-12-12, C06)
IR machine layi hai, function/label structure barkarar
par instruction indent khatam: 121 indent-only
ਲਿਖੋ("  ") call, 16 prefix, 138 embedded \n-indent
hataye. Baseline self-emit IR 916,295 B vich leading
spaces 46,004 B (23,002 lines x 2; purana 52,110 B
E77/E78 ton pehlan da si).
Behavior proof exact: ikko input te nava IR = purana
IR minus leading spaces, byte-for-byte (dono
direction verify). Measured: self-emit IR 916,295 ->
863,302 B (-52,993, -5.78% source shrink samet;
ikko-input farak -46,004, -5.02%). Chhota fixture
382 -> 366 B, 42-term chain 9,377 -> 8,947 B, clang
-O0/-O2 exit 42 dono, stage0 vi 42. Self-emit time
30 run interleaved median 17.85 -> 18.13 ms, noise
vich barabar, speed dawa nahi.
Cargo lib 106 + bin 11 + 4 + 1 pass, native 22/22
(E79 no-leading-space assert add).
Bootstrap byte-identical sha256
af5003d2ee3bc49a9380ea9b7d44a00583f98a23058b5424f79cf6d2b1aaddd2,
863,302 B IR, source 232,806 B, stage2 113,496 B.
Note: branch main ton pichhe hai, rebase E74 te
conflict; merge vele coordinator resolve kare.
Agla waste candidate: align attributes 14,103 B
(E76 vele measure), @str ~10%.

### E80. Selfhost align compaction (2026-12-12, C06)
Align waste measure (self-emit IR 863,302 B): kul
14,184 B — storage load align 4 x727, store align 4
x358, @str align 1 x390, @g global align 4 x95,
text-helper load align 1 x6. Saare ABI-default
barabar san (ਕਿਸਮਸੰਰੇਖਣ natural alignment dinda hai;
LLVM align na hove taan ABI alignment mannda hai),
is layi storage load/store, @g global, @str te
text-helper align hata ditta. Atomic align lazmi
barkarar (E72), volatile/DMA/register/packed
align chhedeya nahi.
Behavior proof exact: storage/text fixture vich
nava IR = purana IR minus align, byte-for-byte;
atomic fixture IR bilkul barabar (6 align barkarar).
Storage IR 1,940 -> 1,868 B, text 3,192 -> 3,138 B,
small 366 B barabar; clang -O0/-O2 exit 42 saare.
Baseline IR ton align strip karke clang -O2 self-emit
output byte-identical; -O0 self-emit baseline vi
segfault karda hai (pre-existing), stripped vi ohi.
Measured: self-emit IR 863,302 -> 847,798 B
(-15,504, -1.80% source shrink samet). Kul hun
1,021,161 -> 847,798 B (-17.0%). Self-emit time
30 run interleaved median 21.3 -> 19.6 ms, min
17.5 -> 17.2 ms, noise wadda — speed dawa nahi.
Cargo lib 106 + bin 11 + 4 + 1 + 4 pass, native
22/22 (E80 no-align assert add, atomic align 8
assert barkarar).
Bootstrap byte-identical sha256
b28adc3604d57839aa1b1eb872b9242d9117d0411938dbd36800197d14a53510,
847,798 B IR, source 232,301 B, stage2 117,592 B.
Note: branch main ton pichhe hai, rebase E74 te
conflict; merge vele coordinator resolve kare.
Agla waste candidate: @str globals ~10% IR
(390 constant, dedup E76 baad vi), call/br/load
lines da pattern analysis.
Merge note (E80 baad): PR #201 main (proof-elim
#199, intent/bitwise) naal merge kita, conflict
resolve: E74-E80 + proof-elim/intent dono barkarar,
atomic raw form vich ਅੰਦਰਕਿਸਮ restore, usage-flag
sets te E73/atomic-raw native asserts restore.
Merged bootstrap byte-identical sha256
ef78ff8bec254a8af81443d7377dbe5ce9a6b669049b11db4e2561ce4d00eacf,
831,981 B IR, source 245,173 B, stage2 126,088 B;
cargo lib 106 + bin 11 + 4 + 1 + 4, native 22/22.

### E81. User generic function emitter parity (2026-12-12, N1)

Audit: generic ਬਣਤਰ/ਚੋਣ declarations, type-argument
inference, cross-module generic calls stage0 vich vi
deferred han; user generic functions (C11) stage0 vich
si par selfhost emitter exit 1 dinda si — genuine
parity gap. Emitter vich source-expansion pre-pass:
template ikatthe (ਜਨਤਕ sameet), har explicit
instantiation layi concrete ਨਾਂ__gN function template
di jagah, call site mangled, type parameter di jagah
type-argument text; nested generic (ਦੋਵਾਰ<T> andar
ਪਛਾਣ<T>) substitution closure, same type arguments
ikko instantiation, mangled-name collision bump.
Reject (stage0 barabar): wrong argument count, bare
generic call, ਤਰਕ > wali invalid instantiation,
duplicate template/function, generic ਰੁਕਾਵਟ/ਬਾਹਰੀ/
ਸਫਾਈ, qualified/dooje-module generic call. Cap:
template 64, parameter 8, instantiation 256, depth
64 — cap te explicit error, guess nahi. Template na
hove taan source nahi badalda.

Proof: generics.nirmal fixture stage1 emit exit 42,
clang -O2 run exit 42; multi-parameter + reuse +
collision fixture exit 42; 3 reject case exit 1.
Bootstrap byte-identical sha256 a834c674, IR
1,117,653 B, source 323,253 B, stage1 157,600 B,
stage2 161,360 B, self-emit 32/33 ms. Generics
fixture emit (9 run): stage1 min 1.6/med 3.43 ms,
stage0 emit-ir min 1.86/med 2.02 ms (chhota input,
process start dominant; jeet da dawa nahi). Fixture
IR stage1 2,303 B vs stage0 3,982 B.

E87 generic struct: bootstrap self-emit stage1 36 ms /
stage2 34 ms (single run, shared CPU), IR 984,556 B
byte-identical sha256 1cdc901e; stage1 166,040 B,
stage2 173,968 B. Monomorphized concrete struct, zero
runtime dispatch/boxing; jeet da dawa nahi.

E89 generic enum: bootstrap self-emit stage1 32 ms /
stage2 30 ms (single run, shared CPU), IR 983,782 B
byte-identical sha256 5c042b1d; source 340,035 B,
stage1 166,040 B, stage2 173,968 B. Monomorphized
concrete ਚੋਣ tagged union, zero runtime
dispatch/boxing; jeet da dawa nahi.
### E81. Selfhost string-global compaction (2026-12-12, C06)
@str waste measure (merged self-emit IR 831,981 B):
395 constant, line bytes 51,788 (6.22% IR, E76-E80
baad ~10% wala andaza purana si), raw content
10,226 B, avg 25.9, median 12, max 1,193, refs 818.
Overhead: har byte hex-escape (3 char/byte) extra
20,452 B, decl wrapper 21,110 B. Len <=8: 127
constant. Substring-of-longer 143 (line 11,239 B),
suffix 40, par blob/substring sharing refs nu
getelementptr bana dinda hai (~+55 B/ref x818),
net kharab — nahi kita. Chunya tareeka: printable
ASCII (32-126, quote/backslash chhad ke) literal
c"..." vich, baaki byte hex hi; naam @strN ton @sN.
private unnamed_addr constant barkarar (mutation/
merge safety ohi), length/NUL semantics ohi
(length {ptr,i32} vich hai, NUL hai hi nahi si).
Behavior proof exact: ikko input te nava IR =
purana IR da @str->@s + hex->literal transform,
byte-for-byte, self-source ate fixture dono.
Fixture (13+29=42, escape 7, ਪੰਜਾਬੀ 6, duplicate,
empty): IR 3,593 -> 3,479 B (-3.17%), 5 global,
clang -O0/-O2 exit 42, stage0 vi 42.
Measured: ikko-input self-emit IR 833,824 ->
815,326 B (-18,498, -2.22%); merged baseline ton
831,981 -> 815,326 B (-2.00%, source +377 B helper
samet). Kul hun 1,021,161 -> 815,326 B (-20.2%).
Self-emit time 30 run interleaved median
18.55 -> 18.40 ms, min 17.88 -> 17.51 ms, noise
vich barabar — speed dawa nahi.
Cargo lib 106 + bin 11 + 4 + 1 + 4 pass, native
22/22 (E81 literal @s assert add).
Bootstrap byte-identical sha256
d909ef1dda9fc2d8056a7f4c17497aa8af72a04b5aac66f87af2458a771f5232,
815,326 B IR, source 245,550 B, stage2 126,120 B.
Agla waste candidate: call lines 18.0%, br 15.7%,
load 13.6% (E77 analysis) — redundant load/store
alloca pattern ja icmp/br fusion emitter level te.

### E82. Selfhost GEP compaction (2026-12-12, C06)
icmp/br measure pehlan: 2,010 icmp/fcmp vicho 1,345
sirf ik br condition layi, 338 phi (short-circuit),
83 store, 47 ret — materialization waste hai hi nahi,
emitter pehlan hi direct br karda hai, fusion slice
nahi banya. Redundant load (ikko alloca, same block,
vachkar store/call nahi) sirf 12, 332 B — oh vi slice
nahi banya. Asal waste GEP si: 1,122 line, 78,246 B
(9.6% IR), jina vicho 1,116 storage array form
`getelementptr inbounds [N x T], ptr @g, i32 0, i32 idx`.
Index-check (ਸੂਚਕਜਾਂਚ) GEP ton pehlan hi trap karda
hai, inbounds redundant si; hun
`getelementptr T, ptr @g, i32 idx` (3 site: atomic
raw, storage load, storage store) ate i8 helper/
index GEP ton inbounds hataya (10 jagah). inbounds
hatan naal LLVM assumption kamzor hunda hai, safe
direction; offset/semantics ohi.
Behavior proof exact: ikko input te nava IR = purana
IR da GEP transform, non-@s line byte-for-byte barabar.
Fixture storage: IR 1,817 -> 1,729 B (-4.84%),
clang -O0/-O2 exit 42, stage0 vi 42, OOB trap
exit 132 dono barabar.
Measured: ikko-input self-emit IR 814,174 ->
788,301 B (-25,873, -3.18%); E81 baseline ton
815,326 -> 788,301 B (-3.31%, source -447 B samet).
Kul hun 1,021,161 -> 788,301 B (-22.8%).
Self-emit time 30 run interleaved median
18.14 -> 18.05 ms, min 17.54 -> 17.62 ms, noise
vich barabar — speed dawa nahi.
Cargo lib 106 + bin 11 + 4 + 1 + 4 pass, native
22/22 (E82 no-inbounds assert add).
Bootstrap byte-identical sha256
b294ce2a95999e28f3b084c2b0bdfee81de23807e5702ef271f42de538e2a517,
788,301 B IR, source 245,103 B, stage2 126,120 B.
Agla waste candidate: call 16.5%, br 15.3%, load
15.2% (E82 analysis) — load alloca pattern ja
extractvalue {i32,i1} pair (1,192 line, 54,834 B).

### E83. Selfhost named-type compaction (2026-12-12, C06)
extractvalue pair measure pehlan: checked-arith site
576 self-emit vich, saare i32 signed (sadd 381, ssub
102, smul 93), har site dono extract (result + overflow
flag) hamesha use hunde ne — ikko extract wala farak
hai hi nahi. Proof-elim (#199) baad vi 576 bache ne;
overflow check hatana C16 da hai, chhedeya nahi.
Asal farak type spelling si: { i32, i1 } 1,728 vaar
(call + 2 extract har site), { ptr, i32 } text type
1,976 vaar. Hun named type %o = { i32, i1 } ate
%x = { ptr, i32 }, def module shuru vich bina shart
(35 B; use ton pehlan lazmi hai, conditional flag
fragile si — text bina string/keyword vi aa sakda hai).
Hor widths (i8/i16/i64) pair literal hi rehnde ne.
Sach cost: chhota fixture 366 -> 399 B (+33, defs),
ik-site overflow fixture 751 -> 757 B; 2+ site ja
text use ton net bachat shuru hundi hai.
Behavior proof exact: ikko input te nava IR = purana
IR + 2 def line, baaki { i32, i1 } -> %o ate
{ ptr, i32 } -> %x transform, @s line barabar,
byte-for-byte 0 diff.
Fixture text+checked: IR 1,569 -> 1,515 B (-3.44%),
clang -O0/-O2 exit 42, stage0 vi 42; overflow trap
exit 132 dono barabar; i64 pair literal barkarar,
exit 42 barabar.
Measured: ikko-input self-emit IR 788,301 ->
753,432 B (-34,869, -4.42%); nava source self-emit
753,649 B (-4.40%). Kul hun 1,021,161 -> 753,649 B
(-26.2%). Self-emit time 30 run interleaved median
17.96 -> 18.13 ms, min 17.59 -> 17.67 ms, noise
vich barabar — speed dawa nahi.
Cargo lib 106 + bin 11 + 4 + 1 + 4 pass, native
22/22 (E83 named-type assert add).
Bootstrap byte-identical sha256
d17ae3e97af8f93b150bcdb58455fbc32c0b08cb387c6a1c6351d46c4963649d,
753,649 B IR, source 245,245 B, stage2 126,144 B.
Agla waste candidate: br 16.6%, load 16.3%, call
14.1%, icmp/fcmp 9.4%, gep 7.6% (E83 analysis) —
load alloca pattern ja br label naam.

### E84. Selfhost space/helper-naam compaction (2026-12-12, C06)
Call/function naam measure pehlan: user function
pehlan hi @fN ne (1,530 ref), internal @text_*
helper sirf 13 ref / 141 B, runtime @nirmal_*
678 ref / 8,847 B (@nirmal_write 651 vaar),
intrinsic @llvm.* 644 ref / 16,807 B. Alias
tareeka clang naal test kita: alias declaration
(intrinsic/runtime) te invalid hai, "Alias must
point to a definition" — oh raah band hai.
Public/ਬਾਹਰੀ symbol naam chhedeya nahi; sirf
private @text_chars/slice/find/starts/ends hun
@h0-@h4 ne (user naam @fN/@pub naal takraav
nahi). Br label vi base36 pehlan hi hai, label
keyword lazmi hai — oh slice nahi banya.
Asal waste spaces si: " = " 15,741 vaar ate
", " 23,501 vaar (string constant bahar).
Hun dono compact ne, sirf emitter de IR string
literal badle, source code nahi.
Behavior proof exact: ikko input (purana source)
te nava IR = purana IR da space/helper transform,
byte-for-byte 0 diff (@s content barabar).
Fixture text: IR 2,994 -> 2,743 B (-8.38%),
clang -O0/-O2 exit 42, stage0 vi 42.
Measured: ikko-input self-emit IR 753,649 ->
698,642 B (-55,007, -7.30%); nava source self-emit
697,946 B. Kul hun 1,021,161 -> 697,946 B
(-31.7%). Self-emit time 30 run interleaved median
20.24 -> 18.38 ms, min 17.72 -> 17.68 ms, noise
wadda — speed dawa nahi.
Bootstrap byte-identical sha256
94f977b9b09609a3a4f85b77471b8c85f0f35f06a2423d80bdc860b7f38ec9db,
697,946 B IR, source 244,330 B, stage2 122,048 B.
Agla waste candidate: br/load/call line bache
pattern, define/declare signature spelling.

### E85. Selfhost digit-table number printing (2026-12-12, C06)
Compile-time scaling profile pehlan: synthetic
duplicate-function source N=100/200/400/800
(src 54,353/108,864/217,885/435,938 B, IR
398,081/803,198/1,613,597/3,327,843 B), 30-run
min 5.95/11.64/22.77/50.12 ms — ratio 1.96/1.96/
2.20, lagbhag linear, 800 te halka superlinear
(function table/bucket cap 1024 nede). Quadratic
string-jod hai hi nahi: output pehlan hi host
64 KiB buffer vich janda hai (E68).
Hotspot gprof naal labhya: nirmal_write 375,943
call ik self-emit vich, avg 2.2 B/call — har
digit ik ਲਿਖੋ call si (ਅੰਕਛਾਪੋ branch-chain),
temp/constant number digit-by-digit chhapde san.
E85: ਸੰਖਿਆਛਾਪੋ hun 2-digit decimal table slice
naal 1-2 call/number (5-digit recursion + padded
pair), ਨਾਮਸੰਖਿਆਛਾਪੋ 2-char base36 table slice
naal (1296 ton upar recursion + pair), ਅੰਕਛਾਪੋ/
ਨਾਮਅੰਕਛਾਪੋ ik slice call. Table literal dedup
(E76) karke ikko global bandi hai. Cost sach:
source 275,992 -> 282,022 B (+6,030 table),
self-emit IR 812,738 -> 814,402 B (+0.20%).
Behavior proof exact: ikko input (purana emitter
source) te nava IR purane IR naal byte-identical,
812,738 B dono. Fixture waddi constants
12345/6789/345/67/-890 saare IR vich, clang -O2
exit 42.
Measured: nirmal_write call 375,943 -> 313,537
(-16.6%). Self-emit ikko input 60-run interleaved
median 27.58 -> 25.61 ms (-7.1%), p25 24.69 ->
22.93 ms, min 23.97 -> 22.25 ms. Synthetic 800
min 49.52 -> 44.96 ms (-9.2%), median noise
wadda (dooje worker CPU), is ton wadda dawa nahi.
Bootstrap byte-identical sha256
0b9d357c309e1626437e2ea839d86e371bb787f16e9b45d7b0eb794f1aa28378,
814,402 B IR, source 282,022 B, stage2 143,600 B.
Agla candidate: bache 313k tiny ਲਿਖੋ call —
piece-wise line emission; buffer flush layi
ਲਿਖਤ construction hai hi nahi, oh language
hissa hai, C06 nahi.

### E86. Selfhost prefix-name write-call compaction (2026-12-12, C06)
Bache write call measure pehlan (instrumented host,
self-emit ikko input): kul 315,806 call, 814,402 B,
avg 2.58 B/call; 1 B wale 117,307, 2 B wale
129,368 (dono 78.1%), 3-4 B 24,583, 5-8 B 32,760,
9-16 B 9,844, 17+ B 1,944. Sab ton wadda caller
ਨਾਮਅੰਕਛਾਪੋ 50,050 ik-byte call — har wadda naam
"%t" + leading digit + pair = 3 call si (%t ref
34,506, %v 6,045, %L 9,648, label-def 6,097;
3-char base36 naam dominant).
E86: ਉਪਸਰਗਨਾਮਛਾਪੋ prefix + leading digit ikko
table slice call vich ("%t0%t1...%tz" aadi, %t/%v/%L
stride 3, L stride 2), pair ਨਾਮਜੋੜਾਛਾਪੋ helper naal
(base36 pair table source vich ikko vaar, pehlan
do vaar si). Negative/46656+ purana raah barkarar.
Behavior proof exact: ikko input (purana emitter
source) te nava IR purane IR naal byte-identical,
814,402 B dono. Fixture 1400-statement program
(temp counter 1296 paar) clang -O2 exit 42.
Measured: write call 315,806 -> 265,583 (-15.9%,
-50,223); 1-2 B call 246,675 -> 151,066. Time
60-run interleaved ikko input: median noise wadda
(dooje worker CPU, purana median 33.23 ms
contaminated), p25 23.26 -> 22.89 ms, p10 22.87 ->
22.58 ms, min 22.56 -> 22.30 ms — is ton wadda
speed dawa nahi. Cost sach: source 282,022 ->
280,767 B (-1,255, pair table dedup), self-emit IR
814,402 -> 817,863 B (+0.42%, helper/table code).
Bootstrap byte-identical sha256
a1f235f3090f754046cc76db1da01adaa7e4c6a9f672399ba6d52946875f158e,
817,863 B IR, source 280,767 B, stage2 147,752 B.
Cargo lib 106 + bin 11 + 4 + 1 + native 22/22 + 4
pass. Agla candidate: bache 265k call vich ","/"\n"/
" " literal piece (adjacent literal pair 0 ne,
literal->temp-print pattern sab ton aam hai).

### E87. Selfhost type+space write-call compaction (2026-12-12, C06)
Bache 1-2 B write call caller measure pehlan
(instrumented host, self-emit): kul 266,831 call,
1 B 62,705 ("\\n" 19,058, " " 10,616, "," 4,613),
2 B 89,189 (":\\n" 6,111, ")\\n" 2,937, "%t" 2,436).
Transition measure: sab ton wadda pattern
ਕਿਸਮਨਾਂਛਾਪੋ + ਲਿਖੋ(" ") si — "i32"+" " ikalla
6,822 vaar, "%o"+" " 1,424, "%x"+" " 821,
"i1"+" " 765; type+space kul 8,440 call.
E87: ਕਿਸਮਥਾਂਛਾਪੋ type + space ikko literal call
vich (aam k layi "i32 "/"i64 "/"double "/"ptr "
aadi), struct/enum fallback purana 2-call raah.
53 site badle.
Behavior proof exact: ikko input (purana emitter
source) te nava IR purane IR naal byte-identical,
817,863 B dono. Fixture widths/float clang -O2
exit 42.
Measured: write call 266,831 -> 258,391 (-3.16%,
-8,440); space call 10,616 -> 2,176. Time ikko
input 60-run interleaved median 23.83 -> 23.10 ms
(-3.1%), p25 22.73 -> 22.45, min 22.19 -> 21.85.
Peak RSS self-emit dono 8,600 KiB barabar. Cost
sach: source 280,767 -> 280,391 B (-376),
self-emit IR 817,863 -> 819,115 B (+0.15%,
helper code).
Bootstrap byte-identical sha256
9cebb6b8ded2ec8f0fc6cbcfe295af5e35ddace0ab9879ddcfdd537a5db736f3,
819,115 B IR, source 280,391 B, stage2 147,784 B.
Agla candidate: "\\n" ikalla 19,058 call (number/
temp suffix pattern), "," 4,613; emitter peak RSS
8,600 KiB baseline.

### E88. Selfhost type-suffix write-call fusion (2026-12-12, C06)
Transition measure pehlan (instrumented host, self-emit
purana source): kul 259,026 write call; "\\n" ikalla
19,135 (prev base36 pair 13,851, number 5,234),
"," 4,628 (prev pair 4,107), ":\\n" 6,156,
")\\n" 2,901. Adjacent literal pair sab ton wadda
"=load "+"i32" ate "i32"+",ptr " dono 4,169 vaar.
Suffix-table experiment reject: pair+suffix tables
naal write call 259,026 -> 233,150 (-10.0%) par
time batch-median +2.4..3.3% slow, self-emit IR
+4.65% — slice/branch cost write-call bachat ton
wadda, ship nahi kita. Number-newline ikalla vi
+2.1..3.4% slow si. RSS/memory experiment vi
reject: ਸਰੋਤਬਾਈਟਾਂ 3-byte/i32 pack BSS 7,375,456 ->
4,579,248 B (-2.80 MB) par division-per-byte time
+49.5% slow; [ਕੁਦਰਤੀ੮;N] storage stage0 parser
reject karda hai (ਪੂਰਨ੩੨ elements lazmi).
E88 ship: ਕਿਸਮਪੀਟੀਆਰਛਾਪੋ type+",ptr " (8 site),
ਕਿਸਮਨਵੀਂਛਾਪੋ type+"\\n" (6 site), ਲੋਡਕਿਸਮਛਾਪੋ
"=load "+type+",ptr " (6 site), struct/enum
fallback purana raah. Behavior proof exact: ikko
input (purana emitter source) te nava IR purane IR
naal byte-identical, 819,115 B dono. Fixture struct
fallback + i64 load clang -O2 exit 42.
Measured: write call 259,026 -> 249,221 (-3.79%,
-9,805). Time ikko input 60-run interleaved median
23.47 -> 23.22 ms (-1.0%), p25 22.29 -> 22.50,
min 21.96 -> 21.86 — noise vich, wadda speed dawa
nahi. Peak RSS 11,544 -> 11,488 KiB barabar, BSS
barabar 7,375,456 B. Cost sach: source 280,391 ->
283,319 B (+2,928, pre-generic-merge base te),
self-emit IR 819,115 -> 829,064 B (+1.21%).
Bootstrap (current main base) byte-identical
sha256 6918759cf6eea4d3d357b128e5550b076136fc87a834b21f5f56eae368e95007,
960,138 B IR, source 329,732 B, stage2 165,688 B.
Agla candidate: "\\n" prev pair 13,851 hale hai par
suffix-table raah measured slow hai; host-side
buffering ja slice-cost ghat hon te dobara vekho.

### E89. Selfhost br-pattern write-call fusion (2026-12-12, C06)
Transition measure pehlan (instrumented host, self-emit
current source): kul 290,593 write call, 960,138 B IR.
Store pattern: "\nstore " 1,493 ("i32 " agge 1,223),
"store " 549. Icmp pattern: "=icmp eq " 873, slt 404,
sge 217, ne 163, type agge kul ~1,755. Br pattern sab
ton wadda: ",label " 7,390, "br i1 " 3,695, "br label "
2,812 — kul 13,897 transition.
E89 ship: ਸ਼ਾਖਾਲੇਬਲਛਾਪੋ "br label %L" table stride 12,
ਕੌਮਾਲੇਬਲਛਾਪੋ ",label %L" stride 10 (12 site),
ਸ਼ਰਤਸ਼ਾਖਾਛਾਪੋ "br i1 %t" stride 9 (5 site), E86
ਉਪਸਰਗਨਾਮਛਾਪੋ table-slice raah, negative/entry fallback
purana. Behavior proof exact: ikko input (purana
emitter source) te nava IR purane IR naal byte-identical,
960,138 B dono. Fixture ਜੇ/ਜਦਤੱਕ/&&/|| clang -O2 exit 42,
stage0 vi 42.
Measured: write call 290,593 -> 276,696 (-4.78%,
-13,897, ginati prediction barabar). Time ikko input
60-run interleaved CPU median 28.60 -> 28.86 ate dobara
28.13 -> 28.17 ms, p25/min barabar — noise vich, wadda
speed dawa nahi, slow vi nahi (wall median CPU load
4.7 karke contaminated si). Peak RSS 9,080-9,164 KiB
dono barabar. Cost sach: source 329,732 -> 331,432 B
(+1,700 table), self-emit IR 960,138 -> 962,449 B
(+0.24%).
Bootstrap byte-identical sha256
c020ae739ad607aab6f6376d21fbdc2b76f5c87747f0926b5528bdc25e71574f,
962,449 B IR, source 331,432 B, stage2 169,864 B.
Agla candidate: store "\nstore "+type 1,708 transition,
icmp predicate+type ~1,755 — dono br ton chhote, ikko
slice vich literal helper naal.

### E90. Selfhost store+icmp/fcmp write-call fusion (2026-12-12, C06)
Candidate E89 ton: store "\nstore "+type 1,708 ate icmp
predicate+type ~1,755 transition. Ship: ਸਟੋਰਕਿਸਮਛਾਪੋ
"\nstore i32 "/"store i32 " (ਨਵੀਂ flag, 7 site, struct/enum
fallback purana) ate ਤੁਲਨਾਕਿਸਮਛਾਪੋ "=icmp sge i32 "/
"=fcmp oeq double " ikko literal call (i32/i1/float/double
fused, baaki type fallback purani predicate chon bilkul
ohi). Behavior proof exact: ikko input (purana emitter
source) te nava IR purane IR naal byte-identical,
962,449 B dono. Fixture plain store + NaN fcmp ordered
(oeq/olt/oge false) + unsigned ult/ugt + signed sge/sle
clang -O2 exit 42, stage0 vi 42.
Measured (instrumented host, ikko input): write call
278,204 -> 274,421 (-1.36%, -3,783; prediction store
~2,042 + icmp ~1,755 = ~3,797 nede, farak fallback
struct store). Time ikko input 60-run interleaved CPU
median 28.78 -> 28.64 ms (-0.49%) ate dobara 28.63 ->
28.33 ms (-1.05%), p25/min barabar ja behtar; wall
median contaminated (p25/min barabar), wadda speed dawa
nahi, slow nahi. Peak RSS 9,080 KiB dono barabar. Cost
sach: source 331,432 -> 336,770 B (+5,338 helper),
self-emit IR 962,449 -> 976,520 B (+1.46%).
Bootstrap byte-identical sha256
741f900e0799c22ea921e16f35f81377e428166984d22eebd6aa6c5817f169f0,
976,520 B IR, source 336,770 B, stage2 174,024 B.
Agla candidate: bache 1-2 B write call da caller measure
dobara (","/number suffix pattern), ja emitter peak RSS
9,080 KiB vicho wadda hissa.

### E91. Differential check + bool materialization (2026-12-12, C06)
Parity dobara check current main (0c2cf52) naal: volatile/
prefetch/partition/register/alloc-quota hale main vich nahi
(emitter vich 0 occurrence har ik), dooje worker kol hi ne,
list badli nahi.
Nava script compiler/selfhost/differential.py: stage0 vs
selfhost emitter, manifest ਮੁੱਖ rows + error rows +
benchmarks, exit code + stdout compare. Pehla run: cases 36,
match 21, both-reject 4, mismatch 11. Us vicho 10 known gap
(alloc/register/partition/quota/hardware/sync volatile-alloc
other worker, float char type/literal E64 other worker,
reborrow C05, immutable C04 emitter-accept, mixed-digits
C01 emitter-accept) ate 1 asal C06 bug: functions.nirmal.
Bug: comparison/&&/|| sirf condition context vich si, value
context (decl/return/assignment/call-arg) vich reject hunda
si, bool-returning function condition vich vi fail si kyunki
usda body comparison return karda si. Fix: ਤੁਲਨਾ bina
comparison plain value wapas karda hai, value site ਸ਼ਰਤ
chalande ne, condition/&&/||/! site ਤਰਕ type check karde
ne (int condition hun vi reject). Fixture functions.nirmal
emitter exit 42 stage0 barabar; bool decl/&&/call fixture
clang -O2 exit 42, int condition exit 1.
Dobaara differential: cases 36, skipped entry rows 28,
match 22, both-reject 4, known-gap 10, mismatch 0.
Bootstrap byte-identical sha256
44e3fb262457387460d8175a8b9c7fe672f1a0e2f0abaea9b0842934f6b92ad5,
978,235 B IR, source 337,320 B, stage2 174,024 B.
Cargo lib 106 + bin 11 + 4 + 1 + native 22/22 + 4 pass.
Agla candidate: known-gap vicho jo pehlan merge hove usdi
parity verify, ja differential vich non-ਮੁੱਖ entry support
(emitter entry select) taan 28 skipped rows vi cover hon.

### E92. Entry-select + differential full coverage (2026-12-12, C06)
28 skipped rows da karan: emitter sirf ਮੁੱਖ entry support
karda si, stage0 --entry NAME support karda hai. Emitter
vich --entry NAME add kita: chunya function @nirmal_entry
+ root banda hai, ਮੁੱਖ aam function rehnda hai, unknown/
duplicate/galat-signature entry exit 1, bina --entry purana
behavior barabar. Fixture ਪਰਖ entry exit 42, unknown exit 1.
Differential hun saariyaan manifest rows: cases 36 -> 64,
match 22 -> 48, both-reject 4, known-gap 10 -> 12 (float
entry rows), mismatch 0, skipped 0.
Coverage naal 2 asal C06 bug labhe + fix: (1) parenthesized
shift (1 << 5) != 32 condition samajh ke reject hunda si —
paren scan hun pichla byte vekhda hai, << / >> comparison
nahi; (2) negate -(MIN) plain sub wrap karda si, hun
checked sub trap (stage0 barabar, SIGILL dono).
Bootstrap byte-identical sha256
84ce87298e373b1205fcfee32b6c9b86bbae17029871a46c1b22f5d6e462ffb7
(main merge baad), IR 1,025,492 B, source 354,900 B,
stage2 178,384 B.
Cargo lib 106 + bin 11 + 4 + 1 + native 22/22 + 4 pass.

### E93. Differential all-files + ਪੜ੍ਹੋ + storage shadow (2026-12-12, C06)
examples/ folder hai hi nahi. Manifest ton bahar uncovered
si: 7 fixture (drop/module-main/module-math/separate-main/
sparse-tile/storage/text) + kernel 11 + selfhost 3 +
compiler/selfhost 9 = 30 file. Differential hun saare
chalanda hai; dono-reject mismatch nahi (library/module/
opt-in), ikko build kare taan mismatch. Naal do script bug
fix: emitter IR host_io.c naal link (bootstrap.sh barabar;
bina isde driver/bootstrap/intent/emitter nakli
stage0-only lagde san) ate stdin ik line (ਪੜ੍ਹੋ program).
Coverage naal 2 asal C06 bug labhe + fix:
(1) ਪੜ੍ਹੋ() builtin emitter vich hai hi nahi si, parity doc
galat yes kehnda si — kernel/greet.nirmal reject hunda si.
Hun nirmal_read out-slot, stage0 Builtin::Read barabar,
galat arity exit 1, user-declared ਪੜ੍ਹੋ jeetda hai. Greet
dono raah ikko output: ਸਤਿ ਸ੍ਰੀ ਅਕਾਲ, ਮਨਜਿੰਦਰ!
(2) ਸਥਿਤੀ storage naam C-layout offset builtin naal
takraunda si — compiler/selfhost/lexer.nirmal reject
hunda si. ਆਕਾਰ/ਮਾਪ/ਸਥਿਤੀ/ਥਾਂ hun sirf '(' agge hon te
ate local/storage shadow na hon te builtin ne (stage0
parser barabar).
Differential pehlan-baad: cases 64 -> 94, match 48 -> 67,
both-reject 4 -> 15, known-gap 12, mismatch 0, skipped 0.
Bootstrap byte-identical sha256
83126497cd975af2db2d84da656f215cdedb0f941e0d163660bf943722721120,
IR 1,028,485 B, source 356,935 B, stage2 178,416 B.
Cargo lib 107 + bin 11 + 4 + 1 + native 22/22 + 4 pass.

### E94. Differential argv/stdin synthetic (2026-12-12, C06)
differential.py vich synthetic argv/stdin case add:
ਦਲੀਲਗਿਣਤੀ/ਦਲੀਲ program 0/1/3 arg, khaali arg, Punjabi
arg, 5000-char arg, space/--entry arg; ਪੜ੍ਹੋ program ik
line, khaali stdin, bina newline, 5000-char line, Punjabi
line, do line (pehli hi padhi jandi hai). Dono raah
exit code + stdout compare; ਦਲੀਲ(0) compare nahi (binary
path alag hai). Saare 13 synthetic match, koi C06 bug nahi
labhya — argv/stdin parity pehlan hi sahi si, hun script
har vaar verify karda hai.
Differential pehlan-baad: cases 94 -> 107, match 67 -> 80,
both-reject 15, known-gap 12, mismatch 0, skipped 0.
Main merge (generic enum/struct) baad bootstrap
byte-identical sha256
e7267eaeda34203f485199e3a4b32c279266f4b4a119db7a36b9ee300e9369bd,
IR 1,027,710 B, source 356,812 B, stage2 178,416 B.
Cargo lib 108 + bin 11 + 4 + 1 + native 22/22 + 4 pass.

### E95. Differential error synthetic + immutable assign (2026-12-12, C06)
differential.py vich synthetic error case add: unknown
var/function, type mismatch (decl/return/assign), arity
ghat/vadh, duplicate decl/function, int condition,
overflow literal/i8, missing return, stray break, borrow
conflict/shared-mut, syntax, div-type, call-nonfn, index
OOB const, bad entry — kul 24 case, dono raah reject exit
code compare (message C15 da hai, compare nahi).
Pehla run ikko mismatch si: assign-immutable emitter
accept karda si (known-gap C04). Fix emitter vich:
ਸਥਾਨਕਬਦਲਯੋਗ per-local flag (ਰੱਖ=0, ਬਦਲ=1, param=0,
match binding=0), plain assign ate struct field assign
immutable te reject exit 1 stage0 barabar; ਬਦਲ assign
accept barkarar, fixture clang exit 42. Immutable
known-gap khatam.
Differential pehlan-baad: cases 107 -> 131, match 80,
both-reject 15 -> 40 (24 synthetic + immutable fixture),
known-gap 12 -> 11, mismatch 0, skipped 0.
Bootstrap byte-identical sha256
b8979f74e72000e0baf9befa184b15e9f6d70a879f6b6068cbb5c65226a2a56f,
IR 1,029,343 B, source 357,361 B, stage2 178,448 B.
Cargo lib 108 + bin 11 + 4 + 1 + native 22/22 + 4 pass.

### E96. Differential runtime trap synthetic (2026-12-12, C06)
differential.py vich synthetic runtime trap case add:
div/mod zero, INT_MIN/-1 div/mod, negate INT_MIN,
overflow add/sub/mul, array OOB read/write/negative
(global storage), shift wide/negative, stdout-before-trap
— kul 14 case. Runtime value ਦਲੀਲਗਿਣਤੀ() ton aanda hai
taan const-fold/reject na hove; exit code/signal + stdout
compare, timeout 10s har case. Null/raw pointer case
nahi paya: ਅਸੁਰੱਖਿਅਤ crash signal platform te nirbhar
hai, safe test nahi banda.
Saare 14 trap dono raah ikko signal/exit + stdout naal
match, koi C06 bug nahi labhya — trap parity pehlan hi
sahi si, hun script har vaar verify karda hai.
Differential pehlan-baad: cases 131 -> 145, match
80 -> 94, both-reject 40, known-gap 11, mismatch 0,
skipped 0.
Bootstrap byte-identical sha256
b8979f74e72000e0baf9befa184b15e9f6d70a879f6b6068cbb5c65226a2a56f,
IR 1,029,343 B, source 357,361 B, stage2 178,448 B
(emitter nahi badlya, sirf script + docs).
Cargo lib 108 + bin 11 + 4 + 1 + native 22/22 + 4 pass.
- Type-argument inference E90 (N1): bare generic call/struct/enum construction stage0 + emitter, exact-typed value (ਤਰਕ/ਲਿਖਤ/ਅੱਖਰ literal, ordinary construction) direct parameter position ton infer, ambiguity/conflict/underdetermined/wrapper reject dono stage, nested bare template andar closure, bootstrap byte-identical sha256 90b1d56e, IR 1,069,381 B, source 368,376 B, stage1 178,976 B, stage2 186,960 B, self-emit 34/33 ms. Conformance 126/4/4 of 134 (v0.5-24).

### E97. Differential float edge synthetic (2026-12-12, C06)
differential.py vich synthetic float edge case add:
NaN, +/-inf, -0.0, subnormal f32/f64, f32 narrowing/
f64 widening, rounding (0.1+0.2, 2^53), checked
conversion trunc/overflow, ਫਮਾ exact (fused -1 vs
unfused 0), min/max NaN propagate, literal parse
(max/min-normal) — kul 12 match case; print-format
1 case dono-reject (float print builtin hai hi nahi,
ਲਿਖੋ sirf text, host runtime da karan).
Pehla run 3 asal C06 bug labhe: (1) float != fcmp one
si, NaN te false; hun une stage0 barabar. (2) -0.0
literal fadd 0 base naal sign gumda si; hun -0.0 base
(-0 + -0 = -0, -0 + 0.0 = +0). (3) underflow literal
(f32 1.0e-46, f64 1.0e-330) clang IR reject karda si;
hun ਦਸ਼ਮਲਵਸਿਫ਼ਰ threshold (f32 2^-150, f64 2^-1075)
digit-compare naal signed zero chhapda hai.
Differential pehlan-baad: cases 145 -> 158, match
94 -> 106, both-reject 40 -> 41, known-gap 11,
mismatch 0, skipped 0.
Bootstrap byte-identical sha256
e9de335a14d89c48f11d0d373eb35e9cecc7bd5026441a633f13c450f6eb160b,
IR 1,133,622 B, source 391,353 B, stage2 191,464 B
(main merge baad measure).
Cargo lib 109 + bin 11 + 4 + 1 + native 22/22 + 4 pass.

### E98. Differential string/unicode edge synthetic (2026-12-12, C06)
differential.py vich synthetic string/unicode case add:
khaali, combining/nukta (decomposed vs precomposed),
emoji surrogate-pair, escape, slice mid-codepoint/OOB,
find overlap/Punjabi, starts/ends, text comparison
saare op + var, 5000-char lambi — 12 match case;
invalid escape (u/0/q/x wale, surrogate, too-big),
control/NUL literal, concat 9 case dono-reject;
char literal known-gap (E64 other worker).
Pehla run 2 asal C06 bug labhe: (1) text comparison
==/!=/</<=/>/>= emitter reject karda si; hun @h5
lexicographic byte compare (stage0 C12 barabar) +
icmp 0. (2) invalid escape literal byte ban janda si
(u-escape = u akhar); hun pre-scan sirf backslash,
quote, n, r, t escape dinda hai, control/NUL literal
vi reject, stage0 lexer barabar. Note: comment vich
quote paan naal ik scan fasda si, comment saaf kita.
Differential pehlan-baad: cases 158 -> 180, match
106 -> 118, both-reject 41 -> 50, known-gap 11 -> 12,
mismatch 0, skipped 0.
Bootstrap byte-identical sha256
38cc542079b3aaa3e21e4ab6e3bc7fe16f39b9652a32c833e9544e16269128a2,
IR 1,138,398 B, source 394,282 B, stage2 195,592 B.
Cargo lib 109 + bin 11 + 4 + 1 + native 22/22 + 4 pass.

### E99. Differential integer width edge synthetic (2026-12-12, C06)
differential.py vich synthetic int width case add:
min/max literal har width (ਪੂਰਨ੮/੧੬/੩੨/੬੪, ਕੁਦਰਤੀ੮/੧੬/
੩੨/੬੪, ਪੂਰਨਆਕਾਰ/ਕੁਦਰਤੀਆਕਾਰ), hex/binary, shift
boundary (i8 <<7 = -128, u64 <<63), division sign,
signed/unsigned compare, checked conversion widen/
narrow-ok/narrow-trap/sign-trap, runtime overflow trap
i8/u8/i64/u64 + underflow u8 + mul i16, minmax width —
17 match case; literal out-of-range (i8/u8-neg/i32/u64/
hex), invalid/empty/upper-prefix base, mixed-width add
10 case dono-reject.
Pehla run asal C06 bug labhya: 0x/0b literal emitter
vich hai hi nahi si (stage0 lowercase 0x/0b dinda hai,
0X/0B reject). Hun ਸ਼ਾਬਦਿਕ 0x/0b parse karda hai,
decimal digit array (ਬੇਸਅੰਕ little-endian) naal
range-check har width + emission, u64 max hex samet,
float context vich vi; invalid digit/empty reject
stage0 barabar.
Differential pehlan-baad: cases 180 -> 207, match
118 -> 135, both-reject 50 -> 60, known-gap 12,
mismatch 0, skipped 0.
Bootstrap byte-identical sha256
73e30262e73b0d3e4adf29de4af8c65c03b30f101521304085bb7f96659cc730,
IR 1,164,768 B, source 400,998 B, stage2 195,648 B.
Cargo lib 109 + bin 11 + 4 + 1 + native 22/22 + 4 pass.

### E100. Differential struct/enum/match edge synthetic (2026-12-12, C06)
differential.py vich synthetic struct/enum/match case add:
field order, copy/mutation, param/return, generic
struct/enum, field/payload scalar type (i64/float/bool),
nested match, unit enum — 15 match case; nested/empty
struct, mixed/struct payload, enum-in-struct, wildcard/
guard, struct/enum compare, missing/unknown/dup field,
nonexhaustive/dup arm, unknown variant, payload type/
arity, unit payload, immutable field, text/ptr field,
recursive struct, nested same-var binding — 24 case
dono-reject. Design C09 da hai, emitter behavior hi
stage0 barabar kita.
Pehla run 4 asal C06 bug labhe: (1) nested ਮਿਲਾਨ reject
hunda si — bahar wale match di seen-arm halat (ਖੇਤਰਵੇਖੇ)
andar wala match saaf kar dinda si, dooji arm duplicate
lagdi si; hun arm block aale-duaale stack te save/restore.
(2) struct/enum comparison invalid IR chhapda si (clang
fail), stage0 reject karda hai; hun emitter vi reject.
(3) struct field ਲਿਖਤ/ਚੋਣ/ਬਣਤਰ/pointer accept hunda si,
recursive struct construction segfault karda si; hun field
sirf scalar, stage0 barabar. (4) nested match ikko binding
naam shadow ban janda si (galat value); hun duplicate
binding reject.
Differential pehlan-baad: cases 207 -> 246, match
135 -> 150, both-reject 60 -> 84, known-gap 12,
mismatch 0, skipped 0.
Bootstrap byte-identical sha256
15e73b1b5ae18a38c402d8b38838fb86f8ffb5d90bad3c1169a7ddf5d4bb08fe,
IR 1,168,751 B, source 403,286 B, stage2 195,712 B.
Cargo lib 109 + bin 11 + 4 + 1 + native 22/22 + 4 pass.

### E101. Differential array/storage edge synthetic (2026-12-12, C06)
differential.py vich synthetic array/storage case add:
storage basic, zero-init, wadda (10000), OOB const/
negative read/write trap, index side-effect order,
store order, loop sum, length text — 10 match case;
nested/empty/init storage, local array (bina-type/
type-naal), length storage, array param, bina-ਅਸੁਰੱਖਿਅਤ,
immutable storage, index float/text/bool/i64, whole
assign/compare, dup storage, local/param/binding
storage shadow, compound assign — 20 case dono-reject.
Non-i32 element (i64/u8/float/bool/text) 5 case
known-gap: typed storage emitter agge hai (E57
documented, native test hai), stage0 parser sirf
ਪੂਰਨ੩੨ dinda hai — pehlan main isnu bug samajh ke
reject kita si, native test fail hoya, wapas leya.
Local array language vich hai hi nahi, storage hi
array hai.
Pehla run ik asal C06 bug labhya: local/param storage
naam shadow kar sakda si, stage0 E107 reject karda
hai; hun local/param/match-binding teeno ਭੰਡਾਰਲੱਭੋ
check naal reject.
Differential pehlan-baad: cases 246 -> 281, match
150 -> 160, both-reject 84 -> 104, known-gap
12 -> 17, mismatch 0, skipped 0.
Bootstrap byte-identical sha256
05d791954b1591fb0f6f8f15b5409d67aa4efce3cfa11a1de2c84711ba121e42,
IR 1,169,576 B, source 404,057 B, stage2 195,712 B.
Cargo lib 109 + bin 11 + 4 + 1 + native 22/22 + 4 pass.

### E102. Differential control-flow edge synthetic (2026-12-12, C06)
differential.py vich synthetic control-flow case add:
nested break/continue, break-outer flag, return nested
loop vicho, else-if chain (milya/na-milya),
short-circuit &&/|| side-effect (counter storage naal
verify ke dooja operand chalda hi nahi) ate order,
!/&&/|| precedence, recursion fib/deep-50000/mutual,
musttail 2M-deep, loop variable mutation, condition
function call, while-false, while-true break, nested
if, bool var condition, continue-last — 21 match case;
loop shadow, break/continue bahar, break sirf if vich,
compare chain 1<2<3, missing return path, return type
loop vich, unreachable after return, do-while, for
loop — 10 case dono-reject. Loop shadow pehlan match
samajhya si, dono raah reject karde ne (shadow
allowed hi nahi), case dono-reject vich paya.
Koi C06 bug nahi labhya — control-flow parity pehlan
hi sahi si, hun script har vaar verify karda hai.
Differential pehlan-baad: cases 281 -> 312, match
160 -> 181, both-reject 104 -> 114, known-gap 17,
mismatch 0, skipped 0.
Bootstrap byte-identical sha256
05d791954b1591fb0f6f8f15b5409d67aa4efce3cfa11a1de2c84711ba121e42,
IR 1,169,576 B, source 404,057 B, stage2 195,712 B
(emitter nahi badlya, sirf script + docs).
Cargo lib 109 + bin 11 + 4 + 1 + native 22/22 + 4 pass.
- Cross-module generics E91 (N1): qualified explicit + bare-inferred generic fn/struct/enum stage0 (linker re-parse monomorphize defining module vich) + emitter source-expansion (module-aware template table, public/import check), qualified ordinary nominal type, nested qualified generic template andar, qualified/generic type arguments, same template naam do module, private/missing-import/unknown/wrong-count/bare-type/integer-inference reject dono stage, musttail nested-arg bug fix, forward type-name pre-register emitter vich, bootstrap byte-identical sha256 9d745e30, IR 1,167,877 B, source 412,633 B, stage1 196,480 B, stage2 200,136 B, self-emit 38/39 ms. Conformance 127/4/4 of 135 (v0.5-25).

### E103. Differential generics edge synthetic (2026-12-12, C06)
differential.py vich synthetic generics case add:
generic function har type (i32/i64/float/bool/text),
do type param, ikko type do param, nested call,
generic nested return call, generic recursion,
unused generic, multi-instantiation, generic
struct/enum (do param samet, none variant), generic
fn struct arg, generic match+struct, struct type
argument, unused type param — 22 match case;
inference fn/struct/enum (integer inference dono
reject, E90/E91 exact-typed hi), nested generic
struct, galat type-arg arity ghat/vadh, type
mismatch arg/return, unknown type arg, struct galat
arity, struct field mismatch, enum payload
mismatch, duplicate type param, bina call-args,
bound syntax — 15 case dono-reject.
Pehla run (main merge ton pehlan) ik known-gap si:
generic nested return call stage0 musttail invalid
IR chhapda si (C07 codegen, non-generic vi ohi
fail), emitter sahi si. Main merge (cross-module
generics E91, musttail nested-arg fix samet) baad
oh case match hai, known-gap khatam. Koi C06 bug
nahi labhya — generics emitter parity pehlan sahi
si, hun script har vaar verify karda hai.
Differential pehlan-baad: cases 312 -> 349, match
181 -> 203, both-reject 114 -> 129, known-gap 17,
mismatch 0, skipped 0.
Bootstrap byte-identical sha256
470a1be7df6b113661d4a9674e0ce0de1774e32d3976e350a0fd150ef1fedda0,
IR 1,268,092 B, source 448,314 B, stage2 212,984 B.
Cargo lib 110 + bin 11 + 4 + 1 + native 22/22 + 4 pass.

### E104. Differential modules edge synthetic (2026-12-12, C06)
differential.py vich synthetic multi-file modules
case add (temp dir, stage0 saariyaan files naal,
emitter saariyaan files ikko vaar): import/qualified
call, duplicate naam alag module, cross-module
generic function/struct/enum, struct/enum type-decl
ate returned, storage cross-module counter, alias
ਇਕਾਈ/ਲਿਆਓ/ਸਾਂਝਾ, reversed file order, duplicate
function naam alag module, three-module chain,
private helper cross call — 15 match case; private
function/generic, bina import, missing module/
function, circular import, self-import, duplicate
import, duplicate module, bina module declaration,
unqualified imported call, transitive bina import,
public struct/enum/storage syntax, storage direct
qualified access, wildcard import, generic galat
type-arg arity — 20 case dono-reject.
Do asal C06 bug labhe ate fix kite: (1) ਸਾਂਝਾ
(public alias) emitter reject karda si — ਸਿਰਲੇਖ,
top scan ate storage-skip scan vich ਜਨਤਕ naal
ਸਾਂਝਾ vi accept; (2) duplicate ਵਰਤ ikko module
layi emitter accept karda si — ਆਯਾਤਹੈ check naal
hun reject, stage0 barabar.
Differential pehlan-baad: cases 349 -> 384, match
203 -> 218, both-reject 129 -> 149, known-gap 17,
mismatch 0, skipped 0.
Bootstrap byte-identical sha256
8938b6ccf5cbc54c441940b3c176db032c5b7545b9900fd1412e97231c1c17a8,
IR 1,269,516 B, source 448,813 B, stage2 212,984 B.
Cargo lib 110 + bin 11 + 4 + 1 + native 22/22 + 4 pass.

### E105. Differential borrow/ownership edge synthetic (2026-12-12, C06)
differential.py vich synthetic borrow case add:
&T/&ਬਦਲ T param, do shared borrow, shared copy,
mut move, borrow loop vich, param ref return,
assign-through block, shared param dobara, i64/
bool/float inner, scalar move baad use — 13 match;
use-after-move, mut+shared conflict, shared baad
mut (lexical), do mut borrow, dangling return
(ਤਾਜ਼ਾ &x ate owner-wala ref local), struct-field
borrow/mut, ਰੱਖ ate param te &ਬਦਲ, shared write,
assign-through direct, mut param dobara, ਲਿਖਤ/
ਬਣਤਰ/ਚੋਣ inner, temp/expr/nested borrow, storage
borrow — 20 dono-reject; reborrow shared/mut
known-gap C05 (2 case).
Tin asal C06 bug labhe ate fix kite: (1) dangling
return emitter accept karda si — ਵਾਪਸ vich owner
check naal reject; (2) ਰੱਖ/param immutable te
&ਬਦਲ accept karda si — ਸਥਾਨਕਬਦਲਯੋਗ check naal
reject; (3) ਲਿਖਤ/ਬਣਤਰ/ਚੋਣ reference inner accept
karda si — sirf scalar inner, stage0 E101 barabar.
Differential pehlan-baad: cases 384 -> 419, match
218 -> 231, both-reject 149 -> 169, known-gap
17 -> 19, mismatch 0, skipped 0.
Bootstrap byte-identical sha256
b267935005928ff68704564723c8f60f66d6d35c33d0a8725bd691b75f1e6da7,
IR 1,274,596 B, source 450,676 B, stage2 212,984 B.
Cargo lib 110 + bin 11 + 4 + 1 + native 22/22 + 4 pass.

### E106. Differential dialect alias edge synthetic (2026-12-12, C06)
differential.py vich synthetic dialect alias case add:
har emitter-relevant alias (GLOSSARY + parser/check
reserved list) ik chhota program stage0 vs emitter
exit+stdout — type digit alias ਪੂਰਨ8/16/32/64,
ਕੁਦਰਤੀ8/16/32/64, ਦਸ਼ਮਲਵ32/64, ਢਾਂਚਾ, ਚੁਣਾਅ+ਚੁਣੋ,
ਸੀਢਾਂਚਾ+ਮਾਪ/ਥਾਂ, ਪਰਖਬਦਲੀ, ਗੁਣਾਜੋੜ/ਗੁਣਾਜੋੜੋ,
ਛੋਟਾ/ਵੱਡਾ, ਦਲੀਲਾਂਗਿਣਤੀ, ਫਾਈਲਪੜ੍ਹ/ਫਾਈਲਲਿਖ,
ਹਿੱਸਾ/ਖੋਜੋ/ਸ਼ੁਰੂਆਤ/ਅੰਤਵਿੱਚ/ਅੱਖਰਾਂਦੀਗਿਣਤੀ, atomic
ਪਰਮਾਣੂਪੜ੍ਹ/ਲਿਖ/ਵਧਾ + order ਨਰਮ/ਫੜ/ਮੁਕਤ/ਪੱਕਾ,
ਰੁਕਾਵਟ fence, ਕਾਰਜਪਤਾ, ਬਾਹਰਲਾ, ਛੱਡੋ, ਵਿਘਨ,
ਕੰਮਚਲਾਓ/ਧਾਗਾਉਡੀਕ, nukta decomposed/precomposed
identifier dono direction, user-declared alias naam
jeetda hai — 38 match; Roman/Devanagari keyword
dono-reject (formal grammar Gurmukhi, GLOSSARY rule),
mixed-digits dono-reject; alloc/quota/volatile/
register/DMA/partition/prefetch alias 7 known-gap
(canonical vi emitter vich nahi, dooja worker).
Tin asal C06 bug labhe ate fix kite: ਦਲੀਲਾਂਗਿਣਤੀ,
ਫਾਈਲਪੜ੍ਹ ate ਕਾਰਜਪਤਾ alias emitter reject karda si,
hun stage0 barabar.
Differential pehlan-baad: cases 419 -> 467, match
231 -> 269, both-reject 169 -> 172, known-gap
19 -> 26, mismatch 0, skipped 0.
Bootstrap byte-identical sha256
b910eee76b19d13c75cccd059eefa54475aa4b467dd3ccde10a5a338d54abfb0,
IR 1,275,901 B, source 450,952 B, stage2 212,984 B.
Cargo lib 110 + bin 11 + 4 + 1 + native 22/22 + 4 pass.
## E92 emitter gaps (2026-12-12)

Differential fixture known gaps 10 -> 0 (5 C06 typed-storage remain). Bootstrap self-emit
stage1 119 ms / stage2 104 ms, IR 1,338,034 B, byte-identical
(SHA-256 prefix `52821633`). No speed claim beyond measured
bootstrap numbers.

### E107. Differential file IO edge synthetic (2026-12-12, C06)
differential.py vich synthetic file IO case add: har
case dono raah alag temp dir vich ikko setup naal
chalda hai, exit code + stdout + dir snapshot (file
bytes, mode, symlink target, temp residue) compare
hunda hai; path ਦਲੀਲ(1)/(2) ton aanda hai (variable
path, literal nahi). Match 22: roundtrip (ਪੰਜਾਬੀ
content), missing-read empty, empty-read, empty-write
overwrite, 100KB read+write-copy, Punjabi read-print,
overwrite shorter, bad-dir write -1, dir write -1,
dir read empty, invalid-UTF-8 read empty, NUL
roundtrip (byte zero valid data, utf8.h), symlink
write -1 (real file barkarar), symlink read, mode
preserve 0600, new file mode 0644, relative path
(cwd), empty path, 5000-char long path, write-read-
write, CRLF content, no-trailing-newline. Dono-reject
8: append builtin hai hi nahi (check.rs Builtin list
vich koi append nahi, ਫਾਈਲਜੋੜੋ unknown function —
C14 gap, lukaya nahi), read arity 0/2, write arity
1/3, read/write path/text type galat. Binary data:
ਲਿਖਤ sirf valid UTF-8 hai, is layi binary file read
empty dinda hai ate binary write da koi raah nahi —
host runtime semantics, dono raah barabar. Koi C06
bug nahi labhya, file IO parity pehlan sahi si.
Differential final (current main te): cases 497,
match 308, both-reject 181, known-gap 8 (5 typed-
storage emitter-ahead + alloc/quota/DMA alias),
mismatch 0, skipped 0. E107 nave 30 case: 22 match
+ 8 dono-reject.
Bootstrap byte-identical sha256
289a9cdcf7011f384a1028d8b771c8ec394c2dc8fc277e461f8ad9c633568d43,
IR 1,345,843 B, source 482,057 B, stage2 221,352 B.
Cargo lib 110 + bin 11 + 4 + 1 + native 22/22 + 4 pass.

### E108. Differential threads/atomics edge synthetic (2026-12-12, C06)
differential.py synthetic sync 38 case: atomic load/
store/add har order (ਢਿੱਲਾ/ਗ੍ਰਹਿਣ/ਰਿਹਾਈ/ਗ੍ਰਹਿਣਛੱਡ/ਕ੍ਰਮਬੱਧ,
prev value check), negative add, i64/u8 width, fence
store-load vichkar, volatile sequence, storage cell,
plain storage bina spawn, thread spawn/join counter
1 thread 1000, 2 thread 5000+5000=10000, 8 thread,
i32-return worker (join 0 dinda hai, worker value
nahi) — 14 match, join baad final value deterministic,
race case nahi. Dono-reject 24: load release/acq_rel,
store acquire/acq_rel, unknown/number order, atomic/
fence arity, fence/atomic bina ਅਸੁਰੱਖਿਅਤ, spawn unknown/
arg/param-fn/bool-text return, join arity, spawn non-fn,
atomic float, mutex builtin (hai hi nahi, design gap),
threaded module vich plain storage write/read (unsafe
vich vi). Join non-handle ਧਾਗਾਉਡੀਕੋ(1) dono raah
segfault karda hai — checker gap dono taraf, case nahi
paya, lukaya nahi.
Bug fix: param wala ja bool/text-return function spawn
emitter accept karda si (pthread_create galat signature
naal), ate threaded plain storage access vi accept si;
hun spawn sirf () -> ਖਾਲੀ/ਪੂਰਨ੩੨, ate ਪਹੁੰਚਜਾਂਚ token
scan (string/comment skip) ਧਾਗਾਹੈ set karke plain
storage read/write reject karda hai, stage0 E117
barabar, library mode vich vi. Partition-only module
(ਵੰਡਚਲਾਓ) flag nahi lagda, masked plain access barkarar.
Differential: cases 497 -> 535, match 308 -> 327,
both-reject 181 -> 205, known-gap 3 (main typed-
storage merge naal 5 storage case match ho gaye),
mismatch 0,
skipped 0. E108 nave 38 case: 14 match + 24 dono-reject.
Bootstrap byte-identical sha256
c7e4f8335221809785a2a0c76a300e40acc6d29cac41ff59064dc8eaeeb347ad,
IR 1,347,808 B, source 483,493 B, stage2 221,384 B.
Cargo lib 110 + bin 11 + 4 + 1 + native 22/22 + 4 pass.

### E109. Differential known-gap band: alloc/quota/DMA alias (2026-12-12, C06)
Canonical ਯਾਦਵੰਡ/ਹੱਦਵੰਡ/ਡੀਐਮਏਸੌਂਪੋ/ਡੀਐਮਏਮੁਕੰਮਲ emitter
vich pehlan si, sirf dialect alias ghat san. Hun
ਥਾਂਛੱਡੋ (free alias), ਕੋਟਾਵੰਡ (quota alias),
ਯੰਤਰਸੌਂਪੋ/ਯੰਤਰਮੁਕੰਮਲ (DMA alias) ate ਯੰਤਰਬਫਰ<T>
type alias vi stage0 barabar ne. Volatile/register/
partition/prefetch alias pehlan hi match san, stale
KNOWN_GAPS entries saaf kite, hun list khaali hai.
Differential: cases 535, match 327 -> 330,
both-reject 205, known-gap 3 -> 0, mismatch 0,
skipped 0.
Bootstrap byte-identical sha256
5918a92d25f0b37344eaed5ce1bd296bb1847e388b6b44b43958f5bb05cdd1ff,
IR 1,350,291 B, source 484,137 B, stage2 221,384 B.
Cargo lib 110 + bin 11 + 4 + 1 + native 22/22 + 4 pass.

### E110. Differential CI vich pakka + bootstrap step (2026-12-12, C06)
Differential pehlan CI vich chalda hi nahi si, sirf
local script si. Local serial measure: 189.8 s, dobara 234.2 s
(CPU load), cases
535, match 330, both-reject 205, known-gap 0,
mismatch 0 (stage0 release cached si; fresh CI cargo
build da time local measure nahi kita, dawa nahi).
Hun .github/workflows/compiler.yml vich alag parallel
`differential` job hai (timeout 15 min): differential.py
chalanda hai, mismatch te exit 1 naal job fail, phir
bootstrap.sh stage1/stage2 byte-identical proof.
Parallel job karke test job da wall time nahi vadhda.
differential.py hun clang NIRMAL_CLANG/CLANG env ton
lainda hai (CI clang-18) ate elapsed_s print karda hai.
Bootstrap local: 21.8 s, PASS byte-identical sha256
5918a92d25f0b37344eaed5ce1bd296bb1847e388b6b44b43958f5bb05cdd1ff,
IR 1,350,291 B, source 484,137 B, stage2 221,384 B.

### E111. Differential script speed (2026-12-13, C06)
Profile sample 30 fixture: clang+host_io.c 0.255 s/case
sab ton wadda, stage0 build 0.082, emitter 0.002,
run 0.001. host_io.o precompile naal clang 0.092 s/case.
Fix: host_io.o ik vaar precompile karke saare emitter
case ohi link karde ne (module section samet), pehla
case-set ThreadPoolExecutor worker pool vich (jobs =
NIRMAL_DIFF_JOBS ja min(8,cpu), har case apna subdir,
map order deterministic), work dir akhir vich saaf
(--keep naal rakho; pehlan har run ~12 MB /tmp chhad
janda si, ik vaar /tmp bhar ke emitter build fail hoya).
Synthetic section serial hi ne, host_io.o da fayda
laindiya ne.
Numbers ikko machine: baseline elapsed 207.2 s
(user+sys 162.6 s), nava 189.2 s load vich ate
100.2 s load ghat hon te (user+sys 92.4 / 90.2 s,
CPU -44%). Wall load-nirbhar hai, CPU number pakka hai.
Ginati barabar: cases 536, match 331, both-reject 205,
known-gap 0, mismatch 0, exit 0 dono vaar.
Bootstrap byte-identical sha256
5918a92d25f0b37344eaed5ce1bd296bb1847e388b6b44b43958f5bb05cdd1ff,
IR 1,350,291 B, source 484,137 B, stage2 221,384 B.
Cargo lib 110 + bin 11 + 4 + 1 + native 22/22 + 4 pass.

### E112. Differential synthetic section parallel (2026-12-13, C06)
E94-E108 synthetic section (argv/stdin, error, trap,
float, string, int, struct-enum, array, control,
generics, modules, borrow, dialect, file IO, threads)
hun worker pool vich ne: har case apna subdir
(src/stage0-bin/emit-bin/file-dir alag, path takraav
nahi), tally lock naal, mismatch order sort karke
deterministic. File IO case apne stage0/emitter dir
vich, thread case join-final-value deterministic hi.
Numbers ikko machine interleaved 3-3 run: purana wall
80.0/94.8/81.8 s (median 81.8), nava 89.6/65.2/80.3 s
(median 80.3, -1.8% noise vich); CPU user+sys purana
median 85.5 s, nava median 87.6 s (+2.5% pool
overhead). Eh machine shared 1.5-CPU cell hai, wall
variance wadda hai; zyada-core CI te fayda expected
hai par local measure nahi hoya, dawa nahi. Jobs=2
wall 100.3 s si.
Ginati har run barabar (nava 3 vaar + jobs=2 ik vaar,
flaky nahi): cases 536, match 331, both-reject 205,
known-gap 0, mismatch 0, exit 0.
Bootstrap byte-identical sha256
5918a92d25f0b37344eaed5ce1bd296bb1847e388b6b44b43958f5bb05cdd1ff,
IR 1,350,291 B, source 484,137 B, stage2 221,384 B.
Cargo lib 110 + bin 11 + 4 + 1 + native 22/22 + 4 pass.

### E113. Conformance v0.6-20 emitter O0/O2 sync (2026-12-13, C06)
Conformance partial/deferred vicho emitter-relevant item
v0.6-20 si: debug/release preserve defined synchronization
+ observable device effects. Baaki partial kernel/lock
(N3) ate deferred per-boli (C19) ne, chhede nahi.
Differential vich opt section add: 5 sync program
(atomic thread counter, volatile sequence, fence,
atomic add har order, storage cell) stage0 -O0/-O2 ate
emitter IR clang -O0/-O2, chaaron raah exit 42 stdout
barabar, 10 navin match case. Real device MMIO hale
pending hai, v0.6-20 partial hi reha, dawa nahi vadaya.
Ginati: cases 536 -> 546, match 331 -> 341,
both-reject 205, known-gap 0, mismatch 0, elapsed 69.1 s.
Bootstrap byte-identical sha256
5918a92d25f0b37344eaed5ce1bd296bb1847e388b6b44b43958f5bb05cdd1ff,
IR 1,350,291 B, source 484,137 B, stage2 221,384 B
(emitter nahi badlya, sirf differential + docs).
Cargo lib 110 + bin 11 + 4 + 1 + native 22/22 + 4 pass.

### E114. O0/O2 representative differential (2026-12-13, C06)
E113 opt section vadhaaya: sync 5 program de naal
representative 12 hor — arithmetic, nested loop,
struct field, enum match, string compare/slice, float
NaN/-0.0, ate trap div-zero/overflow/OOB/stdout-before-
trap. Har program stage0 -O0/-O2 ate emitter IR clang
-O0/-O2, chaaron raah ikko exit/stdout; trap case vich
signal vi barabar (O2 trap hatave taan UB/invalid IR da
sanket hovega). Koi mismatch nahi labhya, emitter
badalna nahi peya.
Ginati: cases 546 -> 570, match 341 -> 365,
both-reject 205, known-gap 0, mismatch 0, elapsed 72.0 s.
Bootstrap byte-identical sha256
5918a92d25f0b37344eaed5ce1bd296bb1847e388b6b44b43958f5bb05cdd1ff,
IR 1,350,291 B, source 484,137 B, stage2 221,384 B
(emitter nahi badlya, sirf differential + docs).
Cargo lib 110 + bin 11 + 4 + 1 + native 22/22 + 4 pass.

### E115. Sanitizer differential (2026-12-13, C06)
E114 representative 17 program (sync 5 + arithmetic/
loop/struct/enum/string/float/trap 12) emitter IR clang
-O1 -fsanitize=address,undefined
-fno-sanitize-recover=all naal compile+run, stage0 -O2
barabar exit/stdout ate stderr khaali (koi ASan/UBSan
report nahi, leak check samet). Trap case vich
intentional trap signal barabar ate sanitizer report
nahi aaya (checked arithmetic/OOB trap UB ton pehlan
rukda hai). Local clang 23 da sanitizer runtime
missing si, is layi script clang-instrumented object nu
gcc libasan naal link fallback rakhda hai; dono fail
hon taan mismatch hai, chup-chaap skip nahi. Koi
sanitizer error nahi labhya, emitter badalna nahi peya.
Ginati: cases 570 -> 587, match 365 -> 382,
both-reject 205, known-gap 0, mismatch 0, elapsed
80.9 s (E114 72.0 s ton +8.9 s sanitizer section).
Bootstrap byte-identical sha256
5918a92d25f0b37344eaed5ce1bd296bb1847e388b6b44b43958f5bb05cdd1ff,
IR 1,350,291 B, source 484,137 B, stage2 221,384 B
(emitter nahi badlya, sirf differential + docs).
Cargo lib 110 + bin 11 + 4 + 1 + native 22/22 + 4 pass.

### E116. Cross-target IR verify (2026-12-13, C06)
E114 representative 17 program emitter IR clang
--target=aarch64-linux-gnu ate riscv64-linux-gnu
-O2 -c compile-only, object da ELF e_machine verify
(aarch64=183, riscv=243) taan asal cross object
banya hai. Emitter IR vich target triple/datalayout
nahi hai, ikko IR dono target te janda hai.
x86-specific program cross case vicho bahar ne:
register rsp/rbp (llvm.read_register invalid register
error) ate interrupt x86_intrcc (unsupported calling
convention) — ohna da native compile theek ate cross
compile fail expected hai, eh vi ginati vich verify
hunda hai (2 program x 2 target). host_io.c cross
compile nahi hunda (sysroot libc headers missing),
is layi eh sirf emitter IR compile-only verify hai,
cross run da dawa nahi. Koi compile fail nahi
labhya, emitter badalna nahi peya.
Ginati: cases 587 -> 625, match 382 -> 420,
both-reject 205, known-gap 0, mismatch 0, elapsed
75.7 s (E115 80.9 s ton ghat, load farak; cross
section 38 case).
Bootstrap byte-identical sha256
5918a92d25f0b37344eaed5ce1bd296bb1847e388b6b44b43958f5bb05cdd1ff,
IR 1,350,291 B, source 484,137 B, stage2 221,384 B
(emitter nahi badlya, sirf differential + docs).
Cargo lib 110 + bin 11 + 4 + 1 + native 22/22 + 4 pass.

### E117. IR verifier + opt pipeline (2026-12-13, C06)
opt tool available nahi, clang equivalent vartya:
clang -x ir parse module verify karda hai (type
mismatch wali IR hath-test vich reject hoyi), ate
clang -O2 -S -emit-llvm optimizer pipeline chala ke
IR dobara chhapda hai. Representative 17 program +
self-emit (emitter apna source) verify hoye, koi
verifier error nahi labhya, emitter badalna nahi peya.
Size sach: emitter IR kul 1,374,211 B, clang -O2
reprint 2,387,477 B (+73.7%) — clang da reprint
verbose hai (datalayout/triple/attributes/explicit
type), emitter da compact form chhota hai. Self-emit
IR 1,350,291 B, clang -O0 reprint 2,527,458 B,
-O2 reprint 2,340,710 B (O2 pipeline O0 reprint ton
-7.4%, define 158 -> 157). Is layi per-case chhota
hona shart nahi rakhi, sirf verify + pipeline safal.
Ginati: cases 625 -> 643, match 420 -> 438,
both-reject 205, known-gap 0, mismatch 0, elapsed
87.7 s (E116 75.7 s; verify section 18 case).
Bootstrap byte-identical sha256
5918a92d25f0b37344eaed5ce1bd296bb1847e388b6b44b43958f5bb05cdd1ff,
IR 1,350,291 B, source 484,137 B, stage2 221,384 B
(emitter nahi badlya, sirf differential + docs).
Cargo lib 110 + bin 11 + 4 + 1 + native 22/22 + 4 pass.

### E118. Compile-time benchmark emitter vs stage0 (2026-12-13, C06)
Differential vich benchmark section: representative 17
program + self-source (emitter.nirmal), stage0 emit-ir
--single-core vs selfhost emitter, 30-run interleaved
median/p25/min ms, IR bytes dono raah. Speed te assert
nahi (machine load badalda hai), sirf print; dono safal
ate IR khaali na hove taan match. Loadavg bench shuru
te 0.63/1.89/1.21 si, shared machine hai is layi
median vich variance wadda hai, min zyada bharoseyog.
Representative 17: stage0 median range 1.81-2.86 ms
(median-of-medians 1.96), emitter 1.25-1.55 ms
(median-of-medians 1.35); IR kul stage0 47,082 B,
emitter 23,920 B (-49.2%).
Self-source: stage0 237.64/200.83/162.24 ms, emitter
118.19/95.31/65.70 ms (median ratio 0.497); IR stage0
1,671,708 B, emitter 1,350,291 B (-19.2%). Emitter
is run vich dono size ate time vich agge si, par eh
ikko machine/load da number hai, har jagah da dawa nahi.
Ginati: cases 643 -> 661, match 438 -> 456,
both-reject 205, known-gap 0, mismatch 0, elapsed
154.2 s (bench section serial hai, self-source 60 run
sab ton wadda hissa).
Bootstrap byte-identical sha256
5918a92d25f0b37344eaed5ce1bd296bb1847e388b6b44b43958f5bb05cdd1ff,
IR 1,350,291 B, source 484,137 B, stage2 221,384 B
(emitter nahi badlya, sirf differential + docs).
Cargo lib 110 + bin 11 + 4 + 1 + native 22/22 + 4 pass.

### E119. Generated-code runtime benchmark (2026-12-13, C06)
Differential vich runtime section: benchmarks/src 6
program (array/branch/call/divmod/float/workload-
recursion) + string-compute + struct-compute synthetic,
stage0 IR ate emitter IR dono clang -O2, exit/stdout
barabar pehlan verify, phir 30-run interleaved run time
median/p25/min ms ate binary bytes. Speed assert nahi,
sirf report; loadavg bench shuru te 5.59/2.72/1.61 si,
shared machine, median variance wadda hai.
Median ms stage0 -> emitter: array 7.14 -> 7.11,
branch 14.83 -> 16.67 (+12.4%, emitter slow is run
vich, hotspot Collatz branch loop), call 18.66 ->
18.89, divmod 17.97 -> 18.06, float 385.20 -> 381.54,
workload 12.10 -> 12.18, string 0.99 -> 1.03, struct
11.93 -> 9.47 (-20.6%, emitter tez). Baaki farq ~1%
noise vich hai, wadda dawa nahi.
Binary bytes: stage0 15,880-15,920 B, emitter
18,104-22,224 B (aam +2,224 B, +14%; emitter raah
host_io.o link karda hai, stage0 apna runtime chunda
hai — size farq sach hai, lukaya nahi).
Ginati: cases 661 -> 669, match 456 -> 464,
both-reject 205, known-gap 0, mismatch 0, elapsed
122.0 s.
Bootstrap byte-identical sha256
5918a92d25f0b37344eaed5ce1bd296bb1847e388b6b44b43958f5bb05cdd1ff,
IR 1,350,291 B, source 484,137 B, stage2 221,384 B
(emitter nahi badlya, sirf differential + docs).
Cargo lib 110 + bin 11 + 4 + 1 + native 22/22 + 4 pass.
### E120. Branch slow karan + range-check form (2026-12-13, C06)
E119 branch (Collatz) emitter +12.4% slow da karan IR
diff naal labhya: stage0 inner loop vich x*3 layi ik
range-check pair (icmp slt/sgt + or) phir plain mul/add,
kull+1 plain add (proof); emitter har checked op layi
llvm.*.with.overflow call + 2 extractvalue + br (inner
loop vich 3 intrinsic: *3, +1, kull+1). Alloca/load/
store dono raah barabar, phi koi nahi. Literal
add 0,N temp clang fold kar dinda hai, karan nahi si
(hand IR variant: litfold 16.99 vs emitter 17.21 ms,
range-check 15.28, alloca-hoist 15.12, stage0 14.77).
Fix C06 hai, C16 proof nahi: i32 checked add/sub/mul
ikko constant operand naal hun stage0-mirror icmp range
check + plain op, overflow te ohi trap. Mul bound
exact (c MIN nu vandda hove taan ik kadam sudhaar);
146 boundary case (add/sub/mul, c 2/3/-2/-3/7/-7/
1000/-1000/+-1/+-1000000, x MIN..MAX) saare sahi
result ja trap, bad 0. Non-constant ate c - x intrinsic
hi rehnde ne; hor width vi intrinsic.
Bench 30-run interleaved, exit 94 teeno: purana emitter
median 17.00 ms, nava 15.33 ms (-9.8%), stage0 15.45 ms
(loadavg 2.42/2.77/2.08, shared machine, ikko run da
number). Differential runtime/branch vi stage0 15.06
vs emitter 14.91 ms barabar.
Ginati: cases 669 -> 680, match 464 -> 472,
both-reject 205 -> 208, known-gap 0, mismatch 0,
elapsed 126.7 s (main agge vadhan karke case vadhe).
Bootstrap byte-identical sha256
727d4389ffe3abe14daf6fe3d1a68d353f225864306bce65f4ca49db3beaa35e,
IR 1,322,470 B, source 494,561 B, stage2 229,728 B.
Cargo lib 110 + bin 11 + 4 + 2 + native 22/22 + 4 pass.
### E121. Range-check hor width te (2026-12-13, C06)
Stage0 check pehlan: ikalla constant-operand checked
op har width te intrinsic hai (i64/u32/u64/i16/u8
saare llvm.*.with.overflow); sirf fused x*a+b stage0
range-check karda hai, saariyaan width te. E120 form
semantics exact hai, is layi ohi form hor width te
vadaya: i16/u8/u16/u32 constant-operand add/sub/mul
hun icmp range + plain op, ohi trap. Unsigned mul
ikko ugt bound floor(MAX/c); u32 bound do hisseyaan
vich ginida (floor((2*2147483647+1)/c), c <= 10^9,
wadda c intrinsic), u32 add bound 4294967295-c
split-print (hi*10^6 + 6-digit pad lo). Signed mul
bound trunc-division exact (MIN/c ceil, MAX/c floor,
c<0 ulta); i32 MIN print literal hai (number printer
MIN negate karke trap karda si, boundary test ne
labhya). i64/u64 bound emitter de i32 hisaab/print
vich nahi aunda, oh intrinsic hi rehnde ne (fused
i64 emitter hale 2 intrinsic, stage0 range pair —
eh gap sach note hai).
Boundary verify: model signed-mul 526,384 boundary
case bad 0, u8 exhaustive bad 0; runtime 768 case
(i32/i16/u8/u16/u32 add/sub/mul, valid 493 exit 42,
trap 275 SIGILL) bad 0.
Bench width-heavy (u32 x*3+1, i16 y*3+1, u16 z*5+3,
5M loop, exit 42 teeno) 30-run interleaved median:
purana emitter 24.32 ms, nava 13.87 ms (-43%),
stage0 13.70 ms barabar is run vich. Overflow
intrinsic ref bench IR vich 6 -> 0.
Differential cases 680 match 472 both-reject 208
known-gap 0 mismatch 0 elapsed 123.4 s.
Bootstrap byte-identical sha256
6f7ce1e5c95ec5e3dc53d75bfb0438c9a312d875ae050cfe5d6e2c812e5b70ae,
IR 1,332,199 B, source 499,296 B, stage2 229,784 B.
Cargo lib 110 + bin 11 + 4 + 2 + native 22/22 + 4 pass.
### E122. u64 range-check, i64 intrinsic barkarar (2026-12-13, C06)
i64/u64 bound (MAX-c) emitter de i32 hisaab/print vich
nahi aunda. Result-compare form try kita: plain op
pehlan, overflow te wrapped result x ton ulta paase
(add c>0 result<x, sub c>0 result>x, unsigned ult/ugt),
ohi trap, result reuse. Model 330 boundary case bad 0.
Par signed i64 Collatz bench (ਕੁੱਲ+1 inner loop) vich
result-compare 15.85 -> 19.84 ms slow si, bound-literal
form vi 20.15 ms, sign-trick 20.34 ms — intrinsic
llvm.sadd.with.overflow da jo flag muft hai, icmp+br
extra hai. Is layi signed i64/isize intrinsic hi
rehnda hai, sach note. u64/usize form tez/barabar si:
Collatz u64 bench purana 16.71/16.66 ms, nava
16.08/16.55 ms median (30-run interleaved do vaar),
IR 2210 -> 1931 B. Sirf unsigned add/sub constant
ship kita; mul i64/u64 intrinsic hi (bound division
mehnga, risky). Boundary runtime 176 case (i64/u64
add/sub, c 1/7/1000000/2147483647/-1/-7/-1000000/
-2147483648, x MIN..MAX/UMAX) valid 128 trap 48
bad 0.
Differential cases 680 match 472 both-reject 208
known-gap 0 mismatch 0 elapsed 139.5 s.
Bootstrap byte-identical sha256
326fa376b5539ae0f8e5c7d732ea6b47bf516c281990a5d743b24bb7da9f1a90,
IR 1,336,197 B, source 501,849 B, stage2 229,784 B.
Cargo lib 110 + bin 11 + 4 + 2 + native 22/22 + 4 pass.
### E132. Bool literal constant + bool eq/ne fold (2026-12-13, C06)
Icmp pattern analysis (self-emit IR 1,204,286 B):
icmp/fcmp 5,751 (165,402 B, 13.7%). Pattern ginati:
uge i32 temp,lit 943, sgt 840, eq i32 temp,lit 804,
eq i32 0,1 611, slt temp,lit 376, slt temp,0 313,
eq i1 temp,temp 293, eq i32 1,1 186. Range pair
sab ton wadda hai par asal waste bool literal si:
ਸੱਚ/ਝੂਠ icmp eq i32 1,1/0,1 constant def
paunda si (797 vaar), ate x==ਝੂਠ icmp eq i1 x,0
(293 vaar). Hun bool literal known-constant temp
hai (E124 mechanism, def emit nahi, operand 1/0,
br true/false), bool eq/ne constant fold hai:
x==ਸੱਚ/x!=ਝੂਠ identity sidha x, x==ਝੂਠ/x!=ਸੱਚ
xor i1 x,1, dono constant hon taan constant
result. NaN fcmp chhedeya nahi.
Ikko-input self-emit IR 1,208,254 -> 1,186,424 B
(-21,830, -1.81%), icmp 5,751 -> 4,954, const-bool
icmp 797 -> 0, xor i1 294. Fixture (decl/assign/
call/if/&&/||/!/eq/ne/struct) IR 3,231 -> 2,883 B,
clang -O0/-O2 exit 42 stage0 barabar. Self-emit
time 30-run interleaved median 108.76 -> 108.07 ms,
p25 97.35 -> 97.84, min 73.8 -> 75.6 (loadavg
3.79) — noise vich barabar, speed dawa nahi.
Differential vich icmp section add kita:
representative 17 + self-emit te const-bool icmp
0 verify hunda hai. Merged main te cases 725
match 517 both-reject 208 known-gap 0 mismatch 0
elapsed 123.1 s, icmp_cases 18
icmp_total 4846 const_bool_icmp 0.
Bootstrap byte-identical sha256
672f66a2ded027833ba65791f2e6dbe9e2ea8cdb4d413d3ed71aaa2f92b084ca,
IR 1,189,633 B, source 541,023 B, stage2 234,448 B.
Cargo lib 110 + bin 11 + 4 + 6 + native 22/22 + 4 pass.
### E133. Range pair single-compare (2026-12-13, C06)
Range check pair ginati self-emit vich: signed mul
ate fused x*a+b da slt+sgt+or pair 122 vaar /
11,365 B si (icmp kul 4,720). Unsigned trick
(x - lo) u> (hi - lo) ikko compare hai: sub wrap
defined hai, lo..hi andar hon te farak hi-lo ton
ghat ja barabar, bahar hon te wrap karke wadda.
Model verify har width (8/16/32/64) boundary +
20k random case bad 0, jad lo/hi width andar hon
(full-range hi-lo = 2^width-1 vi sahi). Caller
guarantee: signed mul/fused vich c/a >= 2, is
layi lo >= MIN/2, hi <= MAX/2, hi-lo emitter i32
hisaab vich fit (<= 2147483647), lo MIN nahi.
Helper ਸੀਮਾਜਾਂਚ dono site te: signed mul
(i32/i16) ate fused signed; unsigned pehlan hi
ikko ugt si, barkarar. Trap ohi, result ohi.
Boundary runtime 134 case (i32 mul c
2/-2/3/-3/7/-7/1000/-1000, fused a/b 3+1/2+0/
7+5/1000+999, i16 mul, x lo-1/lo/hi/hi+1/MIN/
MAX) stage0 = purana = nava exit/signal, bad 0.
Ikko-input self-emit IR 1,189,633 -> 1,186,201 B
(-3,432, -0.288%), icmp 4,720 -> 4,598 (-122,
pair ginati barabar), pair pattern 122 -> 0
differential icmp section verify karda hai.
Bench mul-heavy loop 20M (30-run interleaved do
vaar, exit 214 teeno): purana median 54.72/55.76,
nava 54.09/54.84 ms (-1.2%/-1.7%), stage0
80.48/80.69 ms (intrinsic). Collatz branch
median purana 14.84/15.18, nava 14.86/15.40,
stage0 14.76/14.86 ms — noise vich barabar,
speed dawa nahi, slow vi pakka nahi.
Differential cases 725 match 517 both-reject 208
known-gap 0 mismatch 0 elapsed 217.3 s,
icmp_cases 18 icmp_total 4723 const_bool_icmp 0.
Bootstrap byte-identical sha256
f2aab41be5cdd35baf5fe7ddb2e0725b291c79eb3b7cfd5cd4cd9335c4544d62,
IR 1,188,640 B, source 542,442 B, stage2 234,480 B
(merged main, N1 E133 fence samet).
Cargo lib 110 + bin 11 + 4 + 6 + native 22/22 + 4 pass.
### E134. Call pattern internal linkage (2026-12-13, C06)
Call analysis self-emit IR 1,188,640 B vich: call
instruction 4,016 (152,062 B, 13.0%); top callee
nirmal_write 904, f40 401, f13 304, f6 244,
f34 188, sadd intrinsic 159. Chhote define sirf
2 (<=12 line), tail/musttail 0, single-call define
34. Asal safe pattern linkage si: private @fN
define external san (stage0 vi external hai),
clang inline/IPCP ghatt karda si. Hun private @fN
internal linkage hai; public @pub, entry
@nirmal_entry, interrupt x86_intrcc ate drop
@drop external barkarar, ohna de symbol bahar ton
link hunde ne. Fixture private internal + public/
entry external, clang -O2 exit 42 stage0 barabar.
Numbers ikko-input: IR 1,189,785 -> 1,191,306 B
(+1,521, +0.13% "internal " shabad), internal
define 170, external sirf entry+main. Binary
clang -O2 234,480 -> 228,880 B (-5,600, -2.39%).
Hand-transform bench 30-run interleaved self-emit
runtime median 72.34 -> 70.50 ms (-2.5%), p25
71.27 -> 68.04, min 70.39 -> 67.18. Nava emitter
emit time median 75.82 -> 75.50 ms noise barabar.
Differential vich call section add kita:
representative 17 + self-emit te external @fN 0
verify hunda hai. Cases 744 match 536 both-reject
208 known-gap 0 mismatch 0 elapsed 284.3 s (load),
call_cases 18 call_total 4087 external_fN 0.
Bootstrap byte-identical sha256
ef690d641376557ab29c1d457904b6549d7ba6275ec648861cd3755a558721a7,
IR 1,191,306 B, source 542,922 B, stage2 228,888 B.
Cargo lib 110 + bin 11 + 4 + 6 + native 22/22 + 4 pass
(E134 assert add, 4 purane define assert internal
form te update).
### E131. Load pattern analysis + mem2reg proof (2026-12-13, C06)
Load waste 17.7% da analysis (self-emit IR
1,204,286 B): load 9,208 (227,642 B, 18.9%),
local alloca ptr 7,670, global 790, temp-ptr 748;
type i32 8,003, %x text 1,026, i1 131, i64 26,
i8 22. Store 3,220 (79,514 B), alloca 1,546
(26,001 B). Same-block redundant load (ikko ptr,
vichkar store/call nahi) sirf 90 (2,247 B); call
paar alloca cache rakho taan 394 (9,780 B, 0.8%
IR). Stage0 vi ikko model hai: load 9,209, alloca
1,547 ikko source te. Is layi emitter value cache
nahi paya: invalidation (store/call/branch/loop/
borrow escape) risky hai ate fayda vad ton vad
0.8% IR, jad ke clang mem2reg -O2 te load
9,208 -> 3,041 (-67%) ate alloca 1,546 -> 31 kar
dinda hai — bache load global/escaped ne.
Differential vich mem2reg section add kita:
representative 17 + self-emit, emitter IR vs
clang -O2 reprint load/alloca ginati, kul dono
ghatne shart hai nahi taan mismatch. Emitter
badalna nahi peya, behavior barabar.
Differential cases 705 match 497 both-reject 208
known-gap 0 mismatch 0 elapsed 126.9 s.
Bootstrap byte-identical sha256
2f00ad66ba9f9ed04c49e0be5d24d1676300de0fae5e69bfbe2fb95b41713c23,
IR 1,204,286 B, source 537,357 B, stage2 234,448 B.
Cargo lib 110 + bin 11 + 4 + 6 + native 22/22 + 4 pass.
### E130. While-end continuation label reuse (2026-12-13, C06)
Bache khaali block 431 (8,987 B) vicho while-end
pattern: block da akhri ਜਦਤੱਕ, end label + br
continuation (outer cond / if join / match join)
khaali block banda si. Source vich while-last-in-block
34 (246 ਜਦਤੱਕ vicho). Hun parent continuation hint
(ਅੰਤਸੰਕੇਤ: while body = cond label, if then/else =
join, match arm = join) dinda hai; akhri ਜਦਤੱਕ
pre-scan (body brace match, string/char/comment
andar de brace nahi, 2048-byte cap fail-safe purana
raah) naal pehchanda hai ate while-end ohi
continuation label hai — end label define nahi hunda,
break vi sidha continuation te, parent br dobara
nahi paunda (ਸੰਕੇਤਵਰਤਿਆ flag). Safety: ਸਫਾਈ
(destructor) local scope vich hove taan hint nahi
vartda (cleanup while-end block vich chalda hai, skip
nahi hona chahida); unsafe block andar hint saaf hai
(unsafe baad wala statement skip nahi hunda). Phi
emitter vich hai hi nahi, predecessor masla nahi.
Fixture nested-while/if-while/match-while/
break/continue/cleanup-guard/unsafe IR 4,934 ->
4,900 B, khaali block 5 -> 3, clang -O0/-O2 exit 42
stage0 barabar (cleanup log ate unsafe baad wala
statement dono verify).
Ikko-input self-emit IR 1,202,659 -> 1,202,075 B
(-584, -0.049%), khaali block 435 -> 407
(9,071 -> 8,487 B). Cap 512/1024 IR -439/-500 B si,
2048 sab ton zyada bachat.
Self-emit time 30-run interleaved do vaar: purana
median 71.38/71.36 ms, nava 72.30/71.50 ms — noise
vich barabar, speed dawa nahi.
Differential cases 687 match 479 both-reject 208
known-gap 0 mismatch 0 elapsed 297.8 s (merged main, load).
Bootstrap byte-identical sha256
2f00ad66ba9f9ed04c49e0be5d24d1676300de0fae5e69bfbe2fb95b41713c23,
IR 1,204,286 B, source 537,357 B, stage2 234,448 B
(merged main).
Cargo lib 110 + bin 11 + 4 + 6 + native 22/22 + 4 pass
(E130 native assert add).
### E129. Else-if join label reuse (2026-12-13, C06)
Bache khaali block measure (self-emit 1,195,872 B):
khaali block (label + br) 643 (13,386 B), target
agla label 472, target-empty-chain 274. Sab ton
wadda safe pattern else-if join chain si (source vich
212 ਨਹੀਂਤਾਂ ਜੇ): har andar wala join label + br bahar
wale join te khaali block banda si. Hun ਜੋੜਸੰਕੇਤ hint
naal andar wala ਜੇ bahar wale join label hi vartda
hai, andar wala join define karda hai, bahar wala
dobara define nahi karda (ਸੰਕੇਤਦਿੱਤਾ flag); chain
saari ikko join te. Else fallthrough br join lazmi
rehnda hai (LLVM block terminator; br hata ke test
kita, clang reject karda hai).
Fixture else-if chain IR 1,028 -> 994 B, clang
-O0/-O2 exit 42 stage0 barabar; all-return else-if
ate loop break/continue else-if edge vi exit 42.
Ikko-input (nava emitter source) self-emit IR
1,196,709 -> 1,192,244 B (-4,465, -0.373%),
khaali block 643 -> 431 (13,386 -> 8,987 B).
Self-emit time 30-run interleaved median purana
69.71 -> nava 70.19 ms, p25 68.93 -> 69.23, min
68.33 -> 68.71 — noise vich barabar, speed dawa
nahi. Bache khaali 431: while-end/match-check/
short-circuit join pattern, target-empty-chain 82.
Differential cases 686 match 478 both-reject 208
known-gap 0 mismatch 0 elapsed 151.8 s (merged main dobara run).
Bootstrap byte-identical sha256
2aa5b88dbb4fef97f9ff5b219d17fabc13d0e500125c5cecb1686a85733cbc03,
IR 1,192,244 B, source 529,848 B, stage2 234,328 B.
Cargo lib 110 + bin 11 + 4 + 6 + native 22/22 + 4 pass
(E129 native assert add).
### E128. If-no-else empty else block elimination (2026-12-13, C06)
Br fallthrough analysis (self-emit 1,202,129 B):
unconditional br 4,352, agle label te fallthrough
3,291 (48,977 B), conditional br dono target ikko
0; khaali block (label + br) 2,055 (42,611 B).
Sab ton wadda safe pattern if-no-else da khaali else
block si. Hun ਹੋਰਬਲਾਕਹੈ pre-scan (string/char/comment
andar de brace ginati vich nahi, direct ਸਰੋਤਬਾਈਟਾਂ
access, 512-byte scan cap, fail-safe purana raah)
naal no-else te cond sidha join label te janda hai;
else/else-if/then-return barkarar. Vadda then-block
cap paar kare taan purana raah, khaali else rehnda
hai.
Fixture no-else/else/else-if/then-return/string-brace
clang -O0/-O2 exit 42 stage0 barabar, IR 1,723 ->
1,672 B.
Ikko-input (purana emitter source) self-emit IR
1,202,129 -> 1,172,049 B (-30,080, -2.50%).
Self-emit time 30-run interleaved: cap 256 te median
barabar (+1.0%/-0.2% do run), cap 512 load vich
pakka number nahi; uncapped scan +3-4% slow si, is
layi cap rakheya. Speed dawa nahi.
Main merge (N1 atomic rmw E123) conflict ikko hunk
si: main de sub/and/or/xor ops + E127 ਪਤਾਛਾਪੋ dono
barkarar, function ginati union 168 = merged 168.
Differential merged main te cases 686 match 478
both-reject 208 known-gap 0 mismatch 0 elapsed
175.1 s. Dooji main merge (N1 cmpxchg E124) baad
cmpxchg storage ptr vi ਪਤਾਛਾਪੋ naal fix kita
(negative sentinel %t undefined si), fixture exit 42.
Bootstrap byte-identical sha256
ebf84e3076d5b68ef9966dba77f5f2965501a0d9c1ae3105287414f8df17d6fa,
IR 1,195,872 B, source 528,737 B, stage2 234,304 B.
Cargo lib 110 + bin 11 + 4 + 6 + native 22/22 + 4 pass
(E128 native assert add).
### E127. Storage gep-zero elimination (2026-12-13, C06)
Top IR waste dobara analysis (self-emit 1,249,118 B):
br 261,105 B (20.9%), load 220,806 (17.7%), icmp
161,029 (12.9%), call 147,601 (11.8%), gep 89,744
(7.2%), store 76,930 (6.2%), label 66,516 (5.3%).
Sab ton wadda safe pattern gep const-0 si: storage
index known-0 te 1,194 gep line / 46,623 B, ptr sidha
@gN hi hai (opaque ptr, address ohi). Hun
ਭੰਡਾਰਪਤਾ/ਪਤਾਛਾਪੋ helper read/write/atomic/prefetch
chaaron site te; nonzero index gep barkarar.
Fixture storage read/write/atomic/prefetch index 0 +
index 2, clang -O0/-O2 exit 42 stage0 barabar.
Ikko-input self-emit IR 1,249,866 -> 1,202,129 B
(-47,737, -3.82%), gep const-0 1,194 -> 0.
Self-emit time 30-run interleaved median 68.83 ->
67.65 ms (-1.7%), p25 67.34 -> 66.81, min 66.12 ->
66.03.
Differential cases 683 match 475 both-reject 208
known-gap 0 mismatch 0 elapsed 193.0 s.
Bootstrap byte-identical sha256
0e59d8dd5feb5af85b3a71d721224bfc9e18139c18661df10b0b02e40c0dc71a,
IR 1,202,129 B, source 518,520 B, stage2 230,176 B.
Cargo lib 110 + bin 11 + 4 + 6 + native 22/22 + 4 pass
(E127 native assert add).
### E126. Statement call discard (2026-12-13, C06)
Self-emit IR vich zero-use assigned call sirf 1 bacha
si (E125 baad), par aam program vich statement-context
user/builtin call result zero-use assigned si (fixture:
user call + ਫਾਈਲਲਿਖੋ dono %t=call). Hun ਬਿਆਨ pre-scan
ikko-call statement pehchanda hai (name, module::name,
generic name<T>, balanced paren string/char/comment
skip naal, phir ';'), ਫੈਕਟਰ flag capture karda hai taan
sirf sab ton bahar wala call bare hunda hai; nested arg
call ate expression-context assigned barkarar. Safe
sites: user/fn-pointer call, pthread_join, read_register,
fma, min/max, ਲਿਖੋ (generic), ਦਲੀਲਗਿਣਤੀ, ਫਾਈਲਲਿਖੋ/
append, text h0-h4. Constructed-result builtin
(ਪੜ੍ਹੋ/ਦਲੀਲ/ਫਾਈਲਪੜ੍ਹੋ) assigned barkarar, kyunki call
temp baad vich insertvalue vich use hunda hai.
pthread_create result hamesha zero-use si, hun har
context vich bare call hai.
Fixture statement bare, nested/expression assigned,
clang -O0/-O2 exit 42 stage0 barabar. Ikko-input
self-emit IR 1,249,124 -> 1,249,118 B (-6, ikko
zero-use call si), zero-use assigned call 1 -> 0.
Self-emit time 30-run interleaved median 70.78 ->
71.00 ms, p25 68.45 -> 68.14, min 66.29 -> 66.41,
noise vich barabar, speed dawa nahi.
Differential cases 683 match 475 both-reject 208
known-gap 0 mismatch 0 elapsed 126.9 s.
Bootstrap byte-identical sha256
284d8267cc40c6d818f5da6f7e5771e14c59235bb0010ddecfbd1fedcdbc6fef,
IR 1,249,118 B, source 518,721 B, stage2 230,120 B.
Cargo lib 110 + bin 11 + 4 + 6 + native 22/22 + 4 pass
(ik vaar sync native test load vich flaky fail hoya,
ikalla ate suite dobara pass).
### E125. Statement write discard (2026-12-13, C06)
Self-emit IR vich zero-use temp def 891, 41,085 B,
saare call (890 nirmal_write + 1 user call);
pure zero-use def koi nahi, side-effect call
barkarar lazmi hai. Statement-context ਲਿਖੋ da
result kade use nahi hunda si, par emitter %t=
assignment paunda si; hun bare call emit hunda
hai (literal ate non-literal dono branch),
expression-context assigned barkarar (fixture
vich statement bare, expression assigned, exit
42 dono raah stage0 barabar).
Ikko-input self-emit IR 1,240,646 -> 1,235,120 B
(-5,526, -0.445%), assigned write call 893 -> 0
self-source vich. Self-emit time 30-run
interleaved median 93.01 -> 92.81 ms, p25
89.88 -> 87.65, min 64.90 -> 61.03, noise vich
barabar, speed dawa nahi.
Differential cases 683 match 475 both-reject 208
known-gap 0 mismatch 0 elapsed 124.9 s.
Bootstrap byte-identical sha256
2aa5f8ae26334608c5c4ebd26d4275b87313361bf9a58cec1efe648e1abd5e5f,
IR 1,237,426 B, source 513,901 B, stage2 225,904 B
(main merge baad dobara measure).
Cargo lib 110 + bin 11 + 4 + 6 + native 22/22 + 4 pass.
### E124. Literal operand, def defer (2026-12-13, C06)
Self-emit IR vich add 0,N literal def 5,839 vaar,
107,327 B (7.9% IR); 4,875 ik-use, 925 zero-use.
Stage0 vich add-0 def 0, literal sidha operand hai.
Hun known-constant temp (<=9-digit literal, char,
ਆਕਾਰ/ਸਥਿਤੀ, fold result) da def emit nahi hunda;
ਅਸਥਾਈਛਾਪੋ operand thaan sidha number chhapda hai.
LHS def site fresh temp hai (flag saaf), naam hi
chhapda hai. Temp 65536 ton uppar ja >9-digit
(wadda i64/u64) purana def raah barkarar, fail-safe.
Ikko-input self-emit IR 1,365,093 -> 1,240,646 B
(-124,447, -9.12%), add-0 def 5,839 -> 11.
Fixture IR 2,958 -> 2,361 B (-20.2%), exit 42 dono
raah (clang -O0/-O2, stage0 barabar). Self-emit time
30-run interleaved median 69.3 -> 67.0 ms (-3.3%),
p25 67.5 -> 66.4, min 66.0 -> 65.4 (loadavg
0.84/2.09/2.60 shared machine). Differential bench
self-emit emitter 67.52 ms, stage0 148.09 ms,
IR emitter 1,240,646 stage0 1,761,415 B.
Differential cases 682 match 474 both-reject 208
known-gap 0 mismatch 0 elapsed 122.3 s.
Bootstrap byte-identical sha256
386249d7dd473a86ba5fdf5a8401f929a6958e5d09a88da2ebee57eb4c015133,
IR 1,240,646 B, source 513,139 B, stage2 225,904 B.
Cargo lib 110 + bin 11 + 4 + 5 + native 22/22 + 4 pass.
### E123. Fused x*a+b range-check (2026-12-13, C06)
Stage0 fused_ax_b mirror: x plain local, a literal
2..10^6, b literal 0..10^6, ikko range-check pair
(lo=ceil(min/a), hi=floor((max-b)/a), bound hisaab
i64 vich) mul+add dono overflow trap karda hai.
Emitter pehlan mul range pair + add icmp (3 icmp,
2 br) paunda si; hun fused pair (2 icmp, 1 br;
unsigned ikko ugt). Mul plain emit hunda hai (wrap
defined hai), trap add ton pehlan fused check naal,
observable behavior ohi. Parser pre-scan pattern-first
hai (lookup sirf match te; pehla lookup-first form
self-emit 94 -> 171 ms kar gaya si, pattern-first +
inline naam scan naal self-emit barabar 68.0 ms dono
median). vk E120 set hi (i32/i16/u8/u16/u32);
i64/u64 fused stage0 karda hai par emitter bound
print gap karke purana raah barkarar, sach note.
Collatz branch IR 1905 -> 1837 B, bench 30-run
interleaved median purana 15.11/15.50, nava
14.92/15.22, stage0 14.81/14.98 ms (loadavg
2.01/4.17/3.17 shared machine; differential runtime
branch stage0 14.19 vs emitter 14.46 ms). Boundary
runtime 630 case (har width, a 2/3/7/1000/10^6 fit
hon te, b 0/1/7/1000, x lo/hi/min/max boundary)
bad 0.
Differential cases 680 match 472 both-reject 208
known-gap 0 mismatch 0 elapsed 142.4 s.
Bootstrap byte-identical sha256
3dc523b51dea1dbdce02043463790195e651fac185db6217299fc861f84ae205,
IR 1,360,935 B, source 511,428 B, stage2 234,096 B.
Cargo lib 110 + bin 11 + 4 + 4 + native 22/22 + 4 pass.
### E109. File append builtin ਫਾਈਲਜੋੜੋ (2026-12-12, N1)
Differential E107 known-gap band: ਫਾਈਲਜੋੜੋ (alias ਫਾਈਲਜੋੜ,
spelling PROPOSED) stage0 + emitter dono vich
(path, text) -> bytes appended ja -1. Host
@nirmal_append_file: O_APPEND|O_CREAT|O_NOFOLLOW, nava
file 0644, symlink/dir/non-regular -1, fsync. Atomic
nahi: mid-write failure te partial append reh sakda hai
(documented; all-or-nothing layi ਫਾਈਲਲਿਖੋ).
Differential: cases 535 -> 545, match 327 -> 334,
both-reject 205 -> 208, known-gap 3 (alloc/quota/DMA
alias, other worker), mismatch 0. Nave case: append
create/existing/empty/symlink/dir/bad-dir/mode 7 match,
arity/type 4 dono-reject (append-builtin case hata).
Bootstrap byte-identical native suite vich barkarar.
### E111. Sync/MMIO proof -O3 + message passing (2026-12-13, N1)

Known-gap 3 (alloc/quota/DMA alias) main te C06 E109 naal
pehlan band si, ready code skip. v0.6-20 partial agge:
stage0 -O3 opt level add; sync, mmio-mock ate nava
sync-mp (release/acquire message passing, bounded spin)
fixtures -O0/-O2/-O3 har ik x5 exit 42, native test 1.29 s.
Real device MMIO hale pending, conformance partial hi hai
127/4/4 of 135, jhootha covered daava nahi.
### E116. Held-out intake validator (2026-12-13, N1)

v0.10-17 deferred -> partial: held-out set 10 -> 16 navi
combination (roman/gurmukhi open/show/delete-confirm/
reported/conditional/negation), native-intake SYNTHETIC
example 4 boli x2 speaker + validator (per-boli >=2
speaker, intake text training ton disjoint, per-boli
score alag, safety invariant). Dialect tests 4 -> 5 pass.
Native-speaker coverage daava nahi; asli held-out
speakers pending.

### E120. Negation corpus 42 -> 54 (2026-12-13, N1)

v0.10-07 partial agge: kade/bilkul/kabhi, Shahmukhi mat,
Devanagari nahi + kholna (nava alias stage0 + selfhost
intent), don't, show/delete negation, double-negation
clarify (guess nahi), scope-delete confirm. Corpus
54/54 pass, safety invariant barkarar. Native corpus
hale pending, conformance partial hi hai, covered
daava nahi. Release publish nahi.

### E121. Atomic exchange parmanu-badlo (2026-12-13, N1)

v0.6-20 partial agge: parmanu-badlo / parmanu-badal
(PROPOSED spelling) atomic exchange stage0 + selfhost
emitter parity, atomicrmw xchg, previous value result.
Spinlock acquire/release 2 thread x2000 + raw-pointer
exchange fixture O0/O2/O3 x5 exit 42 dono stage.
Shared-pointer, bina-unsafe, unknown-order reject.
Real device MMIO hale pending, conformance partial
127/8/0 of 135 barkarar, covered daava nahi.
Release publish nahi.
### E122. Negation infinitive forms 54 -> 66 (2026-12-13, N1)

- Gap: ਵਿਖਾਉਣਾ/ਦਿਖਾਉਣਾ/ਮਿਟਾਉਣਾ/ਹਟਾਉਣਾ (+ Roman vikhana/dikhana/mitana/hatana, Shahmukhi وکھانا/دکھانا/مٹانا/ہٹانا/کھولنا, Devanagari दिखाना/मिटाना/हटाना) verb alias nahi si — "ਨਹੀਂ ਮਿਟਾਉਣਾ" Blocked(Delete) di jagah sirf Abstain aunda si (safe, par intent gum).
- Fix stage0 intent.rs + selfhost intent.nirmal dono: 12 navi negation case sahi intent naal Blocked, act kadey nahi.
- Conformance v0.10-07 partial barkarar 127/8/0 of 135 — every-variant native corpus pending, covered daava nahi.


### E123. Atomic rmw sub/and/or/xor (2026-12-13, N1)

v0.6-20 partial agge: parmanu-ghatao, parmanu-bitt-ate,
parmanu-bitt-jan, parmanu-bitt-vakhh (PROPOSED spellings,
aliases ghata/ate/jan/vakhh) atomicrmw sub/and/or/xor
stage0 + selfhost emitter parity, previous value result.
Two threads fetch-or flags + fetch-sub countdown 4000,
raw-pointer exact previous values, fixture O0/O2/O3 x5
exit 42 dono stage. Shared-pointer, bina-unsafe,
unknown-order reject. Real device MMIO hale pending,
### E124. Atomic compare-exchange parmanu-tulna-badlo (2026-12-13, N1)

v0.6-20 partial agge: parmanu-tulna-badlo / parmanu-tulna-badal
(PROPOSED spelling) strong compare-exchange stage0 + selfhost
emitter parity, cmpxchg, previous value result (success iff
previous == expected). Failure order release-half drop
(acq_rel->acquire, release->monotonic, LLVM rule).
2 thread CAS-retry increment x2000 = 4000 + raw-pointer
success/failure/all-orders fixture O0/O2/O3 x5 exit 42
dono stage. Shared-pointer, bina-unsafe, unknown-order,
wrong-arg-count reject. Real device MMIO hale pending,
conformance partial 127/8/0 of 135 barkarar, covered
daava nahi. Release publish nahi.
### E125. Atomic min/max parmanu-ghhatto-ghhatt/vaddho-vaddh (2026-12-13, N1)

v0.6-20 partial agge: parmanu-ghhatto-ghhatt / parmanu-vaddho-vaddh
(PROPOSED spellings, aliases chhota/vadda) atomicrmw min/max
stage0 + selfhost emitter parity, previous value result.
Signedness operand type ton (smin/smax vs umin/umax), guess
kadey nahi. 2 thread fetch-max race 2000 + fetch-min race 0,
signed negative + unsigned raw fixture O0/O2/O3 x5 exit 42
dono stage. Shared-pointer, bina-unsafe, unknown-order reject.
Real device MMIO hale pending, conformance partial 127/8/0
of 135 barkarar, covered daava nahi. Release publish nahi.


### E126. Negation hargiz/naa/honorific forms (2026-12-13, N1)

v0.10-07 partial agge: negation corpus 66 -> 78 cases.
hargiz (Gurmukhi/Roman/Devanagari/Shahmukhi), naa, roman
honorific kholiyo/vikhaiyo/dikhaiyo/mitaiyo stage0 +
selfhost intent parity, sahi intent Blocked, act kadey
nahi. Native corpus hale pending, conformance partial
127/8/0 of 135 barkarar, covered daava nahi. Release
publish nahi.

### E129. Atomic weak compare-exchange parmanu-kamzor-tulna-badlo (2026-12-13, N1)

v0.6-20 partial agge: parmanu-kamzor-tulna-badlo / -badal
(PROPOSED spelling) weak compare-exchange stage0 + selfhost
emitter parity, cmpxchg weak. Result tarak success hai,
previous value nahi: spurious failure previous-value result
naal distinguish nahi hunda, retry loop lazmi hai. Failure
order release-half drop. 2 thread weak-CAS retry increment
x2000 = 4000 + raw-pointer success/mismatch/orders fixture
O0/O2/O3 x5 exit 42 dono stage. Shared-pointer, bina-unsafe,
unknown-order, wrong-arg-count reject. Real device MMIO hale
pending, conformance partial 127/8/0 of 135 barkarar,
covered daava nahi. Release publish nahi.

### E130. Atomic nand parmanu-bitt-naan (2026-12-13, N1)

v0.6-20 partial agge: parmanu-bitt-naan / parmanu-naan-ate
(PROPOSED spellings) atomicrmw nand stage0 + selfhost
emitter parity, previous value result, new = ~(old & value).
Eh akhri LLVM atomicrmw op si jo bacha si (add/sub/and/or/
xor/xchg/min/max/nand hun saare). Raw exact sequence
(12 nand 10 = -9, nand 0 = -1, nand -1 = 0) + 2 thread
fetch-nand 0 x2000 fixture O0/O2/O3 x5 exit 42 dono stage.
Shared-pointer, bina-unsafe, unknown-order reject. Real
device MMIO hale pending, conformance partial 127/8/0 of
135 barkarar, covered daava nahi. Release publish nahi.

### E131. Negation naanh/manha prohibition forms (2026-12-13, N1)

v0.10-07 partial agge: negation corpus 78 -> 90 cases.
naanh/manha (Gurmukhi/Roman/Shahmukhi/Devanagari) stage0 +
selfhost intent parity, sahi intent Blocked, act kadey
nahi. Native corpus hale pending, conformance partial
127/8/0 of 135 barkarar, covered daava nahi. Release
publish nahi.

### E132. Spin hint ghumm-sanket (2026-12-13, N1)

v0.6-20 partial agge: ghumm-sanket / ghummo-sanket
(PROPOSED spellings) spin-loop hint stage0 + selfhost
emitter parity, no args, no value, x86 PAUSE
(llvm.x86.sse2.pause). Spinlock acquire spins with the
hint, 2 thread x2000 counter exact 4000, fixture
O0/O2/O3 x5 exit 42 dono stage; wrong arg count reject
dono stage. Real device MMIO hale pending, conformance
partial 127/8/0 of 135 barkarar, covered daava nahi.
Release publish nahi.

### E133. Ordered fence arrika(order) (2026-12-13, N1)

v0.6-20 partial agge: arrika() seq_cst barkarar,
arrika(order) acquire/release/acq_rel/seq_cst stage0 +
selfhost emitter parity. Relaxed fence orders nothing,
reject; unknown order te bina-unsafe vi reject, guess
kadey nahi. Message-passing fixture (release fence +
acquire fence, relaxed flag/data) O0/O2/O3 x5 exit 42
dono stage. Real device MMIO hale pending, conformance
partial 127/8/0 of 135 barkarar, covered daava nahi.
Release publish nahi.

### E134. Negation varjia/pabandi corpus 90 -> 102 (2026-12-13, N1)

v0.10-07 partial agge: varjia/pabandi prohibition forms
(PROPOSED) har script (Gurmukhi/Roman/Shahmukhi/
Devanagari) stage0 + selfhost intent parity, sahi
intent Blocked, act kadey nahi. Native corpus hale
pending, conformance partial 127/8/0 of 135 barkarar,
covered daava nahi. Release publish nahi.

### E135. Negation manahi/nikhedhi corpus 102 -> 114 (2026-12-13, N1)

v0.10-07 partial agge: manahi/nikhedhi prohibition forms
(PROPOSED) har script (Gurmukhi/Roman/Shahmukhi/
Devanagari) stage0 + selfhost intent parity, sahi
intent Blocked, act kadey nahi. Native corpus hale
pending, conformance partial 127/8/0 of 135 barkarar,
covered daava nahi. Release publish nahi.

### E136. Storage/global linkage analysis (2026-12-13, C06)

Private storage @gN pehlan hi internal global hai ate
string @sN private unnamed_addr constant hai; public
storage syntax stage0/emitter dono reject karde ne
(E104), is layi external storage hai hi nahi.
Internal storage ikko module andar thread/atomic
access layi safe hai, linkage sirf bahar visibility
rokda hai. Differential linkage section representative
17 + self-emit te verify karda hai ke koi @gN/@sN
external nahi (linkage_cases=18, external_gs=0).
Emitter badlya nahi. Differential cases 762, match 554,
both-reject 208, known-gap 0, mismatch 0, elapsed
193.2 s. Bootstrap byte-identical sha256 ef690d64,
IR 1,191,306 B, source 542,922 B, stage2 228,888 B.
Cargo lib 110 + bin 11 + conformance 4 + dialect 6 +
native 22/22 + text 4 pass.

### E137. Function attributes stage0 parity (2026-12-13, C06)

Stage0 har define ate extern declare te noredzone
nounwind paunda hai (main nounwind), emitter sirf
helpers h0-h5 te paunda si: self-emit 172 define
vicho sirf 7 te nounwind si. Hun har define
noredzone nounwind, extern declare noredzone
nounwind, main nounwind hai. Nirmal vich exception/
unwind hai hi nahi; noredzone kernel/interrupt
context layi safe hai. Builtin declare
(nirmal_write/pthread/malloc/free) stage0 barabar
plain barkarar; readnone/readonly andaze naal nahi
paya (helpers memory read karde ne, user function
da effect prove nahi). Trap alag function nahi,
inline llvm.trap + unreachable hai, noreturn di
lod nahi. Fixture private/public/extern/entry/main
saare attribute form, clang -O0/-O2 exit 42,
stage0 vi 42. Ikko-input self-emit IR
1,191,410 -> 1,194,649 B (+3,239, +0.272%),
binary 228,888 -> 228,880 B (-8). Runtime 30-run
interleaved median 95.16 -> 95.45 ms, p25
93.04 -> 91.91, min 68.81 -> 67.20, load vich
noise barabar, speed dawa nahi. Differential attr
section representative 17 + self-emit har define
nounwind verify karda hai; cases 780, match 572,
both-reject 208, known-gap 0, mismatch 0, elapsed
268.7 s. Bootstrap byte-identical sha256 e081bc3d,
IR 1,194,649 B, source 543,266 B, stage2
228,888 B. Cargo lib 110 + bin 11 + conformance 4
+ dialect 6 + native 22/22 + text 4 pass (do test
load vich flaky fail hoye, dobara pass).

- E136 negation inkaar/asvikaar refusal har script stage0+selfhost, corpus 114 -> 126, Blocked act kadey nahi; conformance 127/8/0 of 135 partial native pending.

### E137. Negation radd/nakaar corpus 126 -> 138 (2026-12-13, N1)

v0.10-07 partial agge: radd/nakaar refusal forms
(PROPOSED) har script (Gurmukhi/Roman/Shahmukhi/
Devanagari) stage0 + selfhost intent parity, sahi
intent Blocked, act kadey nahi. Native corpus hale
pending, conformance partial 127/8/0 of 135 barkarar,
covered daava nahi. Release publish nahi.
### E138. Parameter/return attributes (2026-12-13, C06)

Stage0 ate emitter dono parameter attribute 0 san
(self-source 172 define, stage0 331 param, emitter
332 param; noundef/signext/zeroext/dereferenceable/
nonnull/align/readonly saare 0). Hun sirf internal
define te attribute ne: har param noundef, non-void
return noundef, narrow signed (i8/i16) signext,
unsigned/bool (u8/u16/i1) zeroext, reference param
(&scalar) nonnull dereferenceable(inner size) align
(inner align). Public/entry/interrupt/drop/extern/
main plain barkarar, bahar wala caller promise nahi
karda. noundef prove hoya hai: local decl
initializer lazmi (uninit dono raah reject), storage
zero-init, struct/enum saare field insertvalue baad
hi value banda hai, non-void return har raah lazmi.
Raw ptr/fn-ptr/DMA te nonnull nahi, oh null ho sakde
ne; readonly/nocapture andaze naal nahi paya.
Fixture narrow signed/unsigned/bool + reference +
public, clang -O0/-O2 exit 42, stage0 vi 42.
Ikko-input self-emit IR 1,200,234 -> 1,204,346 B
(+4,112, +0.343%), binary 228,920 -> 228,920 B
barabar. Runtime 30-run interleaved median 70.00 ->
70.71 ms, p25 68.32 -> 67.93, min 67.49 -> 67.05,
noise barabar, speed dawa nahi; fayda optimizer nu
sahi jaankari hai, measure hoya speed fayda nahi.
Differential paramattr section representative 17 +
self-emit verify karda hai internal param saare
noundef (337) ate external define te noundef nahi;
cases 798, match 590, both-reject 208, known-gap 0,
mismatch 0, elapsed 253.7 s. Bootstrap
byte-identical sha256 12d85a2b, IR 1,204,346 B,
source 545,880 B, stage2 228,912 B. Cargo lib 110 +
bin 11 + conformance 4 + dialect 6 + native 22/22 +
text 4 pass.

### E139. Load/store alignment (2026-12-13, C06)

Stage0 self-source te load 9,325 vicho sirf 22
align (i8 byte load, align 1), store 3,249 align 0,
alloca 1,558 align 0, noundef load 0; storage
global 206 align 4 si. Emitter load 9,324 / store
3,248 / alloca 1,557 align 0, global align 0 si;
atomic/volatile load/store align pehlan ton si.
Har load/store/alloca align + noundef load
(!noundef metadata) transform measure kita:
IR 1,204,346 -> 1,429,273 B (+18.7%), binary
228,912 -> 228,920 B (+8), runtime 30-run
interleaved median 69.52 -> 70.09 ms noise —
reject, compact IR kharab hunda hai ate mem2reg
(E131) zyada load hata hi dinda hai. Ship sirf
storage global element align stage0 parity
(i32 align 4, i64 align 8, u8 align 1), atomic
access layi alignment pakka. Fixture storage
i32/i64/u8 + atomic load/store, clang -O0/-O2
exit 42, stage0 vi 42. Ikko-input self-emit IR
1,204,610 -> 1,206,258 B (+1,648, +0.137%,
206 x 8 B), binary 228,920 barabar dono. Runtime
30-run interleaved median 71.56 -> 70.31 ms,
p25 68.89 -> 68.53, min 67.94 -> 67.36, noise
barabar, speed dawa nahi. Differential align
section representative 17 + self-emit verify
karda hai har @g global align naal (209) ate
atomic/volatile align bina koi nahi; cases 816,
match 608, both-reject 208, known-gap 0,
mismatch 0, elapsed 127.1 s. Bootstrap
byte-identical sha256 706141ea, IR 1,206,258 B,
source 546,121 B, stage2 228,912 B. Cargo lib
110 + bin 11 + conformance 4 + dialect 6 +
native 22/22 + text 4 pass.
- E138 negation rok/thahir stop har script stage0+selfhost, corpus 138 -> 150, Blocked act kadey nahi; conformance 127/8/0 of 135 partial native pending.
- E139 negation ruk/band stop har script stage0+selfhost, corpus 150 -> 162, Blocked act kadey nahi; conformance 127/8/0 of 135 partial native pending.

### E140. Branch weight / cold trap path (2026-12-13, C06)

Stage0 ate emitter dono te !prof branch_weights 0
si. Self-emit vich trap br 2,249 / 5,741 cond br,
133 function vich shared trap block. !prof
transform measure kita (har trap br te ,!prof !0
ate ikko metadata node): IR 1,206,258 ->
1,226,538 B (+20,280, +1.68%), binary 228,912 B
barabar dono, runtime 30-run interleaved median
96.32 -> 96.61 ms, p25 94.11 -> 93.84, min
67.20 -> 67.81, noise barabar -- reject, compact
IR kharab hunda hai ate fayda measure nahi hoya.
Wajah: trap layout pehlan hi cold hai -- har trap
br da normal target agla label fallthrough hai
(2,249/2,249) ate shared trap block function de
akheer te hai (133/133), is layi clang nu weight
di lod nahi pai. Fixture overflow trap exit 132
(SIGILL) clang -O0/-O2 ate stage0 barabar, normal
fixture exit 42 teeno. Differential cold section
representative 17 + self-emit verify karda hai
trap br fallthrough ate trap block function-end,
!prof bina (trap_br_total 2,264); cases 834,
match 626, both-reject 208, known-gap 0,
mismatch 0, elapsed 135.5 s. Bootstrap
byte-identical sha256 706141ea, IR 1,206,258 B,
source 546,121 B, stage2 228,912 B. Cargo lib
110 + bin 11 + conformance 4 + dialect 6 +
native 22/22 + text 4 pass.

### E141. Loop metadata / vectorize (2026-12-13, C06)

Stage0 ate emitter dono te !llvm.loop metadata 0
si. Array bench (benchmarks/src/array.nirmal)
clang -O2 te bina metadata hi vectorize hunda
hai: emitter IR 2 loop vectorized (width 4,
interleave 2, -Rpass=loop-vectorize remark),
stage0 IR 1; sirf outer pass loop nahi hunda.
Checked overflow/bounds trap wala inner sum loop
vi vectorize hunda hai. Har backedge br te
!llvm.loop vectorize.enable transform measure
kita: array IR 2,331 -> 2,438 B, self-emit IR
1,206,258 -> 1,209,823 B (+3,565, +0.30%, 250
backedge), vectorized ginati ohi 2, clang
transform-warning dinda hai (force hoya outer
loop vi nahi vectorize hunda). Wadda array bench
(200,000 pass, exit 11 teeno) 30-run interleaved
do vaar: stage0 median 669.49/595.93 ms, emitter
381.83/319.70 ms, metadata 398.06/315.91 ms,
load/throttle vich noise barabar, metadata da
fayda measure nahi hoya -- reject, compact IR
kharab hunda hai. Wajah: clang cost model aap
vectorize kar dinda hai, hint di lod nahi pai.
Differential loop section representative 17 +
self-emit te !llvm.loop 0 ate backedge ginati
verify karda hai (loop_cases 18, backedge_total
257), ate array bench te clang -Rpass naal
emitter vectorized loop >= 1 proof har vaar
banda hai (stage0 1, emitter 2); cases 853,
match 645, both-reject 208, known-gap 0,
mismatch 0, elapsed 132.4 s. Bootstrap
byte-identical sha256 706141ea, IR 1,206,258 B,
source 546,121 B, stage2 228,912 B. Cargo lib
110 + bin 11 + conformance 4 + dialect 6 +
native 22/22 + text 4 pass.
- E141 negation hatt/hatto stop har script stage0+selfhost, corpus 162 -> 174, Blocked act kadey nahi; conformance 127/8/0 of 135 partial native pending.

### E142. Restrict/noalias &ਬਦਲ param reject + conflicting-arg fix (2026-12-13, C06)

&ਬਦਲ exclusive borrow hai, par noalias guarantee
saaf nahi mili. Stage0 checker majboot hai
(active borrow conflict, reborrow suspension,
conflicting borrowed arguments v0.5-07 E111
reject), par do suraakh mile: (1) emitter ikko
call vich conflicting temporary borrow accept
karda si -- f(&ਬਦਲ x, &ਬਦਲ x), f(&ਬਦਲ x, &x),
reborrow f(&ਬਦਲ *r, &ਬਦਲ *r) saare stage0 reject
par emitter IR bana dinda si; (2) stage0 raw
pointer alias f(&ਬਦਲ x, p) jithe p: *ਬਦਲ ਪੂਰਨ੩੨
= &ਬਦਲ x hai accept karda hai, matlab language
guarantee adhuri hai (emitter oh form reject
karda hai, par noalias da vaada har accepted
program te pakka nahi). Shared & te noalias
bilkul nahi la sakde, shared alias jaiz hai.
Fix ship kita: emitter call-frame temporary borrow
registry (owner + exclusive, nested call andar
wale frame vich sequential), conflicting
arguments hun dono-reject stage0 barabar;
shared+shared ate nested-call borrow match,
fixture exit 42. Noalias transform reference-
heavy loop bench (a/b &ਬਦਲ ਪੂਰਨ੩੨, 2000 call x
100000 iteration, exit 42 dono) 30-run
interleaved do vaar: plain median 620.49/598.23
ms, noalias 622.05/607.31 ms, binary 22,296 B
barabar, IR 2,545 -> 2,561 B -- fayda measure
nahi hoya, reject. Differential noalias section
representative 17 + self-emit te noalias/restrict
0 verify karda hai (noalias_cases 18), borrow
synthetic arg-conflict 3 dono-reject + shared-
shared/nested 2 match add; cases 876, match 665,
both-reject 211, known-gap 0, mismatch 0,
elapsed 129.8 s. Bootstrap byte-identical
sha256 7bb5ec31, IR 1,210,366 B, source
548,232 B, stage2 228,976 B. Cargo lib 110 +
bin 11 + conformance 4 + dialect 6 + native
22/22 + text 4 pass (E142 native assert add).
- E142 negation rehndo/chhaddo leave-it har script stage0+selfhost, corpus 174 -> 186, Blocked act kadey nahi; conformance 127/8/0 of 135 partial native pending.

### E143. Borrow differential gehara + held-borrow fix (2026-12-13, C06)

Borrow conflict hor context probe kite (84 case):
struct/enum/storage literal borrow, match arm,
assignment, return, nested expression. Struct/
enum/storage ref field/payload/element dono-reject
(scalar-only), match arm held conflict dono-reject,
generic/fn-pointer arg conflict dono-reject pehlan
hi san. Emitter accept karda si jithe stage0
reject: held borrow (shared/mut/copy) wale local
te sidha assign x=42, held reborrow parent use
(*r read, *r=42, parent call, sibling reborrow,
parent assign), param reborrow held parent use,
dangling reborrow return ate copy return. Stage0
accept karda si jithe emitter reject: *(expr)
temporary deref (*(&x), *(&ਬਦਲ x)+*(&x)), returned
borrow owner (stage0 checker returned borrow track
nahi karda -- known-gap sach, emitter hun stage0
barabar accept karda hai, guarantee da daava
nahi). Fix: parent-chain owner tracking
(ਸਥਾਨਕਮਾਪਾ + ਉਧਾਰਟਕਰਾਅ ancestor-aware check),
assign/decl/return register saaf + copy owner
propagation, call arg register bacha/wapas,
*(expr) deref factor. Differential borrow
synthetic 28 case add (11 match exit 42, 17
dono-reject); cases 904, match 676, both-reject
228, known-gap 0, mismatch 0, elapsed 180.0 s
(merged main te). Bootstrap byte-identical
sha256 62ebab2e, IR 1,226,811 B, source
557,865 B, stage2 233,192 B. Cargo lib 110 +
bin 11 + conformance 4 + dialect 6 + native
22/22 + text 4 pass (E143 native assert add).

### E145. Ownership/move differential gehara + moved-holder fix (2026-12-13, C06)

Move baad use hor context probe kite (81 case):
call arg, struct/enum literal, loop, branch ikko
side move, match arm, copy type (scalar/text/
struct/enum/shared) use-after-bind/call. Copy
type match pehlan hi san; move-only (&mut/DMA/
droppable ਸਫਾਈ) branch/match-arm/two-arg use
dono-reject pehlan hi san. Tin diff mile:
(1) emitter self-assign move-only (r=r, a=a, t=t)
baad use accept karda si, stage0 reject;
(2) call-arg move baad owner use (write/shared/
&mut, cond/nested/decl/assign context) emitter
reject karda si, stage0 accept (v0.5-06 borrow
call baad khatam); (3) bare naam eval (r;, t;)
emitter moved gin ke baad wala use reject karda
si, stage0 eval move nahi karda. Fix: conflict
scan (ਉਧਾਰਟਕਰਾਅ, borrow creation, owner read,
assign held check, fused scan) moved holder nu
chhad dinda hai, self-assign move-only baad
binding moved rehnda hai, bare naam eval &mut/DMA
da moved jhanda wapas saaf karda hai (droppable
eval dono-reject barkarar). Loop vich move dobara
iteration te linear checker dono accept karde ne
-- known-gap sach, guarantee da daava nahi.
Differential borrow synthetic 21 case add (12
match exit 42, 9 dono-reject); cases 925, match
688, both-reject 237, known-gap 0, mismatch 0,
elapsed 242.9 s. Bootstrap byte-identical sha256
aeeeec71, IR 1,233,826 B, source 560,319 B,
stage2 233,192 B. Cargo lib 110 + bin 11 +
conformance 4 + dialect 6 + native 22/22 + text 4
pass (E145 native assert add).

### E146. Drop/cleanup differential gehara + temp-field fix (2026-12-13, C06)

ਸਫਾਈ/drop context probe kite (57 case): early
return, break/continue, nested scope, move baad
drop, overwrite, param/return owner, match arm,
two type, alias, trap raah, double drop. Cleanup
log order scope-reverse/early-return/break/
overwrite/param/match-arm saare match pehlan hi
san; loop-body owner, droppable struct-field/
enum-payload dono-reject pehlan hi san; trap raah
(overflow/div-zero) cleanup dono nahi chalande,
signal+stdout barabar. Chaar diff mile:
(1) bare droppable temp statement (struct literal
ja call result) emitter accept karke drop leak
karda si, stage0 reject; (2) droppable storage
element emitter accept karda si (global owner drop
kadey nahi, overwrite double ownership), stage0
reject; (3) ਸਫਾਈ galat signature (0/2 param,
return type) emitter accept karda si, stage0
reject; (4) temporary struct field access
(literal/call/paren .field) emitter reject karda
si, stage0 accept. Fix: bare droppable result
statement reject, registration baad droppable
storage scan reject (typed storage emitter-ahead
barkarar), ਸਫਾਈ signature pakka (ikko param, ohi
struct kism, return type nahi), ਅਸਥਾਈਖੇਤਰ helper
naal temp .field extractvalue. Temp owner field
access te drop dono leak karde ne -- known-gap
sach, guarantee da daava nahi. Bare scalar literal
statement (42;) stage0 accept emitter reject,
eh slice ton bahar known-gap sach.
Differential borrow synthetic 23 case add (14
match, 9 dono-reject); cases 948, match 703,
both-reject 245, known-gap 0, mismatch 0,
elapsed 207.1 s. Bootstrap byte-identical sha256
b459ebe7, IR 1,239,879 B, source 563,350 B,
stage2 233,216 B. Cargo lib 110 + bin 11 +
conformance 4 + dialect 6 + native 22/22 + text 4
pass (E146 native assert add).
### E148. Bare expression statement (2026-12-13, C06)

Bare expression statement probe kite (46 case):
literal (int/neg/text/bool/float/char/hex),
binary/compare/paren, field, storage index, deref,
borrow, side-effect order, trap, block/loop/match-arm
andar. Stage0 saare accept karda si, emitter sirf
naam-naal shuru hon wale statement accept karda si
(42; "x"; 1+2; s.a; g[0]; *r; &x; saare reject) --
E146 da known-gap. Fix: expression-statement tail
ikko ਪ੍ਰਗਟਾਵਾਬਿਆਨ helper vich; non-naam shuruaat
sidha othe, field/storage/deref assign branch
pre-scan naal sirf = wale te chalday ne (== bare
expression hai). Eval + discard: side-effect order
ate trap (div-zero signal) barabar, pure literal
known-constant hai is layi zero extra IR (396 B
barabar), text literal +114 B emitter (stage0
+300 B) sach. Bare droppable temp/paren, empty
statement, unknown naam, literal-assign dono-reject
barkarar.
Differential borrow synthetic 13 case add (9 match,
4 dono-reject); cases 961, match 712, both-reject
249, known-gap 0, mismatch 0, elapsed 174.8 s.
Bootstrap byte-identical sha256 b22c163c, IR
1,246,683 B, source 567,421 B, stage2 233,216 B.
Cargo lib 110 + bin 11 + conformance 4 + dialect 6
+ native 22/22 + text 4 pass (E148 native assert
add).

### E149. Assignment target differential (2026-12-13, C06)

Assignment target probe kite (81 case): field
basic/chain/generic/immutable/param/unknown/type,
storage index expr/var/order/outside-unsafe/type/
whole, deref expr/paren/shared/type, paren target,
compound (+=/-=/*=), chained, tuple, assign-as-expr,
call-result, match-binding, param, width/bool/text
mismatch, whole struct/enum, RHS order, OOB/neg
index trap. Ikko diff labhya: (p.x) = ... paren
field assign stage0 accept karda si (nested paren,
spaces, generic, loop andar vi), emitter reject
karda si. Fix: statement pre-scan (ਪੈਰਨਡੂੰਘਾਈ
ginati samet) pehchan ke aam field-assign raah te
paunda hai, band paren kha ke; immutable/type/
unknown field dono-reject barkarar. Compound,
chained, tuple, assign-as-expr, paren-var,
paren-storage, paren-deref, field-chain (nested
struct field) dono-reject barkarar sach. Storage
index/RHS side-effect order ate OOB trap signal
barabar. Fixture clang -O0/-O2 exit 42 stage0 barabar.
Differential 15 case add (4 match, 11 dono-reject);
cases 976, match 716, both-reject 260, known-gap 0,
mismatch 0, elapsed 183.5 s.
Bootstrap byte-identical sha256 0e247db9, IR
1,250,609 B, source 570,138 B, stage2 237,312 B.
Cargo lib 110 + bin 11 + conformance 4 + dialect 6
+ native 22/22 + text 4 pass (E149 native assert
add).

### E151. Declaration differential (2026-12-13, C06)

Declaration probe kite (146 case): shadow same/
nested/param/match-binding, type annotation
mismatch/width/float/bool/struct/ref, inferred
text/float/bool/char/call, multiple comma, tuple
pattern, bina initializer, const expr initializer
(overflow/div-zero samet), generic struct/call decl,
top-level decl. Do diff labhe: (1) stage0 reserved
shabad (parser.rs list 110) identifier nahi ban
sakde, emitter decl/param/fn/struct/enum/field/
variant/match-binding/module/import/storage/generic
naam te generic type-param accept karda si (39+
emitter-only case); hun ਰਾਖਵਾਂਸ਼ਬਦਹੈ helper har
registration site te reject karda hai. (2) &ਬਦਲ
annotation & init naal (mutability upgrade) ate
& annotation &ਬਦਲ init naal emitter accept karda
si; hun dono-reject stage0 barabar, raw ptr
coercion (* annot & init, & annot *ਬਦਲ init)
barkarar match. Shadow same-scope/nested/param,
no-init, comma multi-decl, tuple pattern dono-reject
barkarar sach. E138 native fixture da fn naam
ਸਾਂਝਾ reserved si (stage0 vi reject karda si), hun
ਸਾਂਝਾਕੰਮ hai. Fixture clang -O0/-O2 exit 42 stage0
barabar. Differential 22 case add (5 match, 17
dono-reject); cases 998, match 721, both-reject
277, known-gap 0, mismatch 0, elapsed 182.5 s.
Bootstrap byte-identical sha256 67c59edb, IR
1,288,903 B, source 584,046 B, stage2 241,440 B.
Cargo lib 110 + bin 11 + conformance 4 + dialect 6
+ native 22/22 + text 4 pass (E151 native assert
add).

### E152. Function signature differential (2026-12-13, C06)

Signature probe kite (76 case): duplicate param
naam, return type mismatch har raah (branch/loop/
match/width/struct/ref-local), missing return path,
void return value/use, param/return type unknown,
param default/vararg/array/fn type, generic bound/
dup-tparam/unused/ret-only/wrong-targ, extern
signature (body/no-semi/unknown/generic/dup-decl/
plus-def), duplicate fn def, entry signature
(ਮੁੱਖ param/void/text/bool/i64/u32/i8/generic/
public/interrupt, custom --entry), call arg
count/type. Do diff labhe: (1) default ਮੁੱਖ entry
signature emitter check nahi karda si — param wala
ਮੁੱਖ exit 0 garbage, void ਮੁੱਖ exit 1, bool/i64/
u32/i8 return ਮੁੱਖ accept, ਵਿਘਨ ਮੁੱਖ segfault
(exit -11) si, stage0 saare reject karda hai
(check.rs entry rule: param 0, return ਪੂਰਨ੩੨);
--entry wala pakka check pehlan hi si, hun default
ਮੁੱਖ te vi ohi hai (ਪਹੁੰਚਜਾਂਚ vich ਪ੍ਰਵੇਸ਼ਲੰਬਾਈ
shart hati). (2) ਬਾਹਰੀ decl duplicate param naam
stage0 accept karda hai (param naam ignore hunde
ne, body hai hi nahi), emitter reject karda si;
hun match, reserved param naam dono-reject
barkarar. Baaki saare case pehlan hi match ja
dono-reject san. Fixture extern-dup-param clang
-O2 exit 42 stage0 barabar. Differential 21 case
add (4 match, 17 dono-reject); cases 1019, match
725, both-reject 294, known-gap 0, mismatch 0,
elapsed 146.0 s. Bootstrap byte-identical sha256
d6b2099d, IR 1,288,924 B, source 584,572 B,
stage2 241,440 B. Cargo lib 110 + bin 11 +
conformance 4 + dialect 6 + native 22/22 + text 4
pass (E152 native assert add). Note: N1 da vi E152
draft PR #323 hai, number takraav merge vele
resolve hovega.

### E153. Call site differential (2026-12-13, C06)

Call site probe kite (162 case): arg count/type har
position, width literal (i64/i8/u32 bounds), generic
targ inference (bool/text/char/struct/enum literal
match; int/float literal, var, call, wrapper &T
dono-reject), fn-pointer call (count/type/sig/ret
mismatch, param-position, 5/6 param), method-style
dono-reject, recursion/mutual/forward, arg eval
order side-effect + trap-after-side signal barabar,
builtin/enum-ctor arg check, trailing comma/named
arg dono-reject. Tin diff labhe: (1) fnptr
signature non-scalar param/result (ਲਿਖਤ/ਬਣਤਰ/ਚੋਣ/
&T/ਡੱਬਾ<T>) ate 7 param emitter accept karda si,
stage0 v0.5-16 scalar param <=6 ate scalar/unit
result reject karda hai; hun ਕਿਸਮਪੜ੍ਹੋ vich ohi
check hai. (2) fnptr call literal arg param width
naal coerce nahi hunda si — i64/i8/i16/u8/u16/
u32/u64/f32/isize/usize literal reject si, sidha
call ate variable arg theek san; hun ਉਮੀਦਕਿਸਮ
signature ton aunda hai, literal match exit 42.
(3) storage element ਬਣਤਰ/&T/ਕੰਮਪਤਾ decl-only
emitter accept karda si (use-site pehlan hi reject
si); hun scalar-only (ਲਿਖਤ samet) stage0 barabar.
Differential 21 case add (6 match, 15 dono-reject);
cases 1040, match 731, both-reject 309, known-gap
0, mismatch 0, elapsed 249.4 s. Bootstrap
byte-identical sha256 b7f59f1e, IR 1,291,936 B,
source 585,927 B, stage2 241,440 B. Cargo lib 110
+ bin 11 + conformance 4 + dialect 6 + native
22/22 + text 4 pass (E153 native assert add).

### E156. Operator precedence differential (2026-12-13, C06)

Operator probe kite (195 case): har operator jodi
precedence, associativity (sub/div/mod/shift/
bitwise), unary chain, comparison chain, shift/add,
bitwise/comparison (C ton alag), and/or mix,
deref/field/index/call postfix, float/text,
short-circuit order, generic < ambiguity. Panch
diff labhe: (1) ==/!= rel ton hethaan hai par
emitter ikko ਤੁਲਨਾ si — a<b==ਸੱਚ, ਸੱਚ==a<b,
a==b==ਸੱਚ, text "a"<"b"==ਸੱਚ reject hunde san;
hun eq left-assoc loop, rel ikko vaar, chained
rel a<b<c dono-reject barkarar. (2) ! poori
comparison khanda si — !a<b ate !a==b emitter
accept karda si (stage0 reject), hun ! ਫੈਕਟਰ
vich unary hai; !(a<b) ate (a<b)==ਸੱਚ match
(paren condition scan ਫੈਕਟਰ vich aaya).
(3) - -a/-~a/-*r ate - 42/- /*x*/ 42 reject
hunde san — negative literal hun sirf digit
agge hove taan ਸ਼ਾਬਦਿਕ raah, baki unary neg
recursion, MIN literal range barkarar.
(4) block comment /* */ emitter vich hai hi
nahi si; ਖਾਲੀਥਾਂ vich stage0 lexer barabar
non-nested skip hai. (5) generic fn naam shadow
local (ਬਦਲ ਪਛਾਣ=1; ਪਛਾਣ<2) generic call samajh
ke reject hunda si; hun angle baad '(' na hove
taan comparison hai, dono generic scan vich,
andar wala generic call vi collect hunda hai.
Differential 28 case add (23 match, 5
dono-reject); cases 1068, match 754, both-reject
314, known-gap 0, mismatch 0, elapsed 180.9 s.
Bootstrap byte-identical sha256 e643751d, IR
1,298,208 B, source 591,375 B, stage2 237,312 B.
Cargo lib 110 + bin 11 + conformance 4 + dialect
6 + native 22/22 + text 4 pass (E156 native
assert add). Note: N1 de E154/E155 weekday
branch han, is layi number E156 rakheya.

### E157. Lexer differential (2026-12-13, C06)

Lexer probe kite (112 case): comment har thaan
(decl/param/string andar/unterminated/nested),
whitespace tab/CR/CRLF/formfeed/BOM/NBSP/ZWSP,
semicolon optional/double/trailing comma,
identifier unicode (ascii/Gurmukhi/nukta/emoji/
Devanagari/mixed/ZWJ/combining), underscore
number har form. Panch diff labhe: (1) block
comment sirf ਖਾਲੀਥਾਂ chhad da si; template/body/
string pre-scan sirf line comment chhad de san —
ਕੰਮ/*c*/ਮੁੱਖ, block andar } ja quote, generic
call vich block stage0 accept par emitter reject,
ate file akheer unterminated block emitter accept
karda si (stage0 reject). Hun ਟਿੱਪਣੀਸਾਫ਼ ikko
preprocess pass comment byte space kar dinda hai
(string/char andar comment nahi banda, newline ate
position barkarar), unterminated dono-reject.
(2) formfeed stage0 whitespace hai, emitter nahi
si; line comment CR te vi band hunda hai.
(3) underscore number emitter vich hai hi nahi
si — 4_2/0x2_a/0b1010_10/4_2.5_5/੪_੨/storage
size 4_2 hun stage0 barabar; 4__2/42_/0x_2a
dono-reject barkarar, float 42_.5/42.5_ stage0
barabar accept. (4) identifier har byte >= 128
naam si — Devanagari/emoji/ZWJ/combining-start/
mixed-script (xਨਾਮ) emitter accept karda si,
stage0 reject; hun codepoint charset stage0
lexer barabar (mangled __g<digits> suffix andar
wala naam exempt). Ulta ੲ/ੳ/ੴ naam reject hunde
san kyunki digit-start check sirf e0 a9 vekhda
si; hun teeja byte a6-af pakka hai.
(5) raw ptr deref (*p, *(expr), *p =) ਅਸੁਰੱਖਿਅਤ
ton bahar emitter accept karda si; hun stage0
E112 barabar dono-reject, borrow deref bahar
barkarar match. Differential 28 case add (17
match, 11 dono-reject); cases 1096, match 771,
both-reject 325, known-gap 0, mismatch 0,
elapsed 208.1 s. Bootstrap byte-identical
sha256 21d0289d, IR 1,329,316 B, source
604,379 B, stage2 237,344 B. Cargo lib 110 +
bin 11 + conformance 4 + dialect 6 + native
22/22 + text 4 pass (E157 native assert add).

### E159. Numeric literal differential (2026-12-13, C06)

Numeric literal probe kite (240 case): float
exponent (dot samet/bina, upper E, sign, underscore
har thaan, overflow/underflow/subnormal, f32/f64
max boundary), hex-float, int suffix, leading zero,
radix 0o/0x/0b upper-lower, underscore har thaan,
Gurmukhi digit (int/float/hex/mixed script), char
escape (n/t/r/0/backslash/quote/x/u/u-brace) ate
char context (eq/order/param/struct/match), literal
context (match pattern, storage size, call arg
width). Chaar diff labhe: (1) f32 literal overflow
3.4028235e38 emitter accept karda si (clang fadd
float max te round kar dinda hai), stage0 f64 parse
karke f32 max ton vadda reject karda hai; hun
f64-midpoint threshold (34028234663852887870117011
40963097780224 x 10^38, tie max wal) digit-by-digit
compare reject hai, 3.4028234663852887e38 match
barkarar. (2) int/hex literal float wal u64 max ton
vadda (18446744073709551616, 0x1p64 form) emitter
accept karda si, hun dono-reject stage0 barabar.
(3) leading-zero int 000...42 ate 000127 i8 emitter
reject karda si (digit-count limit), stage0 accept;
hun ਅੰਕਸੀਮਾ leading zero chhad da hai, narrow width
value check hai, v accumulation value-cap hai taan
000...127 da value sahi bande. (4) char '"' ikalla
tin scan (main string collect, ਸਰੀਰਛੱਡੋ, token scan)
vich string shuru ban ke unterminated reject hunda
si, do '"' hon te pair ban janda si; hun ਅੱਖਰਛੱਡੋ
helper char literal skip karda hai. Exponent bina
dot (1e2), .5, 5., suffix (42i32), hex-float
(0x1p4), char \x escape, mixed digit 4੨ dono-reject
barkarar. Differential 24 case add (13 match, 11
dono-reject); cases 1120, match 784, both-reject
336, known-gap 0, mismatch 0, elapsed 169.4 s.
Bootstrap byte-identical sha256 65ac0eee, IR
1,343,284 B, source 610,868 B, stage2 237,400 B.
Cargo lib 110 + bin 11 + conformance 4 + dialect
6 + native 22/22 + text 4 pass (E159 native assert
add). Fixture char '"'/f32 midpoint/leading-zero
i8 exit 42 clang -O0/-O2/stage0 barabar.

### E160. String literal differential (2026-12-13, C06)

String literal probe kite (76 case): escape har
kisam (n/r/t/backslash/quote valid; squote/0/a/b/e/
f/v/x/u/U/space/dollar/brace dono-reject), raw string
r""/r#""# dono-reject, interpolation {x}/${x} akhar
literal match (feature hai hi nahi), adjacent string
ate multiline/CRLF/tab/NUL/FF/VT/ESC literal dono-
reject, U+2028/U+2029/BOM/ZWJ/emoji-ZWJ match,
invalid UTF-8 (0xFF/overlong/surrogate bytes/
truncated/lone continuation/U+110000 bytes, comment
ate bahar vi) dono-reject pehlan hi, char escape
u{...} 6-digit max match 7-digit/empty/underscore/
nobrace dono-reject. Tin diff labhe: (1) C1 control
U+0080..U+009F string andar emitter accept karda si
(byte scan sirf c<32/127 rokda si), stage0 is_control
reject karda hai; hun collect scan C2 80..9F byte
jodi reject karda hai, NBSP (C2 A0) match barkarar.
(2) char literal DEL (U+007F) ate C1 emitter accept
karda si, hun literal raah reject; escape \u{7f}/
\u{85} dono accept barkarar (stage0 escape scalar
check hai, control check sirf literal te hai).
(3) string table cap 4096 si: 5000 statement string
stage0 accept, emitter reject karda si; chaar table
16384 kite, 16384 statement match, stage2 binary
size barabar 237,400 B (BSS). Known-gap sach:
expression height limit stage0 E115 emitter vich hai
hi nahi (300-term + chain stage0 reject, emitter
accept) ate 16384 ton zyada string cap barkarar hai;
dono agle slice candidate ne. Differential 15 case
add (5 match, 10 dono-reject); cases 1135, match 789,
both-reject 346, known-gap 0, mismatch 0, elapsed
279.8 s (load). Bootstrap byte-identical sha256
58474185, IR 1,344,394 B, source 611,632 B, stage2
237,400 B. Cargo lib 110 + bin 11 + conformance 4 +
dialect 6 + native 22/22 + text 4 pass (E160 native
assert add). Fixture interpolation/NBSP/char escape
DEL-C1 exit 42 stage0 barabar.
### E161. Expression height/nesting limit (2026-12-13, C06)

Stage0 E115 limit emitter vich hai hi nahi si:
height > 256 ja nesting > 256 reject stage0 karda
si, emitter 300-term + chain, 300 paren, 300
unary, 300 call nest, 300 if-block saare accept
karda si (E160 known-gap). Probe boundary pakki
kiti: chain 257 term ok/258 reject (height 256),
paren/unary/call 256 ok/257 reject, right-nest
1+(1+...) 128 ok/129 reject (nesting 2/level),
&&/||/== chain 257/258, if-block 256/257,
else-if 255/256, unsafe 256/257, call(chain256)
ok/call(chain257) reject, (chain200)+(chain200)
ok (height max hai, sum nahi). Fix: ਫੈਕਟਰ wrapper
frame-stack (ਉਚਾਈਢੇਰ) andar wale subexpression di
vad ton vad height rakhda hai — call/struct/
variant/index/unary vad+1, paren andar wali hi,
leaf 0, borrow/deref/negative-literal 1, field
access har field +1 (ਅਸਥਾਈਖੇਤਰ ginanda hai);
precedence loop (ਸ਼ਰਤ/ਅਤੇਸ਼ਰਤ/ਤੁਲਨਾਕਦਮ/ਬਿਟ*/ਜੋੜ/
ਸ਼ਿਫਟ/ਗੁਣਾ) height max+1 karke >256 reject karda
hai; nesting ਫੈਕਟਰ recursion + binary rhs
ginanda hai (stage0 d ton ik vadha, seema 257);
block depth ਬਲਾਕ recursion + else-if recursion
ginanda hai (function body 1, seema 257). Self-
source depth seema ton bahut hethaan hai, bootstrap
byte-identical sha256 e2a2524b, IR 1,362,463 B,
source 622,522 B, stage2 241,672 B. Differential
22 case add (11 match, 11 dono-reject); cases
1157, match 800, both-reject 357, known-gap 0,
mismatch 0, elapsed 217.6 s. Cargo lib 110 + bin
11 + conformance 4 + dialect 6 + native 22/22 +
text 4 pass (E161 native assert add: chain 257/
paren 256 ok, chain 258/if-block 257 reject).
Known-gap sach: match nesting dono pehlan hi
reject karde ne (binding shadow/cap), type
nesting generic/ref dono-reject pehlan hi si;
16384 ton zyada string cap barkarar hai.
- E143 negation baskaro/baskar enough-stop har script stage0+selfhost, corpus 186 -> 198, Blocked act kadey nahi (joined token hi, bare bas ambiguous); conformance 127/8/0 of 135 partial native pending.
- E144 negation bandkaro/bandkar stop-do har script stage0+selfhost, corpus 198 -> 210, Blocked act kadey nahi (joined token hi); conformance 127/8/0 of 135 partial native pending.
- E145 negation thammo/thamm halt har script stage0+selfhost, corpus 210 -> 222, Blocked act kadey nahi; conformance 127/8/0 of 135 partial native pending.
- E146 negation sambhalo/sambhal hold-on har script stage0+selfhost, corpus 222 -> 234, Blocked act kadey nahi; conformance 127/8/0 of 135 partial native pending.
- E147 deferred udeeko/udeek wait har script stage0+selfhost, corpus 234 -> 246, Abstain act kadey nahi; conformance 127/8/0 of 135 partial native pending.
- E148 deferred pher/pher later-then har script stage0+selfhost, corpus 246 -> 258, Abstain act kadey nahi; conformance 127/8/0 of 135 partial native pending.
- E149 deferred aje/halle not-yet har script stage0+selfhost, corpus 258 -> 270, Abstain act kadey nahi; conformance 127/8/0 of 135 partial native pending.
- E150 deferred agle/agla next-time har script stage0+selfhost, corpus 270 -> 282, Abstain act kadey nahi; conformance 127/8/0 of 135 partial native pending.
- E151 deferred shaam/savere time-of-day har script stage0+selfhost, corpus 282 -> 294, Abstain act kadey nahi; conformance 127/8/0 of 135 partial native pending.
- E152 deferred raat/dophar time-of-day har script stage0+selfhost, corpus 294 -> 306, Abstain act kadey nahi; conformance 127/8/0 of 135 partial native pending.
- E153 deferred somvaar/mangalvaar weekday har script stage0+selfhost, corpus 306 -> 318, Abstain act kadey nahi; conformance 127/8/0 of 135 partial native pending.
- E154 deferred budhvaar/veervaar weekday har script stage0+selfhost, corpus 318 -> 330, Abstain act kadey nahi; conformance 127/8/0 of 135 partial native pending.
- E155 deferred shukkarvaar/shanivaar weekday har script stage0+selfhost, corpus 330 -> 342, Abstain act kadey nahi; conformance 127/8/0 of 135 partial native pending.
- E156 deferred aetvaar/itvaar weekday har script stage0+selfhost, corpus 342 -> 354, Abstain act kadey nahi; conformance 127/8/0 of 135 partial native pending.
- E157 deferred janvari/farvari month har script stage0+selfhost, corpus 354 -> 366, Abstain act kadey nahi; conformance 127/8/0 of 135 partial native pending.
- E158 deferred maarch/aprail month har script stage0+selfhost, corpus 366 -> 378, Abstain act kadey nahi; conformance 127/8/0 of 135 partial native pending.
- E159 deferred mayi/joon month har script stage0+selfhost, corpus 378 -> 390, Abstain act kadey nahi; conformance 127/8/0 of 135 partial native pending.
- E160 deferred julaai/agast month har script stage0+selfhost, corpus 390 -> 402, Abstain act kadey nahi; conformance 127/8/0 of 135 partial native pending.
- E161 deferred sitambar/aktubar month har script stage0+selfhost, corpus 402 -> 414, Abstain act kadey nahi; conformance 127/8/0 of 135 partial native pending.
- E162 deferred navambar/dasambar month har script stage0+selfhost, corpus 414 -> 426, Abstain act kadey nahi; conformance 127/8/0 of 135 partial native pending.

### E162. Resource cap differential (2026-12-13, C06)

Stage0 function/local/param/struct-field/storage te
koi artificial cap nahi launda (sirf representation
cap: struct/enum declaration 256 u8 type index,
enum variant 256 i8 tag), par emitter table cap
ghatt san ate stage0-accept program reject karde
san. Probe boundary pakki kiti: struct field 32
ok/33 reject, enum variant 32/33 (stage0 256 tak),
param 64/65, function kul 1024/1025 (1023 + ਮੁੱਖ
ok), storage 1024/1025, local 4096/4097; struct
256/257 ate enum 256/257 dono-reject pehlan hi san,
mixed struct+enum 300 single-file dono accept.
Fix cap vadhae: field/variant stride 32->256
(table 8192->65536, ਖੇਤਰਵੇਖੇ 256, ਵੇਖੇਸਟੈਕ 8192),
param 64->256 (stride 256, ਕੰਮਪੈਰਾਮਕਿਸਮ 524288),
function/storage 1024->2048, local 4096->8192
(ਦਲੀਲ table samet). Bootstrap byte-identical
sha256 e99c9cc8, IR 1,362,499 B, source 622,846 B,
stage2 241,672 B. Differential 9 case add (6 match
use samet: fn-1500 call, storage-1500, local-5000,
param-200 call, field-200 construct/access,
variant-200 match; 3 dono-reject variant/struct/
enum-257); cases 1166, match 806, both-reject 360,
known-gap 0, mismatch 0, elapsed 270.6 s (load).
Cargo lib 110 + bin 11 + conformance 4 + dialect 6
+ native 22/22 + text 4 pass (E162 native assert
add: field/param 200, fn 1500 ok, variant 257
reject). Known-gap sach: navi cap ton upar
(field/param 257+, function/storage 2049+, local
8193+) stage0 accept karda hai, emitter reject —
cap vadhae ne, khatam nahi kite.

### E164. Generic instantiation cap/recursion (2026-12-13, C06)

Emitter generic cap ghatt san ate stage0-accept
program reject karde san: template 64 (65 generic
fn reject, stage0 512+ accept), type-param 8
(9 reject, stage0 256 accept), instantiation 256.
Fix cap vadhae: template 64->512, type-param 8->64
(stride 8->64 har generic table, ਖਰੜਾ frame 16->128,
ਅਨੁਮਾਨਬੱਝਾ 64), instantiation 256->1024 (mangled
suffix step 256->1024). Boundary probe: template
512 ok/513 reject, type-param 64 ok/65 reject,
instantiation 600 ok/1200 reject, depth chain
63 ok/64 dono-reject stage0 barabar, recursive
generic grow dono-reject, nested generic struct
field scalar-only dono-reject, inference literal
16/32 type-param match exit 42. Known-gap sach:
stage0 17+ generic struct instantiation te PANIC
karda hai (llvm.rs index 16 len 16), emitter sahi
accept karda hai — differential case 16 te
rakheya, panic chhupaya nahi; navi cap ton upar
(template 513+, type-param 65+, instantiation
1025+) stage0 accept, emitter reject. Bootstrap
byte-identical sha256 cc5e2e9e, IR 1,362,747 B,
source 622,920 B, stage2 241,672 B. Differential
10 case add (8 match: template-200, tparam-64,
tparam-struct-32, inst-600, chain-63,
struct-inst-16, enum-inst-50, inference-lit-16;
2 dono-reject chain-64/rec-grow); cases 1176,
match 814, both-reject 362, known-gap 0,
mismatch 0, elapsed 202.0 s. Cargo lib 110 +
bin 11 + conformance 4 + dialect 6 + native
22/22 (sync test load vich flaky fail, ikalla
rerun pass) + text 4 pass (E164 native assert
add: template 200, tparam 64 ok, chain 64
reject).

### E165. Module/import cap (2026-12-13, C06)

Emitter module cap 256 si (main registry ate
generic-scan registry dono), import asal cap vi
256 si (generic-scan table; main import table
1024 si par scan pehlan reject karda si), ate
host_io argv arena 64 KiB har ਦਲੀਲ path copy
karke ~784 input file te bhar janda si — stage0
te koi cap nahi (probe: 2048 module, 2000-deep
import chain, 2000 import, alias-form 300 module
saare stage0 accept, emitter reject; rename
alias syntax hai hi nahi dono-reject). Fix cap
vadhae: module 256->2048 (dono registry), import
4096 (main 1024->4096, generic-scan 256->4096),
argv hun sidha view hai (argv immutable
program-lifetime, arena copy di lod nahi; invalid
UTF-8/out-of-range empty barkarar). Boundary
probe fix baad: module 2048 ok/2049 reject,
import chain 2048 ok, import fan 4000 ok/4100
reject, imports-1500 ok, alias-600 ok. Known-gap
sach: navi cap ton upar (module 2049+, import
4097+) stage0 accept, emitter reject barkarar.
Bootstrap byte-identical sha256 e8764f6b, IR
1,362,783 B, source 622,932 B, stage2 241,672 B.
Differential 5 case add (4 match modules-600/
chain-600/imports-1100/alias-600 exit 42 samet,
1 dono-reject rename-alias); cases 1181, match
818, both-reject 363, known-gap 0, mismatch 0,
elapsed 253.9 s. Cargo lib 110 + bin 11 +
conformance 4 + dialect 6 + native 22/22 + text
4 pass (E165 native assert add: 600 module
multi-file emit ok).
- E163 deferred sardi/garmi season har script stage0+selfhost, corpus 426 -> 438, Abstain act kadey nahi; conformance 127/8/0 of 135 partial native pending.
- E164 deferred barsaat/patjhar season har script stage0+selfhost, corpus 438 -> 450, Abstain act kadey nahi; conformance 127/8/0 of 135 partial native pending.

### E166. Match cap/pattern (2026-12-13, C06)

Probe ~90 case: arm ginati, dup arm, guard, or-pattern,
literal/range/struct/nested pattern, scrutinee form
(unit/payload/generic/local/call/param/paren), binding
after/assign, nested match, many match. Arm cap 256
dono (variant representation), guard/or/wildcard/
literal pattern dono-reject pehlan hi san.
Do diff fix: (1) nested ਮਿਲਾਨ emitter cap 32 si
(ਵੇਖੇਸਟੈਕ 8192/256 seen-arm stack), stage0 256 ok/
257 reject; hun ਵੇਖੇਸਟੈਕ 65536, nest 256 ok dono.
(2) unit variant sidha scrutinee (ਮਿਲਾਨ ਚ::ਕ {)
emitter accept karda si, stage0 parse reject;
payload/generic/paren/local stage0 accept. Hun
pre-scan reject karda hai; generic instantiation
naam mangled __gN banda hai, ohda unit scrutinee
barkarar match (mangled suffix pehchan ke chhadya).
Fixture unit-local clang -O2 exit 42 stage0 barabar.
Differential 10 case add (6 match arms-256/nest-100/
nest-256/unit-local/generic-unit/many-200, 4 dono-
reject unit-direct/guard/or/wildcard); merged main te
cases 1191, match 824, both-reject 367, known-gap 0,
mismatch 0, elapsed 317.7 s. Bootstrap byte-identical
sha256 7d8f45ae, IR 1,367,212 B, source 625,163 B,
stage2 245,768 B. Cargo lib 110 + bin 11 +
conformance 4 + dialect 6 + native 22/22 + text
4 pass (E166 native assert add).

### E168. Array/storage size cap (2026-12-13, C06)

Probe ~70 case: storage size boundary, radix size,
kul cells, string length waddi, source size, array
literal, struct size i64x256. Tin diff fix:
(1) ਸੰਖਿਆਪੜ੍ਹੋ 9 digit ton baad katauti karda si —
storage size 2147483647 vi IR vich 214748364 banda
si ate 2147483648+ accept si; hun exact value i32
max tak, overflow -2 reject stage0
MAX_STORAGE_CELLS barabar, 0x/0b size vi stage0
number() barabar (underscore digit vichkar).
(2) Kul storage cells cap emitter vich hai hi nahi
si; hun kul 2147483647 ton zyada reject, module
paar vi ikko ginati stage0 barabar.
(3) Source buffer 1MiB si — 1.2MB Punjabi string
ate 2MB comment file stage0 accept, emitter reject
si; hun buffer 4MiB dono (ਸਰੋਤਬਾਈਟਾਂ + ਨਵਾਂਸਰੋਤ).
Known-gap sach: 4MiB ton wadda source stage0
accept, emitter reject barkarar; array literal
dono-reject pehlan hi si.
Fixture hex/binary storage + 400k Punjabi string
clang -O0/-O2 exit 42 stage0 barabar; max size
global [2147483647 x i32] exact dono raah.
Differential 13 case add (7 match size-hex/binary/
hex-underscore/max/kul-exact/string-400k/comment-
2mb, 6 dono-reject array-literal-big/size-over/
hex-over/kul-over/0b2/0x); merged main te cases
1204, match 831, both-reject 373, known-gap 0,
mismatch 0, elapsed 161.6 s. Bootstrap
byte-identical sha256 105956a6, IR 1,374,368 B,
source 628,256 B, stage2 245,800 B. Cargo lib
110 + bin 11 + conformance 4 + dialect 6 + native
22/22 + text 4 pass (E168 native assert add; sync
test load vich flaky fail hoya, ikalla pass).
### E169. Source buffer 16MiB (2026-12-13, C06)

Measure: 8MiB/16MiB comment source stage0 accept
(69/110 ms), emitter 4MiB buffer karke reject;
15.9MiB Punjabi string source vi ohi. Fix: static
buffer 4MiB -> 16MiB dono (ਸਰੋਤਬਾਈਟਾਂ + ਨਵਾਂਸਰੋਤ,
chaar thaan ikko cap 16777216); dynamic alloc
nahi kita, saare access badalna risky si. Kharcha
measure: stage1/stage2 file size barabar
(239,896 / 245,800 B, BSS zero-init), self-emit
RSS median 8,576 KiB dono, time 30-run interleaved
median 97.6 -> 99.0 ms, p25 95.8 -> 95.1, min
93.6 -> 93.8 — noise barabar, speed dawa nahi.
Boundary: exact-fit 16,777,215 B source emit ok,
16,777,216 B reject; 16MiB comment + 15.9MiB
string fixture clang exit 42 stage0 barabar.
Known-gap sach: 16MiB ton wadda source stage0
accept, emitter reject barkarar (cap vadhaeya,
khatam nahi kita).
Differential 3 case add (match source-comment-8mb/
15mb/string-punjabi-1p5m); cases 1207, match 834,
both-reject 373, known-gap 0, mismatch 0, elapsed
202.8 s. Bootstrap byte-identical sha256 cad4fe4c,
IR 1,374,401 B, source 628,351 B, stage2
245,800 B. Cargo lib 110 + bin 11 + conformance 4
+ dialect 6 + native 22/22 + text 4 pass (E169
native assert add: 8MiB comment ok, 17MiB reject).

### E171. Identifier length cap (2026-12-13, C06)

Probe ~110 case: local/fn/param naam 16B ton
16KiB, struct/field/enum/variant/binding/tparam/
storage/module 4096B (module 16KiB vi), Punjabi
1024 codepoint (3072B), local 512KiB ikalla,
many 100x8KiB/500x1KiB, same-prefix collide
(naam sirf akheer vich farak, 32B ton 4096B
prefix) local + fn dono. Sach: stage0 ate emitter
dono te identifier lambai cap koi nahi, katauti/
truncation vi nahi — saare match exit 42 dono
raah. Emitter badlya nahi; proof differential
synthetic vich paya (identlen 13 case: local-4096/
65536, fn/param/struct-field/enum-variant/
binding/tparam/storage-4096, punjabi-1024cp,
local/fn-collide-1024, many-100x1024; module
long-module-4096) taan cap/katauti regression
har vaar pakdi jave. Note: N1 da E170 main vich
merge ho gaya si, is layi saada number E171.
Differential 14 case add (saare match); cases
1221, match 848, both-reject 373, known-gap 0,
mismatch 0, elapsed 236.9 s. Bootstrap
byte-identical sha256 cad4fe4c, IR 1,374,401 B,
source 628,351 B, stage2 245,800 B (emitter
badlya nahi, sha E169 barabar). Cargo lib 110 +
bin 11 + conformance 4 + dialect 6 + native
22/22 + text 4 pass.
### E172. Error output differential (2026-12-13, C06)

Probe 14 case (unknown-name, type-mismatch, syntax,
immutable-assign, arg-count, return-type, reserved,
unterminated-string, bad-escape, overflow-literal,
no-main, dup-fn, missing-file, valid) + no-args.
Measure sach: stage0 reject te rc1, stdout 0B,
stderr 226-561B — file:line:col, error code,
source line + caret, Punjabi hint. Emitter reject
te rc1 par stderr 0B har case, stdout partial IR
0-237B — banda nu wajah bilkul pata nahi lagdi
si. Language vich stderr builtin hai hi nahi
(host_io sirf nirmal_write stdout), is layi asli
stderr message C06 ikalla nahi pa sakda; wrapper
ਮੁੱਖ (purana ਮੁੱਖ hun ਚਲਾਓ) rc==1 te stdout akheer
ikko generic Punjabi error comment line paunda
hai: "; ਗ਼ਲਤੀ: ਪ੍ਰੋਗਰਾਮ ਰੱਦ ਹੋਇਆ — ਅਸਲ ਵਜ੍ਹਾ stage0
check ਨਾਲ ਵੇਖੋ" (+133B sirf reject raah te).
Partial IR pehlan hi use joga nahi si, consumer
rc check karda hai; valid emit IR saaf, error
line bilkul nahi, fixture clang -O2 exit 42.
Position/wajah emitter kol hai hi nahi (slice-based
parse, cursor global nahi) — stage0 exact copy da
daava nahi, eh known-gap barkarar hai. No-main
emitter rc42 library mode barkarar (differential
expect None), badleya nahi. Kharcha: self-emit IR
1,374,401 -> 1,375,132 B (+731, wrapper + string),
stage2 245,800 -> 245,832 B.
Differential 10 case add (8 invalid + missing-file
+ no-args, saare both-reject error line samet);
cases 1231, match 848, both-reject 383, known-gap
0, mismatch 0, elapsed 245.3 s, error_cases=10.
Bootstrap byte-identical sha256 2440a4f9, IR
1,375,132 B, source 629,125 B, stage2 245,832 B.
Cargo lib 110 + bin 11 + conformance 4 + dialect
6 + native 22/22 + text 4 pass (E172 native assert
add; sync test load vich flaky fail hoya, ikalla
rerun pass).
### E173. CLI arg differential (2026-12-13, C06)

Probe 32 case stage0 emit-ir vs emitter (plain,
entry, entry-first/dup/missing-val/eq/unknown/
flag-val/long/empty, unknown flag, dashdash,
dash-file, dup-file, missing, missing-2nd, -o,
-o missing/dup, --help/-h/--version, help-after,
no-args, --export, --single-core, --fma-contract,
--float-reassoc, -O2, empty-arg, dir-arg).
Tin diff fix: (1) --help/-h/--version pehli ਦਲੀਲ
te stage0 rc0 usage/version, emitter file samajh
ke rc1 si; hun rc0 usage (182B, -o aadi gap sach
usage vich hi likhya) / version. (2) Duplicate
--entry emitter akheer wala jitda si rc42, stage0
repeated option reject; hun rc1 dono-reject.
(3) Pehli file ton baad unknown dash flag hun
explicit rc1 (pehlan missing-file raah rc1 si,
dash-naam wali file hove taan padh lainda si);
pehli dash-file barkarar, ate file-scan da adha
--e check poora --entry kita (--e1234 naam wali
file chup-chaap skip ho ke reject hundi si, hun
rc42 match). Known-gap sach: -o/--export/
--single-core/--fma-contract/--float-reassoc
stage0 accept, emitter reject — -o exact semantics
(reject te file na bane, purani file na chhede)
buffering bina nahi bandi, language vich
bytes->text hai hi nahi; --entry file ton pehlan
emitter permissive hai, stage0 pehli ਦਲੀਲ input
slot hai is layi reject. Fixture clang -O2 exit 42.
Differential cli section 23 case (6 match, 11
both-reject, 6 gap sirf cli_gap ginati vich);
cases 1248, match 854, both-reject 394, known-gap
0, mismatch 0, cli_cases=23 cli_gap=6.
Bootstrap byte-identical sha256 ec6b59f4, IR
1,380,408 B, source 630,640 B, stage2 245,888 B.
Cargo lib 110 + bin 11 + conformance 4 + dialect
6 + native 22/22 + text 4 pass (E173 native assert
add).

### E174. Float flag semantics (2026-12-13, C06)

Stage0 --fma-contract (E25) a*b±c llvm.fma.f64/f32
karda hai sirf jad expected float jaan literal hint
hove ate pehla operand Name/Float hove;
--float-reassoc (E26) fadd/fmul te reassoc flag
paunda hai, fsub/fdiv/frem saaf, nnan/ninf nahi.
Emitter vich dono flag hai hi nahi san (E173
cli_gap). Hun dono opt-in flag emitter vich ne:
duplicate flag rc1 dono-reject, flag file ton
pehlan rc1 dono-reject, help usage update.
FMA pending-mul mechanism hai: ਗੁਣਾ pehla simple
a*b (naam/float literal, paren samet) fmul rok ke
pending rakhda hai jad agge +/- ja paren-band
hove, ਜੋੜ llvm.fma bananda hai (sub te c fneg
pehlan, stage0 mirror); chain a*b*c, unary,
call-arg, compare, right-mul a*b+c*d saare flush
karke plain fmul rehnde ne, (a*b)+c contract
hunda hai depth-stack preserve naal. Stage0 ton
vadha sach: literal/expected hint bina vi
contract hai (vk pakka float hai, inferred decl
x*y+z vi fma banda hai; stage0 plain rakhda hai)
— opt-in rounding badal hai, chup-chaap nahi.
Reassoc sirf user fadd/fmul te hai, literal
materialization fadd saaf rehnda hai. Value
fixture 1-ulp farak: plain exit 7, fma exit 42,
reassoc exit 7, dono exit 42, stage0 barabar.
Bench 30-run interleaved clang -O2 -march=native:
reassoc reduction median 101.17 -> 7.95 ms
(vectorize), fma dependency loop median 93.08 ->
111.15 ms slow (sum chain fma latency, speed
daava nahi, semantics parity hi maksad hai).
Differential cli fma/reassoc gap ton match,
float-both match, fma-dup/reassoc-dup/fma-first
reject, floatflag section 4 case; cases 1258,
match 861, both-reject 397, known-gap 0,
mismatch 0, cli_cases=27 cli_gap=4,
floatflag_cases=4.
Bootstrap byte-identical sha256 a9b6c609, IR
1,405,774 B, source 643,628 B, stage2 250,288 B.
Cargo lib 110 + bin 11 + conformance 4 + dialect
6 + native 22/22 + text 4 pass (E174 native assert
add; native ik sync test load vich flaky fail
hoya, ikalla rerun pass).
- E165 deferred basant/hunaal season har script stage0+selfhost, corpus 450 -> 462, Abstain act kadey nahi; conformance 127/8/0 of 135 partial native pending.
- E166 deferred hafta/mahina duration har script stage0+selfhost, corpus 462 -> 474, Abstain act kadey nahi; conformance 127/8/0 of 135 partial native pending.
- E167 deferred saal/varha duration har script stage0+selfhost, corpus 474 -> 486, Abstain act kadey nahi; conformance 127/8/0 of 135 partial native pending.
- E168 deferred ghanta/mint duration har script stage0+selfhost, corpus 486 -> 498, Abstain act kadey nahi; conformance 127/8/0 of 135 partial native pending.
- E169 deferred sakint/pal duration har script stage0+selfhost, corpus 498 -> 510, Abstain act kadey nahi; conformance 127/8/0 of 135 partial native pending.
- E170 deferred din/paher duration har script stage0+selfhost, corpus 510 -> 522, Abstain act kadey nahi; conformance 127/8/0 of 135 partial native pending.
- E171 deferred chir/der delay har script stage0+selfhost, corpus 522 -> 534, Abstain act kadey nahi; conformance 127/8/0 of 135 partial native pending.
- E172 deferred pehlan/magron sequence har script stage0+selfhost, corpus 534 -> 546, Abstain act kadey nahi; conformance 127/8/0 of 135 partial native pending.
- E173 deferred pichhle/pichhla previous-time har script stage0+selfhost, corpus 546 -> 558, Abstain act kadey nahi; conformance 127/8/0 of 135 partial native pending.
- E174 deferred aunde/aunda upcoming-time har script stage0+selfhost, corpus 558 -> 570, Abstain act kadey nahi; conformance 127/8/0 of 135 partial native pending.
- E175 deferred ajjkalh/ajjkal nowadays har script stage0+selfhost, corpus 570 -> 582, Abstain act kadey nahi; conformance 127/8/0 of 135 partial native pending.
