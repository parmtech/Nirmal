#!/usr/bin/env python3
# SPDX-License-Identifier: Apache-2.0
"""Parser/checker/emitter/formatter fuzz + resource regressions.

NIR-QA-01 safety slice. Drives the installed self-hosted driver
(`nirmal-self`) with structured hostile inputs and deterministic
seeded mutations, and asserts the safety contract for every case:

* no crash: exit status is never a signal and the driver never
  reports a child that "exited unexpectedly";
* no hang: every invocation finishes inside its timeout;
* diagnostics preserved: a rejected `check`/`emit-ir` prints the
  Punjabi diagnostic marker, never a bare failure;
* formatter safety: `fmt` either rejects unreadable input (rc 3)
  or emits output that formats to itself (idempotent), and
  `fmt --check` agrees with whether formatting changes the input;
* resource bounds: deep nesting, overflow literals, oversized
  sources and many-locals inputs terminate with a diagnostic or
  success inside a generous wall-clock bound.

Usage: fuzz_safety.py PATH_TO_NIRMAL_SELF [--seed N] [--cases N]
       [--repo ROOT]   (also run dictionary editorial boundary checks)
Prints one summary line; exit 1 on any violation (fail closed).
"""
import argparse
import json
import pathlib
import random
import subprocess
import sys
import tempfile
import time

DIAGNOSTIC = "ਗ਼ਲਤੀ".encode()
CRASH_MARKER = b"exited unexpectedly"
MAIN = "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ %s; }\n"
CALL = ("ਕੰਮ f(x: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x; }\n"
        "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ %s; }\n")


def structured_cases():
    """name -> (source bytes, expected check rc or None for either)."""
    cases = {
        "empty": (b"", 1),
        "whitespace": (b"  \n\t\n", 1),
        "nul-bytes": (b"\x00\x00\x00", 1),
        "invalid-utf8": (b"\xff\xfe\xfd abc", 1),
        "truncated-utf8": ("ਕੰਮ ਮੁੱਖ".encode()[:-1], 1),
        "bom": (b"\xef\xbb\xbf" + (MAIN % "42").encode(), 1),
        "stray-close": (b"}}}}}}}}\n", 1),
        "only-keyword": ("ਕੰਮ".encode(), 1),
        "truncated-fn": ("ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ".encode(), 1),
        "unterminated-string": (
            'ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ s = "abc; }\n'.encode(), 1),
        "unterminated-comment": (
            "/* never ends\nਕੰਮ ਮੁੱਖ() {}\n".encode(), 1),
        "nested-comment": (
            ("/* a /* b */ c */ " + MAIN % "42").encode(), 1),
        "escape-overflow": (
            r'ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ s = "\u{110000}"; ਵਾਪਸ 0; }'
            .encode(), 1),
        "char-multibyte": (
            "ਕੰਮ ਮੁੱਖ() -> ਅੱਖਰ { ਵਾਪਸ 'ਅਅਅ'; }\n".encode(), 1),
        "huge-int": ((MAIN % ("9" * 5000)).encode(), 1),
        "int-overflow-64": (
            (MAIN % "99999999999999999999999999").encode(), 1),
        "huge-float-exp": (
            "ਕੰਮ ਮੁੱਖ() -> ਦਸ਼ਮਲਵ੬੪ { ਵਾਪਸ 1e999999999; }\n".encode(), 1),
        "huge-array-type": (
            ("ਬਦਲ a: [ਪੂਰਨ੩੨; 999999999];\n" + MAIN % "42").encode(), 1),
        "array-neg-size": (
            ("ਬਦਲ a: [ਪੂਰਨ੩੨; -1];\n" + MAIN % "42").encode(), 1),
        "self-type": (
            "ਬਣਤਰ A { x: A }\n".encode() + (MAIN % "42").encode(), 1),
        "mutual-type": (
            "ਬਣਤਰ A { x: B }\nਬਣਤਰ B { x: A }\n".encode()
            + (MAIN % "42").encode(), 1),
        "valid-sum42": ((MAIN % "42").encode(), 0),
        "valid-call-100": ((CALL % ("f(" * 100 + "1" + ")" * 100))
                           .encode(), 0),
        "long-string-1m": (
            ('ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ s = "' + "a" * 1000000
             + '"; ਵਾਪਸ 0; }\n').encode(), 0),
        "long-ident-100k": (
            ("ਕੰਮ " + "a" * 100000
             + "() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 0; }\n").encode(), 0),
    }
    # Resource exhaustion: nesting far past every documented cap
    # must be a diagnostic, never a stack-overflow crash. The call
    # form regressed as SIGSEGV in the emitter at depth 249 under
    # the default 8 MiB stack (expression cap was 257 at ~32 KiB of
    # native stack per level).
    for depth in (249, 300, 5000):
        cases[f"deep-call-{depth}"] = (
            (CALL % ("f(" * depth + "1" + ")" * depth)).encode(), 1)
    cases["deep-paren-100k"] = (
        (MAIN % ("(" * 100000 + "1" + ")" * 100000)).encode(), 1)
    cases["deep-unary-50k"] = ((MAIN % ("-" * 50000 + "1")).encode(), 1)
    cases["deep-block-20k"] = (
        ("ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { " + "ਜੇ ਸੱਚ { " * 20000
         + "ਵਾਪਸ 1; " + "} " * 20000 + "}\n").encode(), 1)
    cases["deep-generic-5k"] = (
        ("ਕੰਮ f(x: " + "ਸੂਚੀ<" * 5000 + "ਪੂਰਨ੩੨" + ">" * 5000
         + ") -> ਪੂਰਨ੩੨ { ਵਾਪਸ 0; }\n").encode(), 1)
    cases["long-binop-50k"] = (
        (MAIN % ("1+" * 50000 + "1")).encode(), 1)
    cases["many-args-5k"] = (
        ("ਕੰਮ g() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 0; }\n"
         + MAIN % ("g(" + ",".join(["1"] * 5000) + ")")).encode(), 1)
    cases["many-params-5k"] = (
        ("ਕੰਮ f(" + ",".join(f"a{i}: ਪੂਰਨ੩੨" for i in range(5000))
         + ") -> ਪੂਰਨ੩੨ { ਵਾਪਸ 0; }\n").encode(), 1)
    cases["duplicate-main-5k"] = ((MAIN % "42").encode() * 5000, 1)
    cases["oversize-source-16m"] = (
        ("//" + "a" * (16 * 1024 * 1024) + "\n" + MAIN % "42")
        .encode(), 1)
    # Many locals / declarations: local lookup is quadratic today
    # (8000 locals ~6.9 s measured 2026-12-31); these cases gate
    # against a hang or crash, the per-invoke timeout is the bound.
    cases["many-locals-4000"] = (
        ("ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { "
         + "\n".join(f"ਰੱਖ v{i} = {i};" for i in range(4000))
         + " ਵਾਪਸ v0; }\n").encode(), 0)
    cases["many-decls-2000"] = (
        "\n".join(f"ਕੰਮ f{i}() -> ਪੂਰਨ੩੨ {{ ਵਾਪਸ {i % 100}; }}"
                  for i in range(2000)).encode(), 0)
    # Past the declaration cap: fast diagnostic, not a hang.
    cases["many-decls-20000"] = (
        "\n".join(f"ਕੰਮ f{i}() -> ਪੂਰਨ੩੨ {{ ਵਾਪਸ {i % 100}; }}"
                  for i in range(20000)).encode(), 1)
    # Mixed block + expression nesting near both caps.
    cases["mixed-block-call"] = (
        ("ਕੰਮ f(x: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x; }\n"
         "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { " + "ਜੇ ਸੱਚ { " * 250
         + "ਵਾਪਸ " + "f(" * 200 + "1" + ")" * 200 + "; "
         + "} " * 250 + "ਵਾਪਸ 0; }\n").encode(), 1)
    return cases


