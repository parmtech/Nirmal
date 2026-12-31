#!/usr/bin/env python3
# SPDX-License-Identifier: Apache-2.0
"""Differential: diagnostic.nirmal vs compiler/src/diagnostic.rs.

Builds a Rust reference from diagnostic.rs itself (only the
inner doc-comment markers are stripped so it can be included;
code is verbatim) and a Nirmal driver from the same case
table, runs both, and requires byte-identical output.
Usage: diagnostic_differential.py KIT_DIR
Env: RUSTC overrides the rustc binary (needs >= 1.82 for
Option::is_none_or in the reference source).
"""
import glob
import os
import subprocess
import sys
import tempfile

NL = chr(10)
BS = chr(92)
REPO = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))

ERRORS = [
    "unsupported character", "mixed identifier", "mixed digits",
    "unterminated text", "value out of range", "integer too large",
    "invalid base-2 digit", "invalid char escape", "empty char literal",
    "expected a digit", "invalid literal", "entry must have signature",
    "unknown entry", "never guessed", "from context",
    "prohibited in safe code", "unsynchronized storage", "never null",
    "unsupported atomic", "volatile access", "declaration limit",
    "height limit", "limit exceeded", "borrow of moved value",
    "returning a reference", "raw pointer deref", "outside unsafe",
    "non-exhaustive match", "has no variant", "no field", "payload",
    "module not found", "missing import", "immutable binding",
    "missing return", "unreachable code", "loop only",
    "unknown local", "unknown function", "unknown storage",
    "requires an index", "duplicate name", "shadowed", "conflicts",
    "argument count", "unknown thing", "type does not match",
    "signature mismatch", "expected semicolon", "something else",
    "unknown local at byte 67", "expected x at byte 0",
    "weird at byte ", "weird at byte 12x", "at byte 7 at byte 9",
    "at byte 9999999999", "at byte  42  ",
    "at byte 99999999999999999999",
]

SRC = "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {" + NL + "    ਰੱਖ x = ਅਣਜਾਣ;" + NL + "    ਵਾਪਸ x;" + NL + "}" + NL
SRC_TAB = chr(9) + "ਰੱਖ ਨਤੀਜਾ = 1;" + chr(13) + NL + "ਵਾਪਸ ਨਤੀਜਾ;" + NL
FORMATS = [
    ("test.nirmal", SRC, "unknown local 'ਅਣਜਾਣ' at byte 67"),
    ("test.nirmal", SRC, "unknown local 'ਅਣਜਾਣ'"),
    ("test.nirmal", "", "unknown local at byte 67"),
    ("test.nirmal", SRC, "something else at byte 10"),
    ("test.nirmal", SRC, "something else"),
    ("a/b.nirmal", SRC_TAB, "unknown local at byte 11"),
    ("test.nirmal", SRC, "unknown local at byte 99999"),
    ("test.nirmal", SRC, "unknown local at byte 68"),
    ("test.nirmal", "ਰੱਖ x = 1 + ;" + NL, "expected expression at byte 19"),
]
WARNINGS = [
    ("test.nirmal", SRC, "W001", 67, "unused local 'x'", "hint text"),
    ("test.nirmal", SRC_TAB, "W002", 11, "self-comparison", "ਸੁਝਾਅ"),
]
CLOSEST = [
    ("ਜੋੜੋ", ["ਜੋੜ", "ਘਟਾਓ", "ਮੋਡੀਊਲ::ਜੋੜ"]),
    ("abc", ["abd", "abb", "xyz", "abc"]),
    ("abc", ["xyz", "qqq"]),
    ("ਨਤੀਜਾ", ["ਨਤੀਜੇ", "ਨਤੀਜਾ", "ਮੁੱਲ"]),
    ("abcdef", ["abcdeg", "abcde", "abcdefg", "xyzdef"]),
    ("x", ["y", "xx", "x"]),
    ("ਜੋੜੋ", []),
]
LOCATES = [(SRC, 0), (SRC, 67), (SRC, 68), (SRC, 99999), (SRC_TAB, 11), (SRC_TAB, 1)]


def esc(s):
    return (s.replace(BS, BS + BS).replace('"', BS + '"')
             .replace(NL, BS + "n").replace(chr(9), BS + "t")
             .replace(chr(13), BS + "r"))


