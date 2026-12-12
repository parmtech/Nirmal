
## Dedicated tick entry: measured, neutral

Exporting the tick function directly (`nirmal_export_sched_tick`,
skipping event dispatch) was measured against `step(1)` with
`bench_tick.c`, both orders: step 3.565–3.654 ns/tick, sched_tick
3.611–3.646 ns/tick, checksums identical. Event dispatch is not
the cost (predictable branches); the export is kept as a clean
timer-path API at no measured cost. Bounds/overflow branches
remain the lever.
