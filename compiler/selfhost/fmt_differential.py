#!/usr/bin/env python3
# SPDX-License-Identifier: Apache-2.0
"""Differential: stage0 `fmt` vs Nirmal-written fmt.nirmal.

Synthetic cases cover slices 1-6 (whitespace, brace re-indent,
token spacing, statement/item splitting, comment attachment,
blank cap, fail-safe fallbacks) and must match byte for byte.
`--repo` reports the match count over every repo .nirmal file.

Usage:
  fmt_differential.py --stage0 PATH --fmt-bin PATH_TO_NIRMAL_SELF [--repo ROOT]
"""
import argparse
import pathlib
import subprocess
import sys
import tempfile

CASES = {
    "basic-spacing": "ਕੰਮ ਮੁੱਖ()->ਪੂਰਨ੩੨{\nਰੱਖ x=1+2;\nਵਾਪਸ x;\n}\n",
    "indent-nested": "ਕੰਮ f() -> ਪੂਰਨ੩੨ {\nਜੇ ਸੱਚ {\nਵਾਪਸ 1;\n} ਨਹੀਂਤਾਂ {\nਵਾਪਸ 0;\n}\n}\n",
    "unary": "ਕੰਮ f(a: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ {\nਰੱਖ x=a*-1;\nਰੱਖ y=!ਸੱਚ;\nਵਾਪਸ -x;\n}\n",
    "generic": "ਕੰਮ f(x: ਸੂਚੀ<ਸੂਚੀ<ਪੂਰਨ੩੨>>) -> ਪੂਰਨ੩੨ {\nਰੱਖ y: ਸੂਚੀ<ਪੂਰਨ੩੨>=x;\nਵਾਪਸ 0;\n}\n",
    "comparison": "ਕੰਮ f(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨) -> ਤਰਕ {\nਵਾਪਸ a<b&&a>=b||a==b;\n}\n",
    "call-index-field": "ਕੰਮ f() -> ਪੂਰਨ੩੨ {\nਰੱਖ x=g(1,2)+a[0]+s.ਖੇਤਰ;\nਵਾਪਸ x;\n}\n",
    "keyword-paren": "ਕੰਮ f() -> ਪੂਰਨ੩੨ {\nਜੇ (ਸੱਚ) {\nਵਾਪਸ 1;\n}\nਵਾਪਸ 0;\n}\n",
    "float-number": "ਕੰਮ f() -> ਦਸ਼ਮਲਵ੬੪ {\nਰੱਖ x=1.5e-3;\nਵਾਪਸ x;\n}\n",
    "hex-number": "ਕੰਮ f() -> ਪੂਰਨ੩੨ {\nਰੱਖ x=0x1F_2;\nਵਾਪਸ x;\n}\n",
    "string-literal-preserved": 'ਕੰਮ f() -> ਪੂਰਨ੩੨ {\nਰੱਖ s="a+b  c";\nਵਾਪਸ 0;\n}\n',
    "char-literal": "ਕੰਮ f() -> ਅੱਖਰ {\nਰੱਖ c='+';\nਵਾਪਸ c;\n}\n",
    "line-comment": "ਕੰਮ f() -> ਪੂਰਨ੩੨ { // note x=1\nਵਾਪਸ 0; // tail\n}\n",
    "block-comment-inline": "ਕੰਮ f() -> ਪੂਰਨ੩੨ {\nਰੱਖ x=/*mid*/1;\nਵਾਪਸ x;\n}\n",
    "block-comment-multiline": "/* head\n   interior { } not code\n*/\nਕੰਮ f() -> ਪੂਰਨ੩੨ {\nਵਾਪਸ 0;\n}\n",
    "blank-collapse": "ਕੰਮ f() -> ਪੂਰਨ੩੨ {\nਵਾਪਸ 0;\n}\n\n\n\n\nਕੰਮ g() -> ਪੂਰਨ੩੨ {\nਵਾਪਸ 1;\n}\n",
    "blank-next-to-comment": "// leading\n\n\nਕੰਮ f() -> ਪੂਰਨ੩੨ {\nਵਾਪਸ 0;\n}\n",
    "leading-blanks": "\n\n\nਕੰਮ f() -> ਪੂਰਨ੩੨ {\nਵਾਪਸ 0;\n}\n",
    "crlf": "ਕੰਮ f() -> ਪੂਰਨ੩੨ {\r\nਵਾਪਸ 0;\r\n}\r\n",
    "cr-only": "ਕੰਮ f() -> ਪੂਰਨ੩੨ {\rਵਾਪਸ 0;\r}\r",
    "tabs-leading": "ਕੰਮ f() -> ਪੂਰਨ੩੨ {\n\tਵਾਪਸ 0;\n}\n",
    "trailing-ws": "ਕੰਮ f() -> ਪੂਰਨ੩੨ {   \nਵਾਪਸ 0;\t \n}\n",
    "no-final-newline": "ਕੰਮ f() -> ਪੂਰਨ੩੨ {\nਵਾਪਸ 0;\n}",
    "empty": "",
    "all-blank": "\n\n\n",
    "unbalanced-fallback": "ਕੰਮ f() -> ਪੂਰਨ੩੨ {\nਵਾਪਸ 0;\n",
    "extra-close-fallback": "}\nਕੰਮ f() -> ਪੂਰਨ੩੨ {\nਵਾਪਸ 0;\n}\n",
    "unterminated-string": 'ਕੰਮ f() -> ਪੂਰਨ੩੨ {\r\nਰੱਖ s="abc;\r\n}\r\n',
    "unterminated-comment": "/* never ends\r\nਕੰਮ f() {}\r\n",
    "unrecognized-char": "ਕੰਮ f() -> ਪੂਰਨ੩੨ {\nਰੱਖ x=1#2;\nਵਾਪਸ x;\n}\n",
    "ref-mut": "ਕੰਮ f() -> ਪੂਰਨ੩੨ {\nਰੱਖ x=&ਬਦਲ y;\nਵਾਪਸ 0;\n}\n",
    "qualified": "ਕੰਮ f() -> ਪੂਰਨ੩੨ {\nਰੱਖ x=ਮੋਡੀਊਲ::ਕੰਮ();\nਵਾਪਸ x;\n}\n",
    "array-type": "ਅਸੁਰੱਖਿਅਤ ਬਦਲ a: [ਪੂਰਨ੩੨;4];\n",
    "match-arm-line": "ਕੰਮ f(x: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ {\nਮਿਲਾਨ x {\n0 => ਵਾਪਸ 1,\n_ => ਵਾਪਸ 0,\n}\n}\n",
    "gurmukhi-digits": "ਕੰਮ f() -> ਪੂਰਨ੩੨ {\nਰੱਖ x=੪੨;\nਵਾਪਸ x;\n}\n",
    "binding-generic-assign": "ਕੰਮ f() -> ਪੂਰਨ੩੨ {\nਰੱਖ x: ਸੂਚੀ<ਪੂਰਨ੩੨>=y;\nਵਾਪਸ 0;\n}\n",
    "split-statements": "ਕੰਮ f() -> ਪੂਰਨ੩੨ { ਰੱਖ x = 1; ਰੱਖ y = 2; ਵਾਪਸ x; }\n",
    "split-after-close": "ਕੰਮ f() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 0; } ਕੰਮ g() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 1; }\n",
    "no-split-else": "ਕੰਮ f() -> ਪੂਰਨ੩੨ {\nਜੇ ਸੱਚ { ਵਾਪਸ 1; } ਨਹੀਂਤਾਂ { ਵਾਪਸ 0; }\n}\n",
    "struct-items": "ਬਣਤਰ ਬਿੰਦੂ { x: ਪੂਰਨ੩੨, y: ਪੂਰਨ੩੨ }\n",
    "enum-items": "ਚੋਣ ਰੰਗ { ਲਾਲ, ਹਰਾ(ਪੂਰਨ੩੨), ਨੀਲਾ }\n",
    "match-arms": "ਕੰਮ f(x: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਮਿਲਾਨ x { 0 => ਵਾਪਸ 1, _ => ਵਾਪਸ 0 } }\n",
    "comment-before-close": "ਕੰਮ f() -> ਪੂਰਨ੩੨ {\nਵਾਪਸ 0; /*c*/ }\n",
    "struct-trailing-comment": "ਬਣਤਰ ਬਿੰਦੂ { x: ਪੂਰਨ੩੨, /*c*/ }\n",
}


