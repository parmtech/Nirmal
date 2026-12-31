#!/usr/bin/env python3
"""Driver rebuild/bootstrap equivalence test (no shell scripts).

Usage: test_rebuild_driver.py SEED_KIT_DIR COMPILER_DIR
The seed kit's nirmal-self must already support rebuild/bootstrap.
Bootstraps twice and requires byte-identical kit executables,
plus fail-closed negatives. Each bootstrap takes about a minute.
"""
import hashlib
import subprocess
import sys
import tempfile
from pathlib import Path

seed = Path(sys.argv[1]).resolve()
compiler = Path(sys.argv[2]).resolve()
driver = seed / "nirmal-self"
assert driver.is_file(), driver

def run(*args):
    return subprocess.run([str(driver), *map(str, args)],
                          capture_output=True, text=True, timeout=900)

def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()

with tempfile.TemporaryDirectory(prefix="nirmal-rebuild-test-") as tmp:
    work = Path(tmp)
    # Negatives first: existing output, missing seed, bad arity.
    assert run("rebuild", seed, compiler, seed).returncode == 1
    bad = work / "bad"
    assert run("rebuild", work / "no-seed", compiler, bad).returncode == 1
    assert not bad.exists()
    assert run("rebuild", seed).returncode == 2

    gen1 = work / "gen1"
    p = run("bootstrap", seed, compiler, gen1)
    assert p.returncode == 0, (p.stdout, p.stderr)
    assert "PASS bootstrap byte-identical" in p.stdout
    assert (gen1 / "emitter.ll").read_bytes() == \
        (gen1 / "rebuilt-emitter.ll").read_bytes()

    gen2 = work / "gen2"
    driver2 = gen1 / "nirmal-self"
    p = subprocess.run([str(driver2), "bootstrap", str(gen1),
                        str(compiler), str(gen2)],
                       capture_output=True, text=True, timeout=900)
    assert p.returncode == 0, (p.stdout, p.stderr)
    for name in ("nirmal-self", "nirmal-emitter", "nirmal-native",
                 "nirmal-link"):
        assert digest(gen1 / name) == digest(gen2 / name), name
print("PASS rebuild driver equivalence")
