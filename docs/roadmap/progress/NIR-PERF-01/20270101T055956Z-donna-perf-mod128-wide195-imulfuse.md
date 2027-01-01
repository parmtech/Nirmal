# NIR-PERF-01: branch mod-128 G, divmod 195-wide G, backend imul-imm alias/deferred mov drop

Stacked on #579 (head 0b30908). INCOMPLETE overall: on #579 CI
branch F 5.091 ms was 1.10x behind best safety-matched
D/zig-safe 4.614 ms and divmod F 1.143 ms was 1.15x behind
F/zig-safe 0.998 ms; array B was unstable across runners
(1.698 ms best safety-matched on #578, 2.057 ms and not best
on #579, no array code changed) and call A 0.191 ms was best
overall and safety-matched and must not regress. No
superiority claim. Draft only, no merge/publish/spend.

## Changes

- Branch G (new algorithm, all four languages): mod-128
  Collatz lookahead. F tree plus s==85 -> (3n+1)>>7,+8 (the
  only new odd residue, 3*85+1 = 256), (s&63)==53 -> >>5,+6
  and (s&63)==21 -> >>6,+7 (covering 117/85's F forms), even
  s==0 -> >>7,+7, s==64 -> >>6,+6, (s&63)==32 -> >>5,+5,
  rest as F. Inner iterations 1,698,101 vs F 1,705,719 at
  bound 50000 (Python simulation, residue step verified
  against canonical steps for n < 500000), same total
  steps/exit 94, checked 3n+1 trap point unchanged. Local
  Nirmal timing was slower than F despite fewer iterations
  (extra mask tests on the odd-else path; see below), so CI
  keep-best decides; G is not claimed faster.
- Divmod G (new algorithm, all four languages): 195-wide
  counter blocks with 65/13 fallback plus F's guard-region
  singles loop. Over 195 steps r returns to itself,
  q += 105, m += 1 (mod 97), summed
  inc = 195q + 15r + m + 19513 minus 97 when m > 95
  (verified for every r/m against step simulation;
  195 = 2*97+1 makes the m coefficient 1, so the inc needs
  one fewer multiply than F's 130-wide form). Main loop
  while i <= lim-194 so every block fits; tail (<=194
  steps) single steps; guard region and guaranteed-fit 13
  fallback exactly as F, guard timing preserved. At bound
  10000000: 40,096 blocks of 195 + 20,154 of 65 + 52,472
  of 13 + 188,995 singles in 26,885 guard-region entries,
  301,856 iterations vs F 319,758 and 237,820 inc attempts
  vs F 251,469 (Python simulation), exit 154. Wider chains
  (260/390/520 with more fallbacks) cut iterations further
  but add failed inc attempts and were not taken.
  inc195 <= 1050019714 and t <= 1e9 at this bound, so
  t + inc cannot trap; at far larger bounds the wider inc
  can trap where F's would not.
- Backend imul-imm mov drop (compiler/native/x86-64.nirmal):
  a mul by a constant whose variable is a register alias or
  the deferred EAX result no longer moves into the
  destination register first. Checked/plain EAX forms emit
  imul eax,reg,imm instead of mov eax,reg / imul eax,eax,imm
  (try_checked_eax, try_plain_eax non-LEA values); the ECX
  immediate form emits imul ecx,reg/eax,imm, or
  lea ecx,[src+src*scale] for plain 2/3/5/9, instead of
  mov ecx,src / imul-or-lea ecx,ecx (emit_binary_pair).
  OF is exactly the signed-overflow test of the old form,
  so checked/nsw traps are unchanged. EAX forms keep
  eax_preserve off so the emit hook spills a different
  deferred result / materializes a bare compare first, as
  the mov did; ECX forms preserve a deferred EAX result
  (dropped only on a proven last use) and the deferred
  source declines under a bare compare. Alias drop on
  single use is preserved at every site.
- Harness: branch/divmod A/B/C/D/E/F/G, array/call A/B,
  per-arm verdict keeps the measured best variant;
  safety-matched arms labelled (nirmal, gcc-trapv,
  rust-checked, zig-safe).

## Local validation

- Driver rebuilt from seed kit with the new backend.
- Nirmal exits: branch A-G 94, divmod A-G 154, array A/B 8,
  call A/B 175; G/F agree at small bounds (branch
  0/1/5/21/53/64/85/100/1000, divmod
  0/1/2/63/64/65/129/130/193/194/195/196/390/1000/100000);
  gcc-trapv and rust-checked F/G exits 94/154.
- Mul fixture (checked mul by 130/3/-7/1000/195/5/9/2 from
  promoted locals, wide mul by 1000000007/-13, x in
  [-100,5000)): exits match the seed backend at bounds
  0/1/100/1000/5000; i32 and i64 checked-mul overflow
  fixtures trap (SIGILL) exactly as the seed backend.
  Disassembly of divmod G shows imul $0xc3,%r14d,%eax /
  imul $0xf,%r13d,%eax with no preceding mov (F showed
  imul $0x82,%eax,%eax after a mov).
- Local pure-kit PASS: bootstrap gen2 = gen3 byte-identical,
  library 63/63, differential corpus 67 mismatch 0.
- Local medians indicative only (31-61 interleaved rounds,
  noisy shared host; no local zig, zig numbers are CI-only):
  branch F new-backend 11.483-11.897 vs F old 11.503-12.008,
  branch G 12.273-12.874 (slower locally, see above);
  divmod F new 2.898 vs F old 3.144, divmod G 2.694;
  array B 4.984; call A 0.557. gcc-trapv G exits 94/154
  (branch 22.962, divmod 10.641 local).

CI perf-ab (two runs, array is runner-unstable) + pure-kit
on this head decide keep-best verdicts.
