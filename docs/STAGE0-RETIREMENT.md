# Rust stage0 retirement plan and pure-kit parity gaps

Measured on main `91d1650` (2026-12-31). This is the conversion-D
inventory: what the Rust stage0 still does that the pure Nirmal kit
(`compiler/selfhost/*.nirmal` + `compiler/native/*.nirmal`, driven by
`nirmal-self`) does not, in retirement order. Nothing here deletes
stage0; deletion is the last step, after the gates below pass and
the owner reviews. Blueprint: NIR-BOOT-01..04, NIR-TOOL-01..03,
NIR-OS-12.

## Inventory (tracked files, main 91d1650 + this slice)

| Language | Files | Lines | Where |
|---|---|---|---|
| Nirmal | 233 | 46,085 | compiler/selfhost, compiler/native, lib, kernel, samples |
| Rust | 32 | 39,398 | compiler/src (32,126) + compiler/tests (7,272) |
| Python | 39 | 14,727 | differential/test harnesses, dictionary, mobile, kernel tests |
| C | 80 (+17 headers) | 10,092 (+691) | kernel, host shims, benchmarks, mobile |
| Shell | 18 | 1,342 | bootstrap/rebuild staging, kernel smoke |

Rust stage0 modules (`compiler/src/`): check.rs 7,668; llvm.rs
6,158; lsp.rs 5,579; parser.rs 3,759; fmt.rs 2,134; intent.rs
1,864; modules.rs 1,547; pkg.rs 1,379; main.rs 1,215; lib.rs 520;
diagnostic.rs 303.

Pure kit: selfhost + native `.nirmal` = 34,766 lines including the
new fmt.nirmal. The emitter differential
(`compiler/selfhost/differential.py`) has `KNOWN_GAPS = {}` — the
compile path (lex/parse/check/emit) has no known accept/reject or
exit/stdout gap on its corpus. The remaining gaps are tooling,
driver surface, diagnostics and the native backend, not the
frontend semantics.

## Command-surface parity

| Command | stage0 (Rust) | pure `nirmal-self` |
|---|---|---|
| check / emit-ir / emit-obj / build / link | yes | yes |
| fmt (in place, `--check`) | yes | **no** — fmt.nirmal (this slice) formats to stdout only |
| lsp | yes | **no** |
| new / pkg check / pkg build / pkg run | yes | **no** |
| `--target`, `--target-feature` | diagnosed, x86_64-linux only | **no** (rejected as usage) |
| `--linker`, `--link-arg` | yes (build) | **no** |
| `-O0/-O2/-O3`, `--entry`, `--export`, `--single-core`, `--fma-contract`, `--float-reassoc` | yes | yes |
| `--extern-symbol`, `--link-object`, `--native`, `--compact-x86`, `--clang` | no | yes (pure-only) |

Quirk recorded for parity: stage0 `fmt --check FILE` treats
`--check` as the first input and fails; only `fmt FILE --check`
works. The pure driver should implement the documented form, not
the quirk.

## Parity gaps, in retirement order

1. **Formatter driver wiring (NIR-TOOL-01).** fmt.rs slices 1–6 are
   ported to `compiler/selfhost/fmt.nirmal` in this slice
   (differential below). Remaining: `nirmal-self fmt [--check]
   INPUT...` dispatch, in-place atomic write, multi-file handling,
   invalid-UTF-8 diagnostic. Caps in the port fail closed to
   slice-1/newline-only: 65,536 lines, 8,192 tokens/line; empty and
   missing files both read as empty (`ਫਾਈਲਪੜ੍ਹੋ` limit).
2. **Native-backend IR coverage (NIR-CODE-02).** Measured this
   slice: `nirmal-self build compiler/selfhost/fmt.nirmal
   --single-core` fails with "native backend does not support this
   IR", while pure `emit-ir` + clang and stage0 `build` both
   produce a working formatter. The unsupported IR shape must be
   identified and covered before pure `build` can replace stage0
   for arbitrary programs.
