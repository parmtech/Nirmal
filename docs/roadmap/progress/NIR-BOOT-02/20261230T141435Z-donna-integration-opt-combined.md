# Progress event

- Blueprint: v1 (unchanged)
- Milestone ID: NIR-BOOT-02 + NIR-CODE-02 (combined integration)
- Event: TESTED
- UTC date/time: 2026-12-30T14:14:35Z
- Worker and role: Donna integration worker F
- Unique attempt/event ID: donna-integration-opt-20261230
- Scope: combine draft PR #458 (donna/nir-integration-f-pure-kit
  fe39448 = #454 public/cross-module + #452 u64 native backend) with
  draft PR #455 (opt/native-backend-basics fa181ec = optimizer basics
  77e1058 + its progress entry) on main 169f4ed, prove the combined
  pure kit, re-test library PRs #439-#449 as-is (not included here;
  #448 with the #453 fix), and benchmark against C/Rust/stage0.
  This branch supersedes/combines #455 + #458 for the owner's merge
  decision; merging this one branch instead of both avoids the
  conflict below. Draft only, do not merge. Blueprint unchanged.
- Branch / PR: donna/nir-integration-opt, draft PR, do not merge
- Approval references: owner approved 2026-12-31; draft only

## Merge and conflict resolution

Cherry-pick of 77e1058 onto fe39448: 1 conflicted file
(compiler/native/x86-64.nirmal), 4 conflict hunks;
compiler/selfhost/test_self_driver.py auto-merged (both case sets).
fa181ec (progress entry) applied clean. Resolutions, semantics-first:

1. parse_integer_constant: #452's u64/u32 bit-pattern accumulation
   kept, feeding #455's const_value/emit_integer split (zero uses
   xor eax,eax, register forwarding cache check kept).
2. Division: #455's emit_const_divisor/emit_division_instruction
   kept for sdiv/srem i32, with divisor/dividend normalized from
   u32-magnitude form to signed i32 before the magic sequence;
   udiv/urem i32 and all i64 division keep #452's guarded
   emit_division/emit_wide_division(remainder, unsigned) paths.
3. Checked arithmetic: #452's unsigned logic (SETB add/sub, MUL +
   nonzero-high-half for unsigned mul) combined with #455's
   immediate folding. Unsigned checked multiply must never
   immediate-fold (imul/SETO is signed overflow), so
   emit_binary_pair gained a fold flag; that one case passes
   fold=false, every other caller folds as in #455. Unsigned
   add/sub immediate forms set the same carry flag SETB reads.
4. sdiv/srem i32 dispatch to #455's instruction, udiv/urem i32 to
   #452's path.

## Pure kit rebuild (no clang/cc/cargo/rustc)

Seed = proven main seed kit. Restricted PATH (basename cat chmod cp
dirname ls mktemp mv rm only), env -i, own TMPDIR (/tmp is 100% full).
`rebuild-native-driver.sh seed gen1` 2.25s rc0;
`gen1 -> gen2` 2.03s rc0; `gen2 -> gen3` 1.86s rc0.
gen1 vs gen2 differ in nirmal-emitter/nirmal-link/nirmal-native only
(gen1 was built by the old backend); gen2 vs gen3: `diff -rq`
identical, ALL files byte-identical (fixed point).
Kit (gen2 = gen3): nirmal-self 58,903 B be824623.. (same hash as
#455 alone), nirmal-emitter 742,117 B be8969aa.., nirmal-native
327,127 B 60e08db6.. (#455's 318,853 + #452/#454's 8,274 exactly),
nirmal-link 82,387 B af85d979...

## PR439-449 as-is on combined gen2 (nirmal-self build <test> <lib> --native)

Source sha256 prefixes identical to the #458 entry's table.

| PR | lib | flags | compile ms | size B | exit |
|----|-----|-------|-----------|--------|------|
| 439 | byte_ring | --single-core | 8.7 | 3308 | 42 |
| 440 | byte_slice | --single-core | 7.4 | 5066 | 42 |
| 441 | fixed_buffer | --single-core | 16.0 | 16321 | 42 |
| 442 | memory_align | - | 9.7 | 7307 | 42 |
| 443 | checksum16 | - | 8.8 | 3687 | 42 |
| 444 | utf8_validator | --single-core | 12.2 | 8216 | 42 |
| 445 | bits | - | 19.1 | 24369 | 42 |
| 446 | text_search | - | 9.8 | 8319 | 42 |
| 447 | result_code | --single-core | 12.7 | 5996 | 42 |
| 448+453 | dynamic_array | --single-core | 17.2 | 11455 | 42 |
| 449 | task_queue | --single-core | 24.9 | 12364 | 42 |

Result: 11/11 compile rc0, 11/11 exit 42. Sizes are at or below the
#458-only sizes on every lib (optimizer effect), e.g. bits
30,938 -> 24,369 B, utf8_validator 12,312 -> 8,216 B.

## Resolution edge cases (combined gen2, 12/12)

Unsigned edges program from #452's suite (u64/u32 max/hi constants,
udiv/urem by constants, checked add/sub/mul) exit 42; signed
constant-divisor sweep spot cases (-1000000/89, /-97,
2147483647/1000003, -2147483647/65536) exit 42; traps all SIGILL:
max+1, hi*2, hi*3, hi-max, max/0, max%0, u32 b*2, u32 a+1,
INT32_MIN/-1; public cross-module two-file program (public fn
calling sdiv-by-constant + public i64 fn) exit 42.

Known environment limit: compiler/selfhost/test_self_driver.py
(hosted/clang harness, full kit built OK from this branch) fails at
its first hosted check with "emitter exited unexpectedly (74)" —
identically with #455's own full kit + repo on this VM (/tmp tmpfs
100% full). Not a combination regression; rerun when /tmp has space.
The pure native path above is unaffected.

