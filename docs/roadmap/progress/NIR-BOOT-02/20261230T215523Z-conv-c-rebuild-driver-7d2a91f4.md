# Progress event

- Blueprint: v1
- Milestone ID: NIR-BOOT-02 (driver surface); bootstrap fixed point also
  evidences NIR-BOOT-03, not claimed complete
- Event: TESTED
- UTC date/time: 2026-12-30T21:55:23Z
- Worker and role: conversion worker C (shell bootstrap/rebuild to
  Nirmal driver equivalents)
- Unique attempt/event ID: 7d2a91f4
- Prior/superseded/reopened event paths: none
- Scope / acceptance slice: `nirmal-self rebuild|bootstrap SEED_KIT_DIR
  COMPILER_DIR OUT_DIR` as driver equivalents of
  rebuild-native-emitter.sh, rebuild-native-tools.sh,
  rebuild-native-driver.sh, native-tool-ir.sh and
  bootstrap.sh --from-emitter
- Dependencies and evidence paths: compiler/selfhost/compiler.nirmal,
  compiler/native/driver-files-linux.nirmal,
  compiler/selfhost/driver_posix.c,
  compiler/selfhost/test_rebuild_driver.py,
  docs/NIRMAL-INSTALLED-COMPILER.md
- Base SHA: 91d1650 (main)
- Tested exact SHA: base 91d1650 plus this branch's working tree
  (branch commit recorded in the PR)
- Branch / PR: draft PR from this branch; owner review, no merge
- Integrated main SHA (required for COMPLETE): n/a (TESTED only)
- Test environment: Linux x86-64 VM, seed kit built from 91d1650
  sources, clang 23.1.8 only for the POSIX-shim compile check and the
  initial shell-script gen1 build
- Approval references: owner direction 2026-12-31 (repo 100% Nirmal);
  deletion of shell scripts not done, owner decides

## Changes and evidence

Driver policy (`compiler.nirmal`) gains `rebuild`/`bootstrap`: seed
tools build the emitter, rebuilt emitter + seed backend/linker build
the tools, rebuilt kit builds the driver, all in one private stage
directory. The host shim slot table generalizes from 2 to 33 named
slots and gains `nh_publish_dir` (create-only directory publication)
and `nh_same` (streamed byte comparison), mirrored in the native
Linux shim and the POSIX C shim; host-ABI count 10 -> 12. `bootstrap`
additionally requires rebuilt-emitter self-emit IR to equal
seed-emitter self-emit IR byte for byte. Output directory must not
exist; failed runs publish nothing.

| Criterion | Test and expected outcome | Actual result / exit status | Evidence |
|---|---|---|---|
| Gen1 build from modified sources via existing shell script + 91d1650 seed kit | rebuild-native-driver.sh exits 0, driver --help lists rebuild/bootstrap | PASS, 3m20s | /tmp/kit1 during session |
| Driver bootstrap (native) | kit1 bootstrap seed=kit1 -> PASS bootstrap byte-identical + PASS rebuild | PASS, 70s | emitter.ll == rebuilt-emitter.ll, 1,851,104 bytes |
| Fixed point | kit2 bootstrap seed=kit2 -> kit3; 4 executables byte-identical kit2 vs kit3 | PASS, 64s | sha256 nirmal-self 253a3011…, emitter 70b804fd…, native 770be116…, link 691ec531… (identical both generations) |
| POSIX/clang driver parity | clang-built driver (driver_posix.c -Wall -Wextra -Werror) bootstrap seed=kit3 | PASS, 50s; nirmal-self sha256 identical to native kit | --check-host-abi exit 0 |
| Equivalence test script | python3 compiler/selfhost/test_rebuild_driver.py /tmp/kit3 compiler | PASS rebuild driver equivalence, 105s | includes negatives below |
| Negatives fail closed | existing OUT_DIR -> 1; missing seed -> 1 and no OUT_DIR created; bad arity -> 2 + usage | PASS | session log |
| Regression smoke | kit3 check exit 0; emit-ir exit 0; build of hosted hello fails "native backend does not support this IR" identically on unmodified 91d1650 seed kit (pre-existing, not a regression) | PASS as stated | session log |

## Gate results

G1 (local tests): PASS for the slice above. G2-G7: NOT APPLICABLE /
not run. Not verified: full compiler test suite, CI, Windows/macOS/
AArch64, concurrent rebuild races, symlink attacks on SEED_KIT_DIR /
COMPILER_DIR paths (seed/source paths are trusted inputs, as with the
shell scripts).

## Blockers / honest limits

- Seed creation still shell/clang: `bootstrap.sh` stage0 mode (Rust
  seed + clang) and `build-self-driver.sh` (clang + host_io.c +
  driver_posix.c) have no driver equivalent; `rebuild` requires an
  existing seed kit. `emit-cache.sh` also has no equivalent yet.
- Shell scripts are NOT deleted in this PR; equivalents land first,
  owner decides removal after review.
- `nh_publish_dir` failure after mkdir leaves a partial output
  directory for inspection (documented in code/docs).
- Bootstrap wall time ~60-70s per generation on this VM (emitter
  self-emit dominates); no speed claim.

## Review and next action

Owner/independent review of the draft PR. Next slices if approved:
delete or shim the four rebuild scripts, driver equivalent for
emit-cache, and a seed-creation path that does not need clang.
