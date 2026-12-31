# Seed ancestry: C shims, their Nirmal replacements, and the elimination plan

Conversion B, base `91d1650`. This document is the honest inventory of
where C still exists in the compiler path, what already replaces it in
Nirmal, and how the remaining trust in the original seed is reduced.
It does not claim the ancestry is already erased: a seed that was
first built with other tools cannot be retroactively un-built. What
can be done is (a) prove the kit rebuilds itself with no C/Rust
toolchain, (b) shrink the C surface to a documented bootstrap-only
role, and (c) verify the seed by independent reproduction
(diverse double-compiling) instead of trusting one build.

## The two C shims

| File | Lines | Role |
|---|---|---|
| `compiler/src/host_io.c` (+ `compiler/src/utf8.h`) | 796 (+29) | Host runtime for hosted programs: stdout/stdin, argv, file read/write/append, env, time, sleep, random, pid, process run, loopback TCP (`nirmal_write`, `nirmal_read`, `nirmal_arg*`, `nirmal_*_file`, `nirmal_env*`, `nirmal_time_*`, `nirmal_sleep_ms`, `nirmal_random_byte`, `nirmal_pid`, `nirmal_process_run*`, `nirmal_net_*`). |
| `compiler/selfhost/driver_posix.c` | 234 | Driver host bridge for the clang-linked self driver: argument staging, sibling-tool lookup, slot staging, running sibling tools, publishing output (`nh_begin`, `nh_byte`, `nh_sibling`, `nh_stage`, `nh_slot`, `nh_run`, `nh_readbyte`, `nh_publish`, `nh_show`, `nh_native`). |

Related C outside this slice (not claimed replaced here):
`compiler/dreamer/linux-host.c` (550 lines, dreamer experiment),
`compiler/tests/host_io_concurrency_test.c` (207 lines, test probe),
benchmark C baselines, and the kernel C prototype (NIR-OS-12 owns
that retirement).

## Where each shim is still used at `91d1650`

`host_io.c` is referenced by exactly these paths:

- `compiler/selfhost/bootstrap.sh` — seed creation only
  (stage0 Rust → stage1/2/3 emitter, clang links).
- `compiler/selfhost/build-self-driver.sh` — seed-kit creation only
  (clang links `driver.ll` + `driver_posix.o` + `host_io.o`).
- `compiler/src/main.rs` — the Rust stage0 embeds `host_io.c` and
  links it into hosted user programs that use argv/host builtins
  (`needs_host_io` / `with_host_io`).
- `compiler/dreamer/build.sh`, `compiler/selfhost/differential.py`,
  `compiler/selfhost/test_self_driver.py`,
  `compiler/tests/native.rs`, `compiler/tests/host_io_concurrency.sh`
  — tests/differential harness for the hosted path.

`driver_posix.c` is referenced only by `build-self-driver.sh`
(seed creation, plus its `--check-host-abi` self-check) and
`test_self_driver.py`.

Neither file is used by the pure rebuild path:
`rebuild-native-driver.sh`, `rebuild-native-emitter.sh`,
`rebuild-native-tools.sh` and `native-tool-ir.sh` contain no
reference to clang/cc/gcc/cargo/rustc/ld (grep-audited by
`verify-pure-rebuild.sh`).

## Nirmal replacements that already exist

The native kit replaces both shims for the compiler itself, in
Nirmal, on Linux x86-64 syscalls (no libc):