def rust_driver():
    lines = ['mod diag { include!("diag_ref.rs"); }', "use diag::*;",
             "use std::path::Path;", "fn main() {"]
    n = 0
    for e in ERRORS:
        n += 1
        lines.append('println!("===CASE %d===");' % n)
        lines.append('let e = "%s";' % esc(e))
        lines.append('match punjabi_diagnostic(e) { Some((c, h)) => '
                     'println!("{}|{}", c, h), None => println!("|") }')
        lines.append('println!("{:?}", byte_position(e));')
    for f, s, m in FORMATS:
        n += 1
        lines.append('println!("===CASE %d===");' % n)
        lines.append('print!("{}", Diagnostic::from_error("%s")'
                     '.format(Path::new("%s"), "%s"));'
                     % (esc(m), esc(f), esc(s)))
    for f, s, c, b, m, h in WARNINGS:
        n += 1
        lines.append('println!("===CASE %d===");' % n)
        lines.append('print!("{}", format_warning(Path::new("%s"), "%s", '
                     '"%s", %d, "%s", "%s"));'
                     % (esc(f), esc(s), esc(c), b, esc(m), esc(h)))
    for name, cands in CLOSEST:
        n += 1
        arr = ", ".join('"%s"' % esc(c) for c in cands)
        lines.append('println!("===CASE %d===");' % n)
        lines.append('println!("{}", closest_name("%s", [%s].iter()'
                     '.copied()).unwrap_or(""));' % (esc(name), arr))
        lines.append('println!("{}", did_you_mean("%s", [%s].iter()'
                     '.copied()));' % (esc(name), arr))
    for s, b in LOCATES:
        n += 1
        lines.append('println!("===CASE %d===");' % n)
        lines.append('let (l, c, _) = locate("%s", %d); println!("{}:{}", l, c);'
                     % (esc(s), b))
    lines.append('println!("===END===");')
    lines.append("}")
    return NL.join(lines) + NL, n


def nirmal_driver():
    lines = ["ਮੋਡੀਊਲ ਪਰਖ;", "ਵਰਤ ਨਿਦਾਨ;",
             "ਕੰਮ ਛਾਪਅੰਕ(v: ਪੂਰਨ੩੨) {",
             "    ਜੇ v < 0 { ਲਿਖੋ(\"-\"); ਛਾਪਅੰਕ(0 - v); ਵਾਪਸ; }",
             "    ਜੇ v >= 10 { ਛਾਪਅੰਕ(v / 10); }",
             "    ਲਿਖੋ(ਟੁਕੜਾ(\"0123456789\", v % 10, 1));",
             "}",
             "ਕੰਮ ਛਾਪਵੱਡਾਅੰਕ(v: ਪੂਰਨ੬੪) {",
             "    ਜੇ v >= 10 { ਛਾਪਵੱਡਾਅੰਕ(v / 10); }",
             "    ਬਦਲ r: ਪੂਰਨ੬੪ = v % 10;",
             "    ਬਦਲ d: ਪੂਰਨ੩੨ = ਜਾਂਚਬਦਲੀ(r);",
             "    ਲਿਖੋ(ਟੁਕੜਾ(\"0123456789\", d, 1));",
             "}",
             "ਜਨਤਕ ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {"]
    n = 0
    for e in ERRORS:
        n += 1
        lines.append('    ਲਿਖੋ("===CASE %d===%s");' % (n, BS + "n"))
        lines.append('    ਲਿਖੋ(ਨਿਦਾਨ::ਗ਼ਲਤੀਕੋਡ("%s"));' % esc(e))
        lines.append('    ਲਿਖੋ("|");')
        lines.append('    ਲਿਖੋ(ਨਿਦਾਨ::ਗ਼ਲਤੀਸੁਝਾਅ("%s"));' % esc(e))
        lines.append('    ਲਿਖੋ("%s");' % (BS + "n"))
        lines.append('    ਰੱਖ bp%d = ਨਿਦਾਨ::ਬਾਈਟਥਾਂ("%s");' % (n, esc(e)))
        lines.append('    ਜੇ bp%d < 0 { ਲਿਖੋ("None%s"); } ਨਹੀਂਤਾਂ {'
                     ' ਲਿਖੋ("Some("); ਛਾਪਵੱਡਾਅੰਕ(bp%d); ਲਿਖੋ(")%s"); }'
                     % (n, BS + "n", n, BS + "n"))
    for f, s, m in FORMATS:
        n += 1
        lines.append('    ਲਿਖੋ("===CASE %d===%s");' % (n, BS + "n"))
        lines.append('    ਨਿਦਾਨ::ਗ਼ਲਤੀਛਾਪੋ("%s", "%s", "%s");'
                     % (esc(f), esc(s), esc(m)))
    for f, s, c, b, m, h in WARNINGS:
        n += 1
        lines.append('    ਲਿਖੋ("===CASE %d===%s");' % (n, BS + "n"))
        lines.append('    ਨਿਦਾਨ::ਚੇਤਾਵਨੀਛਾਪੋ("%s", "%s", "%s", %d, "%s", "%s");'
                     % (esc(f), esc(s), esc(c), b, esc(m), esc(h)))
    for name, cands in CLOSEST:
        n += 1
        blob = NL.join(cands)
        lines.append('    ਲਿਖੋ("===CASE %d===%s");' % (n, BS + "n"))
        lines.append('    ਰੱਖ blob%d = "%s";' % (n, esc(blob)))
        lines.append('    ਰੱਖ at%d = ਨਿਦਾਨ::ਨਜ਼ਦੀਕੀਨਾਂ("%s", blob%d);'
                     % (n, esc(name), n))
        lines.append('    ਜੇ at%d >= 0 {' % n)
        lines.append('        ਬਦਲ end%d = at%d;' % (n, n))
        lines.append('        ਜਦਤੱਕ end%d < ਲੰਬਾਈ(blob%d) && '
                     'ਬਾਈਟ(blob%d, end%d) != 10 { end%d = end%d + 1; }'
                     % (n, n, n, n, n, n))
        lines.append('        ਲਿਖੋ(ਟੁਕੜਾ(blob%d, at%d, end%d - at%d));'
                     % (n, n, n, n))
        lines.append('    }')
        lines.append('    ਲਿਖੋ("%s");' % (BS + "n"))
        lines.append('    ਨਿਦਾਨ::ਮਤਲਬਛਾਪੋ("%s", blob%d);' % (esc(name), n))
        lines.append('    ਲਿਖੋ("%s");' % (BS + "n"))
    for s, b in LOCATES:
        n += 1
        lines.append('    ਲਿਖੋ("===CASE %d===%s");' % (n, BS + "n"))
        lines.append('    ਛਾਪਅੰਕ(ਨਿਦਾਨ::ਲਾਈਨਨੰਬਰ("%s", %d));' % (esc(s), b))
        lines.append('    ਲਿਖੋ(":");')
        lines.append('    ਛਾਪਅੰਕ(ਨਿਦਾਨ::ਅੱਖਰਕਾਲਮ("%s", %d));' % (esc(s), b))
        lines.append('    ਲਿਖੋ("%s");' % (BS + "n"))
    lines.append('    ਲਿਖੋ("===END===%s");' % (BS + "n"))
    lines.append("    ਵਾਪਸ 0;")
    lines.append("}")
    return NL.join(lines) + NL, n