def stage0_fmt(stage0, data, tmp):
    path = tmp / "case.nirmal"
    path.write_bytes(data)
    subprocess.run([stage0, "fmt", str(path)], check=True,
                   capture_output=True)
    return path.read_bytes()


def nirmal_fmt(fmt_bin, data, tmp):
    path = tmp / "case.nirmal"
    path.write_bytes(data)
    out = subprocess.run([fmt_bin, "fmt", str(path)], capture_output=True)
    if not data and out.returncode == 3:
        # The native host cannot distinguish empty from unreadable.
        raise ValueError("empty file unsupported")
    out.check_returncode()
    return out.stdout


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--stage0", required=True)
    ap.add_argument("--fmt-bin", required=True)
    ap.add_argument("--repo")
    args = ap.parse_args()
    failures = 0
    with tempfile.TemporaryDirectory() as td:
        tmp = pathlib.Path(td)
        for name, text in sorted(CASES.items()):
            data = text.encode()
            if not data:
                try:
                    nirmal_fmt(args.fmt_bin, data, tmp)
                except ValueError:
                    continue
                raise AssertionError("empty input should be rejected")
            want = stage0_fmt(args.stage0, data, tmp)
            got = nirmal_fmt(args.fmt_bin, data, tmp)
            again = nirmal_fmt(args.fmt_bin, got, tmp)
            if got != want or again != got:
                failures += 1
                print(f"MISMATCH {name}")
                print(f"  stage0: {want!r}")
                print(f"  nirmal: {got!r}")
                if again != got:
                    print(f"  not idempotent: {again!r}")
        print(f"synthetic: {len(CASES) - failures - 1}/{len(CASES) - 1} match, empty rejected")
        if args.repo:
            root = pathlib.Path(args.repo)
            files = sorted(
                p for d in ("compiler", "lib", "kernel", "samples")
                for p in (root / d).rglob("*.nirmal"))
            match = 0
            mismatched = []
            for p in files:
                data = p.read_bytes()
                try:
                    want = stage0_fmt(args.stage0, data, tmp)
                    got = nirmal_fmt(args.fmt_bin, data, tmp)
                except (subprocess.CalledProcessError, ValueError):
                    mismatched.append(str(p.relative_to(root)) + " (error)")
                    continue
                if got == want:
                    match += 1
                else:
                    mismatched.append(str(p.relative_to(root)))
            print(f"repo corpus: {match}/{len(files)} match "
                  f"(rest: caps or divergence)")
            for m in mismatched[:20]:
                print(f"  differs: {m}")
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main())
