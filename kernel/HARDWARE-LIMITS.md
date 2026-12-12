# Hardware is the only limit — artificial limits audit

Owner direction (2026-12-12): the only limit should be the
hardware's own capacity; Nirmal must never impose a limitation
of its own. Audit of current kernel limits, classified:

## Hardware-derived (keep)

- Frame size 4096, page-table entries 512, window slots 512:
  x86_64 architecture facts.
- Identity map first 2 MiB, window at 4 MiB: bootstrap layout,
  sized by page-table structure, not policy.
- Serial/IDE/LAPIC addresses: device facts (ACPI discovery now
  replaces fixed CPU assumptions; MADT count is read, not assumed).

## Artificial (must grow with hardware, tracked)

| Limit | Now | Hardware truth | Path |
| --- | --- | --- | --- |
| Frames | 32,768 (128 MiB) | RAM size from memory map | Size state array from map; 16-bit state halves cost (FRAME-BENCH) |
| Scheduler tasks | 8 | CPU count × runnable work | Arrays sized by task table allocation, SoA preserved |
| Shell image | 8 KiB (2 pages) | RAM | Loader segment count from ELF, frames as needed |
| File slots | 16 | Disk/RAM | Volume directory capacity |
| Lexicon entries | 67, linear scan | RAM/cache | Binary >150, hash >1000 (measured thresholds) |
| CPUs | 2 (BSP+1 AP) | MADT count (now read at boot) | Per-CPU arrays sized by MADT, IPI to all |
| Spin bound | 1,000,000 tries | Time, not count | TSC-based bound; count is a safety net only |
| Sleep/event range | 1,000,003 | Clock width | 64-bit clock when tick rate demands |

## Rule

Every limit in kernel code must cite its hardware source or carry
a tracked path to grow. A limit that exists only because "that
was enough for the test" is a bug against this direction. Safety
bounds (validation, rejection of corrupt input) are not limits on
capacity and stay: the hardware may be big, input may still be
wrong, and wrong input is rejected at any scale.
