#!/usr/bin/env python3
"""Installed selfhost driver end-to-end test, with no Rust invocation."""
import ctypes
import os
from pathlib import Path
import re
import signal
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
    bad_signatures = (
        ("(x T) -> T", "T)"),
        ("(x: T y: T) -> T", "y:"),
        ("(x: T,)", ")"),
        ("(x:)", ")"),
        ("(x: ਚੋਣਵਾਂ<T,>)", ">)"),
        ("(x: ਕੰਮਪਤਾ(T,))", "))"),
        ("(ਜੇ: T)", "ਜੇ"),
        ("() ->", "{"),
        ("() T", "T {"),
    )
    for signature, marker in bad_signatures:
        template = f"ਕੰਮ ਗਲਤ<T>{signature} {{ ਵਾਪਸ; }}\n"
        # Ignore the type parameter <T> when locating the reported byte.
        start = template.index(">")
        offset = len(template[:template.index(marker, start)].encode())
        generic.write_text(template + main, encoding="utf-8")
        for mode in ("check", "emit-ir", "emit-obj", "build"):
            target = None if mode == "check" else work / f"generic-signature-{mode}"
            rejected = compile(mode, generic, target, ok=False)
            assert rejected.stdout == b""
            assert rejected.stderr == (
                f"ਗ਼ਲਤੀ: invalid generic function signature near combined source byte {offset}\n".encode()
            ), (signature, rejected.stderr)
            if target is not None:
                assert not target.exists()

    generic.write_text(
        "ਕੰਮ ਸਿਰਲੇਖ<T>(a: &ਬਦਲ T, b: *T, c: ਕੰਮਪਤਾ(T, ਪੂਰਨ੩੨) -> T) "
        "-> ਚੋਣਵਾਂ<ਨਤੀਜਾ<T, ਪੂਰਨ੩੨>> // { is part of this comment\n"
        "{ ਵਾਪਸ; }\n" + main,
        encoding="utf-8",
    )
    compile("check", generic)

    unknown_signatures = (
        "ਕੰਮ ਗਲਤ<T>(x: ਅਣਜਾਣ) -> T { ਵਾਪਸ x; }\n",
        "ਕੰਮ ਗਲਤ<T>(x: ਕੰਮਪਤਾ(T) -> ਅਣਜਾਣ) -> T { ਵਾਪਸ; }\n",
        "ਕੰਮ ਗਲਤ<T>() -> ਚੋਣਵਾਂ<ਅਣਜਾਣ> { ਵਾਪਸ; }\n",
        "ਕੰਮ ਅਣਜਾਣ<T>() { ਵਾਪਸ; }\n"
        "ਕੰਮ ਗਲਤ<T>(x: ਅਣਜਾਣ) -> T { ਵਾਪਸ x; }\n",
    )
    for template in unknown_signatures:
        generic.write_text(template + main, encoding="utf-8")
        offset = template.encode().rindex("ਅਣਜਾਣ".encode())
        for mode in ("check", "emit-ir", "emit-obj", "build"):
            target = None if mode == "check" else work / f"unknown-generic-type-{mode}"
            rejected = compile(mode, generic, target, ok=False)
            assert rejected.stdout == b""
            assert rejected.stderr == (
                f"ਗ਼ਲਤੀ: unknown type in generic function signature at combined source byte {offset}\n".encode()
            ), rejected.stderr
            if target is not None:
                assert not target.exists()

    generic.write_text(
        "ਕੰਮ ਭਵਿੱਖ<T, // > inside the comment\n U>(a: ਬਿੰਦੂ, b: ਡੱਬਾ<T>, c: U) "
        "-> ਰੰਗ { ਵਾਪਸ; }\n"
        "ਬਣਤਰ ਬਿੰਦੂ { x: ਪੂਰਨ੩੨ }\n"
        "ਬਣਤਰ ਡੱਬਾ<T> { x: T }\n"
        "ਚੋਣ ਰੰਗ { ਲਾਲ, ਨੀਲਾ }\n" + main,
        encoding="utf-8",
    )
    compile("check", generic)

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
    # The first two names share a normalized hash bucket. Also check
    # nukta variants of different and equal byte lengths.
    generic.write_text(
        "ਕੰਮ ਪਛਾਣ3<T>(a: T) -> ਪੂਰਨ੩੨ { ਵਾਪਸ 1; }\n"
        "ਕੰਮ ਪਛਾਣ40<T>(a: T) -> ਪੂਰਨ੩੨ { ਵਾਪਸ 2; }\n"
        "ਕੰਮ ਖ਼ਾਸ<T>(a: T) -> T { ਵਾਪਸ a; }\n"
        "ਕੰਮ ਖ਼ਾਜ਼() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 1; }\n"
        "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ "
        "ਪਛਾਣ3<ਪੂਰਨ੩੨>(1) + ਪਛਾਣ40<ਪੂਰਨ੩੨>(2) + ਖ਼ਾਸ<ਪੂਰਨ੩੨>(38) + ਖ਼ਾਜ਼(); }\n",
        encoding="utf-8",
    )
    compile("build", generic, work / "generic-name-collision")
    execute(work / "generic-name-collision")
    generic.write_text(
        "ਕੰਮ ਚੋਣਕਰ<T>() -> T { ਵਾਪਸ ਝੂਠ; }\n"
        "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਚੋਣਕਰ<ਪੂਰਨ੩੨>(); }\n",
        encoding="utf-8",
    )
    assert b"invalid function body" in compile("check", generic, ok=False).stderr

    # A direct scalar parameter needs no stack slot.
    # Taking its address still needs addressable storage.
    direct = work / "direct-scalars.nirmal"
    body = "ਕੰਮ ਜੋੜ(x: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਰੱਖ y = x + 1; ਵਾਪਸ y+y; }\n"
    call = "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਜੋੜ(20); }\n"
    direct.write_text(body + call, encoding="utf-8")
    assert compile("emit-ir", direct).stdout.count(b"=alloca ") == 1
    compile("build", direct, work / "direct-scalars", "-O0")
    execute(work / "direct-scalars")
    direct.write_text(body.replace("x + 1", "*(&x) + 1") + call, encoding="utf-8")
    assert compile("emit-ir", direct).stdout.count(b"=alloca ") == 2
    compile("build", direct, work / "borrowed-scalar", "-O0")
    execute(work / "borrowed-scalar")

    missing_return=work/"missing-return.nirmal"
    missing_return.write_text("ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ x = 42; }\n",encoding="utf-8")
    assert b"missing return in function body" in compile("check",missing_return,ok=False).stderr
    assert b"could not read source" in compile("check",work/"missing.nirmal",ok=False).stderr
    assert b"entry function is missing" in compile("build",good,work/"missing-entry","--entry","absent",ok=False).stderr
    affine = work / "affine-call.nirmal"
    leaf = "ਕੰਮ inc(x: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਰੱਖ y=x; ਵਾਪਸ y+1; }\n"
    affine.write_text(
        leaf + "ਕੰਮ pair(x: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਰੱਖ y=inc(x)+inc(x); ਵਾਪਸ y; }\n"
        "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ pair(ਦਲੀਲਗਿਣਤੀ()); }\n",
        encoding="utf-8",
    )
    affine_ir = compile("emit-ir", affine, None, "--entry", "ਮੁੱਖ").stdout
    entry_ir = affine_ir.split(b"@nirmal_entry() noredzone nounwind {", 1)[1].split(b"}", 1)[0]
    assert b"icmp ugt i32 " in entry_ir and b",1073741822\n" in entry_ir
    assert b"=mul i32 " in entry_ir and b"call i32 @f" not in entry_ir
    affine_output = work / "affine"
    compile("build", affine, affine_output, "-O2")
    execute(affine_output, 4)
    with_args = subprocess.run([str(affine_output), "extra", "arguments"], cwd=work, env=env)
    assert with_args.returncode == 8
    affine_ll = work / "affine-call.ll"
    affine_ll.write_bytes(affine_ir)
    affine_library = work / "affine-call.so"
    host = root / "compiler" / "src"
    subprocess.run(
        [clang, "-O2", "-shared", "-fPIC", affine_ll, host / "host_io.c",
         "-I", host, "-pthread", "-lm", "-o", affine_library],
        env=env, capture_output=True, check=True, timeout=120,
    )
    boundary_call = (
        "import ctypes, sys\n"
        "lib = ctypes.CDLL(sys.argv[1])\n"
        "lib.nirmal_set_args.argtypes = [ctypes.c_int32, ctypes.c_void_p]\n"
        "lib.nirmal_set_args(int(sys.argv[2]), None)\n"
        "print(lib.nirmal_entry())\n"
    )
    for count, expected in ((1073741822, b"2147483646\n"), (1073741823, None)):
        boundary = subprocess.run(
            [sys.executable, "-c", boundary_call, str(affine_library), str(count)],
            env=env, capture_output=True, timeout=10,
        )
        if expected is None:
            assert boundary.returncode == -signal.SIGILL
        else:
            assert (boundary.returncode, boundary.stdout) == (0, expected)

    # A printing helper must remain a call. An unchecked function body
    # must still reject even if the entry point would not call it.
    affine.write_text(affine.read_text(encoding="utf-8").replace(
        "ਰੱਖ y=x; ਵਾਪਸ y+1;", 'ਲਿਖੋ("a"); ਰੱਖ y=x; ਵਾਪਸ y+1;'
    ), encoding="utf-8")
    with_effect = work / "affine-effect"
    compile("build", affine, with_effect, "-O2")
    assert execute(with_effect, 4).stdout == b"aa"
    affine.write_text(affine.read_text(encoding="utf-8")
                      + "ਕੰਮ unused() -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਝੂਠ; }\n", encoding="utf-8")
    target = work / "affine-rejected"
    compile("build", affine, target, "-O2", ok=False)
    assert not target.exists()
    compact = work / "compact.nirmal"
    leaf = "ਜਨਤਕ ਕੰਮ bump(x: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x+3; }\n"
    ordinary = "ਜਨਤਕ ਕੰਮ other(x: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x*1; }\n"
    entry = "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ bump(other(39)); }\n"
    compact.write_text(leaf + ordinary + entry, encoding="utf-8")
    assert b"module asm" not in compile("emit-ir", compact).stdout
    compact_ir = compile("emit-ir", compact, None, "--compact-x86").stdout
    compact_symbol = re.search(rb"define available_externally i32 @(pub\d+)\(i32 %[pt]\w+\)", compact_ir)
    assert compact_symbol and b"addl $3,%eax" in compact_ir and b"1: ud2" in compact_ir
    assert compact_ir.count(b"module asm") == 1
    assert re.search(rb"define i32 @pub\d+\(i32", compact_ir), "multiplication must use LLVM"
    compact_obj = work / "compact-o0.o"
    compile("emit-obj", compact, compact_obj, "--compact-x86", "-O0")
    compact_symbols = subprocess.check_output(["nm", "--defined-only", compact_obj], env=env)
    assert compact_symbols.count(b" T " + compact_symbol[1] + b"\n") == 1
    compact_exe = work / "compact"
    compile("build", compact, compact_exe, "--compact-x86", "-O2")
    execute(compact_exe)
    compact_ll = work / "compact.ll"
    compact_ll.write_bytes(compact_ir)
    compact_so = work / "compact.so"
    subprocess.run([clang, "-O2", "-shared", "-fPIC", compact_ll, "-o", compact_so],
                   env=env, capture_output=True, check=True, timeout=120)
    call_compact = (
        "import ctypes, sys\n"
        "f = getattr(ctypes.CDLL(sys.argv[1]), sys.argv[2])\n"
        "f.argtypes = [ctypes.c_int32]\n"
        "print(f(int(sys.argv[3])))\n"
    )
    for value, wanted in ((-2147483648, -2147483645), (2147483644, 2147483647),
                          (2147483645, None)):
        result = subprocess.run(
            [sys.executable, "-c", call_compact, str(compact_so),
             compact_symbol[1].decode(), str(value)],
            capture_output=True, env=env, timeout=10,
        )
        if wanted is None:
            assert result.returncode == -signal.SIGILL
        else:
            assert (result.returncode, result.stdout) == (0, f"{wanted}\n".encode())
    compact.write_text(leaf + entry.replace("other(39)", "39")
                       + "ਕੰਮ unused() -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਝੂਠ; }\n", encoding="utf-8")
    compact_rejected = work / "compact-rejected"
    compile("build", compact, compact_rejected, "--compact-x86", "-O2", ok=False)
    assert not compact_rejected.exists()
    marker = work / "compact-marker.nirmal"
    marker_text = "; nirmal: validation-only begin"
    marker.write_text(
        leaf + f'ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {{ ਲਿਖੋ("{marker_text}\\n"); ਵਾਪਸ 42; }}\n',
        encoding="utf-8",
    )
    marker_exe = work / "compact-marker"
    compile("build", marker, marker_exe, "--compact-x86", "-O2")
    assert execute(marker_exe).stdout == (marker_text + "\n").encode()
    bad_leaf = work / "compact-bad-leaf.nirmal"
    bad_leaf.write_text(
        "ਜਨਤਕ ਕੰਮ badleaf(x: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x+ਝੂਠ; }\n"
        "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 42; }\n",
        encoding="utf-8",
    )
    bad_leaf_exe = work / "compact-bad-leaf"
    compile("build", bad_leaf, bad_leaf_exe, "--compact-x86", "-O2", ok=False)
    assert not bad_leaf_exe.exists()
    compact_forms = work / "compact-forms.nirmal"
    compact_forms.write_text(
        "ਜਨਤਕ ਕੰਮ decrement(x: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x-3; }\n"
        "ਜਨਤਕ ਕੰਮ addpair(x: ਪੂਰਨ੩੨,y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x+y; }\n"
        "ਜਨਤਕ ਕੰਮ subpair(x: ਪੂਰਨ੩੨,y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x-y; }\n"
        "ਜਨਤਕ ਕੰਮ reversed(x: ਪੂਰਨ੩੨,y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ y-x; }\n"
        "ਜਨਤਕ ਕੰਮ sumthrough(x: ਪੂਰਨ੩੨,y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ addpair(x,y); }\n"
        "ਜਨਤਕ ਕੰਮ up(x: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਬਦਲ y=x; y=y+3; y=y+4; ਵਾਪਸ y; }\n"
        "ਜਨਤਕ ਕੰਮ down(x: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਬਦਲ y=x; y=y-3; y=y-4; ਵਾਪਸ y; }\n"
        "ਜਨਤਕ ਕੰਮ alternating(x: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਬਦਲ y=x; y=y+7; y=y-7; ਵਾਪਸ y; }\n"
        "ਜਨਤਕ ਕੰਮ wide(x: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਬਦਲ y=x; y=y+900000000; "
        "y=y+900000000; y=y+900000000; ਵਾਪਸ y; }\n",
        encoding="utf-8",
    )
    forms_ir = compile("emit-ir", compact_forms, None, "--compact-x86").stdout
    forms_symbols = {}
    for body in forms_ir.splitlines():
        asm = re.search(rb"\.globl (pub\d+).*?\\0A(subl \$3|addl %esi|subl %esi|addl \$7|subl \$7),%eax", body)
        if asm:
            forms_symbols[asm[2]] = asm[1].decode()
    assert forms_symbols.keys() == {b"subl $3", b"addl %esi", b"subl %esi", b"addl $7", b"subl $7"}
    assert forms_ir.count(b"module asm") == 5
    assert re.search(rb"define i32 @pub\d+\(i32 %[pt]\w+,i32 %[pt]\w+\)", forms_ir)
    # The real public assembly entry remains present. Its checked IR body
    # should let LLVM eliminate the call from the other function at -O2.
    forms_obj = work / "compact-forms.o"
    backend_ir = work / "backend.ll"
    capture_clang = work / "capture-clang"
    capture_clang.write_text(
        f"#!{sys.executable}\n"
        "import os, sys\n"
        "from pathlib import Path\n"
        "args = sys.argv[1:]\n"
        f"Path({str(backend_ir)!r}).write_bytes(Path(args[args.index('ir') + 1]).read_bytes())\n"
        f"os.execv({clang!r}, [{clang!r}, *args])\n",
        encoding="utf-8",
    )
    capture_clang.chmod(0o700)
    run("emit-obj", compact_forms, "--clang", capture_clang, "--compact-x86", "-O2", "-o", forms_obj)
    passed_to_clang = backend_ir.read_bytes()
    assert b"validation-only" not in passed_to_clang
    assert len(passed_to_clang) < len(forms_ir)
    assert passed_to_clang.count(b"module asm") == 5
    assert len(re.findall(rb"^define available_externally ", passed_to_clang, re.M)) == 1
    assert len(re.findall(rb"^define available_externally ", forms_ir, re.M)) == 5
    object_code = subprocess.check_output(["objdump", "-dr", forms_obj], env=env)
    addpair = forms_symbols[b"addl %esi"].encode()
    assert re.findall(rb"^define available_externally i32 @(pub\d+)\(", forms_ir, re.M) == [addpair]
    assert b"<" + addpair + b">:" in object_code
    assert not re.search(rb"R_X86_64_\w+\s+" + addpair + rb"\b", object_code)
    forms_ll = work / "compact-forms.ll"
    forms_ll.write_bytes(forms_ir)
    forms_so = work / "compact-forms.so"
    subprocess.run([clang, "-O2", "-shared", "-fPIC", forms_ll, "-o", forms_so],
                   env=env, capture_output=True, check=True, timeout=120)
    call_form = (
        "import ctypes, sys\n"
        "f = getattr(ctypes.CDLL(sys.argv[1]), sys.argv[2])\n"
        "args = list(map(int, sys.argv[3:]))\n"
        "f.argtypes = [ctypes.c_int32] * len(args)\n"
        "print(f(*args))\n"
    )
    min_i32, max_i32 = -(2**31), 2**31 - 1
    alternating, wide = re.findall(rb"^define i32 @(pub\d+)\(i32 %[pt]\w+\)", forms_ir, re.M)
    forms_symbols[b"alternating"] = alternating.decode()
    forms_symbols[b"wide"] = wide.decode()
    boundaries = {
        b"subl $3": [((min_i32 + 3,), min_i32), ((min_i32 + 2,), None), ((max_i32,), max_i32 - 3)],
        b"addl %esi": [((max_i32 - 1, 1), max_i32), ((min_i32, 1), min_i32 + 1),
                       ((max_i32, 1), None), ((min_i32, -1), None)],
        b"subl %esi": [((min_i32 + 1, 1), min_i32), ((max_i32 - 1, -1), max_i32),
                       ((min_i32, 1), None), ((max_i32, -1), None)],
        b"addl $7": [((max_i32 - 7,), max_i32), ((max_i32 - 6,), None), ((min_i32,), min_i32 + 7)],
        b"subl $7": [((min_i32 + 7,), min_i32), ((min_i32 + 6,), None), ((max_i32,), max_i32 - 7)],
        b"alternating": [((max_i32 - 7,), max_i32 - 7), ((max_i32,), None)],
        b"wide": [((min_i32,), min_i32 + 2700000000), ((0,), None)],
    }
    for form, inputs in boundaries.items():
        for args, wanted in inputs:
            result = subprocess.run(
                [sys.executable, "-c", call_form, str(forms_so), forms_symbols[form],
                 *map(str, args)], capture_output=True, env=env, timeout=10,
            )
            if wanted is None:
                assert result.returncode == -signal.SIGILL
            else:
                assert (result.returncode, result.stdout) == (0, f"{wanted}\n".encode())
    storage=work/"storage.nirmal"
    storage.write_text("ਅਸੁਰੱਖਿਅਤ ਬਦਲ cell: [ਪੂਰਨ੩੨; 1];\nਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਅਸੁਰੱਖਿਅਤ { cell[0] = 42; ਵਾਪਸ cell[0]; } }\n",encoding="utf-8")
    assert b"requires an explicit --single-core" in compile("build",storage,work/"storage-no",ok=False).stderr
    compile("build",storage,work/"storage-ok","--single-core")
    execute(work/"storage-ok")

    array = root / "benchmarks" / "src" / "array.nirmal"
    array_source = array.read_text(encoding="utf-8")
    array_ir = compile("emit-ir", array, None, "--entry", "ਮੁੱਖ", "--single-core").stdout
    assert b"br i1 false" in array_ir
    assert b"@llvm.sadd.with.overflow.i32" not in array_ir
    compile("build", array, work / "array", "--single-core", "-O2")
    execute(work / "array", 8)

    full_sum = work / "array-full.nirmal"
    full_sum.write_text(array_source.replace("ਵਾਪਸ ਕੁੱਲ % 251;", "ਵਾਪਸ ਕੁੱਲ;"), encoding="utf-8")
    full_ir = work / "array-full.ll"
    compile("emit-ir", full_sum, full_ir, "--entry", "ਮੁੱਖ", "--single-core")
    full_library = work / "array-full.so"
    subprocess.run([clang, "-O2", "-shared", "-fPIC", str(full_ir), "-o", str(full_library)],
                   env=env, capture_output=True, check=True, timeout=120)
    full_entry = ctypes.CDLL(str(full_library)).nirmal_entry
    full_entry.argtypes = []
    full_entry.restype = ctypes.c_int32
    assert full_entry() == 479910000

    reachable = work / "array-reachable.nirmal"
    reachable.write_text(
        array_source.replace("1024", "4").replace("10000 {", "2 {")
        .replace("1000000000 {", "10 {").replace("% 1000003;", "% 7;"),
        encoding="utf-8",
    )
    reachable_ir = compile("emit-ir", reachable, None, "--entry", "ਮੁੱਖ", "--single-core").stdout
    assert b"br i1 false" not in reachable_ir
    assert b"@llvm.sadd.with.overflow.i32" in reachable_ir
    compile("build", reachable, work / "array-reachable", "--single-core", "-O2")
    execute(work / "array-reachable", 5)

    exact_bound = work / "array-exact-bound.nirmal"
    exact_bound.write_text(
        reachable.read_text(encoding="utf-8").replace("ਜੇ ਕੁੱਲ > 10", "ਜੇ ਕੁੱਲ > ੭੬੮"),
        encoding="utf-8",
    )
    exact_ir = compile("emit-ir", exact_bound, None, "--entry", "ਮੁੱਖ", "--single-core").stdout
    assert b"br i1 false" in exact_ir
    assert b"@llvm.sadd.with.overflow.i32" not in exact_ir
    compile("build", exact_bound, work / "array-exact-bound", "--single-core", "-O2")
    execute(work / "array-exact-bound", 12)

    shared = work / "array-shared.nirmal"
    shared.write_text(array_source + "ਕੰਮ ਸਹਾਇਕ() { ਖਾਨੇ[0] = -1; }\n", encoding="utf-8")
    shared_ir = compile("emit-ir", shared, None, "--entry", "ਮੁੱਖ", "--single-core").stdout
    assert b"br i1 false" not in shared_ir
    assert b"@llvm.sadd.with.overflow.i32" in shared_ir

    overflow = work / "array-overflow.nirmal"
    overflow.write_text(
        array_source.replace("1024", "4").replace("10000 {", "2 {")
        .replace("i % 97;", "2147483647;")
        .replace("            ਜੇ ਕੁੱਲ > 1000000000 { ਕੁੱਲ = ਕੁੱਲ % 1000003; }\n", ""),
        encoding="utf-8",
    )
    overflow_ir = compile("emit-ir", overflow, None, "--entry", "ਮੁੱਖ", "--single-core").stdout
    assert b"@llvm.sadd.with.overflow.i32" in overflow_ir
    compile("build", overflow, work / "array-overflow", "--single-core", "-O2")
    trapped = subprocess.run([str(work / "array-overflow")], cwd=work, env=env, capture_output=True, timeout=10)
    assert trapped.returncode == -signal.SIGILL, (trapped.returncode, trapped.stderr)

    residues = work / "residues.nirmal"
    residues.write_text(
        "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ i=0; ਬਦਲ ਕੁੱਲ=0; "
        "ਜਦਤੱਕ i < 12 { ਕੁੱਲ=ਕੁੱਲ+i%5; i=i+1; } ਵਾਪਸ ਕੁੱਲ; }\n",
        encoding="utf-8",
    )
    residue_ir = compile("emit-ir", residues, None, "--entry", "ਮੁੱਖ").stdout
    assert b"@llvm.sadd.with.overflow.i32" not in residue_ir
    assert b"br i1 false" in residue_ir and b"store i32 21," in residue_ir
    compile("build", residues, work / "residues", "-O2")
    execute(work / "residues", 21)

    workload = root / "benchmarks" / "src" / "workload.nirmal"
    workload_ir = compile("emit-ir", workload, None, "--entry", "ਮੁੱਖ").stdout
    assert b"br i1 false" in workload_ir and b"store i32 479999278," in workload_ir
    compile("build", workload, work / "workload", "-O2")
    execute(work / "workload", 226)

    residue_overflow = work / "residue-overflow.nirmal"
    residue_overflow.write_text(
        "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ i=500000000; ਬਦਲ ਕੁੱਲ=900000000; "
        "ਜਦਤੱਕ i < 500000003 { ਕੁੱਲ=ਕੁੱਲ+i%900000000; i=i+1; } ਵਾਪਸ ਕੁੱਲ; }\n",
        encoding="utf-8",
    )
    residue_overflow_ir = compile("emit-ir", residue_overflow, None, "--entry", "ਮੁੱਖ").stdout
    assert b"@llvm.sadd.with.overflow.i32" in residue_overflow_ir
    compile("build", residue_overflow, work / "residue-overflow", "-O2")
    trapped = subprocess.run([str(work / "residue-overflow")], cwd=work, env=env, capture_output=True, timeout=10)
    assert trapped.returncode == -signal.SIGILL, (trapped.returncode, trapped.stderr)

    reordered = work / "residue-reordered.nirmal"
    reordered.write_text(
        "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ ਕੁੱਲ=-1; ਬਦਲ i=0; "
        "ਜਦਤੱਕ i < 4 { i=i+1; ਕੁੱਲ=ਕੁੱਲ-i%3; } ਵਾਪਸ ਕੁੱਲ+i+43; }\n",
        encoding="utf-8",
    )
    reordered_ir = compile("emit-ir", reordered, None, "--entry", "ਮੁੱਖ").stdout
    assert b"br i1 false" in reordered_ir and b"store i32 -5," in reordered_ir
    compile("build", reordered, work / "residue-reordered", "-O2")
    execute(work / "residue-reordered", 42)

    observed = work / "residue-observed.nirmal"
    observed.write_text(
        'ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ i=0; ਬਦਲ ਕੁੱਲ=0; '
        'ਜਦਤੱਕ i < 2 { ਕੁੱਲ=ਕੁੱਲ+i%5; ਲਿਖੋ("x"); i=i+1; } ਵਾਪਸ ਕੁੱਲ; }\n',
        encoding="utf-8",
    )
    observed_ir = compile("emit-ir", observed, None, "--entry", "ਮੁੱਖ").stdout
    assert b"br i1 false" not in observed_ir
    compile("build", observed, work / "residue-observed", "-O2")
    assert execute(work / "residue-observed", 1).stdout == b"xx"

    # Rebuild the compiler core with the installed Nirmal tool.
    local=work/"emitter.nirmal";shutil.copy2(root/"compiler/selfhost/emitter.nirmal",local)
    rebuilt=work/"rebuilt-emitter"
    compile("build",local,rebuilt,"--single-core","-O2")
    p=subprocess.run([str(rebuilt),str(good)],cwd=work,env=env,capture_output=True,timeout=120)
    assert p.returncode==42 and b"define i32 @main" in p.stdout
    print("SELF_DRIVER_PASS modes=4 rust_runtime_dependency=0 self_rebuild=1 safety=pass")
