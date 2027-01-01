#!/usr/bin/env python3
"""Pure-kit library acceptance: build every library/sample/kernel/mobile
test with the pure kit (nirmal-self) and run it; exit 42 is pass.

Dependencies are derived from `ਵਰਤ <module>;` imports mapped to the file
declaring `ਮੋਡੀਊਲ <module>;`, so a test is never built with a missing
library (the PR #488 kv_cli failure was an omitted storage dependency,
and game_loop also needs framebuffer + audio_mixer).

Usage: pure_kit_library_test.py KIT_DIR REPO_DIR
Env: NIRMAL_STD_TEST is set for std_test; tests get a temp file argument.
"""
import glob
import os
import re
import subprocess
import sys
import tempfile


def main():
    kit, repo = os.path.abspath(sys.argv[1]), sys.argv[2]
    os.chdir(repo)
    if not os.path.isfile("compiler/selfhost/compiler.nirmal"):
        sys.exit("expected repository root")
    modfile = {}
    for pattern in ("lib/**/*.nirmal", "samples/**/*.nirmal",
                    "mobile/**/*.nirmal", "kernel/*.nirmal",
                    "dictionary/*.nirmal",
                    "compiler/native/*.nirmal"):
        for path in glob.glob(pattern, recursive=True):
            if "_test" in path or "_bench" in path:
                continue
            match = re.search(r"(?m)^\s*ਮੋਡੀਊਲ\s+([^\s;]+);",
                              open(path, encoding="utf8").read())
            if match:
                modfile.setdefault(match.group(1), []).append(path)
    tests = sorted(
        glob.glob("lib/**/*_test.nirmal", recursive=True)
        + glob.glob("samples/**/*_test.nirmal", recursive=True)
        + glob.glob("mobile/*_test.nirmal")
        + glob.glob("kernel/*_test.nirmal"))

    if not tests:
        sys.exit("no library tests found")

    def deps(test):
        seen, queue, visited = [], [test], set()
        while queue:
            cur = queue.pop(0)
            if cur in visited:
                continue
            visited.add(cur)
            for mod in re.findall(r"(?m)^\s*ਵਰਤ\s+([^\s;]+);",
                                  open(cur, encoding="utf8").read()):
                for path in modfile.get(mod, []):
                    if path not in seen and path != test:
                        seen.append(path)
                        queue.append(path)
        return seen

    env = dict(os.environ, NIRMAL_STD_TEST="ਨਿਰਮਲ")
    passed, failed = [], []
    with tempfile.TemporaryDirectory(prefix="pure-kit-lib-") as tmp:
        argfile = os.path.join(tmp, "stdfile.txt")
        open(argfile, "w").write("hello\n")
        for test in tests:
            out = os.path.join(tmp, test.replace("/", "_"))
            build = subprocess.run(
                [os.path.join(kit, "nirmal-self"), "build", test]
                + deps(test) + ["--single-core", "-o", out],
                capture_output=True, text=True, timeout=180)
            if build.returncode != 0:
                failed.append((test, "BUILDFAIL "
                               + (build.stdout + build.stderr).strip()[:120]))
                print(test, "BUILDFAIL")
                continue
            try:
                run = subprocess.run([out, argfile], capture_output=True,
                                     text=True, timeout=30, env=env)
                if run.returncode == 42:
                    passed.append(test)
                    print(test, "42")
                else:
                    failed.append((test, f"run {run.returncode}"))
                    print(test, "run", run.returncode)
            except subprocess.TimeoutExpired:
                failed.append((test, "timeout"))
                print(test, "timeout")
    print(f"PASS {len(passed)}/{len(tests)}")
    for test, why in failed:
        print("FAIL", test, why)
    return 0 if not failed else 1


if __name__ == "__main__":
    sys.exit(main())