3. **Package manager (NIR-TOOL-03).** pkg.rs (1,379 lines): `new`
   scaffold, manifest subset parser, transitive local-path
   resolution, deterministic `nirmal.lock` with hand-written
   SHA-256, pkg build/run. No Nirmal equivalent yet.
4. **LSP (NIR-TOOL-02).** lsp.rs (5,579 lines): stdio JSON-RPC,
   diagnostics, hover/definition/completion incl. cross-file. No
   Nirmal equivalent; needs stdin/stdout byte-stream builtins the
   hosted subset does not expose yet.
5. **Intent layer.** intent.rs (1,864) vs intent.nirmal (871):
   parity unmeasured; needs a differential corpus before either
   is called the replacement.
6. **Diagnostics.** diagnostic.rs (383 on main 48bd34b) is ported
   to `compiler/selfhost/diagnostic.nirmal` (conversion C):
   E-code/Punjabi-hint mapping in the same branch order,
   did-you-mean, byte-position parsing, line/akhar location,
   caret rendering and the exact error/warning format, proven
   byte-identical to the Rust reference on 82 differential cases
   (`diagnostic_cases.nirmal against 48bd34b`) plus exit-42 known answers.
   Remaining: wire the pure driver to print through it (pure
   driver errors are still short English lines with exit 2) and
   main.rs rendering parity (NIR-BOOT-01).
7. **Driver options.** `--target/--target-feature` diagnosis,
   `--linker/--link-arg` (table above).
8. **Host shims.** compiler/src/host_io.c (796) is linked by the
   stage0 build path; compiler/selfhost/driver_posix.c (234) is
   seed ancestry. The pure kit has its own Nirmal host layer
   (compiler/native/driver-*-linux.nirmal); retirement needs the
   symbol/link audit of NIR-OS-12, not just source counts.
9. **Test harnesses.** Rust tests (7,272 lines) and Python
   differential/test_self_driver (9,381 lines) are the safety net
   that proves parity; they retire last, replaced by Nirmal-run
   equivalents or kept as external harness by owner decision.
   Deleting them before the replacement exists destroys the proof.
10. **Targets.** Both compilers support x86_64 Linux only;
    AArch64/RISC-V/Windows/macOS (NIR-CODE-04..07) are gaps in
    both, not stage0-retirement blockers.

## Retirement sequence (each step: draft PR, differential, owner review)

1. Land fmt.nirmal (this slice) → wire `nirmal-self fmt`.
2. Fix native-backend IR gap found by fmt.nirmal; add it as a
   regression fixture so pure `build` covers the whole selfhost
   tree.
3. Port pkg/new; differential against stage0 on scaffold bytes,
   lockfile bytes, and error cases.
4. Port diagnostics rendering; error-class differential corpus.
5. Intent parity corpus; then LSP once stream builtins exist.
6. Stage0 becomes read-only reference: CI runs the full
   differential + conformance against the pure kit only.
7. Archive a seed kit with hashes (NIR-BOOT-03 reproducible
   bootstrap from the archived seed, no Rust on the path).
8. Only then delete `compiler/src/*.rs`, `compiler/Cargo.*`,
   host_io.c and the Rust tests, in one owner-reviewed PR that
   cites the gate evidence. Kernel C, Python harnesses and shell
   staging retire under NIR-OS-12 separately — they are not
   stage0.

## Evidence for this slice

- `nirmal check compiler/selfhost/fmt.nirmal --single-core` (stage0)
  and `nirmal-self check ... --single-core` (pure): both exit 0.
- Pure `emit-ir --entry ਮੁੱਖ` + clang + host_io.c builds the
  formatter; stage0 `build` also builds it. Pure native `build`
  fails (gap 2 above).
- `compiler/selfhost/fmt_differential.py`: synthetic 43/43 exact
  byte matches vs stage0 fmt (incl. idempotence); repo corpus
  221/221 `.nirmal` files under compiler/lib/kernel/samples match
  stage0 fmt byte for byte.