SEED_SOURCES = [
    (MAIN % "42").encode(),
    ("ਕੰਮ f(x: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਜੇ x > 0 { ਵਾਪਸ f(x - 1); } "
     "ਵਾਪਸ 0; }\n" + MAIN % "f(10)").encode(),
    ("ਬਣਤਰ ਬਿੰਦੂ { x: ਪੂਰਨ੩੨, y: ਪੂਰਨ੩੨ }\n"
     "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ p = ਬਿੰਦੂ { x: 1, y: 2 }; "
     "ਵਾਪਸ p.x + p.y; }\n").encode(),
    ('ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ s = "ਸਤਿ ਸ੍ਰੀ ਅਕਾਲ"; '
     "ਰੱਖ a: [ਪੂਰਨ੩੨; 4] = [1, 2, 3, 4]; ਵਾਪਸ a[0] + a[3]; }\n")
    .encode(),
]
TOKEN_SOUP = ["ਕੰਮ", "ਵਾਪਸ", "ਜੇ", "ਨਹੀਂਤਾਂ", "ਰੱਖ", "ਬਦਲ", "{", "}",
              "(", ")", "[", "]", ";", ",", "->", "ਪੂਰਨ੩੨", "42",
              '"abc"', "/*", "*/", "//x\n", "\x00", "੪੨", "&&",
              "ਮਿਲਾਨ", "=>", "_", "*ਬਦਲ", "&ਬਦਲ", "ਅਸੁਰੱਖਿਅਤ"]


