#!/usr/bin/env python3
"""Fuzz gate (NIR-QA-01): parser + checker + emitter + formatter
must never panic, crash by signal, or hang on hostile input.

Deterministic: fixed seed, exact case count printed, fail closed.
Every case runs `check`, `emit-ir` and `fmt --check` only —
generated code is never executed and input is never rewritten.
A case is bad if the compiler exits by signal, times out, prints
a Rust panic, or returns a code other than 0 (accept) / 1
(reject with diagnostic).

Generators: token soup, mutated fixtures, random bytes, and
structured resource-exhaustion shapes (deep nesting, long
operator chains, giant identifiers/literals/strings/comments,
many declarations). Structured sizes stay bounded so a healthy
compiler finishes each case well inside the timeout; the
slowest case time is printed so quadratic regressions are
visible in CI logs.

Options: --seed N --cases N --save-bad DIR (write each failing
input to DIR as case-<i>-<action>.nirmal for minimization and
permanent regression fixtures).
"""
import argparse
import pathlib
import random
import subprocess
import sys
import tempfile
import time

SEED = 20261219
CASES = 300
TIMEOUT = 5
ACTIONS = (("check",), ("emit-ir",), ("fmt", "--check"))

TOKENS = [
    "ਕੰਮ", "ਮੁੱਖ", "ਰੱਖ", "ਬਦਲ", "ਵਾਪਸ", "ਜੇ", "ਨਹੀਂਤਾਂ", "ਜਦਤੱਕ",
    "ਪੂਰਨ੩੨", "ਪੂਰਨ੬੪", "ਲਿਖਤ", "ਤਰਕ", "ਸੱਚ", "ਝੂਠ", "ਅਸੁਰੱਖਿਅਤ",
    "ਬਣਤਰ", "ਚੋਣ", "ਮਿਲਾਨ", "ਮੋਡੀਊਲ", "ਵਰਤ", "ਜਨਤਕ", "ਸਫਾਈ",
    "(", ")", "{", "}", "[", "]", ";", ",", ":", "::", "->", "=",
    "+", "-", "*", "/", "%", "<", ">", "==", "!=", "&&", "||",
    "<<", ">>", "&", "|", "^", "~", "!", "'ਅ'", '"ਪਾਠ"',
    "0", "42", "੪੨", "99999999999999999999999999",
    "x", "ਨਾਂ", "@", "#", "\\", "\x00", "�",
]


def structured(rng):
    """Resource-exhaustion shapes with bounded size."""
    kind = rng.randrange(8)
    n = rng.choice((300, 1000, 5000, 20000))
    head = "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ "
    if kind == 0:  # deep parentheses
        return (head + "(" * n + "1" + ")" * n + "; }").encode()
    if kind == 1:  # deep blocks
        return ("ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { " + "ਜੇ ਸੱਚ { " * min(n, 2000)
                + "ਵਾਪਸ 1;" + " }" * min(n, 2000)
                + " ਵਾਪਸ 0; }").encode()
    if kind == 2:  # long unary / binary chains
        if rng.randrange(2):
            return (head + "-" * n + "1; }").encode()
        return (head + "+".join(["1"] * n) + "; }").encode()
    if kind == 3:  # giant identifier / literal / string / comment
        body = rng.choice(("x" * n, "9" * n, '"' + "ਅ" * n + '"',
                           "/*" + "ਅ" * n + "*/ 1"))
        return (head + body + "; }").encode()
    if kind == 4:  # many declarations (bounded: see audit note on
        # quadratic checker scaling; 2000 keeps a case < ~1 s)
        m = min(n, 2000)
        return "\n".join(
            f"ਕੰਮ f{i}() -> ਪੂਰਨ੩੨ {{ ਵਾਪਸ {i % 100}; }}"
            for i in range(m)).encode()
    if kind == 5:  # nested type spellings
        return ("ਕੰਮ ਮੁੱਖ(x: " + "&" * min(n, 2000)
                + "ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ 1; }").encode()
    if kind == 6:  # unterminated constructs
        return rng.choice((
            head + '"unterminated',
            head + "/* unterminated",
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { " * min(n, 1000),
            head + "1" + "/*" * min(n, 2000),
        )).encode()
    # Repeated keywords / punctuation flood.
    return (" ".join(rng.choice(TOKENS) for _ in range(n))).encode()


def generate(rng, fixtures):
    kind = rng.randrange(4)
    if kind == 0:
        n = rng.randrange(1, 120)
        return " ".join(rng.choice(TOKENS) for _ in range(n)).encode()
    if kind == 1 and fixtures:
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
    if kind == 2:
        return structured(rng)
    return bytes(rng.randrange(256) for _ in range(rng.randrange(0, 512)))


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("binary")
    ap.add_argument("--seed", type=int, default=SEED)
    ap.add_argument("--cases", type=int, default=CASES)
    ap.add_argument("--save-bad", type=pathlib.Path, default=None)
    args = ap.parse_args()
    binary = pathlib.Path(args.binary)
    if not binary.is_file():
        print(f"fuzz binary missing: {binary}", file=sys.stderr)
        return 2
    if args.save_bad is not None:
        args.save_bad.mkdir(parents=True, exist_ok=True)
    fixture_dir = pathlib.Path(__file__).parent / "fixtures"
    fixtures = [p.read_bytes() for p in sorted(fixture_dir.glob("*.nirmal"))]
    if not fixtures:
        print("no fixtures found for mutation corpus", file=sys.stderr)
        return 2
    rng = random.Random(args.seed)
    bad = []
    slowest = 0.0
    with tempfile.TemporaryDirectory() as tmp:
        case_file = pathlib.Path(tmp) / "case.nirmal"
        for i in range(args.cases):
            data = generate(rng, fixtures)
            case_file.write_bytes(data)
            for action in ACTIONS:
                start = time.monotonic()
                try:
                    r = subprocess.run(
                        [str(binary), *action, str(case_file)],
                        capture_output=True, timeout=TIMEOUT)
                except subprocess.TimeoutExpired:
                    bad.append((i, action[0], "timeout"))
                    if args.save_bad is not None:
                        (args.save_bad
                         / f"case-{i}-{action[0]}.nirmal").write_bytes(data)
                    continue
                slowest = max(slowest, time.monotonic() - start)
                why = None
                if r.returncode not in (0, 1):
                    why = f"rc={r.returncode}"
                elif b"panicked" in r.stderr or b"thread '" in r.stderr:
                    why = "panic"
                if why is not None:
                    bad.append((i, action[0], why))
                    if args.save_bad is not None:
                        (args.save_bad
                         / f"case-{i}-{action[0]}.nirmal").write_bytes(data)
    print(f"fuzz_seed={args.seed} fuzz_cases={args.cases} "
          f"fuzz_actions={args.cases * len(ACTIONS)} "
          f"fuzz_bad={len(bad)} fuzz_slowest_ms={int(slowest * 1000)}")
    for i, action, why in bad[:20]:
        print(f"fuzz bad case={i} action={action} why={why}",
              file=sys.stderr)
    return 1 if bad else 0


if __name__ == "__main__":
    raise SystemExit(main())
