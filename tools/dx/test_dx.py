#!/usr/bin/env python3
"""End-to-end tests for nirmal-dx (tools/dx/dx.nirmal).

Usage: python3 tools/dx/test_dx.py [path-to-nirmal-self]
The kit defaults to $NIRMAL_SELF. Builds dx once into a
temp directory and exercises fmt/lint/lsp/pkg through the
real binary. Exit 0 only when every case passes.
"""
import json
import os
import pathlib
import subprocess
import sys
import tempfile

ROOT = pathlib.Path(__file__).resolve().parents[2]
KIT = sys.argv[1] if len(sys.argv) > 1 else os.environ.get("NIRMAL_SELF", "")
if not KIT:
    print("FAIL: pass the nirmal-self path or set NIRMAL_SELF")
    sys.exit(2)

passed = 0
failed = []


def check(name, cond, detail=""):
    global passed
    if cond:
        passed += 1
        print(f"PASS {name}")
    else:
        failed.append(name)
        print(f"FAIL {name} {detail}")


def run(dx, args, cwd, inp=None):
    return subprocess.run([str(dx)] + args, cwd=cwd, input=inp,
                          capture_output=True, timeout=60)


def write(path, text):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(text, encoding="utf-8")


MAIN = "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 42; }\n"

with tempfile.TemporaryDirectory() as td:
    td = pathlib.Path(td)
    dx = td / "nirmal-dx"
    build = subprocess.run(
        [KIT, "build", "compiler/selfhost/fmt.nirmal",
         "tools/dx/dx.nirmal", "--single-core", "-o", str(dx)],
        cwd=ROOT, capture_output=True, text=True, timeout=300)
    check("build dx with pure kit", build.returncode == 0,
          build.stderr[-500:])
    if build.returncode != 0:
        sys.exit(1)

    # ---- fmt ----
    ugly = td / "ugly.nirmal"
    write(ugly, "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ x=1; ਵਾਪਸ x; }\n")
    r = run(dx, ["fmt", "--diff", str(ugly)], td)
    out = r.stdout.decode()
    check("fmt --diff exit 1 with unified diff",
          r.returncode == 1 and "--- " in out and "@@ -1,1 +1,3 @@" in out
          and "+    ਵਾਪਸ x;" in out, out)
    check("fmt --diff does not write",
          ugly.read_text().count("\n") == 1)
    r = run(dx, ["fmt", "--check", str(ugly)], td)
    check("fmt --check dirty exit 1", r.returncode == 1)
    r = run(dx, ["fmt", "--write", str(ugly)], td)
    formatted = ugly.read_text()
    check("fmt --write formats in place",
          r.returncode == 0 and "ਰੱਖ x = 1;" in formatted
          and formatted.count("\n") == 3, formatted)
    r = run(dx, ["fmt", "--check", str(ugly)], td)
    check("fmt --check clean exit 0", r.returncode == 0)
    r = run(dx, ["fmt", "--diff", str(ugly)], td)
    check("fmt --diff clean exit 0, no output",
          r.returncode == 0 and r.stdout == b"")
    r = run(dx, ["fmt", "--write", str(ugly)], td)
    check("fmt --write idempotent",
          r.returncode == 0 and ugly.read_text() == formatted)
    r = run(dx, ["fmt", str(td / "missing.nirmal")], td)
    check("fmt missing file exit 3", r.returncode == 3)

    # ---- lint ----
    clean = td / "clean.nirmal"
    write(clean, "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {\n    ਰੱਖ x = 1;\n    ਵਾਪਸ x;\n}\n")
    r = run(dx, ["lint", str(clean)], td)
    check("lint clean", r.returncode == 0 and "ਸਾਫ਼" in r.stdout.decode(),
          r.stdout.decode())
    dirty = td / "dirty.nirmal"
    write(dirty, (
        "ਕੰਮ ਸਹਾਇਕ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 1; }\n"
        "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {\n"
        "    ਰੱਖ ਬੇਕਾਰ = 1;\n"
        "    ਬਦਲ x = 2;\n"
        "    x = x;\n"
        "    ਜੇ x < x { ਵਾਪਸ 0; }\n"
        "    ਵਾਪਸ x;\n"
        "    ਰੱਖ y = 3;\n"
        "}\n"))
    r = run(dx, ["lint", str(dirty)], td)
    out = r.stdout.decode()
    for code in ("W001", "W002", "W003", "W004", "W005"):
        check(f"lint {code}", code in out, out)
    check("lint dirty exit 1", r.returncode == 1)
    guard = td / "guard.nirmal"
    write(guard, (
        "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {\n"
        "    ਰੱਖ _ਅਣਵਰਤਿਆ = 1;\n"
        "    ਰੱਖ s = \"x = x; ਰੱਖ ਬੇਕਾਰ\";\n"
        "    // ਰੱਖ ਟਿੱਪਣੀ = 1; x < x\n"
        "    ਜੇ ਲੰਬਾਈ(s) == ਲੰਬਾਈ(s) { ਵਾਪਸ 42; }\n"
        "    ਵਾਪਸ 0;\n"
        "}\n"))
    r = run(dx, ["lint", str(guard)], td)
    check("lint no false positives (underscore/string/comment/==)",
          r.returncode == 0, r.stdout.decode())

    # ---- LSP ----
    def frame(msg):
        body = json.dumps(msg).encode()
        return b"Content-Length: %d\r\n\r\n" % len(body) + body

    def session(msgs):
        data = b"".join(frame(m) for m in msgs)
        r = run(dx, ["lsp"], td, inp=data)
        replies = []
        out = r.stdout
        while out:
            head, rest = out.split(b"\r\n\r\n", 1)
            n = int(head.split(b":")[1])
            replies.append(json.loads(rest[:n]))
            out = rest[n:]
        return r.returncode, replies

    doc = ("ਕੰਮ ਜੋੜ(ਅ: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ {\n"
           "    ਰੱਖ ਬੇਕਾਰ = 1;\n    ਵਾਪਸ ਅ;\n}\n"
           "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਜੋੜ(42); }\n")
    code, replies = session([
        {"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {}},
        {"jsonrpc": "2.0", "method": "initialized", "params": {}},
        {"jsonrpc": "2.0", "method": "textDocument/didOpen",
         "params": {"textDocument": {"uri": "file:///tmp/a.nirmal",
                                     "languageId": "nirmal", "version": 1,
                                     "text": doc}}},
        {"jsonrpc": "2.0", "id": 2, "method": "textDocument/documentSymbol",
         "params": {"textDocument": {"uri": "file:///tmp/a.nirmal"}}},
        {"jsonrpc": "2.0", "id": 3, "method": "textDocument/hover",
         "params": {"textDocument": {"uri": "file:///tmp/a.nirmal"},
                    "position": {"line": 4, "character": 30}}},
        {"jsonrpc": "2.0", "id": 4, "method": "textDocument/definition",
         "params": {"textDocument": {"uri": "file:///tmp/a.nirmal"},
                    "position": {"line": 4, "character": 30}}},
        {"jsonrpc": "2.0", "id": 5, "method": "textDocument/completion",
         "params": {"textDocument": {"uri": "file:///tmp/a.nirmal"},
                    "position": {"line": 4, "character": 30}}},
        {"jsonrpc": "2.0", "id": 6, "method": "textDocument/rename",
         "params": {}},
        {"jsonrpc": "2.0", "id": 7, "method": "shutdown"},
        {"jsonrpc": "2.0", "method": "exit"},
    ])
    check("lsp exit 0 after shutdown", code == 0, str(code))
    caps = replies[0]["result"]["capabilities"]
    check("lsp capabilities honest (no rename)",
          caps.get("hoverProvider") and "renameProvider" not in caps)
    diags = replies[1]["params"]["diagnostics"]
    check("lsp diagnostics W001 with UTF-16 range",
          len(diags) == 1 and diags[0]["code"] == "W001"
          and diags[0]["range"]["start"] == {"line": 1, "character": 8},
          str(diags))
    names = [s["name"] for s in replies[2]["result"]]
    check("lsp documentSymbol", names == ["ਜੋੜ", "ਮੁੱਖ"], str(names))
    check("lsp hover signature",
          "ਕੰਮ ਜੋੜ" in replies[3]["result"]["contents"]["value"])
    check("lsp definition line",
          replies[4]["result"]["range"]["start"]["line"] == 0)
    labels = [c["label"] for c in replies[5]["result"]]
    check("lsp completion keywords + decls",
          "ਕੰਮ" in labels and "ਜੋੜ" in labels)
    check("lsp unknown method -32601",
          replies[6]["error"]["code"] == -32601)
    code, _ = session([{"jsonrpc": "2.0", "method": "exit"}])
    check("lsp exit without shutdown is 1", code == 1, str(code))

    # ---- pkg ----
    pkg = td / "pkg"
    for name, ver, deps in [
            ("libb", "0.2.0", ""),
            ("liba", "0.1.0", 'libb = { path = "../libb", version = "0.2.0" }\n'),
            ("app", "1.0.0", 'liba = { path = "../liba" }\nlibb = { path = "../libb" }\n')]:
        write(pkg / name / "nirmal.toml",
              f'[package]\nname = "{name}"\nversion = "{ver}"\n'
              f'entry = "main.nirmal"\n\n[dependencies]\n{deps}')
        write(pkg / name / "main.nirmal", MAIN)
    r = run(dx, ["pkg", "tree", "app"], pkg)
    out = r.stdout.decode()
    check("pkg tree diamond marked",
          r.returncode == 0 and "libb 0.2.0 (*)" in out, out)
    check("pkg tree writes no lock", not (pkg / "app/nirmal.lock").exists())
    r = run(dx, ["pkg", "check", "app"], pkg)
    lock = (pkg / "app/nirmal.lock").read_text()
    check("pkg check writes deterministic lock",
          r.returncode == 0 and lock.count("[[package]]") == 3
          and "fnv1a32:" in lock, lock)
    r = run(dx, ["pkg", "check", "app"], pkg)
    check("pkg check lock byte-identical on re-run",
          (pkg / "app/nirmal.lock").read_text() == lock)
    r = run(dx, ["pkg", "verify", "app"], pkg)
    check("pkg verify ok", r.returncode == 0, r.stdout.decode())
    write(pkg / "libb/main.nirmal", MAIN + "// changed\n")
    r = run(dx, ["pkg", "verify", "app"], pkg)
    check("pkg verify detects stale lock", r.returncode == 1,
          r.stdout.decode())
    write(pkg / "libb/main.nirmal", MAIN)
    (pkg / "app/nirmal.lock").write_text(lock.replace("0.2.0", "9.9.9"))
    r = run(dx, ["pkg", "verify", "app"], pkg)
    check("pkg verify detects tampered lock", r.returncode == 1)

    cyc = td / "cyc"
    for name, dep in [("a", "b"), ("b", "a")]:
        write(cyc / name / "nirmal.toml",
              f'[package]\nname = "{name}"\nversion = "0.1.0"\n'
              f'entry = "main.nirmal"\n[dependencies]\n'
              f'{dep} = {{ path = "../{dep}" }}\n')
        write(cyc / name / "main.nirmal", MAIN)
    r = run(dx, ["pkg", "check", "a"], cyc)
    check("pkg cycle rejected",
          r.returncode == 1 and "cycle" in r.stdout.decode(),
          r.stdout.decode())

    bad = td / "bad"
    write(bad / "app/nirmal.toml",
          '[package]\nname = "app"\nversion = "1.0.0"\n'
          'entry = "main.nirmal"\n[dependencies]\n'
          'libx = { git = "https://example.invalid/libx" }\n')
    write(bad / "app/main.nirmal", MAIN)
    r = run(dx, ["pkg", "check", "app"], bad)
    check("pkg remote dependency rejected offline",
          r.returncode == 1 and "offline" in r.stdout.decode(),
          r.stdout.decode())
    write(bad / "app/nirmal.toml",
          '[package]\nname = "app"\nversion = "1.0.0"\n'
          'entry = "main.nirmal"\n[dependencies]\n'
          'libx = { path = "../libx" }\n')
    r = run(dx, ["pkg", "check", "app"], bad)
    check("pkg missing dependency rejected", r.returncode == 1,
          r.stdout.decode())

    newdir = td / "fresh-app"
    newdir.mkdir()
    r = run(dx, ["pkg", "init", str(newdir)], td)
    check("pkg init scaffolds manifest + main",
          r.returncode == 0 and (newdir / "nirmal.toml").exists()
          and "ਵਾਪਸ 42" in (newdir / "main.nirmal").read_text(),
          r.stdout.decode())
    r = run(dx, ["pkg", "init", str(newdir)], td)
    check("pkg init refuses overwrite", r.returncode == 1)
    r = run(dx, ["pkg", "check", str(newdir)], td)
    check("pkg init result passes pkg check", r.returncode == 0,
          r.stdout.decode())

print(f"\n{passed} passed, {len(failed)} failed")
sys.exit(1 if failed else 0)
