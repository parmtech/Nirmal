# Progress event

- Blueprint: v1
- Milestone ID: NIR-PERF-01
- Event: TESTED
- UTC date/time: 2027-01-01T05:33:19Z
- Worker and role: Donna (Muse subagent), speed compiler slice
- Unique attempt/event ID: e3eb8249
- Scope: branch mod-32 E variant, divmod 65-wide E variant,
  and x86-64 backend loop codegen (direct compares, checked and
  plain arithmetic straight into EAX, load deferral into icmp,
  constant-icmp folding, mask TEST fusion, direct alias spill),
  stacked on draft PR #577 (head dcbcdf9). INCOMPLETE overall:
  on #577 branch D 7.452 ms was 1.36x behind D/zig-safe
  5.477 ms and divmod D 4.056 ms was 1.46x behind D/zig-safe
  2.776 ms; array B and call A were best safety-matched there
  and must not regress. No superiority claim. Draft only; no
  merge/publish/spend.
- Base SHA: dcbcdf9484a6f4cf743566e5fc2651fc09c42160
  (PR #577 head, stacked on PR #576).

## Algorithm variants (all four languages, identical shape)

1. Branch E: mod-32 Collatz lookahead, frequency-ordered tree
   (s==5 -> (3n+1)>>4,+5 first; (s&3)==3 -> >>1,+2;
   (s&15)==13 -> >>3,+4; s==21 -> >>5,+6; else odd >>2,+3;
   even (s&3)==2 -> n>>1,+1; s==0 -> >>5,+5; s==16 -> >>4,+4;
   (s&15)==8 -> >>3,+3; else >>2,+2). Inner iterations
   1,722,575 vs D 1,775,217 at bound 50000 (Python simulation,
   residue step verified against canonical Collatz steps for
   n < 200000), same total steps and exit 94, checked 3n+1
   trap point unchanged. Tree shape was measured locally
   (s==5 first beat odd-first and mod-8 dispatch shapes).
2. Divmod E: 65-wide counter blocks with 13-wide D fallback,
   then single C-form steps. Over 65 steps r returns to
   itself, q += 35, summed inc = 65q + 5r + 65m + 3270 minus
   97(m-31) when m > 31. A block runs only when
   t + inc <= 1000000000, so guard timing is preserved
   exactly. At bound 10000000: 140,443 blocks of 65 +
   52,479 blocks of 13 + 188,978 singles (Python simulation,
   formulas verified for every r in 0..12 and m in 0..96
   against step simulation), exit 154. inc65 <= 350012270
   and t <= 1e9, so t + inc cannot trap at this bound.

## Backend codegen (compiler/native/x86-64.nirmal)

- Constant i32 icmp folding into the branch, with never-taken
  guard sled elision: constant shift guards no longer emit a
  compare/jae per iteration.
- Mask-and TEST fusion: (x & mask) eq/ne 0 emits TEST.
- Direct compares: promoted register vs promoted register,
  promoted register vs a stack local's home slot, and the
  deferred EAX result vs either, as one CMP.
- Load deferral: a stack-local load whose only use is the
  right operand of the next icmp is skipped when the direct
  compare against the home slot is guaranteed to fire.
- Checked add/sub/mul straight into EAX for a deferred-EAX or
  promoted-register variable with an imm32, promoted-register,
  or authoritative stack-slot other operand; commutative add
  swaps when the right operand is the deferred EAX result.
- Plain add/sub/mul/and/or/xor by an imm32 straight into EAX
  for a deferred-EAX, promoted-register, or authoritative
  stack-slot variable; plain mul by 2/3/5/9 is one LEA.
- Alias spill is one direct mov [rsp+disp],reg preserving
  EAX and flags instead of push/mov/store/pop.
- Guards: bare-compare materialization declines the EAX-direct
  forms it would clobber, and the LEA form spills a different
  deferred EAX result before overwriting EAX (both caught by
  the local pure-kit library gate: hash_map_set and alloc
  failed before the LEA spill fix, pass after).

## Local validation (this machine, noisy; CI decides)

- Driver rebuilt from the seed kit with the new backend.
- Nirmal variants branch/divmod A/B/C/D/E, array A/B, call A/B
  built and exits verified: branch 94 at 50000, divmod 154 at
  10000000, array 8 at 10000, call 175 at 20000000.
- E variants in gcc -ftrapv: branch 94, divmod 154.
- Local pure-kit gate PASS: bootstrap gen2 = gen3
  byte-identical fixed point, library 63/63, differential
  corpus 67 mismatch 0.
- Local median ms (21 runs, indicative only): branch D
  12.984-13.944, branch E 11.602-11.631, divmod D
  5.413-5.575, divmod E 3.845-3.933, array B 4.720-4.803,
  call A 0.262-0.328. No local zig; zig numbers are CI-only
  and are not guessed here.

Owner/Codex review; draft only, no merge/publish/spend.
CI perf-ab + pure-kit on this head decides keep-best verdicts
per workload and arm against zig-safe/rust-checked.