def mutated_cases(seed, count):
    rng = random.Random(seed)
    for i in range(count):
        data = bytearray(rng.choice(SEED_SOURCES))
        mode = rng.randrange(4)
        if mode == 0 and data:  # truncate
            data = data[:rng.randrange(len(data) + 1)]
        elif mode == 1:  # byte flips
            for _ in range(rng.randrange(1, 9)):
                if data:
                    data[rng.randrange(len(data))] = rng.randrange(256)
        elif mode == 2:  # token soup splice
            soup = " ".join(rng.choice(TOKEN_SOUP)
                            for _ in range(rng.randrange(1, 40)))
            at = rng.randrange(len(data) + 1)
            data = data[:at] + soup.encode() + data[at:]
        else:  # repeat a slice (resource pressure)
            if data:
                at = rng.randrange(len(data))
                data = data + data[at:at + 64] * rng.randrange(1, 200)
        yield f"mutant-{i}", bytes(data)


class Runner:
    def __init__(self, binary, tmp):
        self.binary = str(binary)
        self.path = tmp / "case.nirmal"
        self.runs = 0
        self.bad = []
        self.slowest = 0.0

    def invoke(self, args, timeout=15):
        self.runs += 1
        t0 = time.perf_counter()
        try:
            proc = subprocess.run([self.binary] + args,
                                  capture_output=True, timeout=timeout)
        except subprocess.TimeoutExpired:
            return None
        self.slowest = max(self.slowest, time.perf_counter() - t0)
        return proc

    def check_case(self, name, data, want_rc):
        self.path.write_bytes(data)
        for action in ("check", "emit-ir"):
            proc = self.invoke([action, str(self.path)])
            if proc is None:
                self.bad.append((name, action, "timeout"))
                continue
            if proc.returncode < 0 or CRASH_MARKER in proc.stderr:
                self.bad.append((name, action,
                                 f"crash rc={proc.returncode} "
                                 f"stderr={proc.stderr[:80]!r}"))
                continue
            if want_rc is not None and proc.returncode != want_rc:
                self.bad.append((name, action,
                                 f"rc={proc.returncode} want {want_rc}"))
            if proc.returncode == 1 and DIAGNOSTIC not in proc.stderr:
                self.bad.append((name, action,
                                 "reject without diagnostic: "
                                 f"{proc.stderr[:80]!r}"))
            if proc.returncode not in (0, 1):
                self.bad.append((name, action,
                                 f"unexpected rc={proc.returncode}"))
        # Formatter: rc 3 = unreadable; rc 0 must be idempotent and
        # agree with --check.
        proc = self.invoke(["fmt", str(self.path)])
        if proc is None:
            self.bad.append((name, "fmt", "timeout"))
            return
        if proc.returncode < 0 or CRASH_MARKER in proc.stderr:
            self.bad.append((name, "fmt", f"crash rc={proc.returncode}"))
            return
        if proc.returncode == 3:
            return
        if proc.returncode != 0:
            self.bad.append((name, "fmt", f"rc={proc.returncode}"))
            return
        formatted = proc.stdout
        self.path.write_bytes(formatted)
        again = self.invoke(["fmt", str(self.path)])
        if again is None or again.returncode != 0 \
                or again.stdout != formatted:
            self.bad.append((name, "fmt", "not idempotent"))
        self.path.write_bytes(data)
        chk = self.invoke(["fmt", "--check", str(self.path)])
        want = 0 if formatted == data else 1
        if chk is None or chk.returncode != want:
            self.bad.append((name, "fmt --check",
                             f"rc={None if chk is None else chk.returncode}"
                             f" want {want}"))


TRAP_EXPECTED = {
    "oob_read": -4, "oob_neg": -4, "oob_write": -4, "in_bounds": 42,
    "shift32": -4, "shift_ok": 32, "div_zero_rt": -4,
    "add_overflow_rt": -4, "u64_overflow": -4,
}  # -4 = SIGILL checked trap, preserved from security_traps.py


