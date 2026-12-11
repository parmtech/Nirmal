# K3 scheduling and two-CPU experiments

[The policy](scheduler.nirmal) chooses the next task. The x86-64 adapter
owns stacks and starts or resumes that task. Both run in the guest. The
host suite also calls the same compiled policy object directly so a failing
decision can be reproduced without booting an emulator.

ਤਿੰਨ ਕੰਮਾਂ ਦਾ ਭਾਰ ਬਰਾਬਰ ਹੋਵੇ ਤਾਂ ਤਿੰਨਾਂ ਨੂੰ ਵਾਰੀ ਸਿਰ ਇੱਕ-ਇੱਕ ਟਿੱਕ
ਮਿਲਦਾ ਹੈ। ਜੇ ਭਾਰ ੧, ੨ ਤੇ ੩ ਹੋਵੇ ਤਾਂ ਪਹਿਲੇ ਕੰਮ ਨੂੰ ਇੱਕ ਟਿੱਕ, ਦੂਜੇ ਨੂੰ
ਦੋ ਤੇ ਤੀਜੇ ਨੂੰ ਤਿੰਨ ਟਿੱਕ ਮਿਲਦੇ ਹਨ। ਸੁੱਤਾ ਹੋਇਆ ਕੰਮ ਜਾਗਣ ਮਗਰੋਂ ਆਪਣੀ
ਅਗਲੀ ਵਾਰੀ ਦੀ ਉਡੀਕ ਕਰਦਾ ਹੈ।

## Scheduler contract

All seven native callbacks have the signature `int32_t (int32_t)` and
the prefix `nirmal_export_`. Calls into this module are serialized with
interrupts masked. ID 0 is idle. IDs 1–8 are permanent for this boot.

| Nirmal function | Export suffix | Input and result |
| --- | --- | --- |
| ਜੋੜ | `add` | Before launch, register weight 1–4 and receive the next ID. |
| ਕਦਮ | `step` | Apply one event and return the selected ID. |
| ਜਗਾਓ | `wake` | Mark a sleeping task runnable. Return 1 and keep the current task. |
| ਹਾਲਤ | `state` | ID 1–8 gives 0 unused, 1 runnable or running, 2 asleep, 3 exited. |
| ਗਿਣਤੀ | `ticks` | ID 0–8 gives the number of charged timer ticks. |
| ਘੜੀ | `clock` | Argument 0 gives all ticks including idle. |
| ਮੌਜੂਦਾ | `current` | Argument 0 gives the running ID, initially 0. |

Invalid operations return −1 before changing state. The first `step(0)`
closes registration. The remaining event codes are as follows.

| Event | Effect |
| --- | --- |
| 1 | Charge the interrupted ID, wake expired sleepers, then continue the current budget or select another ID. |
| 2 | Yield the unused part of the current budget. |
| 3 | Retire the current ID. Its tick counter stays available. |
| 4–1,000,003 | Sleep for event minus three timer ticks. |

Only a timer tick advances time. The clock rejects further ticks at
1,000,000,000. An idle CPU preserves the cursor of the last real task.
Selection scans at most one lap starting after that cursor. A newly
selected task receives its full weight in ticks. A sleeper count avoids
scanning for deadlines when every task is awake. This is weighted
round-robin. Higher weights give longer slices and no strict priority
ordering or real-time guarantee.

## Preemption and recovery

1. Each scheduler image first runs the [K2 memory and IRQ probes](README.md).
   The Nirmal allocator supplies four 4 KiB frames per worker. The adapter
   maps each 16 KiB stack between unmapped pages. The bootstrap stack
   becomes the idle stack.
2. IRQ0 enters vector 32. A kernel-only software gate at vector 48 carries
   launch, yield, sleep and exit. Both paths save 15 general registers, the
   hardware return frame and the 512-byte x87/SSE state on the interrupted
   stack. [switch.s](switch.s) restores the selected stack and uses
   `iretq`. The guest assumes baseline x86-64 without AVX.
