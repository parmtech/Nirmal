# Compiler 100% slice A completion: driver ci, foreign 10 -> 0

Milestone: NIR-CODE-04 (compiler conversion). Base: PR #569 head
`3d4f56b` on main `6e4d6da`. Draft only; owner/Codex merges.
Blueprint frozen; this entry is append-only evidence.

## Exact counts

Compiler foreign code before this slice: **shell 6 + Python 4 = 10**
(`native-tool-ir.sh`, `pure-kit-ci.sh`, `rebuild-native-driver.sh`,
`rebuild-native-emitter.sh`, `rebuild-native-tools.sh`,
`verify-pure-rebuild.sh`, `fmt_differential.py`,
`pure_kit_library_test.py`, `test_rebuild_driver.py`,
`security_traps.py`).

After: **0**. `find compiler -name '*.sh' -o -name '*.py' -o
-name '*.c' -o -name '*.h' -o -name '*.rs' -o -name '*.zig' -o
-name '*.s' -o -name '*.S'` returns nothing, and the driver `ci`
command audits `compiler/` recursively for those extensions on
every run, fail closed. Combined with slice A part 1, compiler
foreign went 17 -> 10 -> 0. This is compiler/ only, not a
whole-repo 100% claim.

## What replaced what

- Host facilities (all Nirmal): directory listing via getdents64
  (`nh_list*`), exec capture with merged stdout/stderr, controlled
  stdin, environment (`PATH=/nonexistent`, optional
  `NIRMAL_STD_TEST`) and timeout with SIGKILL (`nh_exec`,
  `driver_launch2`, signal exit encoding 256+signal), queued
  paths/data, bounded file read, byte compare/copy, mkdir/unlink
  (`compiler/native/driver-files-linux.nirmal`,
  `driver-process-linux.nirmal`; new syscalls getdents64/kill/
  nanosleep emitted by `compiler/native/x86-64.nirmal`).
- `nirmal-self ci SEED OUT` (repo root) replaces `pure-kit-ci.sh`
  + `verify-pure-rebuild.sh`: manifest/tree cross-check
  (library 63, extra 21, corpus 67), compiler foreign audit,
  bootstrap generations to a byte-identical fixed point within 4
  (published as `OUT/gen2`), ELF64/x86-64/no-PT_INTERP check,
  hello exits 42, library 63/63, seed-vs-gen2 differential with
  determinism, native bootstrap match, formatter checks.
  Poisoned-PATH shims are replaced by `PATH=/nonexistent` on
  every subprocess plus explicit-path exec only.
- `nirmal-self library-test KIT` replaces
  `pure_kit_library_test.py`: manifest library+extra tests with
  module dependency closure, same `path 42` lines and
  `PASS n/total` summary.
- `nirmal-self trap-test KIT` replaces `security_traps.py`:
  9 entries (SIGILL = 256+4, in_bounds 42, shift_ok 32), safe
  raw-pointer dereference rejected, shared storage without
  `--single-core` rejected. Honest change: the Python oracle ran
  stage0 `-O0`/`-O2` (20 runs); the native driver has one codegen
  path and rejects `-O` flags, so trap_runs=11. The E112 code was
  stage0-only; the native diagnostic is asserted instead.
- `nirmal-self rebuild-test SEED COMPILER WORK` replaces
  `test_rebuild_driver.py`: negatives (existing output, missing
  seed, bad arity), two bootstraps, emitter IR fixed point,
  four tools byte-identical.
- `compiler/selfhost/fmt_differential_test.nirmal` replaces
  `fmt_differential.py`: same 43 synthetic cases, expected bytes
  captured from the Nirmal formatter at retirement (stage0 oracle
  is gone), idempotence asserted, exit 42. Empty-input rejection
  (status 3) is covered by the ci formatter checks.
- Gate manifest `rebuild_script=` lines became `driver_command=`
  (ci/library-test/trap-test/rebuild-test), validated by
  `pure_kit_gate.nirmal`.

## Seed transition (named, not hidden)

The pinned seed driver predates `ci` and its embedded rebuild
recipe no longer matches current source, so seed tools first
build a current-source gen1 kit (emitter, then tools, then
driver — the exact rebuild recipe). That orchestration lives in
`.github/workflows/pure-kit.yml` (CI config, not repo code);
gen1 then runs `ci`. Locally the same recipe was used to build
gen1 from the pinned seed (hashes match seed-manifest.txt).

## Local evidence (pinned seed, this tree)

- gen1 build from seed: PASS, `ci`/`library-test`/`trap-test`/
  `rebuild-test` in `--help`.
- `trap-test`: `trap_runs=11 trap_bad=0`.
- `rebuild-test`: `PASS rebuild driver equivalence` (27 s).
- `library-test`: `PASS 84/84` (63 library + 21 extra).
- `ci`: PASS in 64 s — fixed point generation 2 = 3
  byte-identical, library 63/63, differential corpus=67
  both-run=15 both-reject=52 mismatch=0, native bootstrap match,
  formatter checks PASS.
- Gate validator + test: PASS / exit 42. Fmt differential
  test: exit 42.

## Lessons

- The native backend rejects 6-argument functions in
  driver-library objects; timeout is passed via a setter.
- Immutable `ਰੱਖ` reassignment is rejected as invalid function
  body; use `ਬਦਲ` for loop-carried results.