def trap_checks(runner, tmp):
    """Trap preservation under the native driver. The older
    security_traps.py targets the deleted stage0 CLI (-O0/-O2,
    E112 text) and fails identically on unmodified main; this
    section gates the same fixture through `nirmal-self build`."""
    fixture = pathlib.Path(__file__).parent / "fixtures" \
        / "security-traps.nirmal"
    if not fixture.is_file():
        runner.bad.append(("traps", "fixture", "missing"))
        return
    for entry, want in sorted(TRAP_EXPECTED.items()):
        out = tmp / f"trap-{entry}"
        proc = runner.invoke(["build", str(fixture), "--entry", entry,
                              "--single-core", "-o", str(out)],
                             timeout=60)
        if proc is None or proc.returncode != 0:
            runner.bad.append((entry, "trap-build",
                               f"rc={None if proc is None else proc.returncode}"))
            continue
        runner.runs += 1
        try:
            run = subprocess.run([str(out)], capture_output=True,
                                 timeout=10)
        except subprocess.TimeoutExpired:
            runner.bad.append((entry, "trap-run", "timeout"))
            continue
        if run.returncode != want:
            runner.bad.append((entry, "trap-run",
                               f"rc={run.returncode} want {want}"))
    # Safe code must not dereference a raw pointer; shared storage
    # without --single-core must be rejected.
    reject = tmp / "reject.nirmal"
    reject.write_text(
        "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ p: *ਪੂਰਨ੩੨ = ਖਾਲੀਪਤਾ; ਵਾਪਸ *p; }\n",
        encoding="utf-8")
    proc = runner.invoke(["check", str(reject)])
    if proc is None or proc.returncode == 0 \
            or DIAGNOSTIC not in proc.stderr:
        runner.bad.append(("safe-null-deref", "check", "not rejected"))
    proc = runner.invoke(["build", str(fixture), "--entry",
                          "in_bounds", "-o", str(tmp / "nostorage")],
                         timeout=60)
    if proc is None or proc.returncode == 0:
        runner.bad.append(("storage-no-single-core", "build",
                           "accepted"))


def dictionary_checks(repo, bad):
    """Editorial boundary: malformed queries stay safe, nothing is
    approved or executable. Does not certify any boli form; owner
    verification remains the only approval path."""
    npud = repo / "dictionary" / "npud.py"
    if not npud.is_file():
        bad.append(("dictionary", "npud", "missing"))
        return 0
    runs = 0
    for query in ("", "a" * 100000, "ਕੱਲ੍ਹ", "\u0301" * 5000):
        runs += 1
        proc = subprocess.run(
            [sys.executable, str(npud), "lookup", query],
            capture_output=True, timeout=30)
        if proc.returncode != 0:
            bad.append(("dictionary", "lookup",
                        f"rc={proc.returncode} qlen={len(query)}"))
            continue
        try:
            result = json.loads(proc.stdout)
        except ValueError:
            bad.append(("dictionary", "lookup", "non-JSON output"))
            continue
        if not isinstance(result, list):
            bad.append(("dictionary", "lookup", "output not a list"))
    runs += 1
    proc = subprocess.run([sys.executable, str(npud), "summary"],
                          capture_output=True, timeout=30)
    summary = json.loads(proc.stdout) if proc.returncode == 0 else {}
    if summary.get("executable_entries") != 0 \
            or summary.get("approved_entries") != 0:
        bad.append(("dictionary", "summary",
                    f"boundary moved: {summary}"))
    return runs


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("binary")
    ap.add_argument("--seed", type=int, default=20261231)
    ap.add_argument("--cases", type=int, default=300)
    ap.add_argument("--repo")
    args = ap.parse_args()
    binary = pathlib.Path(args.binary).resolve()
    if not binary.is_file():
        print("binary missing", file=sys.stderr)
        return 2
    with tempfile.TemporaryDirectory() as td:
        runner = Runner(binary, pathlib.Path(td))
        for name, (data, want) in sorted(structured_cases().items()):
            runner.check_case(name, data, want)
        for name, data in mutated_cases(args.seed, args.cases):
            runner.check_case(name, data, None)
        # Missing file and directory input fail closed, no crash.
        for label, target in (("missing", pathlib.Path(td) / "nope"),
                              ("directory", pathlib.Path(td))):
            for action in ("check", "fmt"):
                proc = runner.invoke([action, str(target)])
                if proc is None or proc.returncode == 0 \
                        or proc.returncode < 0:
                    runner.bad.append((label, action,
                                       "accepted or crashed"))
        # Build must not overwrite an existing output.
        src = pathlib.Path(td) / "ok.nirmal"
        src.write_text(MAIN % "42", encoding="utf-8")
        out = pathlib.Path(td) / "out"
        out.write_bytes(b"existing")
        proc = runner.invoke(["build", str(src), "--single-core",
                              "-o", str(out)])
        if proc is None or proc.returncode == 0 \
                or out.read_bytes() != b"existing":
            runner.bad.append(("build-exists", "build",
                               "overwrote existing output"))
        trap_checks(runner, pathlib.Path(td))
        dict_runs = 0
        if args.repo:
            dict_runs = dictionary_checks(pathlib.Path(args.repo),
                                          runner.bad)
    print(f"fuzz_runs={runner.runs} dict_runs={dict_runs} "
          f"fuzz_bad={len(runner.bad)} "
          f"fuzz_slowest_s={runner.slowest:.2f}")
    for name, action, why in runner.bad[:40]:
        print(f"fuzz bad case={name} action={action} why={why}",
              file=sys.stderr)
    return 1 if runner.bad else 0


if __name__ == "__main__":
    raise SystemExit(main())
