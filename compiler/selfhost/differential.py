#!/usr/bin/env python3
"""C06 differential check: stage0 (Rust) vs selfhost IR emitter.

Har fixture dono raahan naal build karke exit code + stdout
compare karda hai. E92 ton emitter --entry NAME support
karda hai, is layi manifest diyaan saariyaan rows (exit,
signal, error) + benchmarks chalday ne; koi row skip nahi.
E93 ton manifest ton bahar de saare .nirmal vi chalday ne
(fixtures bache, kernel/, selfhost/, compiler/selfhost/);
ohna layi dono-reject mismatch nahi (library/module/opt-in
files), par ikko raah build kare taan mismatch hai. Emitter
IR host_io.c naal link hunda hai (bootstrap.sh barabar),
nahi taan runtime wale program nakli stage0-only lagde ne.
Stdin ik line ditti jandi hai (ਪੜ੍ਹੋ wale program, greet).
E94: synthetic argv/stdin case vi — ਦਲੀਲਗਿਣਤੀ/ਦਲੀਲ (0/1/kai/
khaali/Punjabi/wadda arg) ate ਪੜ੍ਹੋ (ik line/khaali/bina
newline/waddi line/Punjabi/do line) dono raah exit+stdout
compare. ਦਲੀਲ(0) compare nahi hunda, binary path alag hai.
E95: synthetic error case vi — galat program dono raah
reject exit code compare (message C15 da hai, compare
nahi). Emitter immutable assign (ਰੱਖ/param/field) hun
reject karda hai, immutable known-gap khatam.
E96: synthetic runtime trap case vi — div/mod zero,
INT_MIN/-1, negate, overflow add/sub/mul, OOB read/write/
negative, shift wide/negative, stdout-before-trap; runtime
value ਦਲੀਲਗਿਣਤੀ() ton, exit/signal+stdout compare,
timeout 10s. Null/raw pointer nahi (ਅਸੁਰੱਖਿਅਤ crash
signal platform-nirbhar, safe test nahi).
E97: synthetic float edge case vi — NaN, +/-inf, -0.0,
subnormal f32/f64, f32 narrowing/f64 widening, rounding,
checked conversion trunc/overflow, ਫਮਾ exact, min/max
NaN, literal parse; exit+stdout exact compare. Float
print builtin hai hi nahi (ਲਿਖੋ sirf text), oh case
dono-reject hai, host runtime da known karan hai.
E98: synthetic string/unicode edge case vi — khaali,
combining/nukta, emoji, escape, slice mid-codepoint,
find overlap, starts/ends, text comparison saare op,
5000-char lambi; invalid escape (u/0/q/x wale),
control/NUL literal, concat dono-reject (stage0 lexer
sirf backslash, quote, n, r, t escape dinda hai). Char literal
known-gap hai (E64 other worker).
E99: synthetic integer width edge case vi — min/max
literal har width, hex/binary (invalid/empty/upper
prefix dono-reject), shift boundary, division sign,
signed/unsigned compare, checked conversion widen/
narrow trap, runtime overflow trap har width, literal
out-of-range ate mixed-width add dono-reject.
E100: synthetic struct/enum/match edge case vi — field
order, copy/mutation, param/return, generic struct/enum,
field/payload scalar type, nested match; nested/empty
struct, mixed/struct payload, enum-in-struct, wildcard/
guard, struct/enum compare, missing/unknown/dup field,
nonexhaustive/dup arm, unknown variant, payload type/
arity, immutable field, text/ptr field, recursive
struct, nested same-var binding dono-reject.

Usage: python3 compiler/selfhost/differential.py [--keep]
Exit 0 je koi mismatch nahi, 1 je mismatch mile.
"""
import csv
import os
import pathlib
import subprocess
import sys
import tempfile

ROOT = pathlib.Path(__file__).resolve().parents[2]
FIXTURES = ROOT / "compiler/tests/fixtures"
BENCH = ROOT / "benchmarks/src"

# Known gaps dooje hisse/worker kol ne; eh mismatch nahi ginay
# janday, par har vaar print hunde ne taan lukay na rehan.
KNOWN_GAPS = {
    "alloc.nirmal": "alloc E64 other worker",
    "register.nirmal": "register E64 other worker",
    "partition.nirmal": "partition other worker",
    "quota.nirmal": "quota/alloc other worker",
    "hardware.nirmal": "volatile other worker",
    "sync.nirmal": "volatile other worker",
    "float.nirmal": "char type/literal E64 other worker",
    "reborrow.nirmal": "reborrow C05",
    "mixed-digits.nirmal": "mixed digits C01 (emitter accept)",
    "char-literal.nirmal": "char type/literal E64 other worker",
}


def run(cmd, timeout=30, stdin=None):
    try:
        p = subprocess.run(cmd, capture_output=True, timeout=timeout,
                           input=stdin)
        return p.returncode, p.stdout
    except subprocess.TimeoutExpired:
        return "timeout", b""


def build_stage0(stage0, src, out, entry=None):
    cmd = [str(stage0), "build", str(src), "--single-core",
           "-O2", "-o", str(out)]
    if entry and entry != "ਮੁੱਖ":
        cmd[3:3] = ["--entry", entry]
    rc, _ = run(cmd)
    return rc == 0


def build_emitter(emitter, src, work, entry=None):
    cmd = [str(emitter), str(src)]
    if entry and entry != "ਮੁੱਖ":
        cmd += ["--entry", entry]
    rc, ir = run(cmd)
    if rc != 42 or not ir:
        return False
    ll = work / "out.ll"
    ll.write_bytes(ir)
    rc, _ = run(["clang", "-O2", str(ll),
                 str(ROOT / "compiler/src/host_io.c"),
                 "-I", str(ROOT / "compiler/src"),
                 "-o", str(work / "emit-bin")])
    return rc == 0


