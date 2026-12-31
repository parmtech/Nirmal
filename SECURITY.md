# Security policy (PROPOSED — owner approval pending)

Nirmal is experimental software under active development. It is
not production-ready and makes no security guarantees yet.

## Reporting a vulnerability

Please report suspected vulnerabilities privately to the
repository owner (parmtech) instead of opening a public issue,
with: affected revision, a minimal reproducing input, the exact
command, and observed vs expected behaviour. Do not include
secrets or personal data.

## Scope notes

- Safe code must never cross the `ਅਸੁਰੱਖਿਅਤ` (unsafe) contract:
  a safe-path memory-safety violation is always a bug.
- Checked arithmetic, bounds and shift traps must hold at every
  optimisation level; a missing trap is a bug.
- Violations inside an unsafe block are undefined behaviour by
  design (the caller owns liveness, alignment, bounds and
  aliasing), not traps.
- Compiler crashes, panics or hangs on hostile input are bugs;
  `compiler/tests/fuzz_harness.py` is the regression gate.
