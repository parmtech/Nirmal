# Boot-time experiment — QEMU start to first shell prompt

Method (`bench_boot.py`): launch the RAM console image under QEMU
TCG, timestamp process start, stop at the first `ਨਿਰਮਲ> ` prompt on
serial, then quit cleanly. 5 boots per opt level, two runs,
shared-CPU VM. This includes QEMU process start and SeaBIOS; it is
an upper bound on kernel boot, not kernel-only time.

| Image | Median boot-to-prompt | Range |
| --- | --- | --- |
| O0 | 196–197 ms | 194–325 ms |
| O2 | **182–189 ms** | 180–249 ms |

Reading: the whole stack — emulator, firmware, kernel, shell —
reaches an interactive Punjabi prompt in under 200 ms median.
O2 is consistently a little faster and its image is smaller
(console-ram ELF64 45,928 bytes vs 51,240 at O0). No claim is made
about real-hardware boot time; that needs a physical machine.
Next step if boot time matters: split firmware vs kernel time via
a serial marker at kernel entry, measured the same way.
