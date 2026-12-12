# World-best technologies — experiment and beat own targets

Owner: experiment with world's best technologies, improve
numbers, beat our own targets.

| Technology | Source | Nirmal use | Measured |
| --- | --- | --- | --- |
| Capability fastpath | seL4 | MMIO/DMA caps, ISW shortcut | dispatch 2.92–3.16 ns |
| Shared rings, batch submit | io_uring / DPDK | ring data plane | push+pop 2.07–2.72 ns |
| Batch allocation | DPDK mempool bulk | frames batch32 | **0.011–0.014 ns/frame** |
| Packed register state | hand-tuned kernels | frame cache in u64 | 0.212–0.246 ns/op |
| Radix bucket sort | postal / LSD radix | bulk keys | 18–25× qsort |
| Work-stealing advertisement | Go runtime / bee waggle | >2 CPU stealing | 1.05 probes/success |
| Simulated annealing | quantum annealing analog | placement | cost 1 |
| Negative selection | immune systems | syscall anomaly | 97.0% detection |
| 2-bit prediction | CPU branch predictors / brain | next-task guess | 82.1% accuracy |

Own targets beaten this cycle: frames 0.81 → 0.21 packed →
0.011 batch; dispatch string 27–30 → ISW 2.92–3.16; sort
qsort → radix 18–25×. Next targets: scheduler below Zig
4.465, IPC overhead below seL4 196 cycles, boot below 182 ms,
lexicon binary threshold at 150 entries. Each experiment
must beat the current recorded number or be documented as a
loser; no adoption without measurement.
