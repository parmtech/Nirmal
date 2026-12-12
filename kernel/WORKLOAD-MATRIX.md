# Workload matrix — different technology per workload, beat all

Owner direction (2026-12-12): for every workload including the
scheduler, use a different technology and beat C/Rust/Zig all.
Honest current state per workload, measured numbers only.

| Workload | Technology chosen | Nirmal | C | Rust | Zig | Verdict |
| --- | --- | --- | --- | --- | --- | --- |
| Scheduler tick | WRR + SoA state | 4.467–4.512 | 5.029–5.058 | 4.685–4.776 | 4.465–4.565 | **Tied Zig**, beats C/Rust |
| Frame alloc/free | Free-list + double-free guard | 2.90–3.28 | 55.01–56.41 (bitmap) | 3.66–4.48 | **1.83** | Beats C/Rust, **Zig ahead** |
| Lexicon lookup | Linear now, binary >150, hash >1000 | binary 19 ns @53 | linear 116–155 ns | — | — | Algorithm win, language-neutral |
| CPU placement | Integer-table annealing | cost 1 @1.76–4.49 ms | greedy cost 10–31 | — | — | Algorithm win |
| Buffer transform | Staged vectorizable passes | 44.3 ms staged | 121–152 ms fused | — | — | Technique win |
| Boot to prompt | Small static image | 182–189 ms O2 median | — | — | — | No rival measured yet |

Units: ns/tick scheduler, ns/op frames, as labelled elsewhere.
Frame Rust/Zig: `bench_frames_rust.rs`, `bench_frames_zig.zig`,
same free-list algorithm and guards, drain+release 32,256 frames.

## Gap analysis

Where Zig is ahead (frames 1.83 vs 2.90–3.28; scheduler tied),
the cause is the same one found in CODEGEN-AUDIT.md: per-operation
bounds/overflow branches in generated Nirmal code. The technology
per workload is already chosen correctly; the remaining lever is
compiler proof-based check elimination (remove check only where
static proof holds, keep it where it does not — safety and speed
both rise). That is the next experiment, then this matrix is
re-measured workload by workload until every row beats all three.