3. Three workers enter CPU-bound loops with distinct integer and XMM
   values. There is no yield or halt inside the loop. On every hardware
   tick [tasks.c](tasks.c) checks the PIC in-service bit, the saved
   instruction address, stack bounds, register values, CPU time and the
   selected order. The interrupt path deliberately clobbers two live
   registers after saving them. Workers check their restored values and a
   stack-local value again when execution resumes.
4. After six complete rounds the timer is masked during voluntary transitions.
   Task 1 yields. Tasks 2, 3 and 1 sleep for three, one and two ticks.
   The idle context enables IRQ0 and halts. On the next tick task 3 wakes
   and explicitly wakes task 2 early. Both exit. The second idle tick
   wakes task 1, which exits last. Cleanup runs on the idle stack. It
   unmaps and invalidates each stack page before releasing its frame.
   The final free-frame count must match its initial value.

Each image runs with 96 MiB at both optimization levels. The host compares
the full serial transcript and checks QEMU exit status 39. A switch counts
a change of running ID, including launch and idle transitions.

| Mode | Worker ticks | Idle ticks | Total ticks | ID changes | Reclaimed frames |
| --- | --- | ---: | ---: | ---: | ---: |
| Equal weights | 6, 6, 6 | 2 | 20 | 28 | 12 |
| Weights 1, 2, 3 | 6, 12, 18 | 2 | 38 | 28 | 12 |

## Two logical CPUs

A separate PC image starts xAPIC ID 1 from CPU 0. The [startup stub](ap.s)
is copied into the bootstrap-reserved page at 0x8000, below this QEMU
loader's memory map. [ap.c](ap.c) uses the local APIC through a dedicated
page and PIT channel 2 for startup delays. This arrangement is specific
to the tested QEMU PC layout. It assumes xAPIC, two fixed IDs and a
separate 32 KiB stack for the secondary CPU.

[The two workers](smp.c) claim 4,096 jobs in 32 batches through atomic
ticket counters. Each CPU claims one job at the start of each batch and
waits for the peer before competing for the rest. This guarantees that
both CPUs participate. Each job calls [a stateless Nirmal function](job.nirmal).
A duplicate claim fails. CPU 0 checks each owner, each result against an
independent 64-bit calculation and the final totals after the secondary
signals completion. The host expects exit status 41.

This establishes two-CPU startup and shared work distribution. The mutable
scheduler module still runs on a single CPU. Preemptive scheduling across
CPUs, migration, processor-local interrupt timers, user-mode isolation and
general lock APIs remain open. The stack guards are unmapped. A stack
overflow is fatal in this probe.

## Host checks and timing

Run the [full kernel test command](README.md#run-the-probes) from the
repository root. `BENCH_CC=clang-18` selects the C compiler used for the
comparison in CI. Shell artifacts are written under `kernel/build/`.

- [scheduler_test.c](scheduler_test.c) uses absolute deadlines and circular
  rank as an independent model. It checks 16 deterministic sequences of
  8,192 operations per optimization level, as well as fixed traces, invalid
  requests, idle accounting and weight changes between tasks. Each
  scenario starts in a fresh process.
- [bench.c](bench.c) times an eight-runnable-task workload with weights
  1, 2, 3, 4 repeated twice. Every batch has 200,000 tick decisions. Two
  warmups precede nine measured pairs with alternating order. Both
  versions use the same clock, trace buffer and flags for optimization.
  Both can skip the deadline scan. The C comparator implements only the
  tick path. Validation of every returned ID, checksum and charged time
  occurs outside the timed region.
- `scheduler.csv` contains raw samples. `scheduler-timing.txt` records
  the medians. `bench-compiler.txt` and the workflow's `results/versions.txt`
  identify the tools. This hosted benchmark includes the cost of recording
  each decision. It excludes IRQs, register saves, task execution and SMP
  contention. Shared runners vary. A single result cannot establish which
  language is faster overall.
