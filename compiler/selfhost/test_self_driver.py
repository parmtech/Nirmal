#!/usr/bin/env python3
"""Installed selfhost driver end-to-end test, with no Rust invocation."""
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

kit=Path(sys.argv[1]).resolve()
root=Path(sys.argv[2]).resolve()
clang=shutil.which(os.environ.get("NIRMAL_CLANG","clang"))
assert clang
with tempfile.TemporaryDirectory(prefix="nirmal self test ") as tmp:
    work=Path(tmp)
    installed=work/"installed"
    installed.mkdir()
    for name in ("nirmal-self","nirmal-emitter","nirmal-host-io.o"):
        shutil.copy2(kit/name,installed/name)
    driver=installed/"nirmal-self"
    env=dict(os.environ,PATH="/usr/bin:/bin")
    env.pop("RUSTUP_TOOLCHAIN",None)
    env.pop("RUSTC",None)
    env.pop("CARGO",None)
    def run(*args,ok=True):
        p=subprocess.run([str(driver),*map(str,args)],cwd=work,env=env,capture_output=True,timeout=120)
        assert (p.returncode==0)==ok,(args,p.returncode,p.stdout[-300:],p.stderr[-300:])
        return p
    def execute(p,expected=42):
        r=subprocess.run([str(p)],cwd=work,env=env,capture_output=True,timeout=10)
        assert r.returncode==expected,(p,r.returncode,r.stderr)
        return r
    def compile(action,source,out=None,*flags,ok=True):
        args=[action,source,"--clang",clang,*flags]
        if out is not None:args.extend(["-o",out])
        return run(*args,ok=ok)
    good=work/"ਪਹਿਲੀ file.nirmal"
    good.write_text('ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਲਿਖੋ("ਸਤਿ\\n"); ਵਾਪਸ 42; }\n',encoding="utf-8")
    run("--version")
    compile("check",good)
    ir=work/"output.ll"
    compile("emit-ir",good,ir,"--entry","ਮੁੱਖ")
    assert b"define i32 @main" in ir.read_bytes()
    assert compile("emit-ir",good,None,"--entry","ਮੁੱਖ").stdout==ir.read_bytes()
    obj=work/"output.o"
    compile("emit-obj",good,obj,"-O2")
    assert obj.read_bytes()[:4]==b"\x7fELF"
    exe=work/"binary ; $(touch INJECTED)"
    compile("build",good,exe,"-O2")
    assert execute(exe).stdout=="ਸਤਿ\n".encode()
    assert not (work/"INJECTED").exists()
    old=exe.read_bytes()
    compile("build",good,exe,ok=False)
    assert exe.read_bytes()==old
    bad=work/"bad.nirmal"
    bad.write_text("ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਝੂਠ; }\n",encoding="utf-8")
    for mode in ("check","emit-ir","emit-obj","build"):
        target=None if mode=="check" else work/("bad-"+mode)
        rejected=compile(mode,bad,target,ok=False)
        assert rejected.stdout==b""
        assert rejected.stderr.startswith("ਗ਼ਲਤੀ: invalid function body near expanded source byte ".encode()), rejected.stderr
        assert len(rejected.stderr.splitlines())==1, rejected.stderr
        if target:assert not target.exists()
    unused=work/"unused.nirmal"
    unused.write_text("ਕੰਮ ਅਣਵਰਤਿਆ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਝੂਠ; }\nਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 42; }\n",encoding="utf-8")
    rejected=compile("build",unused,work/"unused",ok=False)
    assert b"invalid function body" in rejected.stderr and not (work/"unused").exists()

    generic = work / "generic.nirmal"
    main = "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 42; }\n"
    invalid_templates = (
        "ਕੰਮ ਗਲਤ<T>(x: T) -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਝੂਠ; }\n",
        'ਜਨਤਕ ਕੰਮ ਗਲਤ<T>() -> ਪੂਰਨ32 { ਜੇ ਸੱਚ { ਵਾਪਸ /* gap */ (("ਗ਼ਲਤ")); } ਵਾਪਸ 0; }\n',
        "ਕੰਮ ਗਲਤ<T>() -> ਤਰਕ { ਵਾਪਸ 'ਅ'; }\n",
        "ਕੰਮ ਗਲਤ<T>() -> ਪੂਰਨ੩੨ { ਵਾਪਸ; }\n",
        "ਕੰਮ ਗਲਤ<T>() { ਵਾਪਸ 1; }\n",
        "ਕੰਮ ਗਲਤ<T>() -> ਖਾਲੀ { ਵਾਪਸ ਸੱਚ; }\n",
    )
    for template in invalid_templates:
        generic.write_text(template + main, encoding="utf-8")
        offset = template.encode().index("ਵਾਪਸ".encode())
        for mode in ("check", "emit-ir", "emit-obj", "build"):
            target = None if mode == "check" else work / f"generic-{mode}"
            rejected = compile(mode, generic, target, ok=False)
            assert rejected.stdout == b""
            assert rejected.stderr.endswith(
                f"generic function return does not match its declared type at combined source byte {offset}\n".encode()
            ), rejected.stderr
            if target is not None:
                assert not target.exists()
    generic.write_text(
        'ਕੰਮ ਲਿਖੋਅੰਦਰ<T>() -> ਪੂਰਨ੩੨ { ਲਿਖੋ("ਵਾਪਸ ਝੂਠ;"); '
        "/* ਵਾਪਸ ਝੂਠ; */ ਵਾਪਸ 42; }\n"
        'ਕੰਮ ਤੁਲਨਾ<T>() -> ਤਰਕ { ਵਾਪਸ ("a") == "a"; }\n'
        "ਕੰਮ ਪਛਾਣ<T>(x: T) -> T { ਵਾਪਸ x; }\n"
        "ਕੰਮ ਛਾਇਆ<ਅੱਖਰ>() -> ਅੱਖਰ { ਵਾਪਸ ਝੂਠ; }\n"
        "ਕੰਮ ਸਿਫ਼ਰ<T>() { ਵਾਪਸ; }\n"
        "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਸਿਫ਼ਰ<ਪੂਰਨ੩੨>(); "
        "ਜੇ ਤੁਲਨਾ<ਪੂਰਨ੩੨>() { ਵਾਪਸ ਪਛਾਣ<ਪੂਰਨ੩੨>(42); } ਵਾਪਸ 1; }\n",
        encoding="utf-8",
    )
    compile("check", generic)
    compile("build", generic, work / "valid-generic")
    execute(work / "valid-generic")
    generic.write_text(
        "ਕੰਮ ਚੋਣਕਰ<T>() -> T { ਵਾਪਸ ਝੂਠ; }\n"
        "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਚੋਣਕਰ<ਪੂਰਨ੩੨>(); }\n",
        encoding="utf-8",
    )
    assert b"invalid function body" in compile("check", generic, ok=False).stderr

    missing_return=work/"missing-return.nirmal"
    missing_return.write_text("ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ x = 42; }\n",encoding="utf-8")
    assert b"missing return in function body" in compile("check",missing_return,ok=False).stderr
    assert b"could not read source" in compile("check",work/"missing.nirmal",ok=False).stderr
    assert b"entry function is missing" in compile("build",good,work/"missing-entry","--entry","absent",ok=False).stderr
    storage=work/"storage.nirmal"
    storage.write_text("ਅਸੁਰੱਖਿਅਤ ਬਦਲ cell: [ਪੂਰਨ੩੨; 1];\nਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਅਸੁਰੱਖਿਅਤ { cell[0] = 42; ਵਾਪਸ cell[0]; } }\n",encoding="utf-8")
    assert b"requires an explicit --single-core" in compile("build",storage,work/"storage-no",ok=False).stderr
    compile("build",storage,work/"storage-ok","--single-core")
    execute(work/"storage-ok")
    # Rebuild the compiler core with the installed Nirmal tool.
    local=work/"emitter.nirmal";shutil.copy2(root/"compiler/selfhost/emitter.nirmal",local)
    rebuilt=work/"rebuilt-emitter"
    compile("build",local,rebuilt,"--single-core","-O2")
    p=subprocess.run([str(rebuilt),str(good)],cwd=work,env=env,capture_output=True,timeout=120)
    assert p.returncode==42 and b"define i32 @main" in p.stdout
    print("SELF_DRIVER_PASS modes=4 rust_runtime_dependency=0 self_rebuild=1 safety=pass")