def main():
    work = pathlib.Path(tempfile.mkdtemp(prefix="c06-diff-"))
    stage0 = work / "stage0"
    print("building stage0 ...", flush=True)
    cargo = pathlib.Path.home() / ".cargo/bin/cargo"
    rc, _ = run([str(cargo) if cargo.exists() else "cargo",
                 "build", "--release", "--manifest-path",
                 str(ROOT / "compiler/Cargo.toml")], timeout=600)
    built = ROOT / "compiler/target/release/nirmal"
    if rc != 0 or not built.exists():
        print("stage0 build FAIL")
        return 2
    stage0 = built
    emitter = work / "emitter"
    rc, _ = run([str(stage0), "build",
                 str(ROOT / "compiler/selfhost/emitter.nirmal"),
                 "--single-core", "-O2", "-o", str(emitter)])
    if rc != 0:
        print("emitter build FAIL")
        return 2

    cases = []  # (name, path, expect_reject, entry)
    seen = set()
    with open(FIXTURES / "manifest.tsv", encoding="utf-8") as f:
        for row in csv.DictReader(f, delimiter="\t"):
            key = (row["source"], row["entry"], row["outcome"])
            if key in seen:
                continue
            seen.add(key)
            entry = None if row["entry"] == "-" else row["entry"]
            cases.append((row["source"], FIXTURES / row["source"],
                          row["outcome"] == "error", entry))
    for src in sorted(BENCH.glob("*.nirmal")):
        cases.append((f"bench/{src.name}", src, False, None))
    # E93: manifest ton bahar de saare .nirmal. expect_reject
    # None = dono-reject theek hai (koi ਮੁੱਖ nahi / module /
    # opt-in), ikko build kare taan mismatch.
    in_manifest = {c[0] for c in cases}
    for src in sorted(FIXTURES.glob("*.nirmal")):
        if src.name not in in_manifest:
            cases.append((src.name, src, None, None))
    for pat in ("kernel/*.nirmal", "selfhost/*.nirmal",
                "compiler/selfhost/*.nirmal"):
        for src in sorted(ROOT.glob(pat)):
            cases.append((str(src.relative_to(ROOT)), src, None, None))

    match = both_reject = stage0_only = emitter_only = 0
    mismatches = []
    for name, src, expect_reject, entry in cases:
        s_bin = work / "stage0-bin"
        s_ok = build_stage0(stage0, src, s_bin, entry)
        e_ok = build_emitter(emitter, src, work, entry)
        if expect_reject is None and not s_ok and not e_ok:
            both_reject += 1
            continue
        if expect_reject:
            if not s_ok and not e_ok:
                both_reject += 1
            elif s_ok and e_ok:
                mismatches.append(f"{name}[{entry}]: error fixture dono accept")
            elif s_ok:
                mismatches.append(f"{name}[{entry}]: error fixture stage0 accept, emitter reject")
            else:
                mismatches.append(f"{name}[{entry}]: error fixture emitter accept, stage0 reject")
            continue
        if s_ok and e_ok:
            s_rc, s_out = run([str(s_bin)], timeout=10, stdin=b"test\n")
            e_rc, e_out = run([str(work / "emit-bin")], timeout=10,
                              stdin=b"test\n")
            if s_rc == e_rc and s_out == e_out:
                match += 1
            else:
                mismatches.append(
                    f"{name}[{entry}]: stage0 rc={s_rc} out={s_out[:60]!r} "
                    f"emitter rc={e_rc} out={e_out[:60]!r}")
        elif s_ok:
            stage0_only += 1
            mismatches.append(f"{name}[{entry}]: stage0 build ok, emitter reject/fail")
        elif e_ok:
            emitter_only += 1
            mismatches.append(f"{name}[{entry}]: emitter build ok, stage0 reject/fail")
        else:
            both_reject += 1
            mismatches.append(f"{name}[{entry}]: dono build fail (manifest exit row)")

    # E94 synthetic argv/stdin: ikko program, kai input.
    argv_src = work / "argv-case.nirmal"
    argv_src.write_text(
        "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {\n"
        "    ਜੇ ਦਲੀਲਗਿਣਤੀ() < 2 { ਲਿਖੋ(\"NONE\\n\"); ਵਾਪਸ 1; }\n"
        "    ਲਿਖੋ(\"[\"); ਲਿਖੋ(ਦਲੀਲ(1)); ਲਿਖੋ(\"]\");\n"
        "    ਜੇ ਦਲੀਲਗਿਣਤੀ() > 2 { ਲਿਖੋ(ਦਲੀਲ(2)); } ਨਹੀਂਤਾਂ { ਲਿਖੋ(\"-\"); }\n"
        "    ਲਿਖੋ(\"\\n\");\n"
        "    ਵਾਪਸ ਦਲੀਲਗਿਣਤੀ();\n}\n", encoding="utf-8")
    stdin_src = work / "stdin-case.nirmal"
    stdin_src.write_text(
        "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {\n"
        "    ਰੱਖ ਲਾਈਨ: ਲਿਖਤ = ਪੜ੍ਹੋ();\n"
        "    ਲਿਖੋ(\"[\"); ਲਿਖੋ(ਲਾਈਨ); ਲਿਖੋ(\"]\\n\");\n"
        "    ਵਾਪਸ ਲੰਬਾਈ(ਲਾਈਨ);\n}\n", encoding="utf-8")
    synth = [
        ("argv/0", argv_src, [], None),
        ("argv/1", argv_src, ["hello"], None),
        ("argv/3", argv_src, ["a", "b", "c"], None),
        ("argv/empty", argv_src, [""], None),
        ("argv/punjabi", argv_src, ["ਪੰਜਾਬੀ", "ਦੂਜਾ"], None),
        ("argv/big", argv_src, ["x" * 5000], None),
        ("argv/space-flag", argv_src, ["a b", "--entry"], None),
        ("stdin/line", stdin_src, [], b"hello\n"),
        ("stdin/empty", stdin_src, [], b""),
        ("stdin/no-newline", stdin_src, [], b"no-newline"),
        ("stdin/big", stdin_src, [], b"x" * 5000 + b"\n"),
        ("stdin/punjabi", stdin_src, [], "ਪੰਜਾਬੀ\n".encode()),
        ("stdin/two-lines", stdin_src, [], b"line1\nline2\n"),
    ]
    built_synth = {}
    for name, src, args, stdin in synth:
        if src not in built_synth:
            s_bin = work / f"synth-{src.stem}-stage0"
            s_ok = build_stage0(stage0, src, s_bin)
            e_ok = build_emitter(emitter, src, work)
            e_bin = work / "emit-bin"
            e_copy = work / f"synth-{src.stem}-emitter"
            if e_ok:
                e_copy.write_bytes(e_bin.read_bytes())
                e_copy.chmod(0o755)
            built_synth[src] = (s_ok, s_bin, e_ok, e_copy)
        s_ok, s_bin, e_ok, e_bin = built_synth[src]
        cases.append((name, src, False, None))
        if s_ok and e_ok:
            s_rc, s_out = run([str(s_bin)] + args, timeout=10,
                              stdin=stdin)
            e_rc, e_out = run([str(e_bin)] + args, timeout=10,
                              stdin=stdin)
            if s_rc == e_rc and s_out == e_out:
                match += 1
            else:
                mismatches.append(
                    f"{name}: stage0 rc={s_rc} out={s_out[:60]!r} "
                    f"emitter rc={e_rc} out={e_out[:60]!r}")
        elif s_ok:
            stage0_only += 1
            mismatches.append(f"{name}: stage0 build ok, emitter reject/fail")
        elif e_ok:
            emitter_only += 1
            mismatches.append(f"{name}: emitter build ok, stage0 reject/fail")
        else:
            both_reject += 1
            mismatches.append(f"{name}: dono build fail (synthetic)")

    # E95 synthetic error: galat program, dono reject exit 1.
    # Message compare nahi (C15 diagnostics), sirf exit code.
    M = "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {\n%s\n}\n"
    err_cases = {
        "unknown-var": M % "ਵਾਪਸ ਅਣਜਾਣ;",
        "unknown-fn": M % "ਵਾਪਸ ਅਣਜਾਣ(1);",
        "type-decl": M % 'ਰੱਖ x: ਪੂਰਨ੩੨ = "hi"; ਵਾਪਸ x;',
        "type-ret": M % 'ਵਾਪਸ "hi";',
        "type-assign": M % 'ਬਦਲ x = 1; x = "hi"; ਵਾਪਸ x;',
        "arity-few": "ਕੰਮ ਜੋੜ(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ "
                     "{ ਵਾਪਸ a + b; }\n" + M % "ਵਾਪਸ ਜੋੜ(1);",
        "arity-many": "ਕੰਮ ਜੋੜ(a: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ "
                      "{ ਵਾਪਸ a; }\n" + M % "ਵਾਪਸ ਜੋੜ(1, 2);",
        "dup-decl": M % "ਰੱਖ x = 1; ਰੱਖ x = 2; ਵਾਪਸ x;",
        "dup-fn": "ਕੰਮ f() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 1; }\n"
                  "ਕੰਮ f() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 2; }\n" + M % "ਵਾਪਸ f();",
        "int-condition": M % "ਜੇ 1 { ਵਾਪਸ 1; } ਵਾਪਸ 0;",
        "overflow-literal": M % "ਵਾਪਸ 99999999999999999999;",
        "overflow-i8": M % "ਰੱਖ x: ਪੂਰਨ੮ = 200; ਵਾਪਸ x;",
        "missing-return": "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {\n"
                          " ਜੇ ਝੂਠ { ਵਾਪਸ 1; }\n}\n",
        "stray-break": "ਕੰਮ ਮੁੱਖ() { ਰੋਕ; }\n",
        "borrow-conflict": M % "ਬਦਲ x = 1; ਰੱਖ a = &ਬਦਲ x; "
                               "ਰੱਖ b = &ਬਦਲ x; ਵਾਪਸ *a + *b;",
        "borrow-shared-mut": M % "ਬਦਲ x = 1; ਰੱਖ a = &x; "
                                 "ਰੱਖ b = &ਬਦਲ x; ਵਾਪਸ *a + *b;",
        "assign-immutable": M % "ਰੱਖ x = 1; x = 2; ਵਾਪਸ x;",
        "assign-param": "ਕੰਮ f(a: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ "
                        "{ a = 2; ਵਾਪਸ a; }\n" + M % "ਵਾਪਸ f(1);",
        "assign-field-immutable":
            "ਬਣਤਰ ਬਿੰਦੂ { x: ਪੂਰਨ੩੨, y: ਪੂਰਨ੩੨ }\n"
            + M % "ਰੱਖ p = ਬਿੰਦੂ { y: 2, x: 40 }; p.x = 42; ਵਾਪਸ p.x;",
        "syntax": "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ ; }\n",
        "div-type": M % 'ਵਾਪਸ 1 + "hi";',
        "call-nonfn": M % "ਰੱਖ x = 1; ਵਾਪਸ x();",
        "index-oob-const": M % "ਰੱਖ a: [ਪੂਰਨ੩੨; 3] = [1, 2, 3]; "
                               "ਵਾਪਸ a[5];",
    }
    for name, src_text in err_cases.items():
        src = work / f"err-{name}.nirmal"
        src.write_text(src_text, encoding="utf-8")
        cases.append((f"err/{name}", src, True, None))
        s_rc, _ = run([str(stage0), "build", str(src),
                       "--single-core", "-O2",
                       "-o", str(work / "err-bin")])
        e_rc, _ = run([str(emitter), str(src)])
        if s_rc == 1 and e_rc == 1:
            both_reject += 1
        elif s_rc == 0 and e_rc == 42:
            mismatches.append(f"err/{name}: error case dono accept")
        elif s_rc == 0:
            mismatches.append(
                f"err/{name}: stage0 accept, emitter reject rc={e_rc}")
        elif e_rc == 42:
            mismatches.append(
                f"err/{name}: emitter accept, stage0 reject rc={s_rc}")
        else:
            mismatches.append(
                f"err/{name}: reject exit alag stage0={s_rc} "
                f"emitter={e_rc}")
    # Bad entry: sahi program, galat --entry dono reject.
    cases.append(("err/bad-entry", argv_src, True, "ਅਣਜਾਣ"))
    s_rc, _ = run([str(stage0), "build", str(argv_src),
                   "--entry", "ਅਣਜਾਣ", "--single-core", "-O2",
                   "-o", str(work / "err-bin")])
    e_rc, _ = run([str(emitter), str(argv_src),
                   "--entry", "ਅਣਜਾਣ"])
    if s_rc == 1 and e_rc == 1:
        both_reject += 1
    else:
        mismatches.append(
            f"err/bad-entry: stage0={s_rc} emitter={e_rc}")

    # E96 synthetic runtime trap: program build hunda hai,
    # chaldeyaan trap karda hai. Runtime value ਦਲੀਲਗਿਣਤੀ()
    # ton aanda hai (0 args => 1) taan const-fold/reject na
    # hove. Exit code/signal + stdout compare, timeout 10s.
    # Null/raw pointer case nahi: ਅਸੁਰੱਖਿਅਤ crash signal
    # platform te nirbhar hai, safe test nahi banda.
    Z = "ਰੱਖ z = ਦਲੀਲਗਿਣਤੀ() - 1; "  # runtime 0
    trap_cases = {
        "div-zero": M % (Z + "ਵਾਪਸ 10 / z;"),
        "mod-zero": M % (Z + "ਵਾਪਸ 10 % z;"),
        "div-min": M % ("ਰੱਖ m = 0 - 2147483647 - 1; "
                        "ਰੱਖ n = 0 - ਦਲੀਲਗਿਣਤੀ(); ਵਾਪਸ m / n;"),
        "mod-min": M % ("ਰੱਖ m = 0 - 2147483647 - 1; "
                        "ਰੱਖ n = 0 - ਦਲੀਲਗਿਣਤੀ(); ਵਾਪਸ m % n;"),
        "negate-min": M % ("ਰੱਖ m = 0 - 2147483647 - 1; "
                           "ਵਾਪਸ -m;"),
        "overflow-add": M % ("ਰੱਖ w = 2147483647; "
                             "ਵਾਪਸ w + ਦਲੀਲਗਿਣਤੀ();"),
        "overflow-sub": M % ("ਰੱਖ m = 0 - 2147483647 - 1; "
                             "ਵਾਪਸ m - ਦਲੀਲਗਿਣਤੀ();"),
        "overflow-mul": M % ("ਰੱਖ w = 100000; "
                             "ਵਾਪਸ w * (30000 + ਦਲੀਲਗਿਣਤੀ());"),
        "oob-read": "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਖਾਨੇ: [ਪੂਰਨ੩੨; ੩];\n"
                    + M % "ਵਾਪਸ ਖਾਨੇ[ਦਲੀਲਗਿਣਤੀ() + 2];",
        "oob-write": "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਖਾਨੇ: [ਪੂਰਨ੩੨; ੩];\n"
                     + M % ("ਖਾਨੇ[ਦਲੀਲਗਿਣਤੀ() + 2] = 42; "
                            "ਵਾਪਸ ਖਾਨੇ[0];"),
        "oob-negative": "ਅਸੁਰੱਖਿਅਤ ਬਦਲ ਖਾਨੇ: [ਪੂਰਨ੩੨; ੩];\n"
                        + M % (Z + "ਵਾਪਸ ਖਾਨੇ[z - 1];"),
        "shift-wide": M % "ਵਾਪਸ 1 << (ਦਲੀਲਗਿਣਤੀ() + 31);",
        "shift-negative": M % (Z + "ਵਾਪਸ 1 << (z - 1);"),
        "stdout-before-trap": M % (Z + 'ਲਿਖੋ("before\\n"); '
                                   "ਵਾਪਸ 10 / z;"),
    }
    for name, src_text in trap_cases.items():
        src = work / f"trap-{name}.nirmal"
        src.write_text(src_text, encoding="utf-8")
        cases.append((f"trap/{name}", src, False, None))
        s_bin = work / f"trap-{name}-stage0"
        s_ok = build_stage0(stage0, src, s_bin)
        e_ok = build_emitter(emitter, src, work)
        e_bin = work / f"trap-{name}-emitter"
        if e_ok:
            e_bin.write_bytes((work / "emit-bin").read_bytes())
            e_bin.chmod(0o755)
        if s_ok and e_ok:
            s_rc, s_out = run([str(s_bin)], timeout=10)
            e_rc, e_out = run([str(e_bin)], timeout=10)
            if s_rc == e_rc and s_out == e_out and s_rc != 0:
                match += 1
            elif s_rc == e_rc and s_out == e_out:
                mismatches.append(
                    f"trap/{name}: trap nahi hoya, dono rc=0")
            else:
                mismatches.append(
                    f"trap/{name}: stage0 rc={s_rc} "
                    f"out={s_out[:60]!r} emitter rc={e_rc} "
                    f"out={e_out[:60]!r}")
        elif s_ok:
            stage0_only += 1
            mismatches.append(
                f"trap/{name}: stage0 build ok, emitter reject")
        elif e_ok:
            emitter_only += 1
            mismatches.append(
                f"trap/{name}: emitter build ok, stage0 reject")
        else:
            both_reject += 1
            mismatches.append(f"trap/{name}: dono build fail")

    # E97 synthetic float edge: NaN/inf/-0/subnormal/
    # conversion/rounding/fma/minmax/literal. Har program
    # check pass hon te 42, nahi taan alag code; dono raah
    # exit+stdout exact compare. Print-format: float print
    # builtin hai hi nahi (ਲਿਖੋ sirf text), dono reject.
    float_cases = {
        "nan": M % ("ਰੱਖ z: ਦਸ਼ਮਲਵ੬੪ = 0.0; ਰੱਖ n = z / z; "
                    "ਜੇ n == n { ਵਾਪਸ 1; } "
                    "ਜੇ !(n != n) { ਵਾਪਸ 2; } "
                    "ਜੇ n < 1.0 || n > 1.0 || n <= n { ਵਾਪਸ 3; } "
                    "ਵਾਪਸ 42;"),
        "inf": M % ("ਰੱਖ z: ਦਸ਼ਮਲਵ੬੪ = 0.0; ਰੱਖ i = 1.0 / z; "
                    "ਰੱਖ j = -1.0 / z; "
                    "ਜੇ !(i > 1.0e308) { ਵਾਪਸ 1; } "
                    "ਜੇ !(j < -1.0e308) { ਵਾਪਸ 2; } "
                    "ਰੱਖ n = i - i; ਜੇ n == n { ਵਾਪਸ 3; } "
                    "ਰੱਖ m = i / i; ਜੇ m == m { ਵਾਪਸ 4; } "
                    "ਵਾਪਸ 42;"),
        "neg-zero": M % ("ਰੱਖ z: ਦਸ਼ਮਲਵ੬੪ = -0.0; "
                         "ਜੇ z != 0.0 { ਵਾਪਸ 1; } "
                         "ਜੇ !(1.0 / z < -1.0e308) { ਵਾਪਸ 2; } "
                         "ਰੱਖ p = z * -1.0; "
                         "ਜੇ !(1.0 / p > 1.0e308) { ਵਾਪਸ 3; } "
                         "ਰੱਖ s = z + z; "
                         "ਜੇ !(1.0 / s < -1.0e308) { ਵਾਪਸ 4; } "
                         "ਵਾਪਸ 42;"),
        "subnormal64": M % ("ਰੱਖ a: ਦਸ਼ਮਲਵ੬੪ = 5.0e-324; "
                            "ਜੇ !(a > 0.0) { ਵਾਪਸ 1; } "
                            "ਜੇ !(a < 1.0e-320) { ਵਾਪਸ 2; } "
                            "ਰੱਖ b = a + a; "
                            "ਜੇ b != 1.0e-323 { ਵਾਪਸ 3; } "
                            "ਰੱਖ c: ਦਸ਼ਮਲਵ੬੪ = 1.0e-320; "
                            "ਜੇ !(c > a) { ਵਾਪਸ 4; } "
                            "ਰੱਖ d: ਦਸ਼ਮਲਵ੬੪ = 1.0e-330; "
                            "ਜੇ d != 0.0 { ਵਾਪਸ 5; } "
                            "ਰੱਖ e: ਦਸ਼ਮਲਵ੬੪ = -1.0e-330; "
                            "ਜੇ !(1.0 / e < -1.0e308) { ਵਾਪਸ 6; } "
                            "ਵਾਪਸ 42;"),
        "subnormal32": M % ("ਰੱਖ a: ਦਸ਼ਮਲਵ੩੨ = 1.0e-45; "
                            "ਜੇ !(a > 0.0) { ਵਾਪਸ 1; } "
                            "ਜੇ !(a < 1.0e-40) { ਵਾਪਸ 2; } "
                            "ਰੱਖ b: ਦਸ਼ਮਲਵ੩੨ = 1.0e-46; "
                            "ਜੇ b != 0.0 { ਵਾਪਸ 3; } "
                            "ਰੱਖ c: ਦਸ਼ਮਲਵ੩੨ = -1.0e-46; "
                            "ਰੱਖ d: ਦਸ਼ਮਲਵ੬੪ = ਜਾਂਚਬਦਲੀ(c); "
                            "ਜੇ !(1.0 / d < -1.0e308) { ਵਾਪਸ 4; } "
                            "ਵਾਪਸ 42;"),
        "f32-narrow": M % ("ਰੱਖ a: ਦਸ਼ਮਲਵ੩੨ = ਜਾਂਚਬਦਲੀ(1.1); "
                           "ਰੱਖ b: ਦਸ਼ਮਲਵ੬੪ = ਜਾਂਚਬਦਲੀ(a); "
                           "ਜੇ b == 1.1 { ਵਾਪਸ 1; } "
                           "ਜੇ !(b > 1.1) { ਵਾਪਸ 2; } "
                           "ਰੱਖ c: ਦਸ਼ਮਲਵ੩੨ = ਜਾਂਚਬਦਲੀ(16777217.0); "
                           "ਰੱਖ d: ਦਸ਼ਮਲਵ੬੪ = ਜਾਂਚਬਦਲੀ(c); "
                           "ਜੇ d != 16777216.0 { ਵਾਪਸ 3; } "
                           "ਵਾਪਸ 42;"),
        "rounding": M % ("ਜੇ 0.1 + 0.2 == 0.3 { ਵਾਪਸ 1; } "
                         "ਜੇ !(0.1 + 0.2 > 0.3) { ਵਾਪਸ 2; } "
                         "ਰੱਖ a: ਦਸ਼ਮਲਵ੬੪ = 9007199254740992.0; "
                         "ਜੇ a + 1.0 != a { ਵਾਪਸ 3; } "
                         "ਜੇ a + 2.0 == a { ਵਾਪਸ 4; } ਵਾਪਸ 42;"),
        "convert-trunc": M % ("ਰੱਖ a: ਪੂਰਨ੩੨ = ਜਾਂਚਬਦਲੀ(41.9); "
                              "ਜੇ a != 41 { ਵਾਪਸ 1; } "
                              "ਰੱਖ b: ਪੂਰਨ੩੨ = ਜਾਂਚਬਦਲੀ(-41.9); "
                              "ਜੇ b != -41 { ਵਾਪਸ 2; } "
                              "ਰੱਖ c: ਦਸ਼ਮਲਵ੬੪ = ਜਾਂਚਬਦਲੀ(-42); "
                              "ਜੇ c != -42.0 { ਵਾਪਸ 3; } ਵਾਪਸ 42;"),
        "convert-overflow": M % ("ਰੱਖ a: ਦਸ਼ਮਲਵ੩੨ = "
                                 "ਜਾਂਚਬਦਲੀ(1.0e300); "
                                 "ਜੇ a == a { ਵਾਪਸ 1; } ਵਾਪਸ 42;"),
        "fma-exact": M % ("ਰੱਖ a: ਦਸ਼ਮਲਵ੬੪ = 134217729.0; "
                          "ਰੱਖ b: ਦਸ਼ਮਲਵ੬੪ = 134217727.0; "
                          "ਰੱਖ c: ਦਸ਼ਮਲਵ੬੪ = -18014398509481984.0; "
                          "ਜੇ ਫਮਾ(a, b, c) != -1.0 { ਵਾਪਸ 1; } "
                          "ਜੇ a * b + c != 0.0 { ਵਾਪਸ 2; } "
                          "ਵਾਪਸ 42;"),
        "minmax-nan": M % ("ਰੱਖ z: ਦਸ਼ਮਲਵ੬੪ = 0.0; "
                           "ਰੱਖ n = z / z; "
                           "ਰੱਖ a = ਘੱਟੋਘੱਟ(n, 1.0); "
                           "ਜੇ a == a { ਵਾਪਸ 1; } "
                           "ਰੱਖ b = ਵੱਧੋਵੱਧ(1.0, n); "
                           "ਜੇ b == b { ਵਾਪਸ 2; } "
                           "ਜੇ ਘੱਟੋਘੱਟ(-0.0, 0.0) != 0.0 { ਵਾਪਸ 3; } "
                           "ਵਾਪਸ 42;"),
        "literal-parse": M % ("ਰੱਖ a: ਦਸ਼ਮਲਵ੬੪ = 1.7976931348623157e308; "
                              "ਜੇ !(a > 1.0e308) { ਵਾਪਸ 1; } "
                              "ਰੱਖ b: ਦਸ਼ਮਲਵ੬੪ = 2.2250738585072014e-308; "
                              "ਜੇ !(b > 0.0) { ਵਾਪਸ 2; } "
                              "ਰੱਖ c: ਦਸ਼ਮਲਵ੬੪ = 0.30000000000000004; "
                              "ਜੇ c != 0.1 + 0.2 { ਵਾਪਸ 3; } "
                              "ਵਾਪਸ 42;"),
        "print-format": M % "ਲਿਖੋ(1.5); ਵਾਪਸ 42;",
    }
    for name, src_text in float_cases.items():
        src = work / f"float-{name}.nirmal"
        src.write_text(src_text, encoding="utf-8")
        cases.append((f"float/{name}", src, False, None))
        s_bin = work / f"float-{name}-stage0"
        s_ok = build_stage0(stage0, src, s_bin)
        e_ok = build_emitter(emitter, src, work)
        e_bin = work / f"float-{name}-emitter"
        if e_ok:
            e_bin.write_bytes((work / "emit-bin").read_bytes())
            e_bin.chmod(0o755)
        if s_ok and e_ok:
            s_rc, s_out = run([str(s_bin)], timeout=10)
            e_rc, e_out = run([str(e_bin)], timeout=10)
            if s_rc == e_rc and s_out == e_out:
                match += 1
            else:
                mismatches.append(
                    f"float/{name}: stage0 rc={s_rc} "
                    f"out={s_out[:60]!r} emitter rc={e_rc} "
                    f"out={e_out[:60]!r}")
        elif s_ok:
            stage0_only += 1
            mismatches.append(
                f"float/{name}: stage0 build ok, emitter reject")
        elif e_ok:
            emitter_only += 1
            mismatches.append(
                f"float/{name}: emitter build ok, stage0 reject")
        else:
            both_reject += 1
            if name != "print-format":
                mismatches.append(f"float/{name}: dono build fail")

    # E98 synthetic string/unicode edge: khaali/combining/
    # emoji/escape/slice/find/starts-ends/compare/long
    # match; invalid escape/control/NUL/concat dono-reject;
    # char literal known-gap (E64 other worker).
    string_cases = {
        "empty": M % 'ਲਿਖੋ(""); ਵਾਪਸ ਲੰਬਾਈ("") + ਅੱਖਰਗਿਣਤੀ("") + 42;',
        "combining": M % 'ਲਿਖੋ("ਕਿ \u0a16\u0a3c \u0a59"); ਵਾਪਸ ਅੱਖਰਗਿਣਤੀ("ਕਿ") * 10 + ਅੱਖਰਗਿਣਤੀ("\u0a16\u0a3c");',
        "emoji": M % 'ਲਿਖੋ("\U0001F600"); ਵਾਪਸ ਲੰਬਾਈ("\U0001F600") * 10 + ਅੱਖਰਗਿਣਤੀ("\U0001F600") + ਬਾਈਟ("\U0001F600", 0) - 240;',
        "escapes": M % r'ਲਿਖੋ("a\nb\t\"c\\d\re"); ਵਾਪਸ ਲੰਬਾਈ("a\nb\t\"c\\d\re") + 33;',
        "slice-mid": M % 'ਲਿਖੋ(ਟੁਕੜਾ("aਪੰਜਾਬੀb", 2, 5)); ਲਿਖੋ("|"); ਲਿਖੋ(ਟੁਕੜਾ("aਪੰਜਾਬੀb", 1, 4)); ਵਾਪਸ ਲੰਬਾਈ(ਟੁਕੜਾ("aਪੰਜਾਬੀb", 1, 4)) + 39;',
        "slice-oob": M % 'ਲਿਖੋ(ਟੁਕੜਾ("abc", 2, 99)); ਲਿਖੋ("|"); ਲਿਖੋ(ਟੁਕੜਾ("abc", 5, 9)); ਲਿਖੋ("|"); ਲਿਖੋ(ਟੁਕੜਾ("abc", -1, 2)); ਵਾਪਸ 42;',
        "find": M % 'ਵਾਪਸ ਲੱਭੋ("aaaa", "aa") + ਲੱਭੋ("abcabc", "bc") + ਲੱਭੋ("abc", "") + ਲੱਭੋ("abc", "z") + 42;',
        "find-punjabi": M % 'ਵਾਪਸ ਲੱਭੋ("ਪੰਜਾਬੀ", "ਜਾ") + 42;',
        "starts-ends": M % 'ਜੇ ਸ਼ੁਰੂ("ਪੰਜਾਬੀ", "ਪੰ") { ਜੇ ਅੰਤ("ਪੰਜਾਬੀ", "ਬੀ") { ਵਾਪਸ 42; } } ਵਾਪਸ 1;',
        "compare": M % 'ਜੇ "abc" == "abc" { ਜੇ "abc" != "abd" { ਜੇ "abc" < "abd" { ਜੇ "abc" <= "abc" { ਜੇ "abd" > "abc" { ਜੇ "abc" >= "abc" { ਜੇ "ਪੰ" != "ਪਾ" { ਜੇ "" < "a" { ਵਾਪਸ 42; } } } } } } } } ਵਾਪਸ 1;',
        "compare-var": M % 'ਰੱਖ a = "ਪੰਜਾਬੀ"; ਰੱਖ b = "ਪੰਜਾਬ"; ਜੇ a > b { ਜੇ b < a { ਵਾਪਸ 42; } } ਵਾਪਸ 1;',
        "long": M % ('ਲਿਖੋ("' + "a" * 5000 + '"); ਵਾਪਸ ਲੰਬਾਈ("' + "a" * 5000 + '") - 4958;'),
        "uescape": M % r'ਲਿਖੋ("\u{41}"); ਵਾਪਸ 42;',
        "surrogate": M % r'ਲਿਖੋ("\u{D800}"); ਵਾਪਸ 42;',
        "too-big": M % r'ਲਿਖੋ("\u{110000}"); ਵਾਪਸ 42;',
        "badescape": M % r'ਲਿਖੋ("\q"); ਵਾਪਸ 42;',
        "hexescape": M % r'ਲਿਖੋ("\x41"); ਵਾਪਸ 42;',
        "nul-escape": M % r'ਲਿਖੋ("a\0b"); ਵਾਪਸ 42;',
        "control-literal": M % 'ਲਿਖੋ("a\tb"); ਵਾਪਸ 42;',
        "nul-literal": M % 'ਲਿਖੋ("a\x00b"); ਵਾਪਸ 42;',
        "concat": M % 'ਲਿਖੋ("ਪੰ" + "ਜਾਬੀ"); ਵਾਪਸ 42;',
        "char-literal.nirmal": M % "ਰੱਖ c: ਅੱਖਰ = 'ਪ'; ਵਾਪਸ 42;",
    }
    string_reject = {"uescape", "surrogate", "too-big",
                     "badescape", "hexescape", "nul-escape",
                     "control-literal", "nul-literal", "concat"}
    for name, src_text in string_cases.items():
        src = work / f"string-{name}.nirmal"
        src.write_text(src_text, encoding="utf-8")
        cases.append((f"string/{name}", src, False, None))
        s_bin = work / f"string-{name}-stage0"
        s_ok = build_stage0(stage0, src, s_bin)
        e_ok = build_emitter(emitter, src, work)
        e_bin = work / f"string-{name}-emitter"
        if e_ok:
            e_bin.write_bytes((work / "emit-bin").read_bytes())
            e_bin.chmod(0o755)
        if s_ok and e_ok:
            s_rc, s_out = run([str(s_bin)], timeout=10)
            e_rc, e_out = run([str(e_bin)], timeout=10)
            if s_rc == e_rc and s_out == e_out:
                match += 1
            else:
                mismatches.append(
                    f"string/{name}: stage0 rc={s_rc} "
                    f"out={s_out[:60]!r} emitter rc={e_rc} "
                    f"out={e_out[:60]!r}")
        elif s_ok:
            stage0_only += 1
            mismatches.append(
                f"string/{name}: stage0 build ok, emitter reject")
        elif e_ok:
            emitter_only += 1
            mismatches.append(
                f"string/{name}: emitter build ok, stage0 reject")
        else:
            both_reject += 1
            if name not in string_reject:
                mismatches.append(f"string/{name}: dono build fail")

    # E99 synthetic integer width edge: min/max literal
    # har width, hex/binary, shift boundary, division sign,
    # signed/unsigned compare, checked conversion widen/
    # narrow (overflow trap), runtime overflow trap har
    # width, literal out-of-range dono-reject.
    int_cases = {
        "minmax": M % ("ਰੱਖ a: ਪੂਰਨ੮ = -128; ਜੇ a + 127 != -1 { ਵਾਪਸ 1; } "
                       "ਰੱਖ b: ਪੂਰਨ੧੬ = -32768; ਜੇ b + 32767 != -1 { ਵਾਪਸ 2; } "
                       "ਰੱਖ c: ਪੂਰਨ੩੨ = -2147483648; ਜੇ c + 2147483647 != -1 { ਵਾਪਸ 3; } "
                       "ਰੱਖ d: ਪੂਰਨ੬੪ = -9223372036854775808; "
                       "ਜੇ d + 9223372036854775807 != -1 { ਵਾਪਸ 4; } "
                       "ਰੱਖ e: ਕੁਦਰਤੀ੮ = 255; ਜੇ e - 255 != 0 { ਵਾਪਸ 5; } "
                       "ਰੱਖ f: ਕੁਦਰਤੀ੧੬ = 65535; ਜੇ f - 65535 != 0 { ਵਾਪਸ 6; } "
                       "ਰੱਖ g: ਕੁਦਰਤੀ੩੨ = 4294967295; ਜੇ g - 4294967295 != 0 { ਵਾਪਸ 7; } "
                       "ਰੱਖ h: ਕੁਦਰਤੀ੬੪ = 18446744073709551615; "
                       "ਜੇ h % 10 != 5 { ਵਾਪਸ 8; } "
                       "ਰੱਖ i: ਕੁਦਰਤੀਆਕਾਰ = 18446744073709551615; "
                       "ਜੇ i % 10 != 5 { ਵਾਪਸ 9; } "
                       "ਰੱਖ j: ਪੂਰਨਆਕਾਰ = -9223372036854775808; "
                       "ਜੇ j + 9223372036854775807 != -1 { ਵਾਪਸ 10; } ਵਾਪਸ 42;"),
        "hex-binary": M % ("ਜੇ 0x2A != 42 { ਵਾਪਸ 1; } "
                           "ਜੇ 0b101010 != 42 { ਵਾਪਸ 2; } "
                           "ਰੱਖ a: ਕੁਦਰਤੀ੮ = 0xFF; ਜੇ a != 255 { ਵਾਪਸ 3; } "
                           "ਰੱਖ b: ਪੂਰਨ੬੪ = 0x7FFFFFFFFFFFFFFF; "
                           "ਜੇ b != 9223372036854775807 { ਵਾਪਸ 4; } ਵਾਪਸ 42;"),
        "shift-boundary": M % ("ਰੱਖ a: ਪੂਰਨ੮ = 1; ਜੇ a << 7 != -128 { ਵਾਪਸ 1; } "
                               "ਰੱਖ b: ਕੁਦਰਤੀ੮ = 128; ਜੇ b >> 7 != 1 { ਵਾਪਸ 2; } "
                               "ਰੱਖ c: ਪੂਰਨ੮ = -128; ਜੇ c >> 7 != -1 { ਵਾਪਸ 3; } "
                               "ਜੇ 1 << 30 != 1073741824 { ਵਾਪਸ 4; } "
                               "ਰੱਖ d: ਪੂਰਨ੬੪ = 1; ਜੇ d << 62 != 4611686018427387904 { ਵਾਪਸ 5; } "
                               "ਰੱਖ e: ਕੁਦਰਤੀ੬੪ = 1; ਜੇ e << 63 == 0 { ਵਾਪਸ 6; } ਵਾਪਸ 42;"),
        "div-sign": M % ("ਜੇ -7 / 2 != -3 { ਵਾਪਸ 1; } ਜੇ -7 % 2 != -1 { ਵਾਪਸ 2; } "
                         "ਜੇ 7 / -2 != -3 { ਵਾਪਸ 3; } ਜੇ 7 % -2 != 1 { ਵਾਪਸ 4; } "
                         "ਰੱਖ a: ਕੁਦਰਤੀ੩੨ = 4294967295; ਜੇ a / 2 != 2147483647 { ਵਾਪਸ 5; } "
                         "ਜੇ a % 2 != 1 { ਵਾਪਸ 6; } ਵਾਪਸ 42;"),
        "compare-sign": M % ("ਰੱਖ a: ਕੁਦਰਤੀ੮ = 255; ਰੱਖ b: ਕੁਦਰਤੀ੮ = 1; "
                             "ਜੇ !(a > b) { ਵਾਪਸ 1; } "
                             "ਰੱਖ c: ਪੂਰਨ੮ = -1; ਰੱਖ d: ਪੂਰਨ੮ = 1; "
                             "ਜੇ !(c < d) { ਵਾਪਸ 2; } "
                             "ਰੱਖ e: ਕੁਦਰਤੀ੬੪ = 18446744073709551615; "
                             "ਰੱਖ f: ਕੁਦਰਤੀ੬੪ = 9223372036854775807; "
                             "ਜੇ !(e > f) { ਵਾਪਸ 3; } "
                             "ਰੱਖ g: ਪੂਰਨ੬੪ = -9223372036854775808; "
                             "ਜੇ !(g < 0) { ਵਾਪਸ 4; } ਵਾਪਸ 42;"),
        "convert-widen": M % ("ਰੱਖ a: ਪੂਰਨ੮ = -42; ਰੱਖ b: ਪੂਰਨ੬੪ = ਜਾਂਚਬਦਲੀ(a); "
                              "ਜੇ b != -42 { ਵਾਪਸ 1; } "
                              "ਰੱਖ c: ਕੁਦਰਤੀ੮ = 255; ਰੱਖ d: ਪੂਰਨ੩੨ = ਜਾਂਚਬਦਲੀ(c); "
                              "ਜੇ d != 255 { ਵਾਪਸ 2; } "
                              "ਰੱਖ e: ਪੂਰਨ੩੨ = 42; ਰੱਖ f: ਕੁਦਰਤੀ੬੪ = ਜਾਂਚਬਦਲੀ(e); "
                              "ਜੇ f != 42 { ਵਾਪਸ 3; } ਵਾਪਸ 42;"),
        "convert-narrow-ok": M % ("ਰੱਖ a: ਪੂਰਨ੬੪ = 127; ਰੱਖ b: ਪੂਰਨ੮ = ਜਾਂਚਬਦਲੀ(a); "
                                  "ਜੇ b != 127 { ਵਾਪਸ 1; } "
                                  "ਰੱਖ c: ਪੂਰਨ੬੪ = -128; ਰੱਖ d: ਪੂਰਨ੮ = ਜਾਂਚਬਦਲੀ(c); "
                                  "ਜੇ d != -128 { ਵਾਪਸ 2; } ਵਾਪਸ 42;"),
        "convert-narrow-trap": M % ("ਰੱਖ a: ਪੂਰਨ੬੪ = 1000; "
                                    "ਰੱਖ b: ਪੂਰਨ੮ = ਜਾਂਚਬਦਲੀ(a); ਵਾਪਸ 42;"),
        "convert-sign-trap": M % ("ਰੱਖ a: ਕੁਦਰਤੀ੬੪ = 18446744073709551615; "
                                  "ਰੱਖ b: ਪੂਰਨ੬੪ = ਜਾਂਚਬਦਲੀ(a); ਵਾਪਸ 42;"),
        "convert-neg-unsigned-trap": M % ("ਰੱਖ a: ਪੂਰਨ੩੨ = -1; "
                                          "ਰੱਖ b: ਕੁਦਰਤੀ੩੨ = ਜਾਂਚਬਦਲੀ(a); ਵਾਪਸ 42;"),
        "overflow-i8": M % ("ਰੱਖ a: ਪੂਰਨ੮ = 127; ਰੱਖ n: ਪੂਰਨ੮ = ਜਾਂਚਬਦਲੀ(ਦਲੀਲਗਿਣਤੀ()); ਰੱਖ b = a + n; ਵਾਪਸ 42;"),
        "overflow-u8": M % ("ਰੱਖ a: ਕੁਦਰਤੀ੮ = 255; ਰੱਖ n: ਕੁਦਰਤੀ੮ = ਜਾਂਚਬਦਲੀ(ਦਲੀਲਗਿਣਤੀ()); ਰੱਖ b = a + n; ਵਾਪਸ 42;"),
        "overflow-i64": M % ("ਰੱਖ a: ਪੂਰਨ੬੪ = 9223372036854775807; "
                             "ਰੱਖ n: ਪੂਰਨ੬੪ = ਜਾਂਚਬਦਲੀ(ਦਲੀਲਗਿਣਤੀ()); ਰੱਖ b = a + n; ਵਾਪਸ 42;"),
        "overflow-u64": M % ("ਰੱਖ a: ਕੁਦਰਤੀ੬੪ = 18446744073709551615; "
                             "ਰੱਖ n: ਕੁਦਰਤੀ੬੪ = ਜਾਂਚਬਦਲੀ(ਦਲੀਲਗਿਣਤੀ()); ਰੱਖ b = a + n; ਵਾਪਸ 42;"),
        "underflow-u8": M % ("ਰੱਖ a: ਕੁਦਰਤੀ੮ = 0; ਰੱਖ n: ਕੁਦਰਤੀ੮ = ਜਾਂਚਬਦਲੀ(ਦਲੀਲਗਿਣਤੀ()); ਰੱਖ b = a - n; ਵਾਪਸ 42;"),
        "mul-overflow-i16": M % ("ਰੱਖ a: ਪੂਰਨ੧੬ = 30000; ਰੱਖ b = a * 2; ਵਾਪਸ 42;"),
        "minmax-minmax": M % ("ਰੱਖ a: ਪੂਰਨ੮ = -128; ਜੇ ਘੱਟੋਘੱਟ(a, 0) != -128 { ਵਾਪਸ 1; } "
                              "ਰੱਖ b: ਕੁਦਰਤੀ੮ = 255; ਜੇ ਵੱਧੋਵੱਧ(b, 0) != 255 { ਵਾਪਸ 2; } "
                              "ਵਾਪਸ 42;"),
        "literal-i8-over": M % "ਰੱਖ a: ਪੂਰਨ੮ = 128; ਵਾਪਸ 42;",
        "literal-u8-neg": M % "ਰੱਖ a: ਕੁਦਰਤੀ੮ = -1; ਵਾਪਸ 42;",
        "literal-i32-over": M % "ਰੱਖ a: ਪੂਰਨ੩੨ = 2147483648; ਵਾਪਸ 42;",
        "literal-u64-over": M % "ਰੱਖ a: ਕੁਦਰਤੀ੬੪ = 18446744073709551616; ਵਾਪਸ 42;",
        "literal-hex-over": M % "ਰੱਖ a: ਕੁਦਰਤੀ੮ = 0x100; ਵਾਪਸ 42;",
        "hex-invalid": M % "ਵਾਪਸ 0xG;",
        "binary-invalid": M % "ਵਾਪਸ 0b2;",
        "hex-empty": M % "ਵਾਪਸ 0x;",
        "hex-upper-prefix": M % "ਵਾਪਸ 0X2A;",
        "mixed-width-add": M % ("ਰੱਖ a: ਪੂਰਨ੮ = 1; ਰੱਖ b: ਪੂਰਨ੬੪ = 41; "
                                "ਜੇ a + b != 42 { ਵਾਪਸ 1; } ਵਾਪਸ 42;"),
    }
    int_reject = {"literal-i8-over", "literal-u8-neg",
                  "literal-i32-over", "literal-u64-over",
                  "literal-hex-over", "mixed-width-add",
                  "hex-invalid", "binary-invalid", "hex-empty",
                  "hex-upper-prefix"}
    for name, src_text in int_cases.items():
        src = work / f"int-{name}.nirmal"
        src.write_text(src_text, encoding="utf-8")
        cases.append((f"int/{name}", src, False, None))
        s_bin = work / f"int-{name}-stage0"
        s_ok = build_stage0(stage0, src, s_bin)
        e_ok = build_emitter(emitter, src, work)
        e_bin = work / f"int-{name}-emitter"
        if e_ok:
            e_bin.write_bytes((work / "emit-bin").read_bytes())
            e_bin.chmod(0o755)
        if s_ok and e_ok:
            s_rc, s_out = run([str(s_bin)], timeout=10)
            e_rc, e_out = run([str(e_bin)], timeout=10)
            if s_rc == e_rc and s_out == e_out:
                match += 1
            else:
                mismatches.append(
                    f"int/{name}: stage0 rc={s_rc} "
                    f"out={s_out[:60]!r} emitter rc={e_rc} "
                    f"out={e_out[:60]!r}")
        elif s_ok:
            stage0_only += 1
            mismatches.append(
                f"int/{name}: stage0 build ok, emitter reject")
        elif e_ok:
            emitter_only += 1
            mismatches.append(
                f"int/{name}: emitter build ok, stage0 reject")
        else:
            both_reject += 1
            if name not in int_reject:
                mismatches.append(f"int/{name}: dono build fail")

    # E100 synthetic struct/enum/match edge: field order,
    # copy/mutation, param/return, generic struct/enum,
    # field/payload scalar types, nested match; nested/
    # empty struct, mixed/struct payload, enum-in-struct,
    # wildcard/guard, struct/enum compare, missing/unknown/
    # dup field, nonexhaustive/dup arm, unknown variant,
    # payload type/arity, immutable field, text/ptr field,
    # recursive struct, nested same-var binding dono-reject.
    S = "ਬਣਤਰ ਬਿੰਦੂ { x: ਪੂਰਨ੩੨, y: ਪੂਰਨ੩੨ }\n"
    E = "ਚੋਣ ਨਤੀਜਾ { ਸਫਲ(ਪੂਰਨ੩੨), ਅਸਫਲ(ਪੂਰਨ੩੨), ਕੁਝਨਹੀਂ }\n"
    se_cases = {
        "field-order": S + M % "ਰੱਖ p = ਬਿੰਦੂ { y: 2, x: 40 }; ਵਾਪਸ p.x + p.y;",
        "copy-mutation": S + M % ("ਬਦਲ p = ਬਿੰਦੂ { x: 40, y: 2 }; ਬਦਲ q = p; "
                                  "q.x = 1; ਵਾਪਸ p.x + p.y;"),
        "param-return": S + "ਕੰਮ ਵਧਾਓ(p: ਬਿੰਦੂ) -> ਬਿੰਦੂ { ਵਾਪਸ ਬਿੰਦੂ { x: p.x + 2, y: p.y }; }\n"
                        + M % "ਰੱਖ p = ਵਧਾਓ(ਬਿੰਦੂ { x: 40, y: 0 }); ਵਾਪਸ p.x;",
        "enum-copy": E + M % ("ਬਦਲ a = ਨਤੀਜਾ::ਸਫਲ(40); ਬਦਲ b = a; "
                              "b = ਨਤੀਜਾ::ਸਫਲ(2); ਮਿਲਾਨ a { ਸਫਲ(x) => { ਵਾਪਸ x + 2; } "
                              "ਅਸਫਲ(e) => { ਵਾਪਸ e; } ਕੁਝਨਹੀਂ => { ਵਾਪਸ 0; } }"),
        "generic-struct": "ਬਣਤਰ ਡੱਬਾ<T> { v: T }\n"
                          + M % "ਰੱਖ d = ਡੱਬਾ<ਪੂਰਨ੩੨> { v: 42 }; ਵਾਪਸ d.v;",
        "generic-enum": "ਚੋਣ ਚੋਣਵਾਂ2<T> { ਕੁਝ(T), ਕੁਝਨਹੀਂ }\n"
                        + M % ("ਮਿਲਾਨ ਚੋਣਵਾਂ2<ਪੂਰਨ੩੨>::ਕੁਝ(42) { ਕੁਝ(x) => { ਵਾਪਸ x; } "
                               "ਕੁਝਨਹੀਂ => { ਵਾਪਸ 0; } }"),
        "field-i64": "ਬਣਤਰ ਬ { a: ਪੂਰਨ੬੪, b: ਪੂਰਨ੩੨ }\n"
                     + M % "ਰੱਖ p = ਬ { a: 40, b: 2 }; ਵਾਪਸ ਜਾਂਚਬਦਲੀ(p.a) + p.b;",
        "field-float": "ਬਣਤਰ ਬ { a: ਦਸ਼ਮਲਵ੬੪, b: ਪੂਰਨ੩੨ }\n"
                       + M % "ਰੱਖ p = ਬ { a: 1.5, b: 42 }; ਜੇ p.a > 1.0 { ਵਾਪਸ p.b; } ਵਾਪਸ 1;",
        "field-bool": "ਬਣਤਰ ਬ { a: ਤਰਕ, b: ਪੂਰਨ੩੨ }\n"
                      + M % "ਰੱਖ p = ਬ { a: ਸੱਚ, b: 42 }; ਜੇ p.a { ਵਾਪਸ p.b; } ਵਾਪਸ 1;",
        "payload-i64": "ਚੋਣ ਬ { ਕ(ਪੂਰਨ੬੪), ਖ }\n"
                       + M % "ਮਿਲਾਨ ਬ::ਕ(42) { ਕ(x) => { ਵਾਪਸ ਜਾਂਚਬਦਲੀ(x); } ਖ => { ਵਾਪਸ 0; } }",
        "payload-float": "ਚੋਣ ਬ { ਕ(ਦਸ਼ਮਲਵ੬੪), ਖ }\n"
                         + M % ("ਮਿਲਾਨ ਬ::ਕ(1.5) { ਕ(x) => { ਜੇ x > 1.0 { ਵਾਪਸ 42; } ਵਾਪਸ 1; } "
                                "ਖ => { ਵਾਪਸ 0; } }"),
        "payload-bool": "ਚੋਣ ਬ { ਕ(ਤਰਕ), ਖ }\n"
                        + M % "ਮਿਲਾਨ ਬ::ਕ(ਸੱਚ) { ਕ(x) => { ਜੇ x { ਵਾਪਸ 42; } ਵਾਪਸ 1; } ਖ => { ਵਾਪਸ 0; } }",
        "match-nested": E + M % ("ਮਿਲਾਨ ਨਤੀਜਾ::ਸਫਲ(40) { ਸਫਲ(x) => { "
                                 "ਮਿਲਾਨ ਨਤੀਜਾ::ਸਫਲ(2) { ਸਫਲ(y) => { ਵਾਪਸ x + y; } "
                                 "ਅਸਫਲ(e) => { ਵਾਪਸ e; } ਕੁਝਨਹੀਂ => { ਵਾਪਸ 0; } } } "
                                 "ਅਸਫਲ(e) => { ਵਾਪਸ e; } ਕੁਝਨਹੀਂ => { ਵਾਪਸ 0; } }"),
        "match-nested-assign": E + M % ("ਬਦਲ ਕੁੱਲ = 0; ਮਿਲਾਨ ਨਤੀਜਾ::ਸਫਲ(40) { "
                                        "ਸਫਲ(x) => { ਮਿਲਾਨ ਨਤੀਜਾ::ਸਫਲ(2) { "
                                        "ਸਫਲ(y) => { ਕੁੱਲ = x + y; } ਅਸਫਲ(e) => { ਕੁੱਲ = e; } "
                                        "ਕੁਝਨਹੀਂ => { ਕੁੱਲ = 0; } } } ਅਸਫਲ(e) => { ਕੁੱਲ = e; } "
                                        "ਕੁਝਨਹੀਂ => { ਕੁੱਲ = 0; } } ਵਾਪਸ ਕੁੱਲ;"),
        "unit-enum": "ਚੋਣ ਸੂਚੀ { ਸਿਰ(ਪੂਰਨ੩੨), ਅੰਤ }\n"
                     + M % "ਮਿਲਾਨ ਸੂਚੀ::ਸਿਰ(42) { ਸਿਰ(x) => { ਵਾਪਸ x; } ਅੰਤ => { ਵਾਪਸ 0; } }",
        "nested-struct": "ਬਣਤਰ ਅੰਦਰ { v: ਪੂਰਨ੩੨ }\nਬਣਤਰ ਬਾਹਰ { a: ਅੰਦਰ, b: ਪੂਰਨ੩੨ }\n"
                         + M % "ਰੱਖ o = ਬਾਹਰ { a: ਅੰਦਰ { v: 40 }, b: 2 }; ਵਾਪਸ o.a.v + o.b;",
        "empty-struct": "ਬਣਤਰ ਖਾਲੀ { }\n" + M % "ਰੱਖ e = ਖਾਲੀ { }; ਵਾਪਸ 42;",
        "mixed-payload": "ਚੋਣ ਮਿਸ਼ਰਤ { ਸੰਖਿਆ(ਪੂਰਨ੩੨), ਲਿਖਤਵਾਲਾ(ਲਿਖਤ), ਖਾਲੀ }\n"
                         + M % "ਵਾਪਸ 42;",
        "struct-payload": S + "ਚੋਣ ਡੱਬਾ { ਬਿੰਦੂਵਾਲਾ(ਬਿੰਦੂ), ਖਾਲੀ }\n" + M % "ਵਾਪਸ 42;",
        "enum-in-struct": E + "ਬਣਤਰ ਧਾਰਕ { r: ਨਤੀਜਾ, n: ਪੂਰਨ੩੨ }\n" + M % "ਵਾਪਸ 42;",
        "match-wildcard": E + M % ("ਮਿਲਾਨ ਨਤੀਜਾ::ਅਸਫਲ(7) { ਸਫਲ(x) => { ਵਾਪਸ x; } "
                                   "_ => { ਵਾਪਸ 42; } }"),
        "match-guard": E + M % ("ਮਿਲਾਨ ਨਤੀਜਾ::ਸਫਲ(40) { ਸਫਲ(x) ਜੇ x > 100 => { ਵਾਪਸ 1; } "
                                "ਸਫਲ(x) => { ਵਾਪਸ x + 2; } ਅਸਫਲ(e) => { ਵਾਪਸ e; } "
                                "ਕੁਝਨਹੀਂ => { ਵਾਪਸ 0; } }"),
        "struct-compare": S + M % ("ਰੱਖ p = ਬਿੰਦੂ { x: 40, y: 2 }; "
                                   "ਰੱਖ q = ਬਿੰਦੂ { x: 40, y: 2 }; "
                                   "ਜੇ p == q { ਵਾਪਸ 42; } ਵਾਪਸ 1;"),
        "enum-compare": E + M % ("ਜੇ ਨਤੀਜਾ::ਸਫਲ(42) != ਨਤੀਜਾ::ਕੁਝਨਹੀਂ "
                                 "{ ਵਾਪਸ 42; } ਵਾਪਸ 1;"),
        "missing-field": S + M % "ਰੱਖ p = ਬਿੰਦੂ { x: 40 }; ਵਾਪਸ p.x;",
        "unknown-field": S + M % "ਰੱਖ p = ਬਿੰਦੂ { x: 40, y: 2 }; ਵਾਪਸ p.z;",
        "dup-field": S + M % "ਰੱਖ p = ਬਿੰਦੂ { x: 40, x: 2, y: 0 }; ਵਾਪਸ p.x;",
        "field-type": S + M % 'ਰੱਖ p = ਬਿੰਦੂ { x: "a", y: 2 }; ਵਾਪਸ p.y;',
        "nonexhaustive": E + M % "ਮਿਲਾਨ ਨਤੀਜਾ::ਸਫਲ(42) { ਸਫਲ(x) => { ਵਾਪਸ x; } }",
        "dup-arm": E + M % ("ਮਿਲਾਨ ਨਤੀਜਾ::ਸਫਲ(42) { ਸਫਲ(x) => { ਵਾਪਸ x; } "
                            "ਸਫਲ(y) => { ਵਾਪਸ y; } ਅਸਫਲ(e) => { ਵਾਪਸ e; } "
                            "ਕੁਝਨਹੀਂ => { ਵਾਪਸ 0; } }"),
        "unknown-variant": E + M % "ਰੱਖ r = ਨਤੀਜਾ::ਅਣਜਾਣ(42); ਵਾਪਸ 42;",
        "payload-type": E + M % 'ਰੱਖ r = ਨਤੀਜਾ::ਸਫਲ("a"); ਵਾਪਸ 42;',
        "payload-arity": E + M % "ਰੱਖ r = ਨਤੀਜਾ::ਸਫਲ(1, 2); ਵਾਪਸ 42;",
        "unit-payload": E + M % "ਰੱਖ r = ਨਤੀਜਾ::ਕੁਝਨਹੀਂ(42); ਵਾਪਸ 42;",
        "immutable-field": S + M % "ਰੱਖ p = ਬਿੰਦੂ { x: 40, y: 2 }; p.x = 1; ਵਾਪਸ p.x;",
        "field-text": "ਬਣਤਰ ਬ { a: ਲਿਖਤ, b: ਪੂਰਨ੩੨ }\n"
                      + M % 'ਰੱਖ p = ਬ { a: "x", b: 42 }; ਵਾਪਸ p.b;',
        "field-ptr": "ਬਣਤਰ ਬ { p: *ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨ }\n" + M % "ਵਾਪਸ 42;",
        "recursive-struct": "ਬਣਤਰ ਗੰਢ { ਅਗਲਾ: ਗੰਢ, v: ਪੂਰਨ੩੨ }\n" + M % "ਵਾਪਸ 42;",
        "match-same-var": E + M % ("ਮਿਲਾਨ ਨਤੀਜਾ::ਸਫਲ(40) { ਸਫਲ(x) => { "
                                   "ਮਿਲਾਨ ਨਤੀਜਾ::ਸਫਲ(2) { ਸਫਲ(x) => { ਵਾਪਸ x + 40; } "
                                   "ਅਸਫਲ(e) => { ਵਾਪਸ e; } ਕੁਝਨਹੀਂ => { ਵਾਪਸ 0; } } } "
                                   "ਅਸਫਲ(e) => { ਵਾਪਸ e; } ਕੁਝਨਹੀਂ => { ਵਾਪਸ 0; } }"),
    }
    se_reject = {"nested-struct", "empty-struct", "mixed-payload",
                 "struct-payload", "enum-in-struct", "match-wildcard",
                 "match-guard", "struct-compare", "enum-compare",
                 "missing-field", "unknown-field", "dup-field",
                 "field-type", "nonexhaustive", "dup-arm",
                 "unknown-variant", "payload-type", "payload-arity",
                 "unit-payload", "immutable-field", "field-text",
                 "field-ptr", "recursive-struct", "match-same-var"}
    for name, src_text in se_cases.items():
        src = work / f"se-{name}.nirmal"
        src.write_text(src_text, encoding="utf-8")
        cases.append((f"struct-enum/{name}", src, False, None))
        s_bin = work / f"se-{name}-stage0"
        s_ok = build_stage0(stage0, src, s_bin)
        e_ok = build_emitter(emitter, src, work)
        e_bin = work / f"se-{name}-emitter"
        if e_ok:
            e_bin.write_bytes((work / "emit-bin").read_bytes())
            e_bin.chmod(0o755)
        if s_ok and e_ok:
            s_rc, s_out = run([str(s_bin)], timeout=10)
            e_rc, e_out = run([str(e_bin)], timeout=10)
            if s_rc == e_rc and s_out == e_out:
                match += 1
            else:
                mismatches.append(
                    f"struct-enum/{name}: stage0 rc={s_rc} "
                    f"out={s_out[:60]!r} emitter rc={e_rc} "
                    f"out={e_out[:60]!r}")
        elif s_ok:
            stage0_only += 1
            mismatches.append(
                f"struct-enum/{name}: stage0 build ok, emitter reject")
        elif e_ok:
            emitter_only += 1
            mismatches.append(
                f"struct-enum/{name}: emitter build ok, stage0 reject")
        else:
            both_reject += 1
            if name not in se_reject:
                mismatches.append(f"struct-enum/{name}: dono build fail")

    known = [m for m in mismatches
             if m.split("[")[0].split(":")[0].split("/")[-1]
             in KNOWN_GAPS]
    real = [m for m in mismatches if m not in known]
    print(f"cases={len(cases)} skipped_entry_rows=0")
    print(f"match={match} both_reject={both_reject} "
          f"stage0_only={stage0_only} emitter_only={emitter_only} "
          f"known_gap={len(known)} mismatch={len(real)}")
    for m in known:
        print("KNOWN-GAP", m, "|",
              KNOWN_GAPS[m.split("[")[0].split(":")[0]
                         .split("/")[-1]])
    for m in real:
        print("MISMATCH", m)
    return 1 if real else 0


if __name__ == "__main__":
    sys.exit(main())
