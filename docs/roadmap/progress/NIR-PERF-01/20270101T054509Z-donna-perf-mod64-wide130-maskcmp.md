# NIR-PERF-01: branch mod-64 F, divmod 130-wide/guard-region F, backend mask-compare lea/test

Stacked on #578 (head c3a5d94). INCOMPLETE overall: on #578 CI
branch E 6.523 ms was 1.19x behind best safety-matched
D/zig-safe 5.487 ms and divmod E 2.333 ms was 1.24x behind
E/zig-safe 1.883 ms; array B 1.698 ms and call A 0.144 ms were
best safety-matched there and must not regress. No superiority
claim. Draft only, no merge/publish/spend.

## Changes

- Branch F (new algorithm, all four languages): mod-64 Collatz
  lookahead, frequency-ordered tree ((s&31)==5 -> (3n+1)>>4,+5
  first; (s&3)==3 -> >>1,+2; (s&15)==13 -> >>3,+4; s==53 ->
  >>5,+6; s==21 -> >>6,+7; else odd >>2,+3; even (s&3)==2 ->
  n>>1,+1; s==0 -> >>6,+6; s==32 -> >>5,+5; (s&15)==0 -> >>4,+4;
  (s&15)==8 -> >>3,+3; else >>2,+2). Inner iterations
  1,705,719 vs E 1,722,575 at bound 50000 (Python simulation,
  residue step verified against canonical steps for
  n < 500000), same total steps/exit 94, checked 3n+1 trap
  point unchanged.
- Divmod F (new algorithm, all four languages): 130-wide
  counter blocks with 65/13 fallback plus a guard-region
  singles loop. Over 130 steps r returns to itself, q += 70,
  m += 33 (mod 97), summed inc = 130q + 10r + 33m + 9742 minus
  97(m-63) when m > 63 (verified for every r/m against step
  simulation). Main loop runs while i <= lim-129 so every
  block fits; tail (<=129 steps) is single steps. When
  t + 13q + 1225 > 1e9 no block can fit (inc13 <= 13q + 1225),
  so singles run in an inner loop until t crosses 1e9 and
  wraps, instead of recomputing inc65/inc13 per single as E
  does; otherwise the 13 fallback is guaranteed to fit and
  needs no guard test. Guard timing preserved exactly. At
  bound 10000000: 62,278 blocks of 130 + 15,886 of 65 +
  52,473 of 13 + 189,121 singles in 26,885 guard-region
  entries (Python simulation), exit 154. inc130 <= 700011941
  and t <= 1e9 at this bound, so t + inc cannot trap; at far
  larger bounds the wider inc can trap where E's 65-wide inc
  would not.
- Backend mask-compare fusion (compiler/native/x86-64.nirmal):
  a mask-and whose only use is icmp eq/ne against a nonzero
  constant c under a contiguous mask 2^k-1 (c <= mask) now
  defers like the zero compare: the compare emits
  lea ecx,[x+(mask+1-c)] / test ecx,mask (test cl,imm8 for
  mask < 256), whose ZF is exactly (x&mask)==c, replacing
  mov/and/cmp. ECX is scratch within one instruction lowering
  and never live across IR instructions; EAX, the SSA pool
  and promoted registers are untouched. Non-alias operands
  add the adjustment in EAX after the load the plain TEST
  path already did. Zero compares and remainder fusion are
  unchanged (pending_rem_add = 0).
- Harness: branch/divmod A/B/C/D/E/F, array/call A/B, per-arm
  verdict keeps the measured best variant; safety-matched
  arms labelled (nirmal, gcc-trapv, rust-checked, zig-safe).

## Local validation

- Driver rebuilt from seed kit with the new backend.
- Nirmal exits: branch A-F 94, divmod A-F 154, array A/B 8,
  call A/B 175; F/E agree at small bounds (divmod
  0/1/2/63/64/128/129/130/1000, branch 0/1/5/21/53/100).
- Mask-compare fixture (eq/ne, masks 1/3/7/15/31/63/255,
  x in [-100,1000)): exit 5, matching the Python oracle and
  the pre-change backend.
- Local pure-kit PASS: bootstrap gen2 = gen3 byte-identical,
  library 63/63, differential corpus 67 mismatch 0.
- Local medians indicative only (31 runs, noisy shared host;
  no local zig, zig numbers are CI-only): branch F
  11.639-11.671 vs E 11.692-12.588; divmod F 2.647-2.694 vs
  E 3.837-3.863; array B 4.684-4.717; call A 0.240-0.256.
  gcc-trapv F exits 94/154 (branch 22.256-22.415, divmod
  11.209-11.279 local).

CI perf-ab + pure-kit on this head decides keep-best verdicts.
