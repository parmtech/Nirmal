# OS benchmark baseline — Nirmal vs Linux, method and first numbers

Blueprint NIR-PERF-02 (OS boot, scheduler, latency; same-hardware
baseline including Linux where appropriate) starts here as a
methodology + first measured baseline. Rule (kernel/PERFORMANCE.md):
no speed claim without a number, a method and its limits. Nothing in
this file claims Nirmal is faster than Linux; several cells are
explicitly NOT MEASURED yet, with the missing harness named.

## Environment for the numbers below (2026-12-30)

Shared-CPU Linux VM (other agents active, load avg ~1.5–2.9),
AMD EPYC 9D25, 4 vCPU visible, Linux 7.0.0-58-generic host,
QEMU 8.2.2 TCG (no KVM claim), gcc 13.3. Absolute nanoseconds are
inflated/noisy on this VM; treat them as a same-machine baseline to
re-run on quiet hardware, not hardware truth. Medians of 9 reps
unless stated; ranges show the noise instead of hiding it.

## What is measured, and how

| Metric | Nirmal method | Linux method | Comparable? |
|---|---|---|---|
| Boot to prompt | `kernel/bench_boot.py`: QEMU process start → first `ਨਿਰਮਲ> ` serial prompt, 5 boots/opt, includes SeaBIOS | NOT MEASURED: no Linux guest image in repo; needs a minimal Linux initramfs boot in the same QEMU topology | Not yet |
| Syscall latency | NOT MEASURED in-guest: ring-3 syscall path exists (`kernel/user.nirmal`, rings) but no in-guest rdtsc harness yet | `bench_linux_baseline.c`: raw `syscall(SYS_getpid)`, 9×200k | Not yet |
| Context switch / IPC | NOT MEASURED in-guest: scheduler + queues exist, no ping-pong rdtsc harness yet | pipe ping-pong 1 byte, 9×20k round trips (= 2 context switches + 4 syscalls per round trip) | Not yet |
| Scheduler tick policy | `kernel/bench.c` hosted: 9×200k ticks, Nirmal vs identical C policy, checksum-matched | `sched_yield` hosted (different operation: full yield syscall, not tick policy) | Policy-vs-policy only for Nirmal/C; Linux cell is reference, not equivalent |
| Image size | console-ram ELF64 bytes | NOT MEASURED (no comparable minimal Linux image built) | Not yet |

## Numbers (2026-12-30, this VM)

Nirmal, QEMU TCG boot-to-prompt (2 runs × 5 boots):

| Image | Median | Range | ELF64 size |
|---|---|---|---|
| O0 | 546 ms, 637 ms | 468–793 ms | 60,280 B |
| O2 | 228 ms, 231 ms | 224–322 ms | 50,328 B |

Earlier recorded run (kernel/BOOT-TIME.md, quieter VM): O2 median
182–189 ms. The gap between sessions is VM contention, which is
exactly why boot numbers must name the machine and load. This is
emulator + firmware + kernel + shell, an upper bound on kernel
boot, and says nothing about real-hardware boot time.

Nirmal scheduler tick policy, hosted (`kernel/build/bench`, built by
`kernel/smoke.sh --build-only`; checksum identical Nirmal/C):

| Policy | Median ns/tick (2 runs) | Note |
|---|---|---|
| Nirmal | 5.05, ~5.15 | spikes to 16.9 under contention |
| C baseline | 4.51, ~4.56 | same workload, same checksum |

Earlier recorded (PERFORMANCE.md): Nirmal 4.26–4.31, C 4.53–4.54.
On this contended VM the order flips; no winner is claimed from
either session alone. Hosted policy only: IRQ delivery and context
switch excluded.

Linux, hosted on the same VM (`gcc -O2 kernel/bench_linux_baseline.c`,
3 runs, median of 9 reps each):

| Metric | Median | Range across reps/runs |
|---|---|---|
| `syscall(getpid)` | 600–633 ns | 582–1015 ns |
| `clock_gettime` vDSO (reference) | 47–60 ns | 46–65 ns |
| pipe ping-pong round trip | 13.0–13.7 µs | 11.3–18.5 µs |
| `sched_yield` | 892–917 ns | 881–1517 ns |

These Linux numbers are far above bare-metal norms (getpid is
usually tens of ns): shared vCPU quota + virtualization + load.
They are a baseline for this VM only and must be re-measured on
quiet, pinned hardware before any Nirmal-vs-Linux comparison.

## Gaps before any fastest-OS claim (next harnesses, in order)

1. In-guest rdtsc harness in the QEMU kernel: syscall round trip,
   task ping-pong context switch, IPC queue latency — same shapes
   as the Linux cells above. (PERFORMANCE.md queue item 1.)
2. Minimal Linux guest (kernel + initramfs shell) booted in the
   identical QEMU topology for boot-to-prompt; report firmware,
   kernel and userspace splits via serial markers on both sides.
3. Quiet/pinned hardware rerun of every cell, plus real-hardware
   boot on an approved machine; QEMU TCG numbers never substitute.
4. Storage/network throughput and power (NIR-PERF-02 full scope)
   once NIR-OS-06/07 exist.

Until 1–3 land: boot and tick-policy numbers exist for Nirmal,
syscall/IPC/yield numbers exist for Linux on this VM, and no
cross-OS speed conclusion is supported.
