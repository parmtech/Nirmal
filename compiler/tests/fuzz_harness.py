#!/usr/bin/env python3
"""Phase 2 fuzz gate: parser + checker + emitter must never panic,
crash by signal, or hang on hostile input.

Deterministic: fixed seed, exact case count printed, fail closed.
Every case runs `check` and `emit-ir` only — generated code is
never executed. A case is bad if the compiler exits by signal,
times out, prints a Rust panic, or returns a code other than
0 (accept) / 1 (reject with diagnostic).
"""
import pathlib
import random
import subprocess
import sys
import tempfile

SEED = 20261219
CASES = 300
TIMEOUT = 5

TOKENS = [
    "ਕੰਮ", "ਮੁੱਖ", "ਰੱਖ", "ਬਦਲ", "ਵਾਪਸ", "ਜੇ", "ਨਹੀਂਤਾਂ", "ਜਦਤੱਕ",
    "ਪੂਰਨ੩੨", "ਪੂਰਨ੬੪", "ਲਿਖਤ", "ਤਰਕ", "ਸੱਚ", "ਝੂਠ", "ਅਸੁਰੱਖਿਅਤ",
    "ਬਣਤਰ", "ਚੋਣ", "ਮਿਲਾਨ", "ਮੋਡੀਊਲ", "ਵਰਤ", "ਜਨਤਕ", "ਸਫਾਈ",
    "(", ")", "{", "}", "[", "]", ";", ",", ":", "::", "->", "=",
    "+", "-", "*", "/", "%", "<", ">", "==", "!=", "&&", "||",
    "0", "42", "੪੨", "99999999999999999999999999", '"ਪਾਠ"', "'ਅ'",
    "x", "ਨਾਂ", "@", "#", "\\", "\x00", "�",
]


def generate(rng, fixtures):
    kind = rng.randrange(3)
    if kind == 0:
        # Token soup.
        n = rng.randrange(1, 120)
        return " ".join(rng.choice(TOKENS) for _ in range(n)).encode()
    if kind == 1 and fixtures:
        # Mutated real fixture: truncate / duplicate / replace bytes.
        data = bytearray(rng.choice(fixtures))
        for _ in range(rng.randrange(1, 12)):
            if not data:
                break
            op = rng.randrange(3)
            pos = rng.randrange(len(data))
            if op == 0:
                data[pos] = rng.randrange(256)
            elif op == 1:
                del data[pos:pos + rng.randrange(1, 40)]
            else:
                data[pos:pos] = data[pos:pos + rng.randrange(1, 40)]
        return bytes(data)
    # Random bytes, often invalid UTF-8.
    return bytes(rng.randrange(256) for _ in range(rng.randrange(0, 512)))


def main():
    if len(sys.argv) != 2:
        print("usage: fuzz_harness.py PATH_TO_NIRMAL_BINARY", file=sys.stderr)
        return 2
    binary = pathlib.Path(sys.argv[1])
    if not binary.is_file():
        print(f"fuzz binary missing: {binary}", file=sys.stderr)
        return 2
    fixture_dir = pathlib.Path(__file__).parent / "fixtures"
    fixtures = [p.read_bytes() for p in sorted(fixture_dir.glob("*.nirmal"))]
    if not fixtures:
        print("no fixtures found for mutation corpus", file=sys.stderr)
        return 2
    rng = random.Random(SEED)
    bad = []
    with tempfile.TemporaryDirectory() as tmp:
        case_file = pathlib.Path(tmp) / "case.nirmal"
        for i in range(CASES):
            case_file.write_bytes(generate(rng, fixtures))
            for action in ("check", "emit-ir"):
                try:
                    r = subprocess.run(
                        [str(binary), action, str(case_file)],
                        capture_output=True, timeout=TIMEOUT)
                except subprocess.TimeoutExpired:
                    bad.append((i, action, "timeout"))
                    continue
                if r.returncode not in (0, 1):
                    bad.append((i, action, f"rc={r.returncode}"))
                elif b"panicked" in r.stderr or b"thread '" in r.stderr:
                    bad.append((i, action, "panic"))
    print(f"fuzz_seed={SEED} fuzz_cases={CASES} fuzz_actions={CASES * 2} "
          f"fuzz_bad={len(bad)}")
    for i, action, why in bad[:20]:
        print(f"fuzz bad case={i} action={action} why={why}", file=sys.stderr)
    return 1 if bad else 0


if __name__ == "__main__":
    raise SystemExit(main())