def find_rustc():
    if os.environ.get("RUSTC"):
        return os.environ["RUSTC"]
    cands = sorted(glob.glob(os.path.expanduser(
        "~/.rustup/toolchains/*/bin/rustc")), reverse=True)
    return cands[0] if cands else "rustc"


def main():
    kit = os.path.abspath(sys.argv[1])
    with tempfile.TemporaryDirectory(prefix="diag-diff-") as tmp:
        ref_src = open(os.path.join(REPO, "compiler/src/diagnostic.rs"),
                       encoding="utf8").read()
        stripped = NL.join("//" + line[3:] if line.startswith("//!")
                           else line for line in ref_src.split(NL))
        open(os.path.join(tmp, "diag_ref.rs"), "w",
             encoding="utf8").write(stripped)
        rust_src, cases = rust_driver()
        open(os.path.join(tmp, "ref.rs"), "w", encoding="utf8").write(rust_src)
        build = subprocess.run([find_rustc(), "-O",
                                os.path.join(tmp, "ref.rs"),
                                "-o", os.path.join(tmp, "ref")],
                               capture_output=True, text=True, timeout=300)
        if build.returncode != 0:
            print("rust reference build failed", build.stderr[:2000])
            return 1
        nir_src, cases2 = nirmal_driver()
        assert cases == cases2
        drv = os.path.join(tmp, "driver.nirmal")
        open(drv, "w", encoding="utf8").write(nir_src)
        build = subprocess.run(
            [os.path.join(kit, "nirmal-self"), "build", drv,
             os.path.join(REPO, "compiler/selfhost/diagnostic.nirmal"),
             "--single-core", "-o", os.path.join(tmp, "nir")],
            capture_output=True, text=True, timeout=300)
        if build.returncode != 0:
            print("nirmal build failed", build.stdout, build.stderr)
            return 1
        want = subprocess.run([os.path.join(tmp, "ref")],
                              capture_output=True, timeout=60).stdout
        got = subprocess.run([os.path.join(tmp, "nir")],
                             capture_output=True, timeout=60).stdout
        if want != got:
            wl, gl = want.decode("utf8", "replace").split(NL), \
                got.decode("utf8", "replace").split(NL)
            for i, (a, b) in enumerate(zip(wl, gl)):
                if a != b:
                    print("first mismatch line", i)
                    print("rust  :", a)
                    print("nirmal:", b)
                    break
            print("lens", len(want), len(got))
            return 1
        print("PASS diagnostic differential %d/%d cases byte-identical"
              % (cases, cases))
        return 0


if __name__ == "__main__":
    sys.exit(main())
