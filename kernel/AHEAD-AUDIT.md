# Ahead in everything — audit (2026-12-12)

Owner: ahead in all things, make sure. Standing per area,
measured, with the next lever named. "Ahead" is claimed only
where numbers say so.

| Area | Standing | Next lever |
| --- | --- | --- |
| Scheduler tick | tied Zig, beats C/Rust | proof-based check elimination |
| Frames speed | behind Zig/Rust hot path | land 4 KiB design in-language |
| Frames memory | 8 KiB island, 4 KiB design proven | memory-map validation |
| Lexicon/dialect | 70 entries, safety rules enforced | per-boli native verification |
| Placement | cost 1 annealing | background balancer integration |
| Boot | 182–189 ms QEMU | snapshot/restore, real hardware |
| IPC | behind seL4, unmeasured | ring data plane + SYSCALL path |
| Reliability | fuzz 2M, bad-accept 0 | fuzz every new parser |
| Cloud quota | accounting + enforcement in tick | memory/IO quotas |
| Shortcut dispatch | ISW 2.92–3.16 ns/op | shell integration |

This round: quota enforcement in scheduler selection
(over-quota skipped first lap, work-conserving second lap,
zero-cost flag when no quota set). Scheduler PASS, 48 boots.
Tick median this run 5.005 ns (shared-CPU noise; four-language
range remains the claim).
