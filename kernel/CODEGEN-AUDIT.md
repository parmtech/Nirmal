# Codegen audit — scheduler step hot path

Why is the compiled Nirmal scheduler step 4.467–4.512 ns/tick when a
C model of the same algorithm is 0.94–1.10 ns/tick? Audit of
`kernel/build/scheduler-O2.o` (941 bytes text, 172 bytes bss):

- `nirmal_export_step` is 0x287 = 647 bytes, ~167 instructions.
- Scalars are already plain globals (`state_4.0` etc., 4 bytes each,
  one 1-byte flag): the `[i32; 1]` source form does not cost extra
  addressing in generated code. That hypothesis is dead.
- The hot tick path still pays, per tick: started-flag test, event
  dispatch compares, clock limit compare, a bounds compare + branch
  (`cmp $8; ja ud2`) before the used[] update, a signed-overflow
  branch (`jo ud2`), sleeper-count test, and separate RIP-relative
  loads/stores for clock/current/used/budget. Three `ud2` trap sites
  exist in the object.
- All state fits in ~3 cache lines, so this is instruction/branch
  count, not memory layout.

## Levers, in expected order

1. **Bounds-check elimination where provable**: `current` is only
   ever assigned 0..count by the scheduler itself; if the compiler
   can prove the invariant (or the language gains a trusted-index
   form inside `unsafe`), the per-tick compare+branch disappears.
2. **Overflow-check narrowing**: used[] increment overflow is
   unreachable before the clock limit (1e9) fires; proving that
   removes the `jo`.
3. **Event dispatch**: a dedicated tick entry point (no event
   compare chain) for the timer path, keeping the checked generic
   entry for other events.
4. Re-run `bench_all.sh` after each lever; target clearly below
   Zig 4.465–4.565 ns/tick, then keep going per owner bar.

None of these weaken safety if the proof obligation is discharged
by the compiler/language, not by deleting checks by hand.

## Dedicated tick entry: measured, neutral

Exporting the tick function directly (`nirmal_export_sched_tick`,
skipping event dispatch) was measured against `step(1)` with
`bench_tick.c`, both orders: step 3.565–3.654 ns/tick, sched_tick
3.611–3.646 ns/tick, checksums identical. Event dispatch is not
the cost (predictable branches); the export is kept as a clean
timer-path API at no measured cost. Bounds/overflow branches
remain the lever.
