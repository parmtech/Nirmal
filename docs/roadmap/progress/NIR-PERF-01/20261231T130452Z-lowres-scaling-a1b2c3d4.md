# Progress event

- Blueprint: v1
- Milestone ID: NIR-PERF-01
- Event: TESTED
- UTC date/time: 2026-12-31T13:04:52Z
- Worker and role: Muse worker (low-resource + scaling slice)
- Unique attempt/event ID: lowres-scaling-a1b2c3d4
- Prior/superseded/reopened event paths: none
- Scope / acceptance slice: low-resource profiles (CPU/RAM caps, single
  core, small memory) + input/worker scaling vs C/Rust/Zig, fair flags,
  RAM/binary/CPU/time measured, A/B winner only adopted, safety preserved.
- Dependencies and evidence paths: benchmarks/low_resource.py,
  benchmarks/README.md (Low-resource profiles + scaling section)
- Base SHA: 4f477f34a0b9665df7d708000debbc3c9b5f50db
- Tested exact SHA: base + this branch diff (draft PR, unmerged)
- Branch / PR: muse/nir-perf-01-low-resource-scaling (draft PR)
- Integrated main SHA (required for COMPLETE): n/a (TESTED, not COMPLETE)
- Test environment: Linux x86_64 VM, 4 cores, loaded by parallel workers;
  clang 23.1.8, rustc 1.75.0, Zig missing; Nirmal pure kit rebuilt from
  base source with rebuild-native-driver.sh (seed kit ancestry only).
- Approval references: owner task 2026-12-31 (draft PR only, no merge/
  publish/spend/device).

## Changes and evidence

1. `benchmarks/low_resource.py` (new): tiny (1 CPU + 64 MiB RLIMIT_AS),
   small (1 CPU + 256 MiB), standard profiles; A/B variants C
   -O2/-Os/-O2 -march=native, Rust -O / -O opt-s+strip, Nirmal pure
   (traps ON, no check-disabling variant); input scaling 0.1x/1x/2x
   with cross-tool exit agreement; 1/2/4 parallel-process workers
   (labelled process throughput, not threads); min-compile-cap probe.
2. A/B optimization adopted (winner only):
   `compiler/native/emitter-linux.nirmal` +
   `compiler/native/backend-linux.nirmal` source/IR read reservation
   ladder 256→64→16→4→1 MiB on map failure. Reject-never-truncate:
   a source filling the smaller buffer is rejected exactly as an
   oversize source was before. No other optimization adopted; C -Os
   and Rust opt-s+strip lost their A/B and were not adopted anywhere.

| Criterion | Test and expected outcome | Actual result / exit status | Evidence |
|---|---|---|---|
| Tiny compile | compile workload/call/array at 1 CPU + 64 MiB AS cap | Nirmal compiles+runs correct all 3; clang/rustc fail all variants; Zig missing | low_resource.py run 7/compile 3 |
| Min compile cap | grid probe 32..1024 MiB | Nirmal 44 MiB, clang 384, rustc 512 | same run |
| A/B safety | pre/post-fix output + all 6 workloads | workload binary byte-identical; exits 226/175/94/154/8/107 | cmp + manual runs |
| No truncation | 6 MiB source at 64 MiB cap; 20 MiB source | 6 MiB builds+runs 226; 20 MiB clean reject, no output (same pre-fix: pre-existing limit) | manual runs |
| Input scaling | 0.1x/1x/2x exit agreement Nirmal/C/Rust | agree all 3 workloads; 5x Nirmal traps SIGILL on i32 overflow (pre-existing), C wraps UB | same run + manual 5x |
| Worker scaling | 1/2/4 processes throughput | 1.1-2.4x on loaded VM, noise-dominated; no claim | same run |
| Standard A/B | winner per tool | C -march=native, Rust -O; Nirmal ahead workload, behind call/array | README table |

## Gate results

G5 performance: measured, fair flags stated, no universal claim.
Other gates: NOT APPLICABLE to this benchmark slice except safety
(trap behaviour unchanged, verified above). INCOMPLETE: Zig column
(toolchain missing), quiet-machine worker scaling, run-RAM below the
~11.8 MB ru_maxrss floor, thread scaling, Nirmal native-CPU variant,
allocations/strings/I/O representative benchmarks (milestone scope
remaining). No merge, publish, spend, or device use.

## Review and next action

Independent reviewer: check ladder reject path + rerun
`NIRMAL_BIN=<kit>/nirmal-self python3 benchmarks/low_resource.py` on a
quiet machine with Zig installed. Owner decides merge. Next slices:
Zig column, native-CPU codegen variant, quiet scaling rerun.