| C shim surface | Nirmal replacement |
|---|---|
| `driver_posix.c` `nh_*` bridge (staging, sibling tools, run/publish) | `compiler/native/driver-main-linux.nirmal`, `driver-arguments-linux.nirmal` (168 lines), `driver-process-linux.nirmal` (109), `driver-files-linux.nirmal` (390); the `nh_*` externs in `compiler/selfhost/compiler.nirmal` are satisfied by these in the native kit, and by `driver_posix.c` only in the clang-linked seed. |
| `host_io.c` argv/file/env/process subset the driver and emitter need | `driver-arguments-linux.nirmal`, `driver-files-linux.nirmal`, `driver-process-linux.nirmal`, `emitter-linux.nirmal` (191), `backend-linux.nirmal` (106), `utf8-memory.nirmal` (replaces `utf8.h` role), syscall/runtime objects emitted by `nirmal-native` (`--write-native-runtime`, `--write-emitter-system`, `--write-driver-*-system`). |
| clang as assembler/linker for the kit | `compiler/native/x86-64.nirmal` (backend) + `compiler/native/link-x86-64.nirmal` (linker); kit executables have no `PT_INTERP`. |

Not yet replaced (honest gap): the full hosted user-program runtime
in `host_io.c` — net (`nirmal_net_*`), time/sleep/random/pid,
process-run variants, buffered stdin/stdout semantics — for programs
built through the Rust stage0 + clang path. The native kit is a
supported subset (Linux x86-64); hosted-surface parity is a separate
slice and must land with differential tests before `host_io.c` can
be deleted rather than merely bypassed.

## Proof that the kit rebuilds without C/Rust

`compiler/selfhost/verify-pure-rebuild.sh SEED_KIT OUTPUT_DIR`
(fail-closed): poisons clang/clang-19/cc/gcc/cargo/rustc/ld on
`PATH` (shims record the attempt and exit 99), rebuilds gen1 from
the seed and gen2 from gen1 under an otherwise empty environment,
requires two consecutive generations byte-identical file-for-file
(a fixed point within 4 generations: gen1 = gen2 when the seed
matches the source, gen3 = gen4 after a backend codegen change,
so codegen work needs no seed republish), no `PT_INTERP` in any
output executable, and an output-built hello program exiting 42.
Measured results for the run at this base are recorded in the
NIR-BOOT-03 progress entry that accompanies this document.

## Seed-ancestry elimination plan

1. **Freeze and hash the seed.** Publish the seed kit with SHA-256
   per executable and the exact source SHA + toolchain versions that
   produced it. From then on, normal builds use
   `rebuild-native-driver.sh` from that seed; `bootstrap.sh` /
   `build-self-driver.sh` become documented bootstrap-from-scratch
   only, not the default path.
2. **Diverse double-compiling (trust reduction).** Independently
   rebuild the seed on a second host/toolchain combination
   (different clang/Rust versions, ideally different OS image),
   run each seed through two pure generations, and require the two
   gen2 kits to be byte-identical. Agreement of independently
   produced seeds is the standard evidence that no single seed
   build was tampered with or silently divergent. Any mismatch is
   a stop-and-investigate gate, not a warning.
3. **Reproducibility record.** Record source SHA, seed hashes,
   gen1/gen2 hashes and environment in a progress entry per
   release candidate (NIR-BOOT-03/NIR-BOOT-04); signed manifest
   only after owner-approved signing process exists.
4. **Retire `driver_posix.c` from the default path.** Once a frozen
   seed kit is published (step 1), remove the clang-linked
   self-driver from CI/default instructions; keep the file only
   inside the bootstrap-from-scratch recipe until step 2 has two
   independent seeds, then delete it with its test references.
5. **Port the remaining `host_io.c` hosted surface to Nirmal**
   (net/time/random/process/stdio semantics), each builtin with
   differential tests against the C version, then delete
   `host_io.c`/`utf8.h` and the `main.rs` embedding. Deletion is
   gated on parity evidence, not on this plan.
6. **No silent fallback.** Until deletion, any path that still
   links C must say so in its output/docs (as `bootstrap.sh` and
   `build-self-driver.sh` do); the pure path must never fall back
   to clang when a tool is missing — `verify-pure-rebuild.sh`
   fails closed instead.

Scope honesty: Linux x86-64 only; other targets still need their
own native driver/host layer before the same claim can be made.
Nothing here merges or deletes anything by itself; each step is a
separate owner-reviewed draft PR.
