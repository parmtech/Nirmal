# Progress event

- Blueprint: v1
- Milestone ID: NIR-CODE-04 (compiler 100% slice A; also touches
  NIR-BOOT-03 hosted runtime and NIR-QA-01 scaling gate)
- Event: TESTED
- UTC date/time: 2026-12-31T22:52:18Z
- Worker and role: Donna conversion worker (slice A COMPILER)
- Unique attempt/event ID: compiler100a-6e4d6da
- Prior/superseded/reopened event paths: none
- Scope / acceptance slice: retire compiler foreign files with
  byte-identical Nirmal replacements where parity gates pass;
  name exact blockers where they do not. Draft PR only.
- Dependencies and evidence paths:
  compiler/cross/frontend_aarch64.nirmal,
  compiler/cross/frontend_aarch64_test.nirmal,
  compiler/cross/payload_driver.nirmal,
  compiler/tests/check_scaling.nirmal, pure-kit CI
- Base SHA: 6e4d6dab1fa8f948e468c42e502a56cb57a0451c
- Tested exact SHA: draft PR head (see PR)
- Branch / PR: muse/nirmal100-compiler-a (draft)
- Integrated main SHA (required for COMPLETE): not applicable
- Test environment: Linux x86-64, published seed kit
  seed-20261231-48bd34b plus shell-rebuilt gen1 and driver
  bootstrap fixed point (genBoot = genBoot2, all 4 tools
  byte-identical, nirmal-self sha256
  1cef0c5f2287ba259552db4497bc3b7c2da6b57f79556aaedc4215b40e4acabd)
- Approval references (only when required): owner 100% direction
  2027-01-01; draft only, owner merges; no publish/spend

## Exact counts

Compiler foreign files before: .py 10, .S 1, .sh 6 (17).
After this slice: .py 4, .S 0, .sh 6 (10).
Deleted (7): compiler/cross/aarch64_codegen.py,
nirmal_frontend.py, build_mobile_payload.py,
test_aarch64_codegen.py, test_mobile_payload.py,
compiler/native/hosted-runtime.S,
compiler/tests/check_scaling.py.
Added (4): compiler/cross/frontend_aarch64.nirmal,
frontend_aarch64_test.nirmal, payload_driver.nirmal,
compiler/tests/check_scaling.nirmal.
Remaining foreign (10): compiler/selfhost/fmt_differential.py,
pure_kit_library_test.py, test_rebuild_driver.py,
compiler/tests/security_traps.py, and the 6 shell scripts
(native-tool-ir.sh, pure-kit-ci.sh, rebuild-native-driver.sh,
rebuild-native-emitter.sh, rebuild-native-tools.sh,
verify-pure-rebuild.sh). Compiler slice is NOT 100% yet.

## Parity evidence

Cross payload, identical sources/inputs, byte-identical to the
Python original (goldens captured before deletion, pinned in
pure-kit.yml and android-emulator.yml):
- libnirmal_mobile.so 49,989 B sha256
  f9398bf02a095862c5c0226cfc6d3af15ab6333cd8aa3c240eaf4367e86a0497
- mobile_test_aarch64 36,864 B
  c7503322ea4e88472f2c3ef407fec53820de4348af71506c0510bdf3c495d250
- hello_mobile_aarch64 28,672 B
  7456da75a2f96b50e3f46ffc65fef6b6d6bcb8aa62b1990bbfa9c1cfd4142eac
- android_test_aarch64 40,960 B
  09c84b294254ab16b9880304daa57041f52f6f697e326eb030652c57ef64c270
Verified with both the seed kit and the fixed-point kit.
payload_driver exits: 0 ok, 2 usage (no args/bogus/extra),
3 unreadable source, 4 frontend error, 5 ELF writer error.
frontend_aarch64_test exit 42: golden word counts/folds for
arith/logic/loop/div/neg/cross-module call captured from the
Python original, bss/data-vaddr, 7 fail-closed error cases.
aarch64_test and aarch64_so_test exit 42 (enc_adrp and
enc_load_store_reg added to aarch64.nirmal with exact-value
checks; aarch64_so code buffer raised 16384 -> 32768 for the
21,760 B payload code; aarch64 sample global renamed
main_offset -> main_off_store because hosted Nirmal globals,
params and locals share one namespace and it collided with
aarch64_so's main_offset parameter).
Coverage note: the 36 Python unittests (incl. a machine-code
interpreter) are replaced by golden folds + payload sha256
pins + CI determinism/verify-negative cases + qemu-aarch64
exit-42 runs in CI. Interpreter-only semantic cases beyond
the goldens are not re-proven locally (no qemu on this host).

Hosted runtime: hosted-runtime.nirmal emit sequence proven
byte-identical to assembling hosted-runtime.S (gcc): 6,306 B,
45 STATE relocations, masked sha256
a4821e40333cd9b7700dcbe2a586b05244ca5e3c6652dada7219670e470af919,
all 28 symbol offsets equal. Retired .S sha256
39107169adcd73b308ee3b0a14135ba9e429affa27c0ccc0262e6390ea60a42a
recorded in hosted-runtime.nirmal provenance header. No build
caller referenced the .S. Driver bootstrap fixed point above
was rebuilt on the tree without it.

check_scaling.nirmal: same sizes/reps/bounds (5k/20k/50k,
median-of-5, 50k < 10 s, growth < 25x); generated 5,000-decl
source byte-identical to the Python formula (173,390 B).
Differences, documented in file: caller passes SRC_PATH,
child output inherited, no 60 s timeout builtin. Not run
against the Rust stage0 binary here (none on this host; the
seed pure-kit check rejects a 173 KB source, a different
limit than stage0).

## Blockers (exact, not hidden)

1. Shell rebuild scripts (4) cannot be deleted yet: the
   published seed driver's rebuild/bootstrap policy predates
   current compiler sources. Proven: seed bootstrap fails at
   the driver-IR step (rebuilt seed emitter exits 1 on current
   compiler/selfhost/compiler.nirmal, which now needs fmt/dx
   inputs the seed policy does not pass), while the shell
   scripts rebuild gen1 from the seed and gen1+ driver
   bootstrap reaches a byte-identical fixed point. Deletion
   gate: publish a new seed from current main (owner
   approval/publish step), then CI switches gen1 to driver
   bootstrap and the 4 scripts + pure_kit_gate manifest
   rebuild_script entries retire together.
2. pure-kit-ci.sh / verify-pure-rebuild.sh orchestration has
   no Nirmal equivalent yet: hosted Nirmal has no directory
   listing, no exec with captured output / controlled
   environment / timeout, at most 4 exec arguments
   (pure_kit_gate.nirmal header). Smallest next step: a driver
   `ci` command on the existing nh_* host infrastructure
   (manifest-enumerated tests, no readdir) in compiler.nirmal,
   proven against the shell gate, then delete both scripts.
   Faking it via /bin/sh was rejected (unowned dependency).
3. Remaining Python tests need the same missing surface:
   pure_kit_library_test.py (glob + dependency closure +
   many-arg builds + env), fmt_differential.py (stdout
   capture), security_traps.py (7-arg build, stderr E112
   capture, signal distinction), test_rebuild_driver.py
   (binary kit compare; hosted file read is UTF-8 text only,
   plus PASS-line capture). They retire with blocker 2's
   driver command / hosted exec-capture builtin.
