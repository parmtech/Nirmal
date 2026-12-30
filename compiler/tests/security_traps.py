#!/usr/bin/env python3
"""Trap proof tests (NIR-QA-01 security slice).

Builds every entry of fixtures/security-traps.nirmal at -O0 and
-O2 and asserts the exact outcome: SIGILL for checked-arithmetic,
bounds and shift-width traps; the documented exit code otherwise.
Also asserts safe code cannot dereference a raw pointer (E112)
and shared storage without --single-core is rejected.

Usage: security_traps.py PATH_TO_NIRMAL_BINARY
Prints one summary line; exit 1 on any mismatch (fail closed).
"""
import pathlib
import signal
import subprocess
import sys
import tempfile

# entry -> expected: ("signal", SIGILL) or ("exit", code)
EXPECTED = {
    "oob_read": ("signal", signal.SIGILL),
    "oob_neg": ("signal", signal.SIGILL),
    "oob_write": ("signal", signal.SIGILL),
    "in_bounds": ("exit", 42),
    "shift32": ("signal", signal.SIGILL),
    "shift_ok": ("exit", 32),
    "div_zero_rt": ("signal", signal.SIGILL),
    "add_overflow_rt": ("signal", signal.SIGILL),
    "u64_overflow": ("signal", signal.SIGILL),
}

SAFE_REJECT = (
    "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ p: *ਪੂਰਨ੩੨ = ਖਾਲੀਪਤਾ; ਵਾਪਸ *p; }\n"
)


def main():
    if len(sys.argv) != 2:
        print("usage: security_traps.py PATH_TO_NIRMAL_BINARY",
              file=sys.stderr)
        return 2
    binary = pathlib.Path(sys.argv[1]).resolve()
    fixture = (pathlib.Path(__file__).parent / "fixtures"
               / "security-traps.nirmal")
    if not binary.is_file() or not fixture.is_file():
        print("trap binary or fixture missing", file=sys.stderr)
        return 2
    bad = []
    runs = 0
    with tempfile.TemporaryDirectory() as tmp:
        tmp = pathlib.Path(tmp)
        for entry, (kind, want) in sorted(EXPECTED.items()):
            for opt in ("-O0", "-O2"):
                out = tmp / f"{entry}{opt}"
                build = subprocess.run(
                    [str(binary), "build", str(fixture), "--entry",
                     entry, opt, "--single-core", "-o", str(out)],
                    capture_output=True, timeout=60)
                runs += 1
                if build.returncode != 0:
                    bad.append((entry, opt, "build failed"))
                    continue
                run = subprocess.run([str(out)], capture_output=True,
                                     timeout=10)
                if kind == "signal":
                    ok = run.returncode == -want
                else:
                    ok = run.returncode == want
                if not ok:
                    bad.append((entry, opt,
                                f"rc={run.returncode} want {kind} {want}"))
        # Safe-code raw dereference must be rejected (E112).
        reject = tmp / "reject.nirmal"
        reject.write_text(SAFE_REJECT, encoding="utf-8")
        r = subprocess.run([str(binary), "check", str(reject)],
                           capture_output=True, timeout=30)
        runs += 1
        if r.returncode == 0 or b"E112" not in r.stderr:
            bad.append(("safe_null_deref", "check",
                        f"rc={r.returncode} stderr={r.stderr[:120]!r}"))
        # Shared storage without --single-core must be rejected.
        r = subprocess.run(
            [str(binary), "build", str(fixture), "--entry",
             "in_bounds", "-o", str(tmp / "nostorage")],
            capture_output=True, timeout=60)
        runs += 1
        if r.returncode == 0:
            bad.append(("storage_no_single_core", "build", "accepted"))
    print(f"trap_runs={runs} trap_bad={len(bad)}")
    for entry, opt, why in bad:
        print(f"trap bad entry={entry} opt={opt} why={why}",
              file=sys.stderr)
    return 1 if bad else 0


if __name__ == "__main__":
    raise SystemExit(main())
