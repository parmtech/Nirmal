# Progress event

- Blueprint: v1
- Milestone ID: NIR-PERF-01
- Event: TESTED
- UTC date/time: 2027-01-01T04:50:49Z
- Worker and role: Donna (Muse subagent), speed compiler slice
- Unique attempt/event ID: e3eb8246
- Scope: continue draft PR #576 (head 90ae849, stacked on #575).
  Branch C 7.532 ms is 1.20x behind B/zig-safe 6.301 and divmod
  C 14.454 ms is 1.32x behind C/zig-safe 10.987, ahead of
  A/rust-checked 16.055; array B and call A keep best
  safety-matched standing and must not regress. New D algorithm
  variants plus backend loop regalloc; CI A/B/C/D keep-best
  verdicts decide. INCOMPLETE overall, no superiority claim.
  Draft only; no merge/publish/spend.
- Base SHA: 90ae84925accbe27e3ee5ea0170cc5b219a6bf21
  (PR #576 head, stacked on PR #575, stacked on PR #573).

## New algorithm variants (benchmarks/bench.py, all four languages)

1. Branch D, mod-16 lookahead with a frequency-ordered decision
   tree (odd residues first, they are ~90% of iterations):
   5 -> (3n+1)>>4, t+=5; 13 -> (3n+1)>>3, t+=4; 1/9 ->
   (3n+1)>>2, t+=3; 3/7/11/15 -> (3n+1)>>1, t+=2; even:
   0 -> n>>4, t+=4; 8 -> n>>3, t+=3; 4/12 -> n>>2, t+=2;
   2/6/10/14 -> n>>1, t+=1. Inner iterations 1775217 vs
   mod-8 1945025 vs C (mod-4) 2236783 at bound 50000
   (independent Python simulation), same total step count
   5025114 and exit 94; the 1e9 guard never fires at this
   bound, so regrouped t increments cannot change the exit.
   Checked 3n+1 trap point is identical to A/B/C. Local
   gcc -ftrapv and rustc overflow-checks builds of D exit 94.
2. Divmod D, 13-wide counters: over 13 steps r returns to
   itself (13*7 = 7*13), q += 7, m advances 13 mod 97, and
   the summed increment is inc = 13*q + 43 + r + 13*m + 91,
   minus 97*(m-83) when m > 83 (the m wrap inside the block);
   43 + r = sum over k=1..13 of floor((r+7k)/13). A block
   runs only when i+12 <= lim and t + inc <= 1000000000, so
   the guard cannot fire inside a block and per-iteration
   guard timing is preserved exactly; otherwise one C-form
   step runs. inc <= 70001220 and t <= 1e9 by invariant, so
   t + inc <= 1070001220 cannot trap in checked arms.
   Python simulation matches A exit at bounds 1..10000000
   (154 at 10000000; 727271 blocks + 545477 single steps);
   local gcc -ftrapv and rustc overflow-checks builds exit 154.
3. Harness already iterates the variants present per workload
   (branch/divmod A/B/C/D, array/call A/B unchanged) and the
   per-arm verdict keeps the measured best variant.

## Backend loop regalloc (compiler/native/x86-64.nirmal)

Sixth promoted register: RBP joins RBX, R12-R15 as
slot_register 5, so a loop with six hot locals (divmod D:
lim/i/t/q/r/m plus inc; array B accumulators plus counter)
keeps one more local out of its stack slot. Loop-weighted
scoring and the promotability proof are unchanged; the frame
save area grows from 40 to 48 bytes (slots_used starts at
12). RBP has no REX extension, so every encoding site
special-cases reg 5: emit_reg_move, emit_ecx_from_reg,
promoted cmp vs constant, checked store-back, gep index
(SIB index 5, no REX.X), test promoted dividend vs mask,
try_storeback_add (register and immediate forms), register
save/restore (modrm 108, disp 40), and the SIMD movd/load/
cmp/step helpers. RBP is callee-saved under System V and
was otherwise unused by this backend; entry code saves
nothing, helpers save/restore exactly the promoted set.

Owner/Codex review; draft only, no merge/publish/spend.
CI perf-ab + pure-kit on this head decides keep-best
verdicts against zig-safe/rust-checked and whether array/call
keep their best safety-matched standing.
