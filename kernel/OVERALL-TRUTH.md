# Overall truth — how fast, and what backlash (2026-12-12)

> C20 integration note (2026-12-12): dated snapshot, merged
> as written. Since it was written, the 4 KiB frames hot-churn
> design landed (0.811-0.817 ns/op, PR #108/#112), bitwise
> ops landed (PR #102), and the lexicon grew to 70 entries /
> shell 193. Rows below marked "not yet landed" / "lacks
> bitwise" are superseded by those merges; the rest stands
> as the measured record of its day.

Owner asked: overall vs all other languages, how much faster,
and is there backlash/harm in what we are doing. Measured
numbers only, shared-CPU VM, ranges over runs.

## Where Nirmal stands today

| Workload | Nirmal | Best rival | Verdict |
| --- | --- | --- | --- |
| Scheduler tick policy | 4.467–4.512 ns/tick | Zig 4.465–4.565 | tied, beats C 5.03–5.06 / Rust 4.69–4.78 |
| Frames drain (free-list era) | 2.90–3.28 ns/op, 128 KiB | Zig 1.83 ns/op | **behind Zig** |
| Frames hot churn 4 KiB design | island not yet landed | Rust 0.690–0.698 ns/op | **behind Rust/C/Zig until landed** |
| Lexicon lookup 53 entries | binary 19 ns | linear 116–155 ns | algorithm win, not language win |
| Placement 64 tasks | cost 1 @1.76–4.49 ms | greedy cost 10–31 | algorithm win |
| Boot to prompt QEMU | 182–189 ms | no rival measured | unproven vs others |
| Ring push+pop | 2.07–2.72 ns/op | boundary ~200 ns | design win, unproven on hardware |
| IPC/syscall | int 0x80, unmeasured | seL4 744 cycles | **behind, no claim** |

Truth: Nirmal is NOT overall faster than all languages today.
It ties Zig on scheduler, beats C/Rust there, loses frames to
Zig and hot churn to Rust, and its big wins so far are
algorithm/design choices any language could copy. The
language-level edge must come from proof-based check
elimination; until measured below rivals at equal memory and
safety, "faster overall" is a target, not a fact.

## Backlash / downsides of current approach

1. **Safety checks cost speed.** Bounds/overflow branches are
   the measured gap vs Zig (frames) and Rust (hot churn).
   Removing them without static proof would trade away the
   safety that is the point; proof-based elimination is slower
   to build than just deleting checks.
2. **Memory vs validation trade.** 4 KiB frame state cannot
   self-validate sparse offers (~6.24 KiB information minimum
   for 3 states); pushing validation to the memory map adds a
   coupling that must be audited, or a phantom frame (device
   memory) could be handed out.
3. **Cache-scan release.** Cached frames need a scan on release
   to reject double-free; worst case adds latency jitter.
4. **Arithmetic bit tricks.** Single-core emit lacks bitwise
   ops, so bitmap code uses division/multiply loops — slower
   and harder to read than C/Rust/Zig equivalents.
5. **Small scale.** 8 tasks, 2 CPUs, 128 MiB cap, 8 KiB shell:
   numbers may not hold at real scale; every limit needs its
   growth path before claims scale.
6. **QEMU-only proof.** Boot/IPI numbers are emulation
   artifacts; real hardware could reorder every ranking.
7. **Shared-CPU noise.** Benchmark ranges overlap rivals;
   single-run wins are not wins. We report ranges for this
   reason.
8. **Experiment sprawl.** Many nature/quantum-inspired benches;
   each that loses (ant colony, mise-en-place, Grover) costs
   time. Discipline: adopt only measured winners, document
   losers once, move on.
9. **Dialect risk.** Exact-match lexicon is safe but coverage
   is unverified per boli; a wrong invented form would teach
   users wrong Punjabi. Native-speaker verification pending.
10. **Two bitmaps today.** Current island spends 8 KiB for
    self-contained validation — double the owner's 4 KiB bar
    until memory-map validation lands.

None of these are reasons to stop; they are the list the next
steps must burn down, in order: land 4 KiB frames in-language,
proof-based check elimination, real-hardware measurement,
scale limits, per-boli verification.