## Benchmark (combined kit vs C/Rust/stage0/#458 kit; Zig absent)

Zig: not installed on this VM (`which zig` empty; no /usr/bin,
/usr/local/bin, /opt, ~/.local/bin or /snap/bin zig). Not installed
per instructions, so no Zig numbers; benchmarks/src/*.zig exist and
can be run when a zig binary is provided.
Method: benchmarks/src/*.{nirmal,c,rs}, compile median of 7, run
median of 15 interleaved across all five toolchains, 2 warmups,
exit checked every run (226/175/94/154/8/107, identical everywhere).
C = clang 23.1.8 -O2, Rust = rustc 1.88.0 -O, stage0 = Rust
compiler at 169f4ed -O2 (clang backend). Two sessions run; the VM
was heavily contended by other agents in both (absolute times
2-3x the #455 session, session 2 worse), so ratios are quoted as
session1/session2 ranges. Combined binary sizes are byte-identical
to #455-alone sizes on all six workloads (788/485/733/669/1052/642 B),
i.e. the combination does not change benchmark codegen.

Session 1 medians, compile ms / run ms / size B:

| Workload | Compile combined | Compile #458 | Compile stage0 | Compile C | Compile Rust | Run combined | Run #458 | Run stage0 | Run C | Run Rust | Size combined |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| workload | 10.42 | 3.24 | 167.52 | 189.23 | 310.39 | 9.03 | 4.30 | 14.13 | 13.44 | 13.49 | 788 |
| call | 4.04 | 4.14 | 165.46 | 292.27 | 456.48 | 229.83 | 319.96 | 71.93 | 17.53 | 18.97 | 485 |
| branch | 3.29 | 3.91 | 188.59 | 123.57 | 458.78 | 161.97 | 139.78 | 72.07 | 11.11 | 15.96 | 733 |
| divmod | 4.53 | 3.44 | 327.82 | 285.56 | 296.68 | 198.32 | 214.58 | 25.71 | 112.58 | 133.73 | 669 |
| array | 3.77 | 3.75 | 152.84 | 123.29 | 337.91 | 88.25 | 109.60 | 8.79 | 8.64 | 8.48 | 1052 |
| float | 3.23 | 3.07 | 105.65 | 94.51 | 225.44 | 573.56 | 1530.62 | 446.71 | 409.61 | 467.72 | 642 |

Stage0/C sizes ~15.9 KB, Rust ~3.66 MB.

Honest verdict (run time, combined vs C, session1/session2):
workload AHEAD (0.67x / contention-skewed session 2; #455's calmer
session measured 0.31x); float BEHIND 1.40x/1.16x (nearly tied);
divmod BEHIND 1.76x/1.36x; branch BEHIND 14.6x/7.3x; array BEHIND
10.2x/12.1x; call BEHIND 13.1x/10.8x. Combined vs #458-only kit:
call 0.72x/0.70x, divmod 0.92x/0.79x, array 0.81x/0.62x,
float 0.37x/0.35x, branch 1.16x/0.76x (session 1 branch is
contention noise; #455 measured 0.84x), workload noise-dominated
at single-digit ms. Compile time combined is AHEAD of C by
18-72x in session 1 (workload's 10.42 ms is a contention outlier;
the other five are 29-72x) and ahead of stage0/Rust by more.
Binary size AHEAD 15-33x vs stage0/C, ~3500-7500x vs Rust.
No claim of overall superiority: run time is behind C/Rust/stage0
on 5 of 6 workloads. Owner goal "C ton tez" (faster than C) is met
today only on workload run time, compile time, and binary size.

## Remaining gaps, ranked by expected impact

1. Small-function inlining (call ~11-13x behind C): every call is
   a real call with stack-slot arguments/results.
2. Register allocation beyond one forwarded value + bounds/overflow
   check hoisting and induction-variable strength reduction
   (array ~10-12x, branch ~7-15x behind C).
3. Compare-and-branch fusion and loop-invariant hoisting
   (branch; stage0/LLVM divmod shows hoisting value: 25.71 ms vs
   combined 198.32 ms session 1).
4. i64 constant-divisor strength reduction (still guarded IDIV;
   divmod behind 1.4-1.8x vs C, more vs stage0).
5. Float register residency across the loop-carried chain
   (float 1.2-1.4x behind C; forwarding already took it from
   ~3.7x to near-tied).

## Review and next action

Reviewer should check the four resolution points above, especially
the fold=false unsigned-mul exclusion and the sdiv normalization.
Recommended merge order: merge THIS combined branch (one PR)
instead of #455 and #458 separately; then close #455/#458 as
superseded. If the owner prefers separate merges, merge #458 first,
then #455 with this branch's resolution as the conflict guide.
Owner controls integration; do not merge from this entry.
