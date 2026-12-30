# Security audit slice — 2026-12-31 (NIR-QA-01 / NIR-CORE-05)

Base: `main` `91d1650`. Scope: stage0 Rust compiler
(parser/checker/emitter/formatter/LSP), generated-code trap
behaviour, `host_io.c` bridge, unsafe boundary. Method: code
reading, hostile-input probes, extended deterministic fuzz
harness, trap proof runner. This is a slice, not a full audit:
the self-hosted emitter/backend (`.nirmal`), package parser
depth, kernel/OS code and crypto were not fuzzed here.

## Findings (honest, ordered by severity)

### F1 — Quadratic compile time: many-declaration DoS (medium)
`nirmal check` on generated files of N trivial functions:
1k = 0.10 s, 5k = 1.29 s, 10k = 4.71 s, 20k = 18.62 s,
50k > 60 s (timeout). Scaling is ~N², so a ~1 MB hostile
source can pin a compiler/LSP/CI worker for minutes. No
declaration-count or total-work limit exists. Fix direction:
profile the checker symbol resolution (likely linear scans per
declaration), add hash-indexed lookup, and/or a documented
input-size/work budget that fails closed. Not fixed in this
slice (checker internals, needs its own reviewed change); the
fuzz harness now prints `fuzz_slowest_ms` and bounds its
many-declaration generator at 2000 so regressions stay visible.

### F2 — Unsafe null dereference is UB, optimizer-dependent (by design, document)
Inside `ਅਸੁਰੱਖਿਅਤ { *p }` with `p = ਖਾਲੀਪਤਾ`: SIGSEGV at
-O0, exit code 45 at -O2 (LLVM exploits the UB). This matches
the documented unsafe contract (caller owns liveness/bounds),
and safe code cannot dereference at all (E112, proven). Risk
is only that users may expect a trap; docs should state
explicitly that unsafe violations are UB, not traps.

### F3 — No vulnerability-disclosure policy (low)
No `SECURITY.md` existed. A proposed draft is included in
this PR for owner approval; nothing is published by it.

### F4 — Fuzz coverage gaps (low)
Before this slice: 300 cases × `check`/`emit-ir` only.
Formatter, structured resource-exhaustion shapes, LSP, package
manifest parsing and the self-hosted emitter were unfuzzed.
This slice adds formatter + structured generators to the gate.
LSP was probed manually (empty/garbage/oversized/truncated
frames all fail closed, exit 1, no hang). Package parser and
self-hosted emitter fuzzing remain open for NIR-QA-01.

## Verified good (measured, not assumed)

- Parser limits fail closed with diagnostics: expression
  nesting, block nesting (256), type nesting (256), closure
  nesting (32), expression height. 100k-deep parentheses /
  unary chains / 50k nested blocks rejected in <1 s, no crash.
- Traps: storage index OOB read/write and negative index,
  shift-by-32, runtime divide-by-zero, i32 add overflow and
  u64 overflow all trap SIGILL at both -O0 and -O2;
  in-bounds/shift-ok controls exit 42/32. Runner:
  `compiler/tests/security_traps.py` (20 runs, 0 bad).
- Safe boundary: raw-pointer dereference outside
  `ਅਸੁਰੱਖਿਅਤ` rejected (E112); shared storage without
  `--single-core` rejected.
- Stage0 Rust contains zero `unsafe` blocks (grep: only
  strings/comments mention the word).
- `host_io.c`: length checks before copies (path ≤ 4096,
  line ≤ 4096, INT32 bounds, UTF-8 validation, regular-file
  check, atomic temp+rename write). No strcpy/sprintf/system.
- Native build invokes clang via argv array (no shell), IR on
  stdin; `--link-arg` is an explicit user-supplied argument.
- Fuzz: seed 20261219 and 20261231, 300 cases × 3 actions
  each, 0 bad, slowest case 689 ms / 900 ms.

## Not verified

Self-hosted (pure Nirmal) compiler fuzzing, sanitizer build of
`host_io.c`, package-manifest hostile inputs, timing side
channels, kernel/OS security (NIR-OS-08), crypto review.
No claim of production security readiness is made.
