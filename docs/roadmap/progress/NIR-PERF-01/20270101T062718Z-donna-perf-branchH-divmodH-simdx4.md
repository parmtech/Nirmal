# NIR-PERF-01 — branch H test tree, divmod H, backend range/ECX/store-back, SIMD x4 deferred overflow

Stacked on PR #580 head `073912f04e3794cbf768fbf505645b7cae119483`
(branch `muse/perf-mod128-wide195-imulfuse-20270101`). Draft only; no
merge, publish or spend. Overall **INCOMPLETE**, no superiority claim.

Starting point (#580 CI run 1, code `a2a16ed`): branch F 4.779 ms,
1.10x behind best safety-matched D/zig-safe 4.339 ms; divmod G
1.024 ms, 1.22x behind G/zig-safe 0.838 ms; array B 1.924 ms not
best safety-matched in run 1 but 1.671 ms best in run 2 (runner
unstable); call A 0.143/0.124 ms best overall and safety-matched in
both runs, must not regress. Safety-matched arms: Nirmal, gcc-trapv,
rust-checked, zig-safe. Keep-best per workload/arm from CI medians;
two commented CI perf runs required before any array conclusion.

## Branch H (new algorithm, all four languages)

Greedy purity decision tree over `s = n & 63`, same outcome as F for
every residue, same 1,705,719 inner iterations and exit 94 at bound
50000 (Python simulation). Mask tests 4,241,761 (2.487/iteration)
vs F 5,499,907 (3.224/iteration), about 23% fewer tests: root
`(s&3)==1` subtree (`(s&7)==1` -> >>2; `(s&15)==5` -> `(s&31)==5`
>>4, `s==21` >>6, else >>5; else >>3), even subtree, else
`(s&3)==3` -> >>1 (48.9% of iterations). Local Nirmal timing is
slower than F despite fewer tests (layout/prediction), so H is not
claimed faster; CI keep-best decides per arm.

## Divmod H (new algorithm, all four languages)

Exactly G (195-wide blocks, 65/13 fallback, guard-region singles,
same blocks/iterations/inc attempts, exit 154) except the 195-block
`m` update uses the single-if form `m += 1; if m == 97 { m = 0 }`
instead of `m = m < 96 ? m + 1 : m - 96`, identical on the reachable
invariant `m in 0..96`, avoiding the if-conversion sequence.

## Backend (`compiler/native/x86-64.nirmal`)

- **Range-compare fusion**: plain `add/sub i32 x,C` whose only use
  is the next line's unsigned icmp against a constant defers with no
  code; the icmp emits `lea ecx,[alias+disp]; cmp ecx,bound` with
  EAX preserved, so the checked-mul guard keeps the deferred `3n`
  product in EAX with no stack spill/reload. When the dividend's
  only uses are the preceding mul and this sub, its alias drops at
  the compare, removing the old-value spill before the store.
- **ECX parking**: a checked mul-by-constant from a register alias
  parks a single-use deferred EAX result in ECX (`mov ecx,eax`)
  instead of spilling it; the following checked add/sub consumes it
  with `add/sub eax,ecx`. ECX-pending materializes to its slot
  before stores, calls, joins/edges, if-conversion arms, and any
  assignment other than the overflow extracts / checked arithmetic
  that may consume it. (Two spill-encoding bugs found by local
  pure-kit — disp8/disp32 ModRM rm field — fixed and re-verified.)
- **Store-back register-register**: checked and plain store-back
  with a register-alias or ECX-parked right operand emit
  `add/sub reg,right` directly (e.g. `add r12d,ebp` for
  `total += inc`) with the same overflow trap and skip-store state.
- **Dead deferred EAX drop**: a single-use deferred EAX value whose
  only use is an icmp left operand drops after the compare instead
  of spilling (divmod `t + inc` guard).
- **SIMD x4 deferred overflow**: the array reduction vector loop
  runs four chunks (16 elements) per iteration with x2/x1 tails,
  preserving the exact iteration count. Per-chunk signed-overflow
  masks OR into two alternating accumulators (xmm1/xmm6) and are
  tested once after the loop (`pmovmskb`/`and 0x88888888`/`jne`
  trap) before accumulator lanes unpack. The loop body has no other
  observable effect and loads stay inside the proof-indented range,
  so a trap still fires exactly when a scalar checked add would
  have overflowed; only trap timing moves to loop exit. Local array
  timing is not better than the x2 form; CI decides, and array
  needs both commented runs because it was runner-unstable.

Array and call sources unchanged. Call A must not regress.

## Local validation

Driver rebuilt from seed with the new backend. Nirmal exits branch
A–H 94 / divmod A–H 154 / array A–B 8 / call A–B 175 at the harness
bounds; branch F=G=H and divmod F=G=H at small bounds (branch
0,1,5,21,53,64,85,100,1000; divmod
0,1,2,63,64,65,129,130,193,194,195,196,390,1000,100000);
gcc-trapv and rust-checked branch/divmod F/G/H exit 94/154.
Fixtures: SIMD reduction with overflowing lanes traps SIGILL;
checked `3n+1` at n=715827882 exits 234, at n=715827883 traps
SIGILL. Disassembly: branch odd arms `lea eax,[r12+r12*2];
lea ecx,[r12+0x2aaaaaaa]; cmp ecx,0x55555554; ja trap` with no
product spill/reload; divmod H 195-block `imul eax,195,q; mov
ecx,eax; imul eax,15,r; add eax,ecx`, `add ebp,r12d` store-back,
single-if `m` update, no `t+inc` spill; array B x4 loop with
displacements 0/16/32/48, `por` mask accumulation, one deferred
`pmovmskb eax,xmm1`.
Local pure-kit PASS: bootstrap gen2 = gen3 byte-identical, library
63/63, differential corpus 67 mismatch 0, no Rust/C/Python/Clang
invoked by the pure kit.
Local medians indicative only (41 rotated runs, this machine, no
local zig): branch F-old 11.808, F-new 11.461, H-new 13.010;
divmod G-old 2.677, G-new 2.566, H-new 2.568; array B-old 4.840,
B-new 5.000; call A-old 0.418, A-new 0.432 ms.

CI perf-ab two commented runs plus pure-kit decide keep-best.
