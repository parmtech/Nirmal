#!/usr/bin/env python3
"""Installed selfhost driver end-to-end test, with no Rust invocation."""
import ctypes
from decimal import Decimal, localcontext
import os
from pathlib import Path
import re
import signal
import struct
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
    for name in ("nirmal-self","nirmal-emitter","nirmal-host-io.o","nirmal-native","nirmal-link","nirmal-driver-posix.o"):
        shutil.copy2(kit/name,installed/name)
    driver=installed/"nirmal-self"
    env=dict(os.environ,PATH="/usr/bin:/bin")
    env.pop("RUSTUP_TOOLCHAIN",None)
    env.pop("RUSTC",None)
    env.pop("CARGO",None)
    def run(*args,ok=True,env=env):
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
    bridge = root / "compiler/selfhost/driver_posix.c"
    driver_ir = kit / "driver.ll"
    run("--check-host-abi", bridge, driver_ir)
    duplicate_bridge = work / "duplicate-abi.c"
    duplicate_bridge.write_bytes(
        bridge.read_bytes().replace(b"#define nh_byte pub1110518",
                                    b"#define nh_byte pub2914340", 1)
    )
    run("--check-host-abi", duplicate_bridge, driver_ir, ok=False)
    missing_decl = work / "missing-abi.ll"
    missing_decl.write_bytes(
        driver_ir.read_bytes().replace(b"declare i32 @pub1110518(", b"declare i64 @pub1110518(", 1)
    )
    run("--check-host-abi", bridge, missing_decl, ok=False)
    compile("check",good)
    ir=work/"output.ll"
    compile("emit-ir",good,ir,"--entry","ਮੁੱਖ")
    assert b"define i32 @main" in ir.read_bytes()
    assert compile("emit-ir",good,None,"--entry","ਮੁੱਖ").stdout==ir.read_bytes()
    obj=work/"output.o"
    compile("emit-obj",good,obj,"-O2")
    assert obj.read_bytes()[:4]==b"\x7fELF"
    # Keep private callbacks reachable and expose predictable native symbols.
    callbacks = work / "callbacks.nirmal"
    callbacks.write_text(
        "ਕੰਮ ਅੰਦਰਲਾ(x: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x + 1; }\n"
        "ਕੰਮ ਨਤੀਜਾ(x: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਅੰਦਰਲਾ(x) + 1; }\n"
        "ਕੰਮ ਦੂਜਾ(x: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x - 2; }\n"
        "ਕੰਮ ਗ਼ਲਤ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 0; }\n", encoding="utf-8")
    exports = ("--export", "ਨਤੀਜਾ=plus_two", "--export", "ਦੂਜਾ=minus_two")
    exported_ir = compile("emit-ir", callbacks, None, *exports).stdout
    assert b"define i32 @nirmal_export_plus_two" in exported_ir
    assert b"define i32 @nirmal_export_minus_two" in exported_ir
    assert b"define i32 @nirmal_entry" not in exported_ir
    exported_obj = work / "exports.o"
    compile("emit-obj", callbacks, exported_obj, *exports, "-O2")
    exported_lib = work / "exports.so"
    subprocess.run([clang, "-shared", exported_obj, "-o", exported_lib], check=True, timeout=15)
    api = ctypes.CDLL(str(exported_lib))
    assert api.nirmal_export_plus_two(40) == 42
    assert api.nirmal_export_minus_two(44) == 42

    module = work / "module-exports.nirmal"
    module.write_text(
        "ਮੋਡੀਊਲ ਹਿਸਾਬ;\nਕੰਮ ਕੱਢੋ(x: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x + 2; }\n",
        encoding="utf-8",
    )
    module_ir = compile("emit-ir", module, None, "--export", "ਹਿਸਾਬ::ਕੱਢੋ=module_callback").stdout
    assert b"define i32 @nirmal_export_module_callback" in module_ir
    assert b"define i32 @nirmal_export_module_callback" not in (
        compile("emit-ir", module, None, "--export", "ਕੱਢੋ=module_callback", ok=False).stdout
    )

    # The existing kernel bootstrap needs both its entry and a callback.
    boot = root / "kernel/boot.nirmal"
    boot_flags = ("--entry", "ਮੁੱਖ", "--export", "ਸੁਨੇਹਾ=boot_byte")
    boot_ir = compile("emit-ir", boot, None, *boot_flags).stdout
    assert b"define i32 @nirmal_entry(" in boot_ir
    assert b"define i32 @nirmal_export_boot_byte(" in boot_ir
    assert b"define i32 @main(" not in boot_ir
    boot_obj = work / "boot.o"
    compile("emit-obj", boot, boot_obj, *boot_flags, "-O2")
    assert subprocess.check_output(["nm", "-u", boot_obj]) == b""

    for i, invalid in enumerate((
        ("ਨਤੀਜਾ",), ("ਨਤੀਜਾ=1bad",), ("ਅਣਜਾਣ=probe",),
        ("ਨਤੀਜਾ=same", "ਦੂਜਾ=same"), ("ਨਤੀਜਾ=first", "ਨਤੀਜਾ=second"),
    )):
        target = work / f"bad-export-{i}.o"
        flags = [part for spec in invalid for part in ("--export", spec)]
        rejected = compile("emit-obj", callbacks, target, *flags, ok=False)
        assert rejected.stdout == b"" and not target.exists()
    foreign = work / "foreign-symbol.nirmal"
    foreign.write_text(
        "ਬਾਹਰੀ ਕੰਮ ਖਾਲੀਕਰ(stream: *ਬਦਲ ਪੂਰਨ੮) -> ਪੂਰਨ੩੨;\n"
        "ਬਾਹਰੀ ਕੰਮ ਅੱਖਰਲਿਖ(byte: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨;\n"
        "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {\n"
        "    ਰੱਖ stream: *ਬਦਲ ਪੂਰਨ੮ = ਖਾਲੀਪਤਾ;\n"
        "    ਜੇ ਅੱਖਰਲਿਖ(42) != 42 || ਖਾਲੀਕਰ(stream) != 0 { ਵਾਪਸ 1; }\n"
        "    ਵਾਪਸ 42;\n"
        "}\n", encoding="utf-8",
    )
    bindings = ("--extern-symbol", "ਖਾਲੀਕਰ=fflush", "--extern-symbol", "ਅੱਖਰਲਿਖ=putchar")
    bound_ir = compile("emit-ir", foreign, None, "--entry", "ਮੁੱਖ", *bindings).stdout
    assert b"declare i32 @fflush(ptr)" in bound_ir
    assert b"declare i32 @putchar(i32)" in bound_ir
    bound = work / "foreign-bound"
    compile("build", foreign, bound, *bindings, "-O2")
    assert execute(bound).stdout == b"*"

    for i, invalid in enumerate((
        ("ਮੁੱਖ=puts",), ("ਨਹੀਂਹੈ=puts",), ("ਅੱਖਰਲਿਖ=0invalid",),
        ("ਅੱਖਰਲਿਖ=nirmal_write",), ("ਅੱਖਰਲਿਖ=f17",), ("ਅੱਖਰਲਿਖ=malloc",),
        ("ਅੱਖਰਲਿਖ=putchar", "ਅੱਖਰਲਿਖ=getchar"), ("ਅੱਖਰਲਿਖ=putchar", "ਖਾਲੀਕਰ=putchar"),
    )):
        target = work / f"bad-foreign-{i}.o"
        args = [part for spec in invalid for part in ("--extern-symbol", spec)]
        rejected = compile("emit-obj", foreign, target, *args, ok=False)
        assert rejected.stdout == b"" and not target.exists()

    exe=work/"binary ; $(touch INJECTED)"
    compile("build",good,exe,"-O2")
    assert execute(exe).stdout=="ਸਤਿ\n".encode()
    assert not (work/"INJECTED").exists()
    # The experimental native path must work with no tools on PATH.
    native_env = dict(env, PATH="")
    native_backend = installed / "nirmal-native"
    assert subprocess.check_output(["nm", "-u", native_backend]) == b""
    assert b"INTERP" not in subprocess.check_output(["readelf", "-Wl", native_backend])
    assert b"NEEDED" not in subprocess.check_output(["readelf", "-Wd", native_backend])
    native_obj = work / "native-exports.o"
    object_args = ["emit-obj", callbacks, "--native", *exports, "-o", native_obj]
    compiled = subprocess.run([driver, *object_args], cwd=work, env=native_env,
                              capture_output=True, timeout=10)
    assert compiled.returncode == 0, compiled.stderr
    object_bytes = native_obj.read_bytes()
    assert object_bytes[:7] == b"\x7fELF\x02\x01\x01"
    assert object_bytes[16:20] == b"\x01\x00\x3e\x00"
    assert native_obj.stat().st_mode & 0o111 == 0
    assert subprocess.check_output(["nm", "-u", native_obj]) == b""
    symbols = subprocess.check_output(["nm", "-g", "--defined-only", native_obj])
    assert {line.split()[-1] for line in symbols.splitlines()} == {
        b"nirmal_export_plus_two", b"nirmal_export_minus_two"
    }
    native_lib = work / "native-exports.so"
    subprocess.run([clang, "-shared", native_obj, "-o", native_lib], check=True, timeout=15)
    native_api = ctypes.CDLL(str(native_lib))
    for argument in range(-128, 128):
        assert native_api.nirmal_export_plus_two(argument) == api.nirmal_export_plus_two(argument) == argument + 2
        assert native_api.nirmal_export_minus_two(argument) == api.nirmal_export_minus_two(argument) == argument - 2
    rebuilt_obj = work / "repeated-native-exports.o"
    compiled = subprocess.run([driver, *object_args[:-1], rebuilt_obj], cwd=work, env=native_env,
                              capture_output=True, timeout=10)
    assert compiled.returncode == 0 and rebuilt_obj.read_bytes() == object_bytes
    # The generated object exceeds the backend's syscall output buffer.
    long_export_ir = work / "native-long-export.ll"
    long_alias = b"a" * 40000
    long_export_ir.write_bytes(exported_ir.replace(b"nirmal_export_plus_two", b"nirmal_export_" + long_alias))
    long_object = work / "native-long-export.o"
    with long_object.open("wb") as output:
        buffered = subprocess.run([native_backend, long_export_ir, "--emit-object"], cwd=work,
                                  env=native_env, stdout=output, stderr=subprocess.PIPE, timeout=10)
    assert buffered.returncode == 0, buffered.stderr
    assert b"nirmal_export_" + long_alias + b"\0" in long_object.read_bytes()
    with open("/dev/full", "wb") as full:
        failed_output = subprocess.run([native_backend, long_export_ir, "--emit-object"], cwd=work,
                                       env=native_env, stdout=full, stderr=subprocess.PIPE, timeout=10)
    assert failed_output.returncode == 1
    host_source = work / "native-consumer.c"
    host_source.write_text(
        "extern int nirmal_export_plus_two(int);\n"
        "int main(void) { return nirmal_export_plus_two(40); }\n"
    )
    host_obj = work / "native-consumer.o"
    subprocess.run([clang, "-c", host_source, "-o", host_obj], check=True, timeout=15)
    linked = work / "native-object-linked"
    subprocess.run([clang, host_obj, native_obj, "-o", linked], check=True, timeout=15)
    execute(linked, 42)
    run(*object_args, ok=False)
    assert native_obj.read_bytes() == object_bytes
    no_exports = work / "native-no-exports.o"
    rejected_obj = run("emit-obj", callbacks, "--native", "-o", no_exports, ok=False)
    assert b"native backend does not support this IR" in rejected_obj.stderr
    assert not no_exports.exists()

    importer = work / "native-importer.nirmal"
    importer.write_text(
        "ਬਾਹਰੀ ਕੰਮ minus(x: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨;\n"
        "ਬਾਹਰੀ ਕੰਮ plus(x: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨;\n"
        "ਬਾਹਰੀ ਕੰਮ unused(x: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨;\n"
        "ਕੰਮ f(x: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ plus(x) + plus(x) - minus(x); }\n"
        "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ f(36); }\n",
        encoding="utf-8",
    )
    imports = ("--extern-symbol", "plus=nirmal_export_plus_two",
               "--extern-symbol", "minus=nirmal_export_minus_two",
               "--extern-symbol", "unused=unreferenced")
    import_obj = work / "native-importer.o"
    compiled = subprocess.run(
        [driver, "emit-obj", importer, "--native", "--export", "f=consumer", *imports, "-o", import_obj],
        cwd=work, env=native_env, capture_output=True, timeout=10
    )
    assert compiled.returncode == 0, compiled.stderr
    undefined = subprocess.check_output(["nm", "-u", import_obj])
    assert {line.split()[-1] for line in undefined.splitlines()} == {
        b"nirmal_export_plus_two", b"nirmal_export_minus_two"
    }
    relocations = subprocess.check_output(["readelf", "-Wr", import_obj])
    assert relocations.count(b"R_X86_64_PLT32") == 3
    assert relocations.count(b"nirmal_export_plus_two - 4") == 2
    assert relocations.count(b"nirmal_export_minus_two - 4") == 1
    import_lib = work / "native-imports.so"
    subprocess.run([clang, "-shared", "-Wl,-z,defs", import_obj, native_obj, "-o", import_lib],
                   check=True, timeout=15)
    imported_api = ctypes.CDLL(str(import_lib))
    for argument in range(-128, 128):
        assert imported_api.nirmal_export_consumer(argument) == argument + 6
    missing = subprocess.run([clang, "-shared", "-Wl,-z,defs", import_obj, "-o", work / "missing-provider.so"],
                             capture_output=True, timeout=15)
    assert missing.returncode != 0 and b"nirmal_export_plus_two" in missing.stderr
    no_link = work / "native-unresolved-executable"
    refused = run("build", importer, "--native", *imports, "-o", no_link, ok=False)
    assert b"native backend does not support this IR" in refused.stderr and not no_link.exists()
    for collision in (("--export", "f=plus_two", *imports), (*imports, "--export", "f=plus_two")):
        refused = compile("emit-ir", importer, None, *collision, ok=False)
        assert refused.stdout == b"" and b"emitter rejected" in refused.stderr

    import_ir = compile("emit-ir", importer, None, "--export", "f=consumer", *imports).stdout
    assert import_ir.count(b"declare i32 @nirmal_export_plus_two(i32)") == 1
    bad_import_ir = work / "native-wrong-import-arity.ll"
    bad_import_ir.write_bytes(import_ir.replace(b"declare i32 @nirmal_export_plus_two(i32)",
                                               b"declare i32 @nirmal_export_plus_two(i32,i32)"))
    refused = subprocess.run([installed / "nirmal-native", bad_import_ir, "--emit-object"],
                             cwd=work, env=native_env, capture_output=True, timeout=10)
    assert refused.returncode == 2 and refused.stdout == b""

    # Link a freestanding native entry object with a separately compiled library.
    for label, extra in (("entry", ()), ("entry-with-export", ("--export", "f=entry_callback"))):
        entry_obj = work / f"{label}.o"
        built = subprocess.run(
            [driver, "emit-obj", importer, "--native", "--entry", "ਮੁੱਖ", *imports, *extra, "-o", entry_obj],
            cwd=work, env=native_env, capture_output=True, timeout=10
        )
        assert built.returncode == 0, built.stderr
        symbols = subprocess.check_output(["nm", "-g", "--defined-only", entry_obj])
        expected_symbols = {b"_start", b"nirmal_export_entry_callback"} if extra else {b"_start"}
        assert {line.split()[-1] for line in symbols.splitlines()} == expected_symbols
        executable = work / label
        subprocess.run(["ld", "-pie", "--no-dynamic-linker", "-e", "_start",
                        entry_obj, native_obj, "-o", executable], check=True, timeout=15)
        execute(executable, 42)
        segments = subprocess.check_output(["readelf", "-Wl", executable])
        assert b"INTERP" not in segments
        stack = next(line for line in segments.splitlines() if b"GNU_STACK" in line)
        assert stack.split()[-2] == b"RW"
        assert b"NEEDED" not in subprocess.check_output(["readelf", "-Wd", executable])
    standalone_source = work / "native-standalone.nirmal"
    standalone_source.write_text("ਕੰਮ ਸ਼ੁਰੂ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 42; }\n", encoding="utf-8")
    standalone_obj = work / "native-standalone.o"
    built = subprocess.run(
        [driver, "emit-obj", standalone_source, "--native", "--entry", "ਸ਼ੁਰੂ", "-o", standalone_obj],
        cwd=work, env=native_env, capture_output=True, timeout=10
    )
    assert built.returncode == 0, built.stderr
    standalone = work / "native-standalone"
    subprocess.run(["ld", "-static", "-e", "_start", standalone_obj, "-o", standalone],
                   check=True, timeout=15)
    execute(standalone, 42)

    bridge_source = work / "three native objects.nirmal"
    bridge_source.write_text(
        "ਬਾਹਰੀ ਕੰਮ consume(x: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨;\n"
        "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ consume(36); }\n", encoding="utf-8"
    )
    bridge_obj = work / "three native objects.o"
    built = subprocess.run(
        [driver, "emit-obj", bridge_source, "--native", "--entry", "ਮੁੱਖ",
         "--extern-symbol", "consume=nirmal_export_consumer", "-o", bridge_obj],
        cwd=work, env=native_env, capture_output=True, timeout=10
    )
    assert built.returncode == 0, built.stderr
    for label, inputs in (
        ("native-linked-alone", [standalone_obj]),
        ("native-linked-forward", [work / "entry.o", native_obj]),
        ("native-linked-reverse", [native_obj, work / "entry.o"]),
        ("native-linked-three", [bridge_obj, native_obj, import_obj]),
    ):
        target = work / label
        result = subprocess.run([driver, "link", *inputs, "-o", target], cwd=work,
                                env=native_env, capture_output=True, timeout=10)
        assert result.returncode == 0, result.stderr
        assert target.stat().st_mode & 0o100
        execute(target, 42)
        segments = subprocess.check_output(["readelf", "-Wl", target])
        assert b"INTERP" not in segments
        assert next(line for line in segments.splitlines() if b"GNU_STACK" in line).split()[-2] == b"RW"
    linked_bytes = (work / "native-linked-three").read_bytes()
    rebuilt = work / "native-linked-repeat"
    run("link", bridge_obj, native_obj, import_obj, "-o", rebuilt)
    assert rebuilt.read_bytes() == linked_bytes
    run("link", bridge_obj, native_obj, import_obj, "-o", rebuilt, ok=False)
    assert rebuilt.read_bytes() == linked_bytes
    linker = installed / "nirmal-link"
    assert subprocess.check_output(["nm", "-u", linker]) == b""
    assert b"INTERP" not in subprocess.check_output(["readelf", "-Wl", linker])
    assert b"NEEDED" not in subprocess.check_output(["readelf", "-Wd", linker])
    self_linked = work / "self-linked native linker"
    built = subprocess.run([driver, "link", kit / "native-link-runtime.o", kit / "native-link.o",
                            "-o", self_linked], cwd=work, env=native_env, capture_output=True, timeout=10)
    assert built.returncode == 0, built.stderr
    assert self_linked.read_bytes() == linker.read_bytes()
    program_headers = subprocess.check_output(["readelf", "-Wl", self_linked])
    load_permissions = [line.split()[6:-1] for line in program_headers.splitlines()
                        if line.split() and line.split()[0] == b"LOAD"]
    assert load_permissions == [[b"R", b"E"], [b"R"], [b"RW"]]
    reproduced = subprocess.run([self_linked, bridge_obj, native_obj, import_obj], cwd=work,
                                env=native_env, capture_output=True, timeout=10)
    assert reproduced.returncode == 0 and reproduced.stdout == linked_bytes
    llvm_obj = bytearray((kit / "native-link.o").read_bytes())
    shoff = int.from_bytes(llvm_obj[40:48], "little")
    shnum = int.from_bytes(llvm_obj[60:62], "little")
    rela_header = next(shoff + i * 64 for i in range(1, shnum)
                       if int.from_bytes(llvm_obj[shoff+i*64+4:shoff+i*64+8], "little") == 4)
    rela_offset = int.from_bytes(llvm_obj[rela_header+24:rela_header+32], "little")
    llvm_obj[rela_offset+20:rela_offset+24] = (2147483647).to_bytes(4, "little")
    bad_llvm_addend = work / "invalid LLVM relocation addend.o"
    bad_llvm_addend.write_bytes(llvm_obj)
    refused_llvm = subprocess.run([linker, kit / "native-link-runtime.o", bad_llvm_addend],
                                  cwd=work, env=native_env, capture_output=True, timeout=10)
    assert refused_llvm.returncode == 2 and refused_llvm.stdout == b""
    with open("/dev/full", "wb") as full:
        failed_write = subprocess.run([linker, bridge_obj, native_obj, import_obj], cwd=work,
                                      env=native_env, stdout=full, stderr=subprocess.PIPE, timeout=10)
    assert failed_write.returncode == 1
    oversized = work / "oversized.o"
    oversized.write_bytes((work / "entry.o").read_bytes().ljust(2097153, b"\0"))
    invalid_input = subprocess.run([linker, oversized, native_obj], cwd=work,
                                   env=native_env, capture_output=True, timeout=10)
    assert invalid_input.returncode == 2 and invalid_input.stdout == b""

    corrupt_obj = work / "invalid-section-range.o"
    corrupted = bytearray((work / "entry.o").read_bytes())
    sections = int.from_bytes(corrupted[40:48], "little")
    text_size_at = sections + 64 + 32
    corrupted[text_size_at:text_size_at + 8] = (2**32 - 1).to_bytes(8, "little")
    corrupt_obj.write_bytes(corrupted)
    for label, inputs in (
        ("missing-symbol", [bridge_obj]),
        ("missing-entry", [native_obj]),
        ("duplicate-definition", [work / "entry.o", native_obj, native_obj]),
        ("corrupt-section", [corrupt_obj, native_obj]),
    ):
        target = work / f"rejected-{label}"
        refused = run("link", *inputs, "-o", target, ok=False)
        assert b"native linker rejected" in refused.stderr and not target.exists()

    for name, body, expected in (
        ("literal", "ਵਾਪਸ 42;", 42),
        ("slots", "ਰੱਖ x = 40; ਰੱਖ y = x | 2; ਵਾਪਸ y;", 42),
        ("signed", "ਰੱਖ x = -18; ਵਾਪਸ x & 255;", 238),
        ("xor", "ਰੱਖ x = 170; ਵਾਪਸ x ^ 128;", 42),
        ("add", "ਰੱਖ x = 40; ਵਾਪਸ x + 2;", 42),
        ("sub", "ਰੱਖ x = 49; ਵਾਪਸ x - 7;", 42),
        ("mul", "ਰੱਖ x = 21; ਵਾਪਸ x * 2;", 42),
        ("guards", "ਰੱਖ x = 20; ਰੱਖ y = x + 1; ਵਾਪਸ y * 2;", 42),
        ("overflow", "ਰੱਖ x = 2147483647; ਵਾਪਸ x + 1;", -signal.SIGILL),
        ("underflow", "ਰੱਖ x = -2147483648; ਵਾਪਸ x - 1;", -signal.SIGILL),
        ("mul-overflow", "ਰੱਖ x = 1073741824; ਵਾਪਸ x * 2;", -signal.SIGILL),
        ("variable-add", "ਰੱਖ x = -10; ਰੱਖ y = 52; ਵਾਪਸ x + y;", 42),
        ("variable-sub", "ਰੱਖ x = 19; ਰੱਖ y = -23; ਵਾਪਸ x - y;", 42),
        ("variable-mul", "ਰੱਖ x = -6; ਰੱਖ y = -7; ਵਾਪਸ x * y;", 42),
        ("variable-chain", "ਰੱਖ x = -6; ਰੱਖ y = -7; ਰੱਖ z = x * y; ਵਾਪਸ z + x - y;", 43),
        ("variable-add-overflow", "ਰੱਖ x = 2147483647; ਰੱਖ y = 1; ਵਾਪਸ x + y;", -signal.SIGILL),
        ("variable-sub-overflow", "ਰੱਖ x = -2147483648; ਰੱਖ y = 1; ਵਾਪਸ x - y;", -signal.SIGILL),
        ("variable-mul-overflow", "ਰੱਖ x = -2147483648; ਰੱਖ y = -1; ਵਾਪਸ x * y;", -signal.SIGILL),
        ("div-constant", "ਰੱਖ x = 84; ਵਾਪਸ x / 2;", 42),
        ("div-variable", "ਰੱਖ x = -85; ਰੱਖ y = -2; ਵਾਪਸ x / y;", 42),
        ("rem-negative", "ਰੱਖ x = -85; ਰੱਖ y = 2; ਵਾਪਸ x % y;", 255),
        ("rem-negative-divisor", "ਰੱਖ x = 85; ਰੱਖ y = -2; ਵਾਪਸ x % y;", 1),
        ("div-zero", "ਰੱਖ x = 42; ਰੱਖ y = 0; ਵਾਪਸ x / y;", -signal.SIGILL),
        ("rem-zero", "ਰੱਖ x = 42; ਰੱਖ y = 0; ਵਾਪਸ x % y;", -signal.SIGILL),
        ("div-overflow", "ਰੱਖ x = -2147483648; ਰੱਖ y = -1; ਵਾਪਸ x / y;", -signal.SIGILL),
        ("rem-overflow", "ਰੱਖ x = -2147483648; ਰੱਖ y = -1; ਵਾਪਸ x % y;", -signal.SIGILL),
        ("branch-true", "ਰੱਖ x = 20; ਜੇ x < 40 { ਵਾਪਸ x + 22; } ਨਹੀਂਤਾਂ { ਵਾਪਸ 7; }", 42),
        ("branch-false", "ਰੱਖ x = 20; ਜੇ x > 40 { ਵਾਪਸ 7; } ਨਹੀਂਤਾਂ { ਵਾਪਸ x + 22; }", 42),
        ("branch-two-guards", "ਰੱਖ x = 20; ਰੱਖ y = 2; ਜੇ x > 40 { ਵਾਪਸ x * y; } ਨਹੀਂਤਾਂ { ਵਾਪਸ x + y; }", 22),
        ("branch-skips-overflow", "ਰੱਖ x = 2147483647; ਜੇ x < 40 { ਵਾਪਸ x + 1; } ਨਹੀਂਤਾਂ { ਵਾਪਸ 42; }", 42),
        ("branch-traps", "ਰੱਖ x = 2147483647; ਜੇ x < 40 { ਵਾਪਸ 7; } ਨਹੀਂਤਾਂ { ਵਾਪਸ x + 1; }", -signal.SIGILL),
        ("branch-mutation", "ਬਦਲ x = 40; ਜੇ x > 40 { x = 7; ਵਾਪਸ x; } ਨਹੀਂਤਾਂ { ਵਾਪਸ x + 2; }", 42),
        ("join-true", "ਬਦਲ x = 20; ਜੇ x < 30 { x = x + 22; } ਨਹੀਂਤਾਂ { x = x - 20; } ਵਾਪਸ x;", 42),
        ("join-false", "ਬਦਲ x = 20; ਜੇ x > 30 { x = x - 20; } ਨਹੀਂਤਾਂ { x = x + 22; } ਵਾਪਸ x;", 42),
        ("join-after-true-return", "ਬਦਲ x = 20; ਜੇ x > 30 { ਵਾਪਸ 7; } ਨਹੀਂਤਾਂ { x = x + 22; } ਵਾਪਸ x;", 42),
        ("join-after-false-return", "ਬਦਲ x = 20; ਜੇ x < 30 { x = x + 22; } ਨਹੀਂਤਾਂ { ਵਾਪਸ 7; } ਵਾਪਸ x;", 42),
        ("join-ignores-dead-arm", "ਬਦਲ x = 2147483647; ਜੇ x < 30 { x = x + 1; } ਨਹੀਂਤਾਂ { x = 42; } ਵਾਪਸ x;", 42),
        ("join-traps", "ਬਦਲ x = 2147483647; ਜੇ x > 30 { x = x + 1; } ਨਹੀਂਤਾਂ { x = 42; } ਵਾਪਸ x;", -signal.SIGILL),
        ("join-then-traps", "ਬਦਲ x = 1; ਜੇ x < 2 { x = 2147483647; } ਨਹੀਂਤਾਂ { x = 2; } ਵਾਪਸ x + 1;", -signal.SIGILL),
        ("while-zero", "ਬਦਲ x = 2147483647; ਬਦਲ i = 1; ਜਦਤੱਕ i < 1 { x = x + 1; i = i + 1; } ਵਾਪਸ x & 255;", 255),
        ("while-many", "ਬਦਲ i = 20; ਜਦਤੱਕ i < 42 { i = i + 1; } ਵਾਪਸ i;", 42),
        ("while-descending", "ਬਦਲ i = 64; ਜਦਤੱਕ i > 42 { i = i - 1; } ਵਾਪਸ i;", 42),
        ("while-traps", "ਬਦਲ x = 2147483647; ਬਦਲ i = 0; ਜਦਤੱਕ i < 1 { x = x + 1; i = i + 1; } ਵਾਪਸ x;", -signal.SIGILL),
        ("while-arithmetic", "ਬਦਲ x = 84; ਬਦਲ i = 0; ਜਦਤੱਕ i < 2 { x = x / 2; i = i + 1; } ਵਾਪਸ x * 2;", 42),
    ):
        source = work / f"native-{name}.nirmal"
        source.write_text(f"ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {{ {body} }}\n", encoding="utf-8")
        native = work / f"native-{name}"
        reference = work / f"llvm-{name}"
        compiled = subprocess.run([driver, "build", source, "--native", "-o", native],
                                  cwd=work, env=native_env, capture_output=True, timeout=10)
        assert compiled.returncode == 0, compiled.stderr
        compile("build", source, reference)
        assert execute(native, expected).stdout == execute(reference, expected).stdout
        header = native.read_bytes()[:176]
        assert header[:7] == b"\x7fELF\x02\x01\x01"
        assert header[16:20] == b"\x03\x00\x3e\x00"
        assert header[64:72] == b"\x01\x00\x00\x00\x05\x00\x00\x00"
        assert header[120:128] == b"\x51\xe5\x74\x64\x06\x00\x00\x00"

    for name, helper, entry, expected in (
        ("no-args", "ਕੰਮ f() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 42; }", "ਵਾਪਸ f();", 42),
        ("checked", "ਕੰਮ f(x: ਪੂਰਨ੩੨, y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x + y; }", "ਵਾਪਸ f(20,22);", 42),
        ("overflow", "ਕੰਮ f(x: ਪੂਰਨ੩੨, y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x + y; }", "ਵਾਪਸ f(2147483647,1);", -signal.SIGILL),
        ("six", "ਕੰਮ f(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨, c: ਪੂਰਨ੩੨, d: ਪੂਰਨ੩੨, e: ਪੂਰਨ੩੨, g: ਪੂਰਨ੩੨)"
                " -> ਪੂਰਨ੩੨ { ਵਾਪਸ a - b + c - d + e - g; }", "ਵਾਪਸ f(50,7,6,5,4,6);", 42),
        ("nine", "ਕੰਮ f(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨, c: ਪੂਰਨ੩੨, d: ਪੂਰਨ੩੨, e: ਪੂਰਨ੩੨, "
                 "g: ਪੂਰਨ੩੨, h: ਪੂਰਨ੩੨, i: ਪੂਰਨ੩੨, j: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ "
                 "{ ਵਾਪਸ a - b + c - d + e - g + h - i + j; }",
         "ਰੱਖ start = 50; ਰੱਖ last = 4; ਵਾਪਸ f(start,7,6,5,4,6,1,5,last);", 42),
        ("forward", "ਕੰਮ f(x: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ g(x); }\n"
                    "ਕੰਮ g(x: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x + 2; }", "ਵਾਪਸ f(40);", 42),
        ("entry-first", "ਕੰਮ f(x: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x; }", "ਵਾਪਸ f(42);", 42),
        ("wide-add", "ਕੰਮ f(x: ਪੂਰਨ੬੪, y: ਪੂਰਨ੬੪) -> ਪੂਰਨ੬੪ { ਵਾਪਸ x + y; }",
         "ਰੱਖ x: ਪੂਰਨ੬੪ = 4294967316; ਰੱਖ y: ਪੂਰਨ੬੪ = 22; ਰੱਖ z = f(x,y); "
         "ਜੇ z == 4294967338 { ਵਾਪਸ ਜਾਂਚਬਦਲੀ(z & 255); } ਨਹੀਂਤਾਂ { ਵਾਪਸ 1; }", 42),
        ("wide-mixed", "ਕੰਮ f(a: ਪੂਰਨ੬੪, b: ਪੂਰਨ੩੨, c: ਪੂਰਨ੬੪, d: ਪੂਰਨ੩੨, e: ਪੂਰਨ੬੪, g: ਪੂਰਨ੬੪)"
         " -> ਪੂਰਨ੬੪ { ਜੇ b + d == 4 { ਵਾਪਸ a + c + e + g; } ਨਹੀਂਤਾਂ { ਵਾਪਸ 0; } }",
         "ਰੱਖ a: ਪੂਰਨ੬੪ = 4294967296; ਰੱਖ c: ਪੂਰਨ੬੪ = 20; "
         "ਰੱਖ e: ਪੂਰਨ੬੪ = 20; ਰੱਖ g: ਪੂਰਨ੬੪ = 2; ਰੱਖ z = f(a,1,c,3,e,g); "
         "ਜੇ z == 4294967338 { ਵਾਪਸ ਜਾਂਚਬਦਲੀ(z & 255); } ਨਹੀਂਤਾਂ { ਵਾਪਸ 1; }", 42),
        ("wide-min", "ਕੰਮ f(x: ਪੂਰਨ੬੪) -> ਪੂਰਨ੬੪ { ਵਾਪਸ x; }",
         "ਰੱਖ x: ਪੂਰਨ੬੪ = -9223372036854775808; "
         "ਜੇ f(x) == -9223372036854775808 { ਵਾਪਸ 42; } ਨਹੀਂਤਾਂ { ਵਾਪਸ 1; }", 42),
        ("wide-overflow", "ਕੰਮ f(x: ਪੂਰਨ੬੪, y: ਪੂਰਨ੬੪) -> ਪੂਰਨ੬੪ { ਵਾਪਸ x * y; }",
         "ਰੱਖ x: ਪੂਰਨ੬੪ = -9223372036854775808; ਰੱਖ y: ਪੂਰਨ੬੪ = -1; "
         "ਵਾਪਸ ਜਾਂਚਬਦਲੀ(f(x,y));", -signal.SIGILL),
        ("wide-narrowing", "ਕੰਮ f() -> ਪੂਰਨ੬੪ { ਵਾਪਸ 4294967338; }",
         "ਵਾਪਸ ਜਾਂਚਬਦਲੀ(f());", -signal.SIGILL),
        ("wide-sign", "ਕੰਮ f(x: ਪੂਰਨ੩੨) -> ਪੂਰਨ੬੪ { ਵਾਪਸ ਜਾਂਚਬਦਲੀ(x); }",
         "ਵਾਪਸ ਜਾਂਚਬਦਲੀ(f(-2147483606) & 255);", 42),
        ("recursive", "ਕੰਮ f(x: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਜੇ x < 1 { ਵਾਪਸ 0; }"
                      " ਨਹੀਂਤਾਂ { ਵਾਪਸ x + f(x - 1); } }", "ਵਾਪਸ f(8);", 36),
    ):
        source = work / f"native-call-{name}.nirmal"
        entry_source = f"ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {{ {entry} }}\n"
        helper_source = helper + "\n"
        order = (entry_source, helper_source) if name == "entry-first" else (helper_source, entry_source)
        source.write_text("".join(order), encoding="utf-8")
        native = work / f"native-call-{name}"
        reference = work / f"llvm-call-{name}"
        compiled = subprocess.run([driver, "build", source, "--native", "-o", native],
                                  cwd=work, env=native_env, capture_output=True, timeout=10)
        assert compiled.returncode == 0, (name, compiled.stderr)
        compile("build", source, reference)
        assert execute(native, expected).stdout == execute(reference, expected).stdout
        entry_at = int.from_bytes(native.read_bytes()[24:32], "little")
        if name == "entry-first":
            assert entry_at == 176
        else:
            assert entry_at > 176

    call_ir = subprocess.run(
        [installed / "nirmal-emitter", work / "native-call-checked.nirmal", "--driver-strict", "--entry", "ਮੁੱਖ"],
        cwd=work, env=native_env, capture_output=True, timeout=10
    )
    assert call_ir.returncode == 42 and call_ir.stdout.count(b"@f0(i32 20,i32 22)") == 1
    for name, call in (("arity", b"@f0(i32 20)"), ("target", b"@fz(i32 20,i32 22)")):
        invalid_call = work / f"invalid-{name}.ll"
        invalid_call.write_bytes(call_ir.stdout.replace(b"@f0(i32 20,i32 22)", call))
        refused = subprocess.run([installed / "nirmal-native", invalid_call], cwd=work,
                                 env=native_env, capture_output=True, timeout=10)
        assert refused.returncode == 2 and refused.stdout == b""

    # Native closure-pair parity (v0.12-44): the Nirmal-written
    # backend compiles the closure fixture and these shapes to a
    # native ELF whose exit/stdout match the LLVM reference. The
    # pair is {code pointer, capture}; the indirect call extracts
    # both and passes the capture first.
    closure_fixture = root / "compiler/tests/fixtures/closure.nirmal"
    closure_native = work / "native-closure-fixture"
    compiled = subprocess.run([driver, "build", closure_fixture, "--native",
                               "-o", closure_native],
                              cwd=work, env=native_env, capture_output=True, timeout=10)
    assert compiled.returncode == 0, compiled.stderr
    execute(closure_native, 42)
    closure_obj = work / "native-closure-fixture.o"
    run("emit-obj", closure_fixture, "--native", "--entry", "ਮੁੱਖ",
        "-o", closure_obj, env=native_env)
    closure_linked = work / "native-closure-linked"
    run("link", closure_obj, "-o", closure_linked, env=native_env)
    execute(closure_linked, 42)
    for name, source_text in (
        ("float-param",
         "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ x = 20; "
         "ਰੱਖ c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨>(ਦਸ਼ਮਲਵ੬੪) -> ਪੂਰਨ੩੨ = "
         "ਬੰਦਕੰਮ [x: ਪੂਰਨ੩੨] (y: ਦਸ਼ਮਲਵ੬੪) -> ਪੂਰਨ੩੨ "
         "{ ਜੇ y == 22.0 { ਵਾਪਸ x + 22; } ਵਾਪਸ 1; }; ਵਾਪਸ c(22.0); }\n"),
        ("five-params",
         "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ x = 37; "
         "ਰੱਖ c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨, ਪੂਰਨ੩੨, ਪੂਰਨ੩੨, ਪੂਰਨ੩੨, ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = "
         "ਬੰਦਕੰਮ [x: ਪੂਰਨ੩੨] (a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨, e: ਪੂਰਨ੩੨, f: ਪੂਰਨ੩੨, g: ਪੂਰਨ੩੨) "
         "-> ਪੂਰਨ੩੨ { ਵਾਪਸ x + a + b + e + f + g; }; ਵਾਪਸ c(1, 1, 1, 1, 1); }\n"),
        ("text-capture-stack-arg",
         "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ s = \"ਪੰਜਾਬੀ\"; "
         "ਰੱਖ c: ਬੰਦਕੰਮ<ਲਿਖਤ>(ਪੂਰਨ੩੨, ਪੂਰਨ੩੨, ਪੂਰਨ੩੨, ਪੂਰਨ੩੨, ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = "
         "ਬੰਦਕੰਮ [s: ਲਿਖਤ] (a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨, e: ਪੂਰਨ੩੨, f: ਪੂਰਨ੩੨, g: ਪੂਰਨ੩੨) "
         "-> ਪੂਰਨ੩੨ { ਵਾਪਸ ਲੰਬਾਈ(s) + a + b + e + f + g; }; "
         "ਵਾਪਸ c(20, 1, 1, 1, 1); }\n"),
        ("pair-stack-argument",
         "ਕੰਮ ਲਾਗੂ(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨, e: ਪੂਰਨ੩੨, f: ਪੂਰਨ੩੨, g: ਪੂਰਨ੩੨, "
         "c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ "
         "{ ਵਾਪਸ a + b + e + f + g + c(1); }\n"
         "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ x = 20; "
         "ਰੱਖ c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = "
         "ਬੰਦਕੰਮ [x: ਪੂਰਨ੩੨] (y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x + y; }; "
         "ਵਾਪਸ ਲਾਗੂ(1, 1, 1, 1, 17, c); }\n"),
        ("text-pair-stack-argument",
         "ਕੰਮ ਲਾਗੂ(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨, e: ਪੂਰਨ੩੨, f: ਪੂਰਨ੩੨, "
         "c: ਬੰਦਕੰਮ<ਲਿਖਤ>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ "
         "{ ਵਾਪਸ a + b + e + f + c(20); }\n"
         "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ s = \"ਪੰਜਾਬੀ\"; "
         "ਰੱਖ c: ਬੰਦਕੰਮ<ਲਿਖਤ>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = "
         "ਬੰਦਕੰਮ [s: ਲਿਖਤ] (y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਲੰਬਾਈ(s) + y; }; "
         "ਵਾਪਸ ਲਾਗੂ(1, 1, 1, 1, c); }\n"),
        ("unit-i64-bool-results",
         "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ x = 20; "
         "ਰੱਖ u: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨>() -> ਖਾਲੀ = ਬੰਦਕੰਮ [x: ਪੂਰਨ੩੨] () { }; u(); "
         "ਰੱਖ d: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨>(ਪੂਰਨ੬੪) -> ਪੂਰਨ੬੪ = "
         "ਬੰਦਕੰਮ [x: ਪੂਰਨ੩੨] (y: ਪੂਰਨ੬੪) -> ਪੂਰਨ੬੪ "
         "{ ਰੱਖ z: ਪੂਰਨ੬੪ = ਜਾਂਚਬਦਲੀ(x); ਵਾਪਸ z + y; }; "
         "ਜੇ d(22) != 42 { ਵਾਪਸ 1; } "
         "ਰੱਖ e: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਤਰਕ = "
         "ਬੰਦਕੰਮ [x: ਪੂਰਨ੩੨] (y: ਪੂਰਨ੩੨) -> ਤਰਕ { ਵਾਪਸ x == y; }; "
         "ਜੇ e(20) { ਵਾਪਸ 42; } ਵਾਪਸ 2; }\n"),
        ("loop-reassign",
         "ਕੰਮ ਜੋੜੋ(x: ਪੂਰਨ੩੨, y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x + y; }\n"
         "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ i = 0; ਬਦਲ sum = 0; "
         "ਬਦਲ c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ(ਜੋੜੋ, 0); "
         "ਜਦਤੱਕ i < 3 { c = ਬੰਦਕੰਮ(ਜੋੜੋ, i); sum = sum + c(10); i = i + 1; } "
         "ਵਾਪਸ sum + 9; }\n"),
        ("branch-join",
         "ਕੰਮ ਜੋੜੋ(x: ਪੂਰਨ੩੨, y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x + y; }\n"
         "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ x = 2; "
         "ਬਦਲ c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ(ਜੋੜੋ, 0); "
         "ਜੇ x > 1 { c = ਬੰਦਕੰਮ(ਜੋੜੋ, 20); } ਨਹੀਂਤਾਂ { c = ਬੰਦਕੰਮ(ਜੋੜੋ, 1); } "
         "ਵਾਪਸ c(22); }\n"),
        ("nested",
         "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ x = 20; "
         "ਰੱਖ c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = "
         "ਬੰਦਕੰਮ [x: ਪੂਰਨ੩੨] (y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { "
         "ਰੱਖ d: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = "
         "ਬੰਦਕੰਮ [y: ਪੂਰਨ੩੨] (z: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ y + z; }; "
         "ਵਾਪਸ x + d(0); }; ਵਾਪਸ c(22); }\n"),
        ("forward-worker",
         "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { "
         "ਰੱਖ c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ(ਜੋੜੋ, 20); "
         "ਵਾਪਸ c(22); }\n"
         "ਕੰਮ ਜੋੜੋ(x: ਪੂਰਨ੩੨, y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x + y; }\n"),
    ):
        source = work / f"native-closure-{name}.nirmal"
        source.write_text(source_text, encoding="utf-8")
        native = work / f"native-closure-{name}"
        reference = work / f"llvm-closure-{name}"
        compiled = subprocess.run([driver, "build", source, "--native", "-o", native],
                                  cwd=work, env=native_env, capture_output=True, timeout=10)
        assert compiled.returncode == 0, (name, compiled.stderr)
        compile("build", source, reference)
        assert execute(native, 42).stdout == execute(reference, 42).stdout

    # Shapes outside the native closure subset fail closed with no
    # output published: a plain function pointer (not a pair)
    # and a public worker address.
    for name, source in (
        ("fnptr", None),
        ("public-worker",
         "ਜਨਤਕ ਕੰਮ ਜੋੜੋ(x: ਪੂਰਨ੩੨, y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x + y; }\n"
         "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { "
         "ਰੱਖ c: ਬੰਦਕੰਮ<ਪੂਰਨ੩੨>(ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ = ਬੰਦਕੰਮ(ਜੋੜੋ, 20); "
         "ਵਾਪਸ c(22); }\n"),
    ):
        if source is None:
            source = root / "compiler/tests/fixtures/fnptr.nirmal"
        else:
            path = work / f"native-closure-reject-{name}.nirmal"
            path.write_text(source, encoding="utf-8")
            source = path
        rejected = work / f"native-closure-reject-{name}"
        refused = run("build", source, "--native", "-o", rejected,
                      ok=False, env=native_env)
        assert b"native backend does not support this IR" in refused.stderr, name
        assert not rejected.exists(), name

    # Malformed closure IR is refused by the backend itself, with
    # no partial ELF on stdout.
    closure_ir = subprocess.run(
        [installed / "nirmal-emitter", closure_fixture, "--driver-strict",
         "--entry", "ਮੁੱਖ"],
        cwd=work, env=native_env, capture_output=True, timeout=10)
    assert closure_ir.returncode == 42, closure_ir.stderr
    assert b"insertvalue { ptr,i32 } undef,ptr @f" in closure_ir.stdout
    assert b"insertvalue { ptr,%x } undef,ptr @f" in closure_ir.stdout
    assert re.search(rb"call i32 %t[0-9a-z]+\(i32 ", closure_ir.stdout)
    pair_lines = closure_ir.stdout.splitlines(keepends=True)
    complete_at = next(i for i, line in enumerate(pair_lines)
                       if b"insertvalue { ptr,i32 }" in line
                       and line.rstrip().endswith(b",1"))
    for name, mutated in (
        ("unknown-worker", re.sub(
            rb"(insertvalue \{ ptr,i32 \} undef,ptr @f)\d+",
            rb"\g<1>999", closure_ir.stdout, count=1)),
        ("public-worker", re.sub(
            rb"insertvalue \{ ptr,i32 \} undef,ptr @f\d+",
            b"insertvalue { ptr,i32 } undef,ptr @pub123",
            closure_ir.stdout, count=1)),
        ("callee-is-capture", re.sub(
            rb"(extractvalue \{ ptr,i32 \} %t[0-9a-z]+),0",
            rb"\g<1>,1", closure_ir.stdout, count=1)),
        ("missing-capture-insert",
         b"".join(pair_lines[:complete_at] + pair_lines[complete_at + 1:])),
    ):
        assert mutated != closure_ir.stdout, name
        malformed = work / f"native-closure-malformed-{name}.ll"
        malformed.write_bytes(mutated)
        refused = subprocess.run([native_backend, malformed], cwd=work,
                                 env=native_env, capture_output=True, timeout=10)
        assert refused.returncode == 2 and refused.stdout == b"", name

    # Public functions and cross-module calls compile on the
    # native backend: the entry module is emitted first and calls
    # public library definitions named @pub<hash>m<module-hash>,
    # including public-to-public, bool/i64/text/void results and a
    # seven-argument call that spills to the stack.
    public_lib = work / "public-lib.nirmal"
    public_lib.write_text(
        "ਮੋਡੀਊਲ ਹਿਸਾਬ;\n"
        "ਜਨਤਕ ਕੰਮ ਜੋੜੋ(x: ਪੂਰਨ੩੨, y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ x + y; }\n"
        "ਜਨਤਕ ਕੰਮ ਦੂਣਾ(x: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਜੋੜੋ(x, x); }\n"
        "ਜਨਤਕ ਕੰਮ ਠੀਕ(x: ਪੂਰਨ੩੨) -> ਤਰਕ { ਵਾਪਸ x == 42; }\n"
        "ਜਨਤਕ ਕੰਮ ਵੱਡਾ(x: ਪੂਰਨ੬੪) -> ਪੂਰਨ੬੪ { ਵਾਪਸ x + 1; }\n"
        "ਜਨਤਕ ਕੰਮ ਲੰਬਾਈਦੱਸ(s: ਲਿਖਤ) -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਲੰਬਾਈ(s); }\n"
        "ਜਨਤਕ ਕੰਮ ਸ਼ਬਦ() -> ਲਿਖਤ { ਵਾਪਸ \"ਸਤਿ\"; }\n"
        "ਜਨਤਕ ਕੰਮ ਕੁਝਨਹੀਂ() { }\n"
        "ਜਨਤਕ ਕੰਮ ਸੱਤ(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨, c: ਪੂਰਨ੩੨, d: ਪੂਰਨ੩੨, "
        "e: ਪੂਰਨ੩੨, f: ਪੂਰਨ੩੨, g: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ "
        "{ ਵਾਪਸ a + b + c + d + e + f + g; }\n",
        encoding="utf-8",
    )
    public_main = work / "public-main.nirmal"
    public_main.write_text(
        "ਮੋਡੀਊਲ ਪਰਖ;\nਵਰਤ ਹਿਸਾਬ;\n"
        "ਜਨਤਕ ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {\n"
        "    ਹਿਸਾਬ::ਕੁਝਨਹੀਂ();\n"
        "    ਜੇ ਹਿਸਾਬ::ਦੂਣਾ(21) != 42 || !ਹਿਸਾਬ::ਠੀਕ(42) { ਵਾਪਸ 1; }\n"
        "    ਜੇ ਹਿਸਾਬ::ਵੱਡਾ(41) != 42 { ਵਾਪਸ 2; }\n"
        "    ਜੇ ਹਿਸਾਬ::ਲੰਬਾਈਦੱਸ(ਹਿਸਾਬ::ਸ਼ਬਦ()) != 9 { ਵਾਪਸ 3; }\n"
        "    ਜੇ ਹਿਸਾਬ::ਸੱਤ(1, 2, 3, 4, 5, 6, 21) != 42 { ਵਾਪਸ 4; }\n"
        "    ਵਾਪਸ 42;\n}\n",
        encoding="utf-8",
    )
    public_prog = work / "public-prog"
    compiled = subprocess.run(
        [driver, "build", public_main, public_lib, "--native", "-o", public_prog],
        cwd=work, env=native_env, capture_output=True, timeout=10)
    assert compiled.returncode == 0, compiled.stderr
    execute(public_prog, 42)
    # An entry object exports the entry plus every public symbol
    # and links alone; a library object exports only the publics.
    public_obj = work / "public-entry.o"
    compiled = subprocess.run(
        [driver, "emit-obj", public_main, public_lib, "--native",
         "--entry", "ਮੁੱਖ", "-o", public_obj],
        cwd=work, env=native_env, capture_output=True, timeout=10)
    assert compiled.returncode == 0, compiled.stderr
    symbols = subprocess.check_output(["nm", "-g", "--defined-only", public_obj])
    names = {line.split()[-1] for line in symbols.splitlines()}
    assert b"_start" in names and len(names) == 9, names
    assert all(name == b"_start" or re.fullmatch(rb"pub\d+m\d+", name)
               for name in names), names
    assert subprocess.check_output(["nm", "-u", public_obj]) == b""
    public_linked = work / "public-linked"
    run("link", public_obj, "-o", public_linked)
    execute(public_linked, 42)
    public_lib_obj = work / "public-lib.o"
    compiled = subprocess.run(
        [driver, "emit-obj", public_lib, "--native", "-o", public_lib_obj],
        cwd=work, env=native_env, capture_output=True, timeout=10)
    assert compiled.returncode == 0, compiled.stderr
    symbols = subprocess.check_output(["nm", "-g", "--defined-only", public_lib_obj])
    names = {line.split()[-1] for line in symbols.splitlines()}
    assert len(names) == 8 and all(re.fullmatch(rb"pub\d+m\d+", name)
                                   for name in names), names
    assert subprocess.check_output(["nm", "-u", public_lib_obj]) == b""
    # Malformed public IR fails closed with no partial ELF:
    # undefined callee, wrong arity, wrong result kind, a hash
    # past the emitter bound, and a duplicated definition.
    public_ir = run("emit-ir", public_main, public_lib,
                    "--entry", "ਮੁੱਖ", "--clang", clang).stdout
    assert re.search(rb"define i32 @pub\d+m\d+\(", public_ir)
    pub_name = re.search(rb"@pub\d+m\d+", public_ir).group(0)
    pub_lines = public_ir.splitlines(keepends=True)
    text_define = next(i for i, line in enumerate(pub_lines)
                       if line.startswith(b"define %x @pub"))
    text_block = b"".join(pub_lines[text_define:text_define + 6])
    for name, mutated in (
        ("undefined", re.sub(rb"call i32 @pub\d+m\d+",
                             b"call i32 @pub999m999", public_ir, count=1)),
        ("arity", re.sub(rb"(call i32 @pub\d+m\d+\(i32 [^)]*)\)",
                         rb"\1,i32 1)", public_ir, count=1)),
        ("result", re.sub(rb"call i32 (@pub\d+m\d+)",
                          rb"call i64 \1", public_ir, count=1)),
        ("hash-bound", public_ir.replace(pub_name, b"@pub99999999m999")),
        ("duplicate", public_ir.replace(
            b"define i32 @main", text_block + b"define i32 @main", 1)),
    ):
        assert mutated != public_ir, name
        malformed = work / f"native-public-malformed-{name}.ll"
        malformed.write_bytes(mutated)
        refused = subprocess.run([native_backend, malformed], cwd=work,
                                 env=native_env, capture_output=True, timeout=10)
        assert refused.returncode == 2 and refused.stdout == b"", name

    wide_start = work / "wide-entry.nirmal"
    wide_start.write_text(
        "ਬਾਹਰੀ ਕੰਮ f(x: ਪੂਰਨ੬੪, y: ਪੂਰਨ੩੨) -> ਪੂਰਨ੬੪;\n"
        "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ x: ਪੂਰਨ੬੪ = 4294967316; ਰੱਖ z = f(x,22); "
        "ਜੇ z == 4294967338 { ਵਾਪਸ ਜਾਂਚਬਦਲੀ(z & 255); } ਨਹੀਂਤਾਂ { ਵਾਪਸ 1; } }\n",
        encoding="utf-8",
    )
    wide_obj = work / "wide-entry.o"
    binding = ("--entry", "ਮੁੱਖ", "--extern-symbol", "f=wide_provider")
    run("emit-obj", wide_start, "--native", *binding, "-o", wide_obj)
    provider_src = work / "wide-provider.c"
    provider_src.write_text("long wide_provider(long x, int y) { return x + y; }\n")
    provider_obj = work / "wide-provider.o"
    subprocess.run([clang, "-O2", "-ffreestanding", "-fno-ident", "-fno-addrsig",
                    "-fno-unwind-tables", "-fno-asynchronous-unwind-tables",
                    "-c", provider_src, "-o", provider_obj], check=True, timeout=15)
    wide_binary = work / "wide-linked"
    run("link", wide_obj, provider_obj, "-o", wide_binary)
    execute(wide_binary, 42)
    wide_ir = compile("emit-ir", wide_start, None, *binding).stdout
    assert wide_ir.count(b"declare i64 @wide_provider(i64,i32)") == 1
    mismatched_ir = work / "wide-mismatch.ll"
    mismatched_ir.write_bytes(wide_ir.replace(b"declare i64 @wide_provider(i64,i32)",
                                            b"declare i64 @wide_provider(i32,i32)"))
    refused = subprocess.run([native_backend, mismatched_ir, "--emit-object", "--with-entry"],
                             cwd=work, env=native_env, capture_output=True, timeout=10)
    assert refused.returncode == 2 and refused.stdout == b""

    # Hosted writes now have native runtime support. Exercise the real
    # output bytes, including the newline, and keep unknown imports rejected.
    hosted_output = work / "native-hosted-output"
    run("build", good, "--native", "-o", hosted_output, env=native_env)
    assert execute(hosted_output, 42).stdout == "ਸਤਿ\n".encode()
    assert b"INTERP" not in subprocess.check_output(["readelf", "-l", hosted_output])

    # The private IR reader must reject a false arm that reads an SSA value
    # defined only on the true arm, and must publish no partial ELF.
    branch_source = work / "non-dominating-branch.nirmal"
    branch_source.write_text(
        "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ x = 20; "
        "ਜੇ x > 40 { ਵਾਪਸ x | 7; } ਨਹੀਂਤਾਂ { ਵਾਪਸ 42; } }\n", encoding="utf-8"
    )
    branch_ir = subprocess.run(
        [installed / "nirmal-emitter", branch_source, "--driver-strict", "--entry", "ਮੁੱਖ"],
        cwd=work, env=native_env, capture_output=True, timeout=10
    )
    assert branch_ir.returncode == 42, branch_ir.stderr
    lhs = next(line.split(b"=", 1)[0] for line in branch_ir.stdout.splitlines() if b"=or i32 " in line)
    assert branch_ir.stdout.count(b"ret i32 42\n") == 1
    malformed_ir = work / "non-dominating-branch.ll"
    malformed_ir.write_bytes(branch_ir.stdout.replace(b"ret i32 42\n", b"ret i32 " + lhs + b"\n"))
    refused = subprocess.run([installed / "nirmal-native", malformed_ir], cwd=work,
                             env=native_env, capture_output=True, timeout=10)
    assert refused.returncode == 2 and refused.stdout == b""

    # With neither an entry store nor a false-arm store, the join must
    # refuse to read the potentially uninitialized address.
    join_source = work / "uninitialized-join.nirmal"
    join_source.write_text(
        "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ c = 1; ਬਦਲ x = 3; "
        "ਜੇ c > 2 { x = 42; } ਨਹੀਂਤਾਂ { x = 7; } ਵਾਪਸ x; }\n", encoding="utf-8"
    )
    join_ir = subprocess.run(
        [installed / "nirmal-emitter", join_source, "--driver-strict", "--entry", "ਮੁੱਖ"],
        cwd=work, env=native_env, capture_output=True, timeout=10
    )
    assert join_ir.returncode == 42, join_ir.stderr
    lines = join_ir.stdout.splitlines(keepends=True)
    stores = [line for line in lines if line.startswith((b"store i32 3,ptr ", b"store i32 7,ptr "))]
    assert len(stores) == 2 and stores[0].split(b",")[1] == stores[1].split(b",")[1]
    accepted_ir = work / "initialized-join.ll"
    accepted_ir.write_bytes(b"".join(line for line in lines if line != stores[0]))
    accepted = subprocess.run([installed / "nirmal-native", accepted_ir], cwd=work,
                              env=native_env, capture_output=True, timeout=10)
    assert accepted.returncode == 0 and accepted.stdout.startswith(b"\x7fELF")
    malformed_join = work / "uninitialized-join.ll"
    malformed_join.write_bytes(b"".join(line for line in lines if line not in stores))
    refused = subprocess.run([installed / "nirmal-native", malformed_join], cwd=work,
                             env=native_env, capture_output=True, timeout=10)
    assert refused.returncode == 2 and refused.stdout == b""

    # A store inside the body cannot initialize an address on the zero-trip exit.
    loop_source = work / "uninitialized-loop.nirmal"
    loop_source.write_text(
        "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ i = 1; ਬਦਲ x = 3; "
        "ਜਦਤੱਕ i < 1 { x = 42; i = i + 1; } ਵਾਪਸ x; }\n", encoding="utf-8"
    )
    loop_ir = subprocess.run(
        [installed / "nirmal-emitter", loop_source, "--driver-strict", "--entry", "ਮੁੱਖ"],
        cwd=work, env=native_env, capture_output=True, timeout=10
    )
    assert loop_ir.returncode == 42, loop_ir.stderr
    lines = loop_ir.stdout.splitlines(keepends=True)
    entry_stores = [line for line in lines if line.startswith(b"store i32 3,ptr ")]
    assert len(entry_stores) == 1
    malformed_loop = work / "uninitialized-loop.ll"
    malformed_loop.write_bytes(b"".join(line for line in lines if line != entry_stores[0]))
    refused = subprocess.run([installed / "nirmal-native", malformed_loop], cwd=work,
                             env=native_env, capture_output=True, timeout=10)
    assert refused.returncode == 2 and refused.stdout == b""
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

    # Exercise the final positive disp8 stack slot and the first disp32 slot.
    stack_source = work / "native-stack-displacements.nirmal"
    stack_binary = work / "native-stack-displacements"
    locals_source = " ".join(f"ਬਦਲ a{i}: ਪੂਰਨ੩੨ = {i};" for i in range(40))
    stack_source.write_text(f"ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {{ {locals_source} "
                            "ਵਾਪਸ a31 + a32 - a39 + 18; }\n", encoding="utf-8")
    run("build", stack_source, "--native", "-o", stack_binary, env=native_env)
    execute(stack_binary)

    # Constant divisors are strength-reduced in the native backend;
    # quotients and remainders must still satisfy n == (n / d) * d + n % d
    # for negative dividends and the i32 extremes, and the trapping
    # divisors (zero, and -1 with INT32_MIN) must still trap.
    const_div = work / "native-const-div.nirmal"
    const_div.write_text(
        "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ n: ਪੂਰਨ੩੨ = -100003; "
        "ਜਦਤੱਕ n <= 100003 { "
        "ਜੇ (n / 89) * 89 + n % 89 != n { ਵਾਪਸ 1; } "
        "ਜੇ (n / -13) * -13 + n % -13 != n { ਵਾਪਸ 2; } "
        "ਜੇ (n / 1000003) * 1000003 + n % 1000003 != n { ਵਾਪਸ 3; } "
        "n = n + 9973; } "
        "ਬਦਲ m: ਪੂਰਨ੩੨ = -2147483647 - 1; "
        "ਜੇ (m / 97) * 97 + m % 97 != m { ਵਾਪਸ 4; } "
        "ਜੇ m / -2147483648 != 1 || m % -2147483648 != 0 { ਵਾਪਸ 5; } "
        "ਬਦਲ p: ਪੂਰਨ੩੨ = 2147483647; "
        "ਜੇ (p / 2147483647) != 1 || p % 2147483647 != 0 { ਵਾਪਸ 6; } "
        "ਵਾਪਸ 42; }\n", encoding="utf-8")
    run("build", const_div, "--native", "-o", work / "native-const-div",
        env=native_env)
    execute(work / "native-const-div")

    # i64 constant divisors are strength-reduced the same way, and a
    # quotient/remainder pair on the same operands is computed once
    # (divmod fusion). Identity and remainder bounds must hold for
    # negative dividends, divisors past the imm32 range, and the
    # i64 extremes; trapping divisors must still trap.
    wide_div = work / "native-wide-const-div.nirmal"
    wide_div.write_text(
        "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ n: ਪੂਰਨ੬੪ = -100000000003; "
        "ਜਦਤੱਕ n <= 100000000003 { "
        "ਜੇ (n / 97) * 97 + n % 97 != n { ਵਾਪਸ 1; } "
        "ਜੇ (n / -1000003) * -1000003 + n % -1000003 != n { ਵਾਪਸ 2; } "
        "ਜੇ (n / 3037000500) * 3037000500 + n % 3037000500 != n "
        "{ ਵਾਪਸ 3; } "
        "n = n + 999999937; } "
        "ਬਦਲ m: ਪੂਰਨ੬੪ = -9223372036854775808; "
        "ਜੇ (m / 97) * 97 + m % 97 != m { ਵਾਪਸ 4; } "
        "ਜੇ (m / -9223372036854775808) != 1 || "
        "m % -9223372036854775808 != 0 { ਵਾਪਸ 5; } "
        "ਬਦਲ p: ਪੂਰਨ੬੪ = 9223372036854775807; "
        "ਜੇ (p / 9223372036854775807) != 1 || "
        "p % 9223372036854775807 != 0 { ਵਾਪਸ 6; } "
        "ਬਦਲ q: ਪੂਰਨ੬੪ = 1000; "
        "ਜੇ q > 500 { q = q / 97; } "
        "ਜੇ q != 10 || 1000 % 97 != 30 { ਵਾਪਸ 7; } "
        "ਵਾਪਸ 42; }\n", encoding="utf-8")
    run("build", wide_div, "--native", "-o",
        work / "native-wide-const-div", env=native_env)
    execute(work / "native-wide-const-div")
    for name, body in (
        ("wide-div-zero", "ਬਦਲ x: ਪੂਰਨ੬੪ = 5; ਵਾਪਸ ਜਾਂਚਬਦਲੀ(x / 0);"),
        ("wide-rem-zero", "ਬਦਲ x: ਪੂਰਨ੬੪ = 5; ਵਾਪਸ ਜਾਂਚਬਦਲੀ(x % 0);"),
        ("wide-div-min-neg-one",
         "ਬਦਲ x: ਪੂਰਨ੬੪ = -9223372036854775808; "
         "ਵਾਪਸ ਜਾਂਚਬਦਲੀ(x / -1);"),
        ("wide-rem-min-neg-one",
         "ਬਦਲ x: ਪੂਰਨ੬੪ = -9223372036854775808; "
         "ਵਾਪਸ ਜਾਂਚਬਦਲੀ(x % -1);"),
    ):
        trap_source = work / f"native-{name}.nirmal"
        trap_source.write_text(
            f"ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {{ {body} }}\n", encoding="utf-8")
        run("build", trap_source, "--native", "-o",
            work / f"native-{name}-bin", env=native_env)
        execute(work / f"native-{name}-bin", -signal.SIGILL)
    for name, body in (
        ("div-zero", "ਬਦਲ x: ਪੂਰਨ੩੨ = 5; ਵਾਪਸ x / 0;"),
        ("rem-zero", "ਬਦਲ x: ਪੂਰਨ੩੨ = 5; ਵਾਪਸ x % 0;"),
        ("div-min-neg-one", "ਬਦਲ x: ਪੂਰਨ੩੨ = -2147483647 - 1; ਵਾਪਸ x / -1;"),
        ("rem-min-neg-one", "ਬਦਲ x: ਪੂਰਨ੩੨ = -2147483647 - 1; ਵਾਪਸ x % -1;"),
    ):
        trap_source = work / f"native-{name}.nirmal"
        trap_source.write_text(
            f"ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {{ {body} }}\n", encoding="utf-8")
        run("build", trap_source, "--native", "-o", work / f"native-{name}-bin",
            env=native_env)
        execute(work / f"native-{name}-bin", -signal.SIGILL)

    # Small straight-line functions are inlined at direct call sites in
    # the native backend, with the checked-arithmetic guard fused into
    # a trap jump. Results and overflow traps must be unchanged, and
    # recursive or branching functions keep the normal call path.
    inline_source = work / "native-inline.nirmal"
    inline_source.write_text(
        "ਕੰਮ ਜੋੜ(ਅ: ਪੂਰਨ੩੨, ਬ: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਅ + ਬ; }\n"
        "ਕੰਮ ਵਰਗ(ਅ: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਬਦਲ x: ਪੂਰਨ੩੨ = ਅ + 1; "
        "ਵਾਪਸ x * x; }\n"
        "ਕੰਮ ਫਿਬ(ਅ: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਜੇ ਅ < 2 { ਵਾਪਸ ਅ; } "
        "ਵਾਪਸ ਫਿਬ(ਅ - 1) + ਫਿਬ(ਅ - 2); }\n"
        "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ ਕੁੱਲ: ਪੂਰਨ੩੨ = 0; "
        "ਬਦਲ i: ਪੂਰਨ੩੨ = 0; "
        "ਜਦਤੱਕ i < 1000 { ਕੁੱਲ = ਜੋੜ(ਕੁੱਲ, i % 7); i = ਜੋੜ(i, 1); } "
        "ਜੇ ਕੁੱਲ % 251 != 236 { ਵਾਪਸ 1; } "
        "ਜੇ ਵਰਗ(9) != 100 { ਵਾਪਸ 2; } "
        "ਜੇ ਫਿਬ(15) != 610 { ਵਾਪਸ 3; } "
        "ਜੇ ਜੋੜ(ਜੋੜ(1, 2), ਜੋੜ(3, 4)) != 10 { ਵਾਪਸ 4; } "
        "ਵਾਪਸ 42; }\n", encoding="utf-8")
    run("build", inline_source, "--native", "-o", work / "native-inline",
        env=native_env)
    execute(work / "native-inline")
    for name, body in (
        ("inline-add-overflow",
         "ਬਦਲ x: ਪੂਰਨ੩੨ = 2147483647; ਵਾਪਸ ਜੋੜ(x, 1);"),
        ("inline-mul-overflow", "ਵਾਪਸ ਵਰਗ(100000);"),
    ):
        trap_source = work / f"native-{name}.nirmal"
        trap_source.write_text(
            "ਕੰਮ ਜੋੜ(ਅ: ਪੂਰਨ੩੨, ਬ: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਅ + ਬ; }\n"
            "ਕੰਮ ਵਰਗ(ਅ: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਬਦਲ x: ਪੂਰਨ੩੨ = ਅ + 1; "
            "ਵਾਪਸ x * x; }\n"
            f"ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {{ {body} }}\n", encoding="utf-8")
        run("build", trap_source, "--native", "-o",
            work / f"native-{name}-bin", env=native_env)
        execute(work / f"native-{name}-bin", -signal.SIGILL)
    # Hot integer locals are register-allocated in callee-saved
    # registers by the native backend. They must survive loops,
    # branch merges and recursive calls (save/restore), so the
    # recursive and iterative computations must agree exactly.
    regalloc = work / "native-regalloc.nirmal"
    regalloc.write_text(
        "ਕੰਮ ਡੂੰਘਾ(n: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ {"
        " ਬਦਲ a: ਪੂਰਨ੩੨ = n; ਬਦਲ b: ਪੂਰਨ੩੨ = n + 1;"
        " ਬਦਲ c: ਪੂਰਨ੩੨ = n + 2; ਬਦਲ i: ਪੂਰਨ੩੨ = 0;"
        " ਜਦਤੱਕ i < 10 { a = a + b; b = b + c; c = c + 1; i = i + 1; }"
        " ਜੇ n <= 0 { ਵਾਪਸ a + b + c; }"
        " ਬਦਲ r: ਪੂਰਨ੩੨ = ਡੂੰਘਾ(n - 1);"
        " ਵਾਪਸ (r + a + b + c) % 999983; }\n"
        "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {"
        " ਬਦਲ total: ਪੂਰਨ੩੨ = 0; ਬਦਲ i: ਪੂਰਨ੩੨ = 1;"
        " ਜਦਤੱਕ i <= 1000 { total = total + i; i = i + 1; }"
        " ਜੇ total != 500500 { ਵਾਪਸ 1; }"
        " ਬਦਲ x: ਪੂਰਨ੩੨ = 0; ਬਦਲ y: ਪੂਰਨ੩੨ = 1; ਬਦਲ j: ਪੂਰਨ੩੨ = 0;"
        " ਜਦਤੱਕ j < 10000 {"
        "  ਜੇ j % 2 == 0 { x = x + 3; } ਨਹੀਂਤਾਂ { x = x + 5; }"
        "  ਜੇ j % 3 == 0 { y = y + x % 89; }"
        "  ਜੇ y > 1000000000 { y = y % 999983; }"
        "  j = j + 1; }"
        " ਜੇ x != 40000 { ਵਾਪਸ 2; }"
        " ਬਦਲ expect: ਪੂਰਨ੩੨ = 0; ਬਦਲ n: ਪੂਰਨ੩੨ = 0;"
        " ਜਦਤੱਕ n <= 200 {"
        "  ਬਦਲ a: ਪੂਰਨ੩੨ = n; ਬਦਲ b: ਪੂਰਨ੩੨ = n + 1;"
        "  ਬਦਲ c: ਪੂਰਨ੩੨ = n + 2; ਬਦਲ k: ਪੂਰਨ੩੨ = 0;"
        "  ਜਦਤੱਕ k < 10 { a = a + b; b = b + c; c = c + 1; k = k + 1; }"
        "  expect = (expect + a + b + c) % 999983;"
        "  n = n + 1; }"
        " ਜੇ ਡੂੰਘਾ(200) != expect { ਵਾਪਸ 3; }"
        " ਵਾਪਸ 42; }\n", encoding="utf-8")
    run("build", regalloc, "--native", "-o", work / "native-regalloc-bin",
        env=native_env)
    execute(work / "native-regalloc-bin")
    # SSA temporaries are register-allocated in caller-saved pool
    # registers with deferred slot stores. Multi-use temps, temps
    # live across branch arms and call argument setup (including a
    # seventh stack argument), and i64 temps must all agree with a
    # plain recomputation; checked-overflow traps still trap.
    ssa_regalloc = work / "native-ssa-regalloc.nirmal"
    ssa_regalloc.write_text(
        "ਕੰਮ ਜੋੜ7(ਅ: ਪੂਰਨ੩੨, ਬ: ਪੂਰਨ੩੨, ਸ: ਪੂਰਨ੩੨, ਦ: ਪੂਰਨ੩੨,"
        " ਹ: ਪੂਰਨ੩੨, ਕ: ਪੂਰਨ੩੨, ਖ: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ {"
        " ਵਾਪਸ ਅ + ਬ * 2 + ਸ * 3 + ਦ * 4 + ਹ * 5 + ਕ * 6 + ਖ * 7; }\n"
        "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {"
        " ਬਦਲ total: ਪੂਰਨ੩੨ = 0; ਬਦਲ expect: ਪੂਰਨ੩੨ = 0;"
        " ਬਦਲ i: ਪੂਰਨ੩੨ = 1;"
        " ਜਦਤੱਕ i <= 5000 {"
        "  ਬਦਲ a: ਪੂਰਨ੩੨ = i * 3; ਬਦਲ b: ਪੂਰਨ੩੨ = a + i;"
        "  ਜੇ b % 2 == 0 { total = total + b + a; }"
        "  ਨਹੀਂਤਾਂ { total = total + b - a; }"
        "  total = total + ਜੋੜ7(i, i + 1, i + 2, i + 3, i + 4, i + 5, i + 6);"
                "  ਜੇ total > 100000000 { total = total % 1000003; }"
        "  i = i + 1; }"
        " ਬਦਲ j: ਪੂਰਨ੩੨ = 1;"
        " ਜਦਤੱਕ j <= 5000 {"
        "  ਬਦਲ a: ਪੂਰਨ੩੨ = j * 3; ਬਦਲ b: ਪੂਰਨ੩੨ = a + j;"
        "  ਜੇ b % 2 == 0 { expect = expect + b + a; }"
        "  ਨਹੀਂਤਾਂ { expect = expect + b - a; }"
        "  expect = expect + j + (j + 1) * 2 + (j + 2) * 3 + (j + 3) * 4"
        "   + (j + 4) * 5 + (j + 5) * 6 + (j + 6) * 7;"
        "  ਜੇ expect > 100000000 { expect = expect % 1000003; }"
        "  j = j + 1; }"
        " ਜੇ total != expect { ਵਾਪਸ 1; }"
                " ਵਾਪਸ 42; }\n", encoding="utf-8")
    run("build", ssa_regalloc, "--native", "-o",
        work / "native-ssa-regalloc-bin", env=native_env)
    execute(work / "native-ssa-regalloc-bin")
    # Power-of-two divisors use bias-and-shift in both widths, and a
    # compare directly feeding a branch jumps on the compare flags;
    # the materialized Boolean must still serve later uses, and the
    # i64 trapping divisors must still trap.
    pow2_div = work / "native-pow2-div.nirmal"
    pow2_div.write_text(
        "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ n: ਪੂਰਨ੩੨ = -100003; "
        "ਜਦਤੱਕ n <= 100003 { "
        "ਜੇ (n / 2) * 2 + n % 2 != n { ਵਾਪਸ 1; } "
        "ਜੇ (n / -8) * -8 + n % -8 != n { ਵਾਪਸ 2; } "
        "ਜੇ (n / 65536) * 65536 + n % 65536 != n { ਵਾਪਸ 3; } "
        "ਬਦਲ ਅ: ਪੂਰਨ੩੨ = n; ਬਦਲ ਕਦਮ: ਪੂਰਨ੩੨ = 0; "
        "ਜਦਤੱਕ ਅ > 1 && ਕਦਮ < 500 { "
        "ਜੇ ਅ % 2 == 0 { ਅ = ਅ / 2; } ਨਹੀਂਤਾਂ { ਅ = ਅ * 3 + 1; } "
        "ਕਦਮ = ਕਦਮ + 1; } "
        "ਬਦਲ ਵੱਡਾ: ਤਰਕ = n % 97 > 50; "
        "ਜੇ ਵੱਡਾ { ਜੇ !ਵੱਡਾ { ਵਾਪਸ 4; } } "
        "ਨਹੀਂਤਾਂ { ਜੇ ਵੱਡਾ { ਵਾਪਸ 5; } } "
        "n = n + 9973; } "
        "ਬਦਲ m: ਪੂਰਨ੩੨ = -2147483647 - 1; "
        "ਜੇ (m / -1073741824) * -1073741824 + m % -1073741824 != m { ਵਾਪਸ 6; } "
        "ਬਦਲ w: ਪੂਰਨ੬੪ = -9223372036854775807 - 1; "
        "ਜੇ (w / 4611686018427387904) * 4611686018427387904 + "
        "w % 4611686018427387904 != w { ਵਾਪਸ 7; } "
        "ਜੇ w / (-9223372036854775807 - 1) != 1 || "
        "w % (-9223372036854775807 - 1) != 0 { ਵਾਪਸ 8; } "
        "ਬਦਲ v: ਪੂਰਨ੬੪ = -1000000007; "
        "ਜੇ (v / -4294967296) * -4294967296 + v % -4294967296 != v { ਵਾਪਸ 9; } "
        "ਵਾਪਸ 42; }\n", encoding="utf-8")
    run("build", pow2_div, "--native", "-o", work / "native-pow2-div",
        env=native_env)
    execute(work / "native-pow2-div")
    for name, body in (
        ("div64-zero", "ਬਦਲ x: ਪੂਰਨ੬੪ = 5; ਵਾਪਸ ਜਾਂਚਬਦਲੀ(x / 0);"),
        ("rem64-zero", "ਬਦਲ x: ਪੂਰਨ੬੪ = 5; ਵਾਪਸ ਜਾਂਚਬਦਲੀ(x % 0);"),
        ("div64-min-neg-one",
         "ਬਦਲ x: ਪੂਰਨ੬੪ = -9223372036854775807 - 1; ਵਾਪਸ ਜਾਂਚਬਦਲੀ(x / -1);"),
        ("rem64-min-neg-one",
         "ਬਦਲ x: ਪੂਰਨ੬੪ = -9223372036854775807 - 1; ਵਾਪਸ ਜਾਂਚਬਦਲੀ(x % -1);"),
    ):
        trap_source = work / f"native-{name}.nirmal"
        trap_source.write_text(
            f"ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {{ {body} }}\n", encoding="utf-8")
        run("build", trap_source, "--native", "-o", work / f"native-{name}-bin",
            env=native_env)
        execute(work / f"native-{name}-bin", -signal.SIGILL)
    # Compare-and-branch fusion: a comparison or checked-arithmetic
    # overflow flag used only by the following branch is consumed
    # directly from the flags. Every predicate, short-circuit
    # combinations, a comparison value used twice (which must stay
    # materialized), constant folding into a literal slot, and the
    # overflow traps must keep their exact meaning.
    fusion = work / "native-branch-fusion.nirmal"
    fusion.write_text(
        "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ ਕੁੱਲ: ਪੂਰਨ੩੨ = 0; "
        "ਬਦਲ i: ਪੂਰਨ੩੨ = -5000; "
        "ਜਦਤੱਕ i <= 5000 { "
        "ਜੇ i == 123 { ਕੁੱਲ = ਕੁੱਲ + 1; } "
        "ਜੇ i != 123 { ਕੁੱਲ = ਕੁੱਲ + 2; } "
        "ਜੇ i < -123 { ਕੁੱਲ = ਕੁੱਲ + 3; } "
        "ਜੇ i <= -123 { ਕੁੱਲ = ਕੁੱਲ + 4; } "
        "ਜੇ i > 123 { ਕੁੱਲ = ਕੁੱਲ + 5; } "
        "ਜੇ i >= 123 { ਕੁੱਲ = ਕੁੱਲ + 6; } "
        "ਜੇ (i > 0 && i % 3 == 0) || (i < 0 && i % 5 == 0) "
        "{ ਕੁੱਲ = ਕੁੱਲ + 7; } "
        "ਰੱਖ ਵੱਡਾ: ਤਰਕ = i > 0; "
        "ਜੇ ਵੱਡਾ { ਕੁੱਲ = ਕੁੱਲ + 8; } "
        "ਜੇ ਵੱਡਾ { ਕੁੱਲ = ਕੁੱਲ + 9; } ਨਹੀਂਤਾਂ { ਕੁੱਲ = ਕੁੱਲ + 10; } "
        "ਕੁੱਲ = ਕੁੱਲ + i / (6 + 7) + i % (90 + 7); "
        "ਜੇ ਕੁੱਲ > 500 + 999999500 { ਕੁੱਲ = ਕੁੱਲ % (1000000 + 3); } "
        "ਜੇ ਕੁੱਲ < -1000000000 { ਕੁੱਲ = ਕੁੱਲ % 1000003; } "
        "i = i + 7; } "
        "ਜੇ ਕੁੱਲ % 251 != 198 { ਵਾਪਸ 1; } "
        "ਵਾਪਸ 42; }\n", encoding="utf-8")
    run("build", fusion, "--native", "-o", work / "native-branch-fusion",
        env=native_env)
    execute(work / "native-branch-fusion")
    for name, body in (
        ("add-overflow", "ਬਦਲ x: ਪੂਰਨ੩੨ = 2147483647; ਵਾਪਸ x + 1;"),
        ("sub-overflow", "ਬਦਲ x: ਪੂਰਨ੩੨ = -2147483647 - 1; ਵਾਪਸ x - 1;"),
        ("mul-overflow", "ਬਦਲ x: ਪੂਰਨ੩੨ = 100000; ਵਾਪਸ x * x;"),
        ("mul-range-overflow",
         "ਬਦਲ x: ਪੂਰਨ੩੨ = 400000000; ਵਾਪਸ x * 7;"),
    ):
        trap_source = work / f"native-{name}.nirmal"
        trap_source.write_text(
            f"ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {{ {body} }}\n", encoding="utf-8")
        run("build", trap_source, "--native", "-o", work / f"native-{name}-bin",
            env=native_env)
        execute(work / f"native-{name}-bin", -signal.SIGILL)

    # Keep both integer widths and two differently aligned storage objects
    # live across calls. The initial reads exercise loader zero-fill.
    storage_source = (
        "ਅਸੁਰੱਖਿਅਤ ਬਦਲ words: [ਪੂਰਨ੩੨; 3];\n"
        "ਅਸੁਰੱਖਿਅਤ ਬਦਲ longs: [ਪੂਰਨ੬੪; 2];\n"
        "ਕੰਮ f(idx: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਅਸੁਰੱਖਿਅਤ { "
        "ਰੱਖ initial = words[0] + ਜਾਂਚਬਦਲੀ(longs[0]); "
        "words[idx] = 40; longs[idx] = 4294967298; "
        "ਵਾਪਸ initial + words[idx] + ਜਾਂਚਬਦਲੀ(longs[1] & 255); } }\n"
    )
    for index, result in ((1, 42), (2, -signal.SIGILL), (-1, -signal.SIGILL)):
        source = work / f"native-storage-{index}.nirmal"
        source.write_text(storage_source +
                          f"ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {{ ਵਾਪਸ f({index}); }}\n", encoding="utf-8")
        direct = work / f"native-storage-direct-{index}"
        obj = work / f"native-storage-{index}.o"
        linked = work / f"native-storage-linked-{index}"
        reference = work / f"llvm-storage-{index}"
        run("build", source, "--native", "--single-core", "-o", direct, env=native_env)
        run("emit-obj", source, "--native", "--single-core", "--entry", "ਮੁੱਖ", "-o", obj,
            env=native_env)
        run("link", obj, "-o", linked, env=native_env)
        compile("build", source, reference, "--single-core", "-O2")
        for candidate in (direct, linked, reference):
            execute(candidate, result)
        assert b"NOBITS" in subprocess.check_output(["readelf", "-WS", obj])
        assert b"R_X86_64_PC32" in subprocess.check_output(["readelf", "-Wr", obj])
        for candidate in (direct, linked):
            assert b"RWE" not in subprocess.check_output(["readelf", "-Wl", candidate])
        if index == -1:
            # Deliberately weaken the input IR's guard. Address generation must
            # still trap on the negative index before it forms the pointer.
            unchecked = work / "storage-weakened-guard.ll"
            llvm_ir = compile("emit-ir", source, None, "--entry", "ਮੁੱਖ", "--single-core").stdout
            assert b"icmp uge i32" in llvm_ir
            unchecked.write_bytes(llvm_ir.replace(b"icmp uge i32", b"icmp eq i32"))
            guarded = work / "native-storage-own-guard"
            guarded.write_bytes(subprocess.check_output([native_backend, unchecked], env=native_env))
            guarded.chmod(0o700)
            execute(guarded, -signal.SIGILL)

    bool_storage = (
        "ਅਸੁਰੱਖਿਅਤ ਬਦਲ flags: [ਤਰਕ; 3];\n"
        "ਕੰਮ f(idx: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਅਸੁਰੱਖਿਅਤ { "
        "flags[0] = ਸੱਚ; flags[2] = ਸੱਚ; "
        "ਬਦਲ value: ਤਰਕ = flags[0]; flags[idx] = !value; "
        "ਜੇ flags[2] { ਵਾਪਸ 42; } ਨਹੀਂਤਾਂ { ਵਾਪਸ 9; } } }\n"
    )
    for index, expected in ((1, 42), (2, 9), (3, -signal.SIGILL), (-1, -signal.SIGILL)):
        source = work / f"boolean-storage-{index}.nirmal"
        source.write_text(bool_storage +
                          f"ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {{ ਵਾਪਸ f({index}); }}\n", encoding="utf-8")
        native = work / f"boolean-native-{index}"
        obj = work / f"boolean-storage-{index}.o"
        linked = work / f"boolean-linked-{index}"
        reference = work / f"boolean-llvm-{index}"
        run("build", source, "--single-core", "--native", "-o", native, env=native_env)
        run("emit-obj", source, "--single-core", "--native", "--entry", "ਮੁੱਖ", "-o", obj, env=native_env)
        run("link", obj, "-o", linked, env=native_env)
        compile("build", source, reference, "--single-core", "-O2")
        for candidate in (native, linked, reference):
            execute(candidate, expected)

    wrong_width = work / "boolean-wrong-element-width.ll"
    llvm_ir = compile("emit-ir", source, None, "--single-core", "--entry", "ਮੁੱਖ").stdout
    assert b"load i1,ptr @g0" in llvm_ir
    wrong_width.write_bytes(llvm_ir.replace(b"load i1,ptr @g0", b"load i32,ptr @g0"))
    refused = subprocess.run([native_backend, wrong_width], env=native_env, capture_output=True, timeout=10)
    assert refused.returncode == 2 and not refused.stdout

    mixed_abi = (
        "ਅਸੁਰੱਖਿਅਤ ਬਦਲ cells: [ਤਰਕ; 2];\n"
        "ਕੰਮ set(x: ਤਰਕ) { ਅਸੁਰੱਖਿਅਤ { cells[1] = x; } }\n"
        "ਕੰਮ choose(a: ਤਰਕ, b: ਪੂਰਨ੬੪, c: ਪੂਰਨ੩੨, d: ਤਰਕ, e: ਪੂਰਨ੬੪, f: ਤਰਕ) -> ਤਰਕ { "
        "ਜੇ b + e == 4294967298 { ਵਾਪਸ !a == f; } ਨਹੀਂਤਾਂ { ਵਾਪਸ d; } }\n"
    )
    for boolean, expected in (("ਸੱਚ", 42), ("ਝੂਠ", 1)):
        source = work / f"native-mixed-abi-{boolean}.nirmal"
        source.write_text(mixed_abi +
                          "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { "
                          "ਰੱਖ b: ਪੂਰਨ੬੪ = 4294967296; ਰੱਖ e: ਪੂਰਨ੬੪ = 2; "
                          f"set(choose(ਝੂਠ,b,13,ਝੂਠ,e,{boolean})); "
                          "ਅਸੁਰੱਖਿਅਤ { ਜੇ cells[1] { ਵਾਪਸ 42; } ਨਹੀਂਤਾਂ { ਵਾਪਸ 1; } } }\n",
                          encoding="utf-8")
        direct = work / f"native-mixed-direct-{expected}"
        obj = work / f"native-mixed-abi-{expected}.o"
        linked = work / f"native-mixed-linked-{expected}"
        reference = work / f"llvm-mixed-abi-{expected}"
        run("build", source, "--single-core", "--native", "-o", direct, env=native_env)
        run("emit-obj", source, "--single-core", "--native", "--entry", "ਮੁੱਖ", "-o", obj, env=native_env)
        run("link", obj, "-o", linked, env=native_env)
        compile("build", source, reference, "--single-core", "-O2")
        for candidate in (direct, linked, reference):
            execute(candidate, expected)

    valid_abi = compile("emit-ir", source, None, "--single-core", "--entry", "ਮੁੱਖ").stdout
    assert b"call void @f0(i1 " in valid_abi and b"define internal void @f0(" in valid_abi
    invalid_abis = (
        valid_abi.replace(b"call void @f0(i1 ", b"call void @f0(i32 ", 1),
        valid_abi.replace(b"define internal void @f0(", b"define internal noundef i32 @f0(", 1)
                 .replace(b"ret void\n", b"ret i32 0\n", 1),
    )
    for i, invalid_abi in enumerate(invalid_abis):
        malformed = work / f"native-bad-abi-{i}.ll"
        malformed.write_bytes(invalid_abi)
        rejected = subprocess.run([native_backend, malformed, "--emit-object", "--with-entry"],
                                  env=native_env, capture_output=True, timeout=10)
        assert rejected.returncode == 2 and not rejected.stdout

    # The tail contains a UTF-8 continuation byte, a newline, quote and backslash.
    text_literal = 'ਇੱਕ\\n\\"\\\\'
    decoded = 'ਇੱਕ\n"\\'.encode()
    for name, literal, data, index in (
        ("first", text_literal, decoded, 0),
        ("continuation", text_literal, decoded, 1),
        ("last", text_literal, decoded, len(decoded) - 1),
        ("past-end", text_literal, decoded, len(decoded)),
        ("negative", text_literal, decoded, -1),
        ("empty", "", b"", 0),
    ):
        source = work / f"native-text-{name}.nirmal"
        source.write_text(
            "ਅਸੁਰੱਖਿਅਤ ਬਦਲ cells: [ਪੂਰਨ੩੨; 1];\n"
            f'ਕੰਮ byte_at(i: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ {{ ਰੱਖ t = "{literal}"; '
            "ਅਸੁਰੱਖਿਅਤ { cells[0] = ਲੰਬਾਈ(t); "
            "ਵਾਪਸ (cells[0] + ਬਾਈਟ(t,i)) & 255; } }\n"
            f"ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {{ ਵਾਪਸ byte_at({index}); }}\n", encoding="utf-8",
        )
        direct = work / f"text-direct-{name}"
        obj = work / f"text-{name}.o"
        linked = work / f"text-linked-{name}"
        reference = work / f"text-llvm-{name}"
        run("build", source, "--single-core", "--native", "-o", direct, env=native_env)
        run("emit-obj", source, "--single-core", "--native", "--entry", "ਮੁੱਖ", "-o", obj, env=native_env)
        run("link", obj, "-o", linked, env=native_env)
        compile("build", source, reference, "--single-core", "-O2")
        expected = (len(data) + (data[index] if 0 <= index < len(data) else -1)) & 255
        for candidate in (direct, linked, reference):
            execute(candidate, expected)
        assert b".rodata" in subprocess.check_output(["readelf", "-Wr", obj])
        for executable in (direct, linked):
            elf = executable.read_bytes()
            count = int.from_bytes(elf[56:58], "little")
            perms = [int.from_bytes(elf[at + 4:at + 8], "little")
                     for at in range(64, 64 + count * 56, 56)
                     if elf[at:at + 4] == b"\x01\0\0\0"]
            assert perms == [5, 4, 6], (executable, perms)
        if data:
            assert data in obj.read_bytes()
            assert data in direct.read_bytes()

    good_text_ir = compile("emit-ir", source, None, "--single-core", "--entry", "ਮੁੱਖ").stdout
    literal_input = work / "native-sparse-literal.ll"
    literal_input.write_bytes(good_text_ir)
    baseline_literal = subprocess.run([native_backend, literal_input, "--emit-object", "--with-entry"],
                                      env=native_env, capture_output=True, timeout=10)
    assert baseline_literal.returncode == 0
    for label, accepted in ((4095, True), (4096, False)):
        renamed, replacements = re.subn(rb"@s0\b", b"@s" + str(label).encode(), good_text_ir)
        assert replacements >= 2
        literal_input.write_bytes(renamed)
        emitted = subprocess.run([native_backend, literal_input, "--emit-object", "--with-entry"],
                                 env=native_env, capture_output=True, timeout=10)
        if accepted:
            assert emitted.returncode == 0 and emitted.stdout == baseline_literal.stdout
        else:
            assert emitted.returncode == 2 and not emitted.stdout

    write_probe = work / "native-hosted-write.nirmal"
    write_probe.write_text(
        'ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਲਿਖੋ("*"); ਰੱਖ t = ਟੁਕੜਾ("x*",1,1); ਲਿਖੋ(t); ਵਾਪਸ 42; }\n',
        encoding="utf-8",
    )
    write_provider = work / "native-hosted-write-provider.c"
    write_provider.write_text(
        "int nirmal_write(const unsigned char *data, int len) {\n"
        "    long result = 1;\n"
        '    __asm__ volatile ("syscall" : "+a"(result) : "D"(1L), "S"(data), "d"((long)len) '
        ': "rcx", "r11", "memory");\n'
        "    return (int)result;\n}\n"
        "const unsigned char *nirmal_arg(int index, int *len) {\n"
        "    static const unsigned char byte = 42;\n"
        "    *len = index == 1 ? -1 : index == 3 ? 0 : 1;\n"
        "    return index >= 2 ? (const unsigned char *)0 : &byte;\n"
        "}\n",
        encoding="utf-8",
    )
    write_obj = write_probe.with_suffix(".o")
    write_provider_obj = write_provider.with_suffix(".o")
    write_exe = write_probe.with_suffix(".native")
    run("emit-obj", write_probe, "--native", "--entry", "ਮੁੱਖ", "-o", write_obj, env=native_env)
    subprocess.run([clang, "-O2", "-fPIE", "-ffreestanding", "-fno-ident",
                    "-fno-asynchronous-unwind-tables", "-fno-unwind-tables",
                    "-fno-addrsig", "-c", write_provider, "-o", write_provider_obj], check=True, timeout=15)
    run("link", write_obj, write_provider_obj, "-o", write_exe, env=native_env)
    assert execute(write_exe).stdout == b"**"

    discarded_result = work / "native-discarded-results.nirmal"
    discarded_result.write_text(
        "ਅਸੁਰੱਖਿਅਤ ਬਦਲ cell: [ਪੂਰਨ੩੨; 1];\n"
        "ਕੰਮ set() -> ਤਰਕ { ਅਸੁਰੱਖਿਅਤ { cell[0] = 30; } ਵਾਪਸ ਸੱਚ; }\n"
        'ਕੰਮ add() -> ਲਿਖਤ { ਅਸੁਰੱਖਿਅਤ { cell[0] = cell[0] + 12; } ਵਾਪਸ "done"; }\n'
        "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { set(); add(); ਅਸੁਰੱਖਿਅਤ { ਵਾਪਸ cell[0]; } }\n",
        encoding="utf-8",
    )
    discarded_exe = discarded_result.with_suffix(".native")
    run("build", discarded_result, "--native", "--single-core", "-o", discarded_exe, env=native_env)
    execute(discarded_exe)

    for index, expected in ((0, 42), (1, -signal.SIGILL), (2, -signal.SIGILL), (3, 255)):
        arg_probe = work / f"native-hosted-arg-{index}.nirmal"
        arg_probe.write_text(
            f"ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {{ ਰੱਖ text = ਦਲੀਲ({index}); ਵਾਪਸ ਬਾਈਟ(text, 0) & 255; }}\n",
            encoding="utf-8",
        )
        arg_obj = arg_probe.with_suffix(".o")
        arg_exe = arg_probe.with_suffix(".native")
        run("emit-obj", arg_probe, "--native", "--entry", "ਮੁੱਖ", "-o", arg_obj, env=native_env)
        run("link", arg_obj, write_provider_obj, "-o", arg_exe, env=native_env)
        execute(arg_exe, expected)

    for i, malformed in enumerate((
        good_text_ir.replace(b'[0 x i8] c""', b'[1 x i8] c""', 1),
        good_text_ir.replace(b'[0 x i8] c""', b'[1 x i8] c"\\Q0"', 1),
    )):
        bad_text = work / f"bad-native-text-{i}.ll"
        assert malformed != good_text_ir
        bad_text.write_bytes(malformed)
        rejected = subprocess.run([native_backend, bad_text], env=native_env, capture_output=True, timeout=10)
        assert rejected.returncode == 2 and not rejected.stdout

    text_calls = (
        "ਕੰਮ choose(flag: ਪੂਰਨ੩੨, a: ਲਿਖਤ, wide: ਪੂਰਨ੬੪, b: ਲਿਖਤ) -> ਲਿਖਤ { "
        "ਜੇ flag == 0 { ਵਾਪਸ a; } ਨਹੀਂਤਾਂ { ਵਾਪਸ b; } }\n"
        "ਕੰਮ count_bytes(text: ਲਿਖਤ, index: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { "
        "ਵਾਪਸ (ਲੰਬਾਈ(text) + ਬਾਈਟ(text,index)) & 255; }\n"
    )
    for name, flag, index, expected in (
        ("first", 0, 1, 186),
        ("second", 1, 2, 153),
        ("past-end", 0, 18, 17),
        ("negative", 0, -1, 17),
        ("empty", 1, 0, 255),
    ):
        source = work / f"text-call-{name}.nirmal"
        alternative = "" if name == "empty" else "ਖ"
        source.write_text(
            text_calls + "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ wide: ਪੂਰਨ੬੪ = 4294967296; "
            f'ਰੱਖ message = choose({flag},"ਪੰਜਾਬੀ",wide,"{alternative}"); '
            f"ਵਾਪਸ count_bytes(message,{index}); }}\n", encoding="utf-8",
        )
        direct = work / f"text-call-direct-{name}"
        obj = work / f"text-call-{name}.o"
        linked = work / f"text-call-linked-{name}"
        reference = work / f"text-call-llvm-{name}"
        run("build", source, "--native", "-o", direct, env=native_env)
        run("emit-obj", source, "--native", "--entry", "ਮੁੱਖ", "-o", obj, env=native_env)
        run("link", obj, "-o", linked, env=native_env)
        compile("build", source, reference, "-O2")
        for candidate in (direct, linked, reference):
            execute(candidate, expected)

    text_call_ir = compile("emit-ir", source, None, "--entry", "ਮੁੱਖ").stdout
    bad_text_call = work / "native-text-call-wrong-width.ll"
    assert b"call %x @f0(i32 1," in text_call_ir
    bad_text_call.write_bytes(text_call_ir.replace(b"call %x @f0(i32 1,", b"call %x @f0(i64 1,", 1))
    rejected = subprocess.run([native_backend, bad_text_call], env=native_env, capture_output=True, timeout=10)
    assert rejected.returncode == 2 and not rejected.stdout

    stacked_text_args = work / "native-text-stacked-arguments.nirmal"
    stacked_text_args.write_text(
        'ਕੰਮ f(a: ਲਿਖਤ, b: ਲਿਖਤ, c: ਲਿਖਤ, d: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਲੰਬਾਈ(a) + d; }\n'
        'ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ f("x","y","z",41); }\n', encoding="utf-8",
    )
    compile("build", stacked_text_args, work / "llvm-text-stacked", "-O2")
    execute(work / "llvm-text-stacked")
    native_stacked = work / "native-text-stacked"
    run("build", stacked_text_args, "--native", "-o", native_stacked, env=native_env)
    execute(native_stacked)

    mixed_stacked_args = work / "native-mixed-stacked-arguments.nirmal"
    mixed_stacked_args.write_text(
        "ਕੰਮ f(a: ਪੂਰਨ੩੨,b: ਪੂਰਨ੩੨,c: ਪੂਰਨ੩੨,d: ਪੂਰਨ੩੨,e: ਪੂਰਨ੩੨,"
        "text: ਲਿਖਤ, sixth: ਪੂਰਨ੩੨, ok: ਤਰਕ, wide: ਪੂਰਨ੬੪) -> ਪੂਰਨ੩੨ { "
        "ਜੇ !ok || wide != 4294967338 { ਵਾਪਸ 7; } "
        "ਵਾਪਸ a+b+c+d+e+sixth+ਲੰਬਾਈ(text); }\n"
        'ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ text = "ਪੰਜਾਬੀ"; ਰੱਖ wide: ਪੂਰਨ੬੪ = 4294967338; '
        "ਵਾਪਸ f(1,2,3,4,5,text,9,ਸੱਚ,wide); }\n",
        encoding="utf-8",
    )
    direct = work / "mixed-stacked-native"
    reference = work / "mixed-stacked-llvm"
    obj = work / "mixed-stacked.o"
    linked = work / "mixed-stacked-linked"
    run("build", mixed_stacked_args, "--native", "-o", direct, env=native_env)
    run("emit-obj", mixed_stacked_args, "--native", "--entry", "ਮੁੱਖ", "-o", obj, env=native_env)
    run("link", obj, "-o", linked, env=native_env)
    compile("build", mixed_stacked_args, reference, "-O2")
    for candidate in (direct, linked, reference):
        execute(candidate)

    # Exercise the freestanding wrapper, external text return, and signed byte offsets.
    driver_probe = work / "native-driver-library.nirmal"
    driver_probe.write_text(
        "ਬਾਹਰੀ ਕੰਮ arg(argv: ਪੂਰਨ੬੪, index: ਪੂਰਨ੩੨) -> *ਬਦਲ ਕੁਦਰਤੀ੮;\n"
        "ਬਾਹਰੀ ਕੰਮ view(pointer: *ਬਦਲ ਕੁਦਰਤੀ੮, length: ਪੂਰਨ੩੨) -> ਲਿਖਤ;\n"
        "ਜਨਤਕ ਕੰਮ native_main(argc: ਪੂਰਨ੩੨, argv: ਪੂਰਨ੬੪) -> ਪੂਰਨ੩੨ { "
        "ਜੇ argc != 2 { ਵਾਪਸ 7; } ਰੱਖ base = arg(argv, 1); "
        "ਅਸੁਰੱਖਿਅਤ { ਰੱਖ end = base + 2; ਰੱਖ at = end + (-1); "
        "*at = 42; ਰੱਖ text = view(at, 1); ਵਾਪਸ ਬਾਈਟ(text, 0); } }\n",
        encoding="utf-8",
    )
    driver_module = driver_probe.with_suffix(".ll")
    library_ir = subprocess.run(
        [installed / "nirmal-emitter", driver_probe, "--driver-strict", "--single-core", "--driver-library",
         "--extern-symbol", "arg=link_linux_arg", "--extern-symbol", "view=native_text"],
        env=native_env, capture_output=True, timeout=10,
    )
    assert library_ir.returncode == 42, library_ir.stderr
    driver_module.write_bytes(library_ir.stdout)
    driver_object = subprocess.run([native_backend, driver_module, "--emit-object", "--driver-library"],
                                   env=native_env, capture_output=True, timeout=10)
    assert driver_object.returncode == 0, driver_object.stderr
    driver_obj_path = driver_probe.with_suffix(".o")
    driver_obj_path.write_bytes(driver_object.stdout)
    driver_bin = driver_probe.with_suffix(".native")
    run("link", kit / "native-runtime.o", driver_obj_path, "-o", driver_bin, env=native_env)
    executed = subprocess.run([driver_bin, "xx"], env=native_env, capture_output=True, timeout=10)
    assert executed.returncode == 42, executed.stderr
    execute(driver_bin, 7)

    # Rebuild both tools from source with no compiler tools on PATH.
    shell_tools = work / "shell tools"
    shell_tools.mkdir()
    for name in ("basename", "chmod", "cp", "dirname", "mktemp", "mv", "rm"):
        executable = shutil.which(name, path=env["PATH"])
        assert executable, name
        (shell_tools / name).symlink_to(executable)
    rebuild = root / "compiler/selfhost/rebuild-native-tools.sh"
    first_kit = work / "native rebuild one"
    second_kit = work / "native rebuild two"
    rebuild_env = dict(native_env, PATH=str(shell_tools))
    for seed, generation in ((kit, first_kit), (first_kit, second_kit)):
        stage = subprocess.run([rebuild, seed, generation], env=rebuild_env, capture_output=True, timeout=60)
        assert stage.returncode == 0, (stage.stdout, stage.stderr)
    for name in ("native-link.ll", "native.ll", "native-link.o", "native.o",
                 "native-link-runtime.o", "native-runtime.o", "nirmal-link", "nirmal-native"):
        assert (first_kit / name).read_bytes() == (second_kit / name).read_bytes(), name

    emitter_ir = subprocess.run(
        [second_kit / "nirmal-emitter", root / "compiler/selfhost/emitter.nirmal"],
        env=native_env, capture_output=True, timeout=30,
    )
    assert emitter_ir.returncode == 42, emitter_ir.stderr
    emitter_module = work / "native-emitter.ll"
    emitter_module.write_bytes(emitter_ir.stdout)
    emitter_object = subprocess.run(
        [second_kit / "nirmal-native", emitter_module, "--emit-object", "--with-entry"],
        env=native_env, capture_output=True, timeout=30,
    )
    assert emitter_object.returncode == 0 and emitter_object.stdout.startswith(b"\x7fELF"), (emitter_object.returncode, emitter_object.stderr, len(emitter_object.stdout))

    # The hosted object delegates process startup and exit to a Nirmal caller.
    rebuilt_backend = second_kit / "nirmal-native"
    hosted_object = subprocess.run(
        [rebuilt_backend, emitter_module, "--emit-object", "--hosted-entry"],
        env=native_env, capture_output=True, timeout=30,
    )
    assert hosted_object.returncode == 0, hosted_object.stderr
    assert b"\0native_hosted_entry\0" in hosted_object.stdout and b"\0_start\0" not in hosted_object.stdout

    hosted_ir = work / "hosted-entry.ll"
    hosted_obj = work / "hosted-entry.o"
    result = subprocess.run(
        [second_kit / "nirmal-emitter", mixed_stacked_args, "--driver-strict", "--entry", "ਮੁੱਖ"],
        env=native_env, capture_output=True, timeout=10,
    )
    assert result.returncode == 42, result.stderr
    hosted_ir.write_bytes(result.stdout)
    result = subprocess.run([rebuilt_backend, hosted_ir, "--emit-object", "--hosted-entry"],
                            env=native_env, capture_output=True, timeout=10)
    assert result.returncode == 0, result.stderr
    hosted_obj.write_bytes(result.stdout)
    caller = work / "hosted-entry-caller.nirmal"
    caller.write_text(
        "ਬਾਹਰੀ ਕੰਮ entry() -> ਪੂਰਨ੩੨;\n"
        "ਜਨਤਕ ਕੰਮ native_main(argc: ਪੂਰਨ੩੨, argv: ਪੂਰਨ੬੪) -> ਪੂਰਨ੩੨ { "
        "ਰੱਖ status = entry(); ਵਾਪਸ status + 1; }\n",
        encoding="utf-8",
    )
    caller_ir = caller.with_suffix(".ll")
    result = subprocess.run(
        [second_kit / "nirmal-emitter", caller, "--driver-strict", "--single-core", "--driver-library",
         "--extern-symbol", "entry=native_hosted_entry"],
        env=native_env, capture_output=True, timeout=10,
    )
    assert result.returncode == 42, result.stderr
    caller_ir.write_bytes(result.stdout)
    result = subprocess.run([rebuilt_backend, caller_ir, "--emit-object", "--driver-library"],
                            env=native_env, capture_output=True, timeout=10)
    assert result.returncode == 0, result.stderr
    caller_obj = caller.with_suffix(".o")
    caller_obj.write_bytes(result.stdout)
    hosted_bin = caller.with_suffix(".native")
    run("link", second_kit / "native-runtime.o", caller_obj, hosted_obj, "-o", hosted_bin, env=native_env)
    execute(hosted_bin, 43)

    # A runtime provider exports several functions from one object, including
    # pointer returns and a caller-owned i32 out parameter.
    provider_source = work / "multi-export-runtime.nirmal"
    provider_source.write_text(
        "ਅਸੁਰੱਖਿਅਤ ਬਦਲ count: [ਪੂਰਨ੩੨; 1];\n"
        "ਜਨਤਕ ਕੰਮ host_count() -> ਪੂਰਨ੩੨ { ਵਾਪਸ count[0]; }\n"
        "ਕੰਮ identity(n: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ n; }\n"
        "ਜਨਤਕ ਕੰਮ host_reset(n: ਪੂਰਨ੩੨) { count[0] = identity(n); }\n"
        "ਜਨਤਕ ਕੰਮ host_echo(p: *ਬਦਲ ਕੁਦਰਤੀ੮) -> *ਬਦਲ ਕੁਦਰਤੀ੮ { ਵਾਪਸ p; }\n"
        "ਜਨਤਕ ਕੰਮ host_set(out: *ਬਦਲ ਪੂਰਨ੩੨) { ਅਸੁਰੱਖਿਅਤ { *out = 42; } }\n",
        encoding="utf-8",
    )
    provider_caller = work / "multi-export-caller.nirmal"
    provider_caller.write_text(
        "ਬਾਹਰੀ ਕੰਮ host_count() -> ਪੂਰਨ੩੨;\n"
        "ਬਾਹਰੀ ਕੰਮ host_reset(n: ਪੂਰਨ੩੨);\n"
        "ਬਾਹਰੀ ਕੰਮ host_set(out: &ਬਦਲ ਪੂਰਨ੩੨);\n"
        "ਬਾਹਰੀ ਕੰਮ host_echo(p: *ਬਦਲ ਕੁਦਰਤੀ੮) -> *ਬਦਲ ਕੁਦਰਤੀ੮;\n"
        "ਬਾਹਰੀ ਕੰਮ arg_at(argv: ਪੂਰਨ੬੪, index: ਪੂਰਨ੩੨) -> *ਬਦਲ ਕੁਦਰਤੀ੮;\n"
        "ਜਨਤਕ ਕੰਮ native_main(argc: ਪੂਰਨ੩੨, argv: ਪੂਰਨ੬੪) -> ਪੂਰਨ੩੨ { "
        "ਰੱਖ pointer = arg_at(argv, 0); ਜੇ host_echo(pointer) != pointer { ਵਾਪਸ 2; } "
        "ਬਦਲ value = 0; host_set(&ਬਦਲ value); host_reset(value); ਵਾਪਸ host_count(); }\n",
        encoding="utf-8",
    )
    for source, bindings in ((provider_source, []),
                             (provider_caller, ["--extern-symbol", "arg_at=link_linux_arg"])):
        result = subprocess.run(
            [second_kit / "nirmal-emitter", source, "--driver-strict", "--single-core", "--driver-library",
             *bindings],
            env=native_env, capture_output=True, timeout=10,
        )
        assert result.returncode == 42, result.stdout
        module = source.with_suffix(".ll")
        module.write_bytes(result.stdout)
        result = subprocess.run([rebuilt_backend, module, "--emit-object", "--driver-library"],
                                env=native_env, capture_output=True, timeout=10)
        assert result.returncode == 0, result.stderr
        source.with_suffix(".o").write_bytes(result.stdout)
    provider_bin = provider_caller.with_suffix(".native")
    run("link", second_kit / "native-runtime.o", provider_caller.with_suffix(".o"),
        provider_source.with_suffix(".o"), "-o", provider_bin, env=native_env)
    execute(provider_bin)

    argv_source = work / "native-emitter-argv.nirmal"
    argv_source.write_text(
        "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { "
        'ਜੇ ਦਲੀਲਗਿਣਤੀ() != 4 || ਦਲੀਲ(1) != "ਪੰਜਾਬੀ" || ਦਲੀਲ(3) != "𐀀" { ਵਾਪਸ 2; } '
        "ਜੇ ਲੰਬਾਈ(ਦਲੀਲ(2)) != 0 || ਲੰਬਾਈ(ਦਲੀਲ(-1)) != 0 || ਲੰਬਾਈ(ਦਲੀਲ(4)) != 0 "
        "{ ਵਾਪਸ 3; } ਵਾਪਸ 42; }\n",
        encoding="utf-8",
    )
    argv_module = argv_source.with_suffix(".ll")
    result = subprocess.run(
        [second_kit / "nirmal-emitter", argv_source, "--driver-strict", "--entry", "ਮੁੱਖ"],
        env=native_env, capture_output=True, timeout=10,
    )
    assert result.returncode == 42, result.stdout
    argv_module.write_bytes(result.stdout)
    result = subprocess.run([rebuilt_backend, argv_module, "--emit-object", "--hosted-entry"],
                            env=native_env, capture_output=True, timeout=10)
    assert result.returncode == 0, result.stderr
    argv_object = argv_source.with_suffix(".o")
    argv_object.write_bytes(result.stdout)
    emitter_rebuild = root / "compiler/selfhost/rebuild-native-emitter.sh"
    emitter_one = work / "native emitter one"
    emitter_two = work / "native emitter two"
    for args in ((second_kit, emitter_one),
                 (second_kit, emitter_two, emitter_one / "nirmal-emitter")):
        result = subprocess.run([emitter_rebuild, *args], env=rebuild_env,
                                capture_output=True, timeout=60)
        assert result.returncode == 0, (result.stdout, result.stderr)
    for name in ("nirmal-emitter", "emitter.o", "emitter.ll", "emitter-linux.ll",
                 "emitter-linux.o", "emitter-start.o", "emitter-system.o"):
        assert (emitter_one / name).read_bytes() == (emitter_two / name).read_bytes(), name
    assert (emitter_one / "emitter.ll").read_bytes() == emitter_module.read_bytes()
    native_emitter = emitter_two / "nirmal-emitter"
    complete_native_tools = work / "native tools with native emitter"
    result = subprocess.run([rebuild, second_kit, complete_native_tools, native_emitter],
                            env=rebuild_env, capture_output=True, timeout=60)
    assert result.returncode == 0, (result.stdout, result.stderr)
    for name in ("native-link.ll", "native.ll", "native-link.o", "native.o", "nirmal-link", "nirmal-native"):
        assert (complete_native_tools / name).read_bytes() == (second_kit / name).read_bytes(), name
    assert (complete_native_tools / "nirmal-emitter").read_bytes() == native_emitter.read_bytes()
    result = subprocess.run([native_emitter, root / "compiler/selfhost/compiler.nirmal", "--driver-strict"],
                            env=rebuild_env, capture_output=True, timeout=15)
    assert result.returncode == 42, result.stdout[-300:]
    assert result.stdout == driver_ir.read_bytes()
    native_driver_ir = work / "native-driver.ll"
    native_driver_ir.write_bytes(result.stdout)
    result = subprocess.run(
        [complete_native_tools / "nirmal-native", native_driver_ir, "--emit-object", "--hosted-entry"],
        env=rebuild_env, capture_output=True, timeout=15,
    )
    assert result.returncode == 0 and result.stdout.startswith(b"\x7fELF"), result.stderr
    # Rebuild the complete CLI with only the trusted Nirmal toolchain.
    driver_rebuild = root / "compiler/selfhost/rebuild-native-driver.sh"
    native_driver_one = work / "native installed driver one"
    native_driver_two = work / "native installed driver two"
    for seed, destination in ((complete_native_tools, native_driver_one),
                              (native_driver_one, native_driver_two)):
        result = subprocess.run([driver_rebuild, seed, destination], env=rebuild_env,
                                capture_output=True, timeout=90)
        assert result.returncode == 0, (result.stdout, result.stderr)
    for name in ("nirmal-self", "nirmal-emitter", "nirmal-native", "nirmal-link"):
        binary = (native_driver_two / name).read_bytes()
        assert (native_driver_one / name).read_bytes() == binary, name
        assert binary.startswith(b"\x7fELF\x02\x01"), name
        phoff = int.from_bytes(binary[32:40], "little")
        phsize = int.from_bytes(binary[54:56], "little")
        phcount = int.from_bytes(binary[56:58], "little")
        assert phsize == 56 and phcount > 0, name
        assert all(
            int.from_bytes(binary[phoff + i * phsize:phoff + i * phsize + 4], "little") not in (2, 3)
            for i in range(phcount)
        ), name  # Neither PT_DYNAMIC nor PT_INTERP.
    assert (native_driver_two / "driver.ll").read_bytes() == driver_ir.read_bytes()

    native_cli = native_driver_two / "nirmal-self"
    native_work = work / "native products ਪੰਜਾਬੀ"
    native_work.mkdir()
    cli_source = native_work / "source ਪੰਜਾਬੀ.nirmal"
    cli_source.write_text("ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 42; }\n", encoding="utf-8")

    def native_cli_run(*args, status=0):
        result = subprocess.run([native_cli, *args], cwd=native_work, env=native_env,
                                capture_output=True, timeout=20)
        assert result.returncode == status, (args, result.returncode, result.stderr)
        return result

    native_cli_run("check", cli_source)
    assert b"--clang" not in native_cli_run("--help").stdout
    native_cli_run("check", cli_source, "--clang", clang, status=2)
    native_cli_run("--check-host-abi", bridge, native_driver_two / "driver.ll")
    cli_ir = native_cli_run("emit-ir", cli_source, "--entry", "ਮੁੱਖ").stdout
    assert b"ret i32 42" in cli_ir
    native_cli_run("emit-ir", cli_source, "--entry", "ਮੁੱਖ", "-o", "saved IR.ll")
    assert (native_work / "saved IR.ll").read_bytes() == cli_ir
    cli_binary = native_work / "native ਖੇਡ"
    native_cli_run("build", cli_source, "-o", cli_binary)
    execute(cli_binary)
    cli_object = native_work / "native ਖੇਡ.o"
    native_cli_run("emit-obj", cli_source, "--entry", "ਮੁੱਖ", "-o", cli_object)
    cli_linked = native_work / "linked ਖੇਡ"
    native_cli_run("link", cli_object, "-o", cli_linked)
    execute(cli_linked)
    overflow_source = native_work / "overflow.nirmal"
    overflow_source.write_text(
        "ਕੰਮ ਵਧਾਓ(value: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ value + 1; }\n"
        "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਵਧਾਓ(2147483647); }\n",
        encoding="utf-8",
    )
    overflow_binary = native_work / "overflow probe"
    native_cli_run("build", overflow_source, "-o", overflow_binary)
    execute(overflow_binary, -signal.SIGILL)

    # Unsigned 64/32-bit constants above the signed maximum keep
    # their exact two's-complement bits in the native backend, and
    # unsigned checked arithmetic/division run and trap exactly.
    unsigned_source = native_work / "unsigned edges.nirmal"
    unsigned_source.write_text(
        "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {"
        " ਰੱਖ max: ਕੁਦਰਤੀ੬੪ = 18446744073709551615;"
        " ਰੱਖ hi: ਕੁਦਰਤੀ੬੪ = 9223372036854775808;"
        " ਰੱਖ imax: ਪੂਰਨ੬੪ = 9223372036854775807;"
        " ਰੱਖ imin: ਪੂਰਨ੬੪ = -9223372036854775808;"
        " ਜੇ max - hi != 9223372036854775807 { ਵਾਪਸ 1; }"
        " ਜੇ hi + 9223372036854775807 != max { ਵਾਪਸ 2; }"
        " ਜੇ (hi / 2) * 3 != 13835058055282163712 { ਵਾਪਸ 3; }"
        " ਜੇ max / 3 != 6148914691236517205 || max % 3 != 0 { ਵਾਪਸ 4; }"
        " ਜੇ (hi + 5) % 7 != 6 { ਵਾਪਸ 5; }"
        " ਜੇ imax + 0 != imax || imin - 0 != imin { ਵਾਪਸ 6; }"
        " ਰੱਖ a: ਕੁਦਰਤੀ੩੨ = 4294967295;"
        " ਰੱਖ b: ਕੁਦਰਤੀ੩੨ = 2147483648;"
        " ਜੇ a - b != 2147483647 || a / 3 != 1431655765 { ਵਾਪਸ 7; }"
        " ਜੇ a % 7 != 3 || b * 1 != b { ਵਾਪਸ 8; }"
        " ਵਾਪਸ 42; }\n",
        encoding="utf-8",
    )
    unsigned_binary = native_work / "unsigned edges"
    native_cli_run("build", unsigned_source, "-o", unsigned_binary)
    execute(unsigned_binary)
    for index, expression in enumerate((
        "max + 1", "hi * 2", "hi - max", "max / 0", "max % 0",
    )):
        trap_source = native_work / f"unsigned trap {index}.nirmal"
        trap_source.write_text(
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {"
            " ਰੱਖ max: ਕੁਦਰਤੀ੬੪ = 18446744073709551615;"
            " ਰੱਖ hi: ਕੁਦਰਤੀ੬੪ = 9223372036854775808;"
            f" ਰੱਖ x = {expression};"
            " ਜੇ x == 0 { ਵਾਪਸ 1; } ਵਾਪਸ 42; }\n",
            encoding="utf-8",
        )
        trap_binary = native_work / f"unsigned trap {index}"
        native_cli_run("build", trap_source, "-o", trap_binary)
        execute(trap_binary, -signal.SIGILL)
    # Constants outside the unsigned/signed range still fail closed
    # at the backend IR boundary, not silently wrap.
    unsigned_header, unsigned_tail = cli_ir.split(b"ret i32 42\n", 1)
    raw_unsigned = native_work / "unsigned constant.ll"
    for payload in (
        "%t0=add i64 0,18446744073709551616\n",
        "%t0=add i64 0,-9223372036854775809\n",
        "%t0=add i32 0,4294967296\n",
        "%t0=add i32 0,-2147483649\n",
    ):
        raw_unsigned.write_bytes(
            unsigned_header + payload.encode() + b"ret i32 42\n" + unsigned_tail
        )
        rejected = subprocess.run(
            [native_driver_two / "nirmal-native", raw_unsigned],
            env=native_env, capture_output=True, timeout=15,
        )
        assert rejected.returncode != 0, payload

    float_benchmark = root / "benchmarks/src/float.nirmal"
    float_native = native_work / "floating benchmark"
    float_reference = native_work / "floating reference"
    native_cli_run("build", float_benchmark, "-o", float_native)
    compile("build", float_benchmark, float_reference, "-O2")
    execute(float_reference, 107)
    execute(float_native, 107)

    # Float loop-carried XMM forwarding, deferred single-use temp
    # stores and pooled constants must keep exact IEEE results across
    # nested loops, continues, calls and NaN predicates.
    float_loop_cases = (
        (
            "nested",
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ x: ਦਸ਼ਮਲਵ੬੪ = 1.5; "
            "ਬਦਲ y: ਦਸ਼ਮਲਵ੬੪ = 2.5; ਬਦਲ i: ਪੂਰਨ੩੨ = 0; "
            "ਜਦਤੱਕ i < 200 { ਬਦਲ j: ਪੂਰਨ੩੨ = 0; "
            "ਜਦਤੱਕ j < 500 { x = x * 1.00001 + y * 0.001; "
            "y = y + x * 0.0001; ਜੇ x > 100.0 { x = x - 99.0; } "
            "ਜੇ y > 100.0 { y = y - 99.0; } j = j + 1; } i = i + 1; } "
            "ਵਾਪਸ (ਜਾਂਚਬਦਲੀ(x * 100.0) + ਜਾਂਚਬਦਲੀ(y * 100.0)) % 251; }\n",
            53,
        ),
        (
            "temp before if",
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ x: ਦਸ਼ਮਲਵ੬੪ = 1.0; "
            "ਬਦਲ i: ਪੂਰਨ੩੨ = 0; ਜਦਤੱਕ i < 100000 { "
            "ਰੱਖ t: ਦਸ਼ਮਲਵ੬੪ = x * 1.0001 + 0.5; "
            "ਜੇ i % 2 == 0 { x = t; } ਨਹੀਂਤਾਂ { x = t - 0.25; } "
            "ਜੇ x > 1000.0 { x = x - 999.0; } i = i + 1; } "
            "ਵਾਪਸ ਜਾਂਚਬਦਲੀ(x * 100.0) % 251; }\n",
            125,
        ),
        (
            "call in loop",
            "ਕੰਮ ਵਧਾਓ(n: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਵਾਪਸ n * 3 + 1; }\n"
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ x: ਦਸ਼ਮਲਵ੬੪ = 1.0; "
            "ਬਦਲ i: ਪੂਰਨ੩੨ = 0; ਬਦਲ c: ਪੂਰਨ੩੨ = 1; "
            "ਜਦਤੱਕ i < 50000 { ਰੱਖ t: ਦਸ਼ਮਲਵ੬੪ = x * 1.0001; "
            "c = ਵਧਾਓ(c % 10007); x = t + 0.5; "
            "ਜੇ x > 1000.0 { x = x - 999.0; } i = i + 1; } "
            "ਵਾਪਸ (c + ਜਾਂਚਬਦਲੀ(x * 10.0)) % 251; }\n",
            223,
        ),
        (
            "nan predicates",
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ z: ਦਸ਼ਮਲਵ੬੪ = 0.0; "
            "ਰੱਖ nan = z / z; ਰੱਖ inf = 1.0 / z; ਬਦਲ c: ਪੂਰਨ੩੨ = 0; "
            "ਜੇ nan == nan { c = c + 1; } ਜੇ nan != nan { c = c + 2; } "
            "ਜੇ nan < 1.0 { c = c + 4; } ਜੇ nan > 1.0 { c = c + 8; } "
            "ਜੇ inf > 1.0e308 { c = c + 64; } "
            "ਜੇ inf - inf != inf - inf { c = c + 1; } ਵਾਪਸ c % 251; }\n",
            67,
        ),
    )
    for float_name, float_source, float_expected in float_loop_cases:
        float_case = native_work / f"float loop {float_name}.nirmal"
        float_case.write_text(float_source, encoding="utf-8")
        float_binary = native_work / f"float loop {float_name}"
        native_cli_run("build", float_case, "-o", float_binary)
        execute(float_binary, float_expected)

    single_float = native_work / "binary32.nirmal"
    single_float.write_text(
        "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { "
        "ਰੱਖ rounded: ਦਸ਼ਮਲਵ੩੨ = 16777217.0; ਰੱਖ expected: ਦਸ਼ਮਲਵ੩੨ = 16777216.0; "
        "ਜੇ rounded != expected { ਵਾਪਸ 1; } "
        "ਰੱਖ a: ਦਸ਼ਮਲਵ੩੨ = 5.0; ਰੱਖ b: ਦਸ਼ਮਲਵ੩੨ = 2.0; "
        "ਰੱਖ c: ਦਸ਼ਮਲਵ੩੨ = -a / b; ਰੱਖ d: ਦਸ਼ਮਲਵ੬੪ = ਜਾਂਚਬਦਲੀ(c); "
        "ਜੇ d != -2.5 { ਵਾਪਸ 2; } "
        "ਰੱਖ count: ਪੂਰਨ੬੪ = 42; ਰੱਖ converted: ਦਸ਼ਮਲਵ੩੨ = ਜਾਂਚਬਦਲੀ(count); "
        "ਵਾਪਸ ਜਾਂਚਬਦਲੀ(converted); }\n",
        encoding="utf-8",
    )
    single_binary = native_work / "binary32"
    native_cli_run("build", single_float, "-o", single_binary)
    execute(single_binary)
    float_trap = native_work / "float to int overflow.nirmal"
    for expression in ("2147483648.0", "0.0 / 0.0"):
        float_trap.write_text(
            f"ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {{ ਰੱਖ value: ਦਸ਼ਮਲਵ੬੪ = {expression}; "
            "ਵਾਪਸ ਜਾਂਚਬਦਲੀ(value); }\n", encoding="utf-8",
        )
        target_trap = native_work / ("nan-trap" if "/" in expression else "float-overflow")
        native_cli_run("build", float_trap, "-o", target_trap)
        execute(target_trap, -signal.SIGILL)

    # Verify binary values, including exact midpoints and the sticky tail.
    # Use the normal emitter module wrapper so the native backend lowers
    # these hand-written instructions through its usual entry point.
    float_header, float_tail = cli_ir.split(b"ret i32 42\n", 1)
    raw_float = native_work / "float bits.ll"
    raw_binary = native_work / "float bits"

    def verify_float_ir(lines, expected):
        payload = "\n".join(lines) + "\n"
        raw_float.write_bytes(float_header + payload.encode() + float_tail)
        result = subprocess.run([native_driver_two / "nirmal-native", raw_float],
                                env=native_env, capture_output=True, timeout=15)
        assert result.returncode == 0, (lines, result.stderr)
        raw_binary.write_bytes(result.stdout)
        raw_binary.chmod(0o700)
        execute(raw_binary, expected)

    with localcontext() as context:
        context.prec = 1500
        midpoint = Decimal(2) ** -1075
        tail = Decimal(1).scaleb(-1480)
        underflow_edges = [format(value, "e") for value in (midpoint - tail, midpoint, midpoint + tail)]
    for literal in (
        "0.0", "-0.0", "1.00000000000000011102230246251565404236316680908203125",
        "1.000000000000000111022302462515654042363166809082031251",
        "9007199254740993.0", "1.7976931348623157e308", "2.225073858507201e-308",
        "2.2250738585072014e-308", "5e-324", *underflow_edges,
    ):
        bits = struct.unpack("<q", struct.pack("<d", float(literal)))[0]
        verify_float_ir([
            f"%t0=fadd double -0.000000e+00,{literal}",
            "%t1=bitcast double %t0 to i64",
            f"%t2=icmp eq i64 %t1,{bits}",
            "%t3=select i1 %t2,i32 42,i32 1",
            "ret i32 %t3",
        ], 42)
    for predicate, expected in (("oeq", 0), ("olt", 0), ("ole", 0), ("oge", 0), ("ogt", 0),
                                ("une", 1), ("ord", 0), ("uno", 1)):
        verify_float_ir([
            f"%t0=fcmp {predicate} double 0x7FF8000000000000,1.0e+00",
            "%t1=select i1 %t0,i32 1,i32 0",
            "ret i32 %t1",
        ], expected)
    # Branchless select: i64/i8 values and compare-to-cmove flag
    # capture (bare single-use icmp, multi-use icmp, fcmp) must keep
    # exact results; i64/i8 select was previously rejected outright.
    for lines, expected in (
        (["%t0=icmp slt i64 -5,3",
          "%t1=select i1 %t0,i64 10000000042,i64 7",
          "%t2=trunc i64 %t1 to i32", "ret i32 %t2"], 42),
        (["%t0=icmp sgt i64 -5,3",
          "%t1=select i1 %t0,i64 10000000042,i64 42",
          "%t2=trunc i64 %t1 to i32", "ret i32 %t2"], 42),
        (["%t0=icmp eq i32 9,9", "%t1=select i1 %t0,i8 42,i8 1",
          "%t2=zext i8 %t1 to i32", "ret i32 %t2"], 42),
        (["%t0=icmp ne i32 9,9", "%t1=select i1 %t0,i8 42,i8 7",
          "%t2=zext i8 %t1 to i32", "ret i32 %t2"], 7),
        (["%t0=icmp ult i32 3,9", "%t1=select i1 %t0,i32 40,i32 1",
          "%t2=select i1 %t0,i32 2,i32 3", "%t3=add i32 %t1,%t2",
          "ret i32 %t3"], 42),
    ):
        verify_float_ir(lines, expected)
    # If-conversion: a Collatz diamond is emitted branchlessly, but
    # the odd arm's overflow guard must trap only when that arm is
    # selected -- an even value whose speculative 3n+1 would overflow
    # returns normally, an odd overflowing value still traps.
    for start, expected in ((1431655766, 230), (715827881, 183),
                            (715827883, -signal.SIGILL)):
        verify_float_ir([
            "%v1=alloca i32", f"store i32 {start},ptr %v1",
            "%t2=load i32,ptr %v1", "%t3=srem i32 %t2,2",
            "%t4=icmp eq i32 %t3,0", "br i1 %t4,label %L6,label %L8",
            "L6:", "%t5=load i32,ptr %v1", "%t6=sdiv i32 %t5,2",
            "store i32 %t6,ptr %v1", "br label %L7",
            "L8:", "%t7=load i32,ptr %v1", "%t8=mul i32 %t7,3",
            "%t9=sub i32 %t7,-715827882",
            "%ta=icmp ugt i32 %t9,1431655764",
            "br i1 %ta,label %Lb,label %L9",
            "L9:", "%tb=add i32 %t8,1", "store i32 %tb,ptr %v1",
            "br label %L7",
            "L7:", "%tc=load i32,ptr %v1", "%td=srem i32 %tc,251",
            "ret i32 %td",
            "Lb:", "call void @llvm.trap()", "unreachable",
        ], expected)
    verify_float_ir([
        "%t0=fptosi double -9223372036854775808.0 to i64",
        "%t1=icmp eq i64 %t0,-9223372036854775808",
        "%t2=select i1 %t1,i32 42,i32 1",
        "ret i32 %t2",
    ], 42)
    verify_float_ir([
        "%t0=fptosi double 9223372036854775808.0 to i64",
        "%t1=trunc i64 %t0 to i32",
        "ret i32 %t1",
    ], -signal.SIGILL)

    cli_bad = native_work / "invalid source.nirmal"
    cli_bad.write_text("ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ ਅਣਜਾਣ; }\n", encoding="utf-8")
    result = native_cli_run("build", cli_bad, "-o", "rejected", status=1)
    assert b"invalid function body" in result.stderr and not (native_work / "rejected").exists()
    target = native_work / "protected"
    target.write_bytes(b"existing output")
    target_link = native_work / "protected-link"
    target_link.symlink_to(target)
    native_cli_run("build", cli_source, "-o", target, status=1)
    native_cli_run("build", cli_source, "-o", target_link, status=1)
    assert target.read_bytes() == b"existing output" and target_link.is_symlink()

    contested = native_work / "contested output"
    contenders = [
        subprocess.Popen([native_cli, "build", cli_source, "-o", contested], cwd=native_work,
                         env=native_env, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
        for _ in range(2)
    ]
    for contender in contenders:
        contender.communicate(timeout=20)
    assert sorted(contender.returncode for contender in contenders) == [0, 1]
    execute(contested)
    assert not list(native_work.glob(".nirmal-self-*"))

    runtime_objects = [emitter_two / name for name in
                       ("emitter-start.o", "emitter-system.o", "emitter-linux.o")]
    argv_bin = argv_source.with_suffix(".native")
    run("link", *runtime_objects, argv_object, "-o", argv_bin, env=native_env)
    execute(argv_bin, 2)
    for rejected in (b"", b"\xc0\x80", b"\xed\xa0\x80", b"\xf4\x90\x80\x80", b"\xe2\x82"):
        result = subprocess.run([argv_bin, "ਪੰਜਾਬੀ", rejected, "𐀀"],
                                env=native_env, capture_output=True, timeout=10)
        assert result.returncode == 42, (rejected, result.returncode, result.stderr)

    self_source = root / "compiler/selfhost/emitter.nirmal"
    with open("/dev/full", "wb") as full:
        result = subprocess.run([native_emitter, self_source], stdout=full, stderr=subprocess.PIPE,
                                env=rebuild_env, timeout=15)
    assert result.returncode == 74, result.stderr
    reader, writer = os.pipe()
    os.close(reader)
    with os.fdopen(writer, "wb") as sink:
        result = subprocess.run([native_emitter, self_source], stdout=sink, stderr=subprocess.PIPE,
                                env=rebuild_env, timeout=15)
    assert result.returncode == 74, result.stderr
    for bad_case in (work / "does not exist.nirmal", work / "bad utf8.nirmal", work):
        if bad_case.name == "bad utf8.nirmal":
            bad_case.write_bytes(b"\xed\xa0\x80")
        args = [bad_case, "--driver-strict"]
        results = [subprocess.run([program, *args], env=rebuild_env, capture_output=True, timeout=10)
                   for program in (second_kit / "nirmal-emitter", native_emitter)]
        assert results[0].returncode != 42
        assert (results[0].returncode, results[0].stdout) == (results[1].returncode, results[1].stdout)

    # The native process ABI inherits argv and environment, supports file
    # redirection, and distinguishes failure to exec from a child's exit code.
    process_kit = complete_native_tools
    process_backend = process_kit / "nirmal-native"
    process_system = work / "driver-process-system.o"
    result = subprocess.run([process_backend, "--write-driver-process-system"],
                            env=rebuild_env, capture_output=True, timeout=10)
    assert result.returncode == 0, result.stderr
    process_system.write_bytes(result.stdout)
    driver_process = root / "compiler/native/driver-process-linux.nirmal"
    driver_arguments = root / "compiler/native/driver-arguments-linux.nirmal"
    launcher = work / "native process launcher.nirmal"
    launcher.write_text(
        "ਬਾਹਰੀ ਕੰਮ driver_argv_offset(argv: ਪੂਰਨ੬੪, index: ਪੂਰਨ੩੨) -> *ਬਦਲ ਕੁਦਰਤੀ੮;\n"
        "ਬਾਹਰੀ ਕੰਮ arg_at(argv: ਪੂਰਨ੬੪, index: ਪੂਰਨ੩੨) -> *ਬਦਲ ਕੁਦਰਤੀ੮;\n"
        "ਬਾਹਰੀ ਕੰਮ driver_launch(path: *ਬਦਲ ਕੁਦਰਤੀ੮, argv: *ਬਦਲ ਕੁਦਰਤੀ੮, "
        "environment: *ਬਦਲ ਕੁਦਰਤੀ੮, output: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨;\n"
        "ਬਾਹਰੀ ਕੰਮ nh_begin() -> ਪੂਰਨ੩੨;\n"
        "ਬਾਹਰੀ ਕੰਮ nh_byte(byte: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨;\n"
        "ਬਾਹਰੀ ਕੰਮ nh_sibling() -> ਪੂਰਨ੩੨;\n"
        "ਬਾਹਰੀ ਕੰਮ pointer_address(pointer: *ਬਦਲ ਕੁਦਰਤੀ੮) -> ਪੂਰਨ੬੪;\n"
        "ਬਾਹਰੀ ਕੰਮ driver_reset_arguments();\n"
        "ਬਾਹਰੀ ਕੰਮ driver_arguments() -> *ਬਦਲ ਕੁਦਰਤੀ੮;\n"
        "ਕੰਮ queue_argument(raw: *ਬਦਲ ਕੁਦਰਤੀ੮) -> ਤਰਕ { "
        "ਜੇ nh_begin() != 0 { ਵਾਪਸ ਝੂਠ; } ਬਦਲ index = 0; ਅਸੁਰੱਖਿਅਤ { "
        "ਜਦਤੱਕ index < 131072 { ਰੱਖ ptr = raw + index; "
        "ਰੱਖ byte: ਪੂਰਨ੩੨ = ਜਾਂਚਬਦਲੀ(*ptr); ਜੇ byte == 0 { ਵਾਪਸ ਸੱਚ; } "
        "ਜੇ nh_byte(byte) != 0 { ਵਾਪਸ ਝੂਠ; } index = index + 1; } } ਵਾਪਸ ਝੂਠ; }\n"
        "ਕੰਮ probe_fd(raw: *ਬਦਲ ਕੁਦਰਤੀ੮) -> ਪੂਰਨ੩੨ { "
        "ਬਦਲ offset = 0; ਬਦਲ value = 0; ਅਸੁਰੱਖਿਅਤ { ਜਦਤੱਕ offset < 8 { "
        "ਰੱਖ at = raw + offset; ਰੱਖ byte: ਪੂਰਨ੩੨ = ਜਾਂਚਬਦਲੀ(*at); "
        "ਜੇ byte == 0 { ਵਾਪਸ value; } ਜੇ byte < 48 || byte > 57 { ਵਾਪਸ -1; } "
        "value = value * 10 + byte - 48; offset = offset + 1; } } ਵਾਪਸ -1; }\n"
        "ਜਨਤਕ ਕੰਮ native_main(argc: ਪੂਰਨ੩੨, argv: ਪੂਰਨ੬੪) -> ਪੂਰਨ੩੨ { "
        "ਜੇ argc < 3 { ਵਾਪਸ 201; } ਰੱਖ option = arg_at(argv, 1); ਰੱਖ output = probe_fd(option); "
        "ਜੇ nh_byte(65) != 1 { ਵਾਪਸ 202; } "
        "ਬਦਲ sibling = ਝੂਠ; ਅਸੁਰੱਖਿਅਤ { ਜੇ *option == 108 { sibling = ਸੱਚ; } } "
        "ਰੱਖ first = arg_at(argv, 2); ਜੇ !queue_argument(first) { ਵਾਪਸ 203; } "
        "ਜੇ sibling && nh_sibling() != 0 { ਵਾਪਸ 206; } "
        "ਬਦਲ index = 3; ਜਦਤੱਕ index < argc { ਰੱਖ value = arg_at(argv, index); "
        "ਜੇ !queue_argument(value) { ਵਾਪਸ 203; } index = index + 1; } "
        "ਜੇ nh_byte(0) != 1 || nh_byte(256) != 1 { ਵਾਪਸ 204; } "
        "ਰੱਖ child_argv = driver_arguments(); ਰੱਖ vector = pointer_address(child_argv); "
        "ਰੱਖ path = arg_at(vector, 0); "
        "ਰੱਖ env_index = argc + 1; ਰੱਖ environment = driver_argv_offset(argv, env_index); "
        "ਰੱਖ code = driver_launch(path, child_argv, environment, output); "
        "driver_reset_arguments(); ਜੇ driver_arguments() != ਖਾਲੀਪਤਾ { ਵਾਪਸ 205; } "
        "ਜੇ code < 0 { ਵਾਪਸ 200; } ਵਾਪਸ code; }\n",
        encoding="utf-8",
    )
    syscall_bindings = (
        "driver_fcntl", "driver_pipe2", "driver_fork", "driver_dup2", "driver_execve",
        "driver_exit", "driver_wait4",
    )
    bindings = {
        driver_process: {
            **{name: name for name in syscall_bindings},
            "process_map": "native_map", "process_unmap": "emitter_unmap",
            "process_close": "link_linux_close", "process_read": "link_linux_read",
            "process_write": "link_linux_write",
        },
        driver_arguments: {
            "arguments_map": "native_map", "arguments_unmap": "emitter_unmap",
            "arguments_address": "native_address", "arguments_pointer": "native_pointer",
            "driver_store_pointer": "driver_store_pointer", "driver_self_exe": "driver_self_exe",
        },
        launcher: {
            "arg_at": "link_linux_arg", "driver_argv_offset": "driver_argv_offset",
            "pointer_address": "native_address",
        },
    }
    process_objects = []
    for source, externs in bindings.items():
        flags = [arg for name, symbol in externs.items() for arg in ("--extern-symbol", f"{name}={symbol}")]
        result = subprocess.run(
            [native_emitter, source, "--driver-strict", "--single-core", "--driver-library", *flags],
            env=rebuild_env, capture_output=True, timeout=15,
        )
        assert result.returncode == 42, result.stdout[-300:]
        module = work / source.with_suffix(".ll").name
        module.write_bytes(result.stdout)
        result = subprocess.run([process_backend, module, "--emit-object", "--driver-library"],
                                env=rebuild_env, capture_output=True, timeout=10)
        assert result.returncode == 0, result.stderr
        obj = module.with_suffix(".o")
        obj.write_bytes(result.stdout)
        process_objects.append(obj)
    process_bin = launcher.with_suffix(".native")
    run("link", process_kit / "native-runtime.o", emitter_two / "emitter-system.o",
        process_system, *process_objects, "-o", process_bin, env=native_env)
    for child, expected in (
        (["/bin/sh", "-c", "exit 42"], 42),
        (["/bin/sh", "-c", "exit 127"], 127),
        ([work / "missing executable"], 200),
        (["/bin/sh", "-c", 'kill -TERM "$$"'], 200),
    ):
        result = subprocess.run([process_bin, "inherit", *child], env=rebuild_env,
                                capture_output=True, timeout=10)
        assert result.returncode == expected, (child, result.returncode, result.stderr)
    result = subprocess.run(
        [process_bin, "inherit", "/bin/sh", "-c",
         'test "$#" -eq 2 && test -z "$1" && test "${#2}" -eq 131071',
         "probe", "", "a" * 131071],
        env=rebuild_env, capture_output=True, timeout=10,
    )
    assert result.returncode == 0, result.stderr
    process_output = work / "native process output"
    with process_output.open("wb") as sink:
        fd = sink.fileno()
        result = subprocess.run(
            [process_bin, str(fd), "/bin/sh", "-c", 'printf "%s" "$NIRMAL_PROCESS_VALUE"'],
            env=dict(rebuild_env, NIRMAL_PROCESS_VALUE="ਪੰਜਾਬੀ"),
            pass_fds=(fd,), capture_output=True, timeout=10,
        )
    assert result.returncode == 0 and result.stdout == b"", result
    assert process_output.read_text(encoding="utf-8") == "ਪੰਜਾਬੀ"
    result = subprocess.run(
        [process_bin, "inherit", native_emitter, self_source], env=rebuild_env,
        capture_output=True, timeout=15,
    )
    assert result.returncode == 42 and result.stdout == emitter_module.read_bytes(), result.stderr
    sibling_name = "native sibling with spaces"
    shutil.copy2(native_emitter, work / sibling_name)
    result = subprocess.run(
        [process_bin, "local", sibling_name, self_source], cwd=root, env=rebuild_env,
        capture_output=True, timeout=15,
    )
    assert result.returncode == 42 and result.stdout == emitter_module.read_bytes(), result.stderr
    for rejected in ("", ".", "..", "../native sibling with spaces"):
        result = subprocess.run([process_bin, "local", rejected], env=rebuild_env,
                                capture_output=True, timeout=10)
        assert result.returncode == 206, (rejected, result)
    result = subprocess.run([process_bin, "inherit", "/bin/sh", "-c", "exit 42"],
                            env=rebuild_env, preexec_fn=lambda: os.close(1), timeout=10)
    assert result.returncode == 42, result.stderr
    result = subprocess.run([process_bin, "12345", "/bin/sh", "-c", "exit 42"],
                            env=rebuild_env, capture_output=True, timeout=10)
    assert result.returncode == 200, result.stderr

    text_ops = (
        "ਕੰਮ less(a: ਲਿਖਤ, b: ਲਿਖਤ) -> ਪੂਰਨ੩੨ { "
        "ਜੇ a < b { ਵਾਪਸ 1; } ਨਹੀਂਤਾਂ { ਵਾਪਸ 0; } }\n"
        "ਕੰਮ greater(a: ਲਿਖਤ, b: ਲਿਖਤ) -> ਪੂਰਨ੩੨ { "
        "ਜੇ a > b { ਵਾਪਸ 2; } ਨਹੀਂਤਾਂ { ਵਾਪਸ 0; } }\n"
        "ਕੰਮ sliced(a: ਲਿਖਤ, b: ਲਿਖਤ, start: ਪੂਰਨ੩੨, len: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { "
        "ਰੱਖ t = ਟੁਕੜਾ(a,start,len); "
        "ਵਾਪਸ ਲੰਬਾਈ(t)*4 + less(t,b) + greater(t,b); }\n"
    )
    for name, first, second, start, length, expected in (
        ("exact", "ਪੰਜਾਬੀ", "ਪੰ", 0, 6, 24),
        ("suffix", "AਖB", "ਖ", 1, 3, 12),
        ("prefix-less", "ਪੰਜਾਬੀ", "ਪੰਖ", 0, 6, 25),
        ("byte-less", "Aਖ", "Bਖ", 0, 4, 17),
        ("byte-greater", "Bਖ", "Aਖ", 0, 4, 18),
        ("length-greater", "Bਖ", "B", 0, 4, 18),
        ("utf8-start", "ਖB", "x", 1, 3, 1),
        ("utf8-end", "ਖB", "x", 0, 2, 1),
        ("overflow", "ਸ", "x", 2147483647, 2147483647, 1),
        ("negative", "abc", "", -1, 1, 0),
        ("zero", "", "", 0, 0, 0),
    ):
        source = work / f"text-ops-{name}.nirmal"
        source.write_text(
            text_ops + f'ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {{ ਵਾਪਸ sliced("{first}","{second}",{start},{length}); }}\n',
            encoding="utf-8",
        )
        direct = work / f"text-ops-native-{name}"
        obj = work / f"text-ops-{name}.o"
        linked = work / f"text-ops-linked-{name}"
        reference = work / f"text-ops-llvm-{name}"
        run("build", source, "--native", "-o", direct, env=native_env)
        run("emit-obj", source, "--native", "--entry", "ਮੁੱਖ", "-o", obj, env=native_env)
        run("link", obj, "-o", linked, env=native_env)
        compile("build", source, reference, "-O2")
        for candidate in (direct, linked, reference):
            execute(candidate, expected)

    empty_view = work / "native-text-empty-view.nirmal"
    empty_view.write_text(
        'ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਰੱਖ a = ਟੁਕੜਾ("ਖ",1,1); ਵਾਪਸ ਬਾਈਟ(a,0) & 255; }\n',
        encoding="utf-8",
    )
    direct = work / "native-empty-view"
    run("build", empty_view, "--native", "-o", direct, env=native_env)
    execute(direct, 255)

    original = compile("emit-ir", source, None, "--entry", "ਮੁੱਖ").stdout
    altered = work / "native-text-altered-helper.ll"
    assert b"%eok=icmp ule i64 %e64,%n64" in original
    altered.write_bytes(original.replace(b"%eok=icmp ule i64 %e64,%n64",
                                         b"%eok=icmp ult i64 %e64,%n64", 1))
    rejected = subprocess.run([native_backend, altered], env=native_env, capture_output=True, timeout=10)
    assert rejected.returncode == 2 and not rejected.stdout

    for label, condition, argument, expected in (
        ("and-skips", "x < 0 && x + 2147483647 > 0", 1, 1),
        ("and-takes", "x > 0 && x + 2147483647 > 0", 1, -signal.SIGILL),
        ("or-skips", "x > 0 || x + 2147483647 > 0", 1, 42),
        ("or-takes", "x < 0 || x + 2147483647 > 0", 1, -signal.SIGILL),
        ("and-evaluates", "x > 0 && x + 1 == 8", 7, 42),
        ("or-evaluates", "x < 0 || x + 1 == 8", 7, 42),
    ):
        source = work / f"native-short-{label}.nirmal"
        source.write_text(
            f"ਕੰਮ f(x: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ {{ ਜੇ {condition} "
            "{ ਵਾਪਸ 42; } ਨਹੀਂਤਾਂ { ਵਾਪਸ 1; } }\n"
            f"ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {{ ਵਾਪਸ f({argument}); }}\n",
            encoding="utf-8",
        )
        direct = work / f"short-native-{label}"
        obj = work / f"short-{label}.o"
        linked = work / f"short-linked-{label}"
        reference = work / f"short-llvm-{label}"
        run("build", source, "--native", "-o", direct, env=native_env)
        run("emit-obj", source, "--native", "--entry", "ਮੁੱਖ", "-o", obj, env=native_env)
        run("link", obj, "-o", linked, env=native_env)
        compile("build", source, reference, "-O2")
        for candidate in (direct, linked, reference):
            execute(candidate, expected)

    for i, (literal, expected) in enumerate((("ਪੰਜਾਬੀ!", 18), ("!ਪੰਜਾਬੀ", 0), ("ਖ", 3), ("", 0))):
        source = work / f"native-short-loop-{i}.nirmal"
        source.write_text(
            "ਕੰਮ scan(s: ਲਿਖਤ) -> ਪੂਰਨ੩੨ { ਬਦਲ i = 0; "
            "ਜਦਤੱਕ i < ਲੰਬਾਈ(s) && ਬਾਈਟ(s,i) != 33 { i = i + 1; } ਵਾਪਸ i; }\n"
            f'ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {{ ਵਾਪਸ scan("{literal}"); }}\n',
            encoding="utf-8",
        )
        direct = work / f"short-loop-native-{i}"
        reference = work / f"short-loop-llvm-{i}"
        run("build", source, "--native", "-o", direct, env=native_env)
        compile("build", source, reference, "-O2")
        execute(direct, expected)
        execute(reference, expected)

    valid_short = compile("emit-ir", source, None, "--entry", "ਮੁੱਖ").stdout
    assert b"phi i1 [0," in valid_short
    invalid_short = work / "native-bad-short-circuit.ll"
    invalid_short.write_bytes(valid_short.replace(b"phi i1 [0,", b"phi i1 [1,", 1))
    rejected = subprocess.run([native_backend, invalid_short], env=native_env, capture_output=True, timeout=10)
    assert rejected.returncode == 2 and not rejected.stdout

    byte_source = (
        "ਅਸੁਰੱਖਿਅਤ ਬਦਲ bytes: [ਕੁਦਰਤੀ੮; 65536];\n"
        "ਕੰਮ f(index: ਪੂਰਨ੩੨, value: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਅਸੁਰੱਖਿਅਤ { "
        "bytes[0] = 128; bytes[2] = 255; ਬਦਲ narrow: ਕੁਦਰਤੀ੮ = ਜਾਂਚਬਦਲੀ(value); "
        "bytes[index] = narrow; ਰੱਖ wide: ਪੂਰਨ੬੪ = ਜਾਂਚਬਦਲੀ(bytes[2]); "
        "ਵਾਪਸ (ਜਾਂਚਬਦਲੀ(bytes[0]) + ਜਾਂਚਬਦਲੀ(bytes[index]) + ਜਾਂਚਬਦਲੀ(wide)) & 255; } }\n"
    )
    for index, value, expected in (
        (1, 171, 42), (65535, 171, 42), (65536, 171, -signal.SIGILL),
        (-1, 171, -signal.SIGILL), (1, 256, -signal.SIGILL), (1, -1, -signal.SIGILL),
    ):
        source = work / f"native-unsigned-byte-{index}-{value}.nirmal"
        source.write_text(byte_source + f"ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {{ ਵਾਪਸ f({index},{value}); }}\n",
                          encoding="utf-8")
        direct = work / f"byte-native-{index}-{value}"
        obj = work / f"byte-{index}-{value}.o"
        linked = work / f"byte-linked-{index}-{value}"
        reference = work / f"byte-llvm-{index}-{value}"
        run("build", source, "--native", "--single-core", "-o", direct, env=native_env)
        run("emit-obj", source, "--native", "--single-core", "--entry", "ਮੁੱਖ", "-o", obj, env=native_env)
        run("link", obj, "-o", linked, env=native_env)
        compile("build", source, reference, "--single-core", "-O2")
        for candidate in (direct, linked, reference):
            execute(candidate, expected)

    byte_ir = compile("emit-ir", source, None, "--single-core", "--entry", "ਮੁੱਖ").stdout
    assert b"[65536 x i8] zeroinitializer" in byte_ir
    boolean_as_byte = work / "native-byte-type-mismatch.ll"
    boolean_as_byte.write_bytes(byte_ir.replace(b"[65536 x i8] zeroinitializer",
                                               b"[65536 x i1] zeroinitializer", 1))
    rejected = subprocess.run([native_backend, boolean_as_byte], env=native_env,
                              capture_output=True, timeout=10)
    assert rejected.returncode == 2 and not rejected.stdout

    large_storage = work / "native-large-zero-fill.nirmal"
    large_storage.write_text(
        "ਅਸੁਰੱਖਿਅਤ ਬਦਲ source: [ਕੁਦਰਤੀ੮; 33554432];\n"
        "ਅਸੁਰੱਖਿਅਤ ਬਦਲ result: [ਪੂਰਨ੩੨; 1];\n"
        "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਅਸੁਰੱਖਿਅਤ { source[33554431] = 42; "
        "result[0] = ਜਾਂਚਬਦਲੀ(source[33554431]); ਵਾਪਸ result[0]; } }\n",
        encoding="utf-8",
    )
    storage_obj = large_storage.with_suffix(".o")
    storage_exe = large_storage.with_suffix(".native")
    run("emit-obj", large_storage, "--native", "--single-core", "--entry", "ਮੁੱਖ", "-o", storage_obj,
        env=native_env)
    run("link", storage_obj, "-o", storage_exe, env=native_env)
    execute(storage_exe)
    storage_data = subprocess.check_output(["readelf", "-SW", storage_obj])
    assert re.search(rb"\.bss\s+NOBITS\s+\S+\s+\S+\s+2000004\b", storage_data)

    for index, (operator, left, right, expected) in enumerate((
        ("<", 127, 128, 42), ("<", 255, 0, 7),
        (">", 255, 128, 42), (">", 128, 255, 7),
        ("<=", 255, 255, 42), (">=", 128, 127, 42),
        ("==", 255, 255, 42), ("!=", 128, 128, 7),
    )):
        source = work / f"native-byte-compare-{index}.nirmal"
        source.write_text(
            f"ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {{ ਬਦਲ left: ਕੁਦਰਤੀ੮ = {left}; ਬਦਲ right: ਕੁਦਰਤੀ੮ = {right}; "
            f"ਜੇ left {operator} right {{ ਵਾਪਸ 42; }} ਨਹੀਂਤਾਂ {{ ਵਾਪਸ 7; }} }}\n",
            encoding="utf-8",
        )
        direct = source.with_suffix(".native")
        reference = source.with_suffix(".llvm")
        run("build", source, "--native", "--single-core", "-o", direct, env=native_env)
        compile("build", source, reference, "--single-core", "-O2")
        execute(direct, expected)
        execute(reference, expected)
    compare_ir = compile("emit-ir", source, None, "--single-core", "--entry", "ਮੁੱਖ").stdout
    assert b"icmp ne i8 " in compare_ir

    for index, (operator, left, right, expected) in enumerate((
        ("+", 40, 2, 42), ("+", 254, 1, 255), ("+", 255, 1, -signal.SIGILL),
        ("-", 255, 213, 42), ("-", 1, 1, 0), ("-", 0, 1, -signal.SIGILL),
        ("*", 15, 17, 255), ("*", 16, 16, -signal.SIGILL), ("*", 0, 255, 0),
    )):
        source = work / f"native-byte-arithmetic-{index}.nirmal"
        source.write_text(
            f"ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {{ ਬਦਲ left: ਕੁਦਰਤੀ੮ = {left}; ਬਦਲ right: ਕੁਦਰਤੀ੮ = {right}; "
            f"ਰੱਖ value: ਕੁਦਰਤੀ੮ = left {operator} right; ਵਾਪਸ ਜਾਂਚਬਦਲੀ(value); }}\n",
            encoding="utf-8",
        )
        direct = source.with_suffix(".native")
        reference = source.with_suffix(".llvm")
        run("build", source, "--native", "--single-core", "-o", direct, env=native_env)
        compile("build", source, reference, "--single-core", "-O2")
        execute(direct, expected)
        execute(reference, expected)

    raw_byte_add = work / "native-proven-byte-add.ll"
    raw_byte_add.write_bytes(
        b"%x=type{ptr,i32}\ndefine i32 @nirmal_entry() noredzone nounwind {\nentry:\n"
        b"%t0=add i8 255,43\n%t1=zext i8 %t0 to i32\nret i32 %t1\n}\n"
        + compare_ir[compare_ir.index(b"define i32 @main("):]
    )
    emitted = subprocess.run([native_backend, raw_byte_add], env=native_env, capture_output=True, timeout=10)
    assert emitted.returncode == 0
    raw_exe = raw_byte_add.with_suffix(".elf")
    raw_exe.write_bytes(emitted.stdout)
    raw_exe.chmod(0o700)
    execute(raw_exe)

    pointer_provider = work / "native-pointer-provider.c"
    pointer_provider.write_text(
        "#include <stdint.h>\n"
        "static uint8_t cell;\n"
        "uint8_t *probe_get(int32_t which) { if (which == 2) return (uint8_t *)(uintptr_t)0x100000000ULL; "
        "return which ? &cell : 0; }\n"
        "void probe_write(uint8_t *p, int32_t value) { *p = (uint8_t)value; }\n"
        "int32_t probe_read(uint8_t *p) { return *p; }\n"
    )
    provider_obj = work / "native-pointer-provider.o"
    subprocess.run([clang, "-O2", "-fPIE", "-ffreestanding", "-fno-ident",
                    "-fno-asynchronous-unwind-tables", "-fno-unwind-tables", "-fno-addrsig",
                    "-c", pointer_provider, "-o", provider_obj], check=True, timeout=15)
    pointer_bindings = ("--extern-symbol", "get=probe_get", "--extern-symbol", "write_value=probe_write",
                        "--extern-symbol", "read_value=probe_read")
    for which, expected in ((0, 1), (1, 42), (2, 42)):
        source = work / f"native-pointer-{which}.nirmal"
        non_null = "write_value(p,42); ਵਾਪਸ read_value(p);" if which < 2 else "ਵਾਪਸ 42;"
        source.write_text(
            "ਬਾਹਰੀ ਕੰਮ get(which: ਪੂਰਨ੩੨) -> *ਬਦਲ ਕੁਦਰਤੀ੮;\n"
            "ਬਾਹਰੀ ਕੰਮ write_value(p: *ਬਦਲ ਕੁਦਰਤੀ੮, value: ਪੂਰਨ੩੨);\n"
            "ਬਾਹਰੀ ਕੰਮ read_value(p: *ਬਦਲ ਕੁਦਰਤੀ੮) -> ਪੂਰਨ੩੨;\n"
            "ਕੰਮ forward(p: *ਬਦਲ ਕੁਦਰਤੀ੮) -> *ਬਦਲ ਕੁਦਰਤੀ੮ { ਵਾਪਸ p; }\n"
            f"ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {{ ਰੱਖ p = forward(get({which})); "
            f"ਜੇ p == ਖਾਲੀਪਤਾ {{ ਵਾਪਸ 1; }} ਨਹੀਂਤਾਂ {{ {non_null} }} }}\n",
            encoding="utf-8",
        )
        native_obj = work / f"pointer-native-{which}.o"
        llvm_obj = work / f"pointer-llvm-{which}.o"
        native_exe = work / f"pointer-native-{which}"
        reference = work / f"pointer-llvm-{which}"
        run("emit-obj", source, "--native", "--entry", "ਮੁੱਖ", *pointer_bindings, "-o", native_obj,
            env=native_env)
        run("link", native_obj, provider_obj, "-o", native_exe, env=native_env)
        compile("emit-obj", source, llvm_obj, "--entry", "ਮੁੱਖ", *pointer_bindings, "-O2")
        subprocess.run([clang, llvm_obj, provider_obj, "-o", reference], check=True, timeout=15)
        execute(native_exe, expected)
        execute(reference, expected)

    pointer_calls = work / "native-pointer-1.nirmal"
    pointer_ir = compile("emit-ir", pointer_calls, None, "--entry", "ਮੁੱਖ", *pointer_bindings).stdout
    assert b"declare void @probe_write(ptr,i32)" in pointer_ir
    bad_pointer = work / "native-bad-pointer-declaration.ll"
    bad_pointer.write_bytes(pointer_ir.replace(b"declare void @probe_write(ptr,i32)",
                                                b"declare void @probe_write(i64,i32)", 1))
    rejected = subprocess.run([native_backend, bad_pointer, "--emit-object", "--with-entry"],
                              env=native_env, capture_output=True, timeout=10)
    assert rejected.returncode == 2 and not rejected.stdout

    late_loop = (
        "ਅਸੁਰੱਖਿਅਤ ਬਦਲ bytes: [ਪੂਰਨ੩੨; 4]; ਅਸੁਰੱਖਿਅਤ ਬਦਲ rejected: [ਪੂਰਨ੩੨; 1];\n"
        "ਕੰਮ emit(value: ਪੂਰਨ੬੪, width: ਪੂਰਨ੩੨) { ਅਸੁਰੱਖਿਅਤ { "
        "ਜੇ width > 4 { rejected[0] = 1; ਵਾਪਸ; } "
        "ਬਦਲ bits = value; ਬਦਲ i = 0; "
        "ਜਦਤੱਕ i < width { bytes[i] = ਜਾਂਚਬਦਲੀ(bits & 255); bits = bits >> 8; i = i + 1; } } }\n"
    )
    for width, expected in ((0, 32), (1, 36), (4, 42), (5, 33)):
        source = work / f"native-late-loop-{width}.nirmal"
        source.write_text(
            late_loop + f"ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {{ ਰੱਖ v: ਪੂਰਨ੬੪ = 16909060; emit(v,{width}); "
            "ਅਸੁਰੱਖਿਅਤ { ਵਾਪਸ bytes[0]+bytes[1]+bytes[2]+bytes[3]+rejected[0]+32; } }\n",
            encoding="utf-8",
        )
        direct = work / f"late-loop-native-{width}"
        obj = work / f"late-loop-{width}.o"
        linked = work / f"late-loop-linked-{width}"
        reference = work / f"late-loop-llvm-{width}"
        run("build", source, "--native", "--single-core", "-o", direct, env=native_env)
        run("emit-obj", source, "--native", "--single-core", "--entry", "ਮੁੱਖ", "-o", obj, env=native_env)
        run("link", obj, "-o", linked, env=native_env)
        compile("build", source, reference, "--single-core", "-O2")
        for candidate in (direct, linked, reference):
            execute(candidate, expected)

    for operation, value, shift, expected in (
        ("left", 21, 1, 42), ("right", -4, 1, 254),
        ("left", 1, 32, -signal.SIGILL), ("right", -4, -1, -signal.SIGILL),
    ):
        source = work / f"native-shift-{operation}-{shift}.nirmal"
        operator = "<<" if operation == "left" else ">>"
        source.write_text(
            f"ਕੰਮ f(x: ਪੂਰਨ੩੨,s: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ {{ ਵਾਪਸ (x {operator} s) & 255; }}\n"
            f"ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {{ ਵਾਪਸ f({value},{shift}); }}\n",
            encoding="utf-8",
        )
        native = work / f"shift-native-{operation}-{shift}"
        reference = work / f"shift-llvm-{operation}-{shift}"
        run("build", source, "--native", "-o", native, env=native_env)
        compile("build", source, reference, "-O2")
        execute(native, expected)
        execute(reference, expected)

    many_helpers = work / "native-decimal-function-ids.nirmal"
    many_helpers.write_text(
        "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ f115(); }\n" +
        "".join(f"ਕੰਮ f{i}() -> ਪੂਰਨ੩੨ {{ ਵਾਪਸ {42 if i == 115 else 0}; }}\n" for i in range(116)),
        encoding="utf-8",
    )
    many_binary = work / "native-decimal-function-ids"
    run("build", many_helpers, "--native", "-o", many_binary, env=native_env)
    execute(many_binary)

    loop_condition = (
        "ਅਸੁਰੱਖਿਅਤ ਬਦਲ total: [ਪੂਰਨ੩੨; 1];\n"
        "ਕੰਮ run(limit: ਪੂਰਨ੩੨, threshold: ਪੂਰਨ੩੨, delta: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { "
        "ਬਦਲ i = 0; ਅਸੁਰੱਖਿਅਤ { ਜਦਤੱਕ i < limit { "
        "ਜੇ i < threshold { total[0] = total[0] + delta; } "
        "i = i + 1; } ਵਾਪਸ total[0] & 255; } }\n"
    )
    for name, limit, threshold, delta, expected in (
        ("zero", 0, 10, 3, 0),
        ("none", 12, 0, 3, 0),
        ("some", 12, 7, 3, 21),
        ("all", 12, 12, 3, 36),
        ("skip-overflow", 2, 1, 2147483647, 255),
        ("take-overflow", 2, 2, 2147483647, -signal.SIGILL),
    ):
        source = work / f"native-loop-conditional-{name}.nirmal"
        source.write_text(
            loop_condition +
            f"ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {{ ਵਾਪਸ run({limit},{threshold},{delta}); }}\n", encoding="utf-8",
        )
        direct = work / f"loop-conditional-native-{name}"
        obj = work / f"loop-conditional-{name}.o"
        linked = work / f"loop-conditional-linked-{name}"
        reference = work / f"loop-conditional-llvm-{name}"
        run("build", source, "--native", "--single-core", "-o", direct, env=native_env)
        run("emit-obj", source, "--native", "--single-core", "--entry", "ਮੁੱਖ", "-o", obj, env=native_env)
        run("link", obj, "-o", linked, env=native_env)
        compile("build", source, reference, "--single-core", "-O2")
        for candidate in (direct, linked, reference):
            execute(candidate, expected)

    for value, expected in ((0, 1), (1, 42), (5, -signal.SIGILL)):
        source = work / f"native-nested-short-{value}.nirmal"
        source.write_text(
            "ਕੰਮ f(x: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਜੇ x > 0 && (x < 5 || x + 2147483647 > 0) "
            "{ ਵਾਪਸ 42; } ਨਹੀਂਤਾਂ { ਵਾਪਸ 1; } }\n"
            f"ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {{ ਵਾਪਸ f({value}); }}\n", encoding="utf-8",
        )
        direct = work / f"nested-short-native-{value}"
        reference = work / f"nested-short-llvm-{value}"
        run("build", source, "--native", "-o", direct, env=native_env)
        compile("build", source, reference, "-O2")
        execute(direct, expected)
        execute(reference, expected)

    two_arm_loop = (
        "ਅਸੁਰੱਖਿਅਤ ਬਦਲ total: [ਪੂਰਨ੩੨; 1];\n"
        "ਕੰਮ run(limit: ਪੂਰਨ੩੨, threshold: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { "
        "ਬਦਲ i = 0; ਅਸੁਰੱਖਿਅਤ { ਜਦਤੱਕ i < limit { "
        "ਜੇ i < threshold { total[0] = total[0] + 3; } "
        "ਨਹੀਂਤਾਂ { total[0] = total[0] + 5; } "
        "i = i + 1; } ਵਾਪਸ total[0] & 255; } }\n"
    )
    for name, limit, threshold, expected in (
        ("zero", 0, 3, 0), ("true", 4, 10, 12), ("false", 4, 0, 20), ("both", 10, 3, 44),
    ):
        source = work / f"native-two-arm-loop-{name}.nirmal"
        source.write_text(two_arm_loop +
                          f"ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {{ ਵਾਪਸ run({limit},{threshold}); }}\n", encoding="utf-8")
        direct = work / f"two-arm-native-{name}"
        obj = work / f"two-arm-{name}.o"
        linked = work / f"two-arm-linked-{name}"
        reference = work / f"two-arm-llvm-{name}"
        run("build", source, "--native", "--single-core", "-o", direct, env=native_env)
        run("emit-obj", source, "--native", "--single-core", "--entry", "ਮੁੱਖ", "-o", obj, env=native_env)
        run("link", obj, "-o", linked, env=native_env)
        compile("build", source, reference, "--single-core", "-O2")
        for candidate in (direct, linked, reference):
            execute(candidate, expected)

    loop_ir = compile("emit-ir", source, None, "--single-core", "--entry", "ਮੁੱਖ").stdout
    adds = re.findall(rb"(add i32 (%t[a-z0-9]+),[35])",
                      loop_ir)
    assert len(adds) == 2
    invalid_cross_edge = work / "native-two-arm-cross-edge.ll"
    invalid_cross_edge.write_bytes(loop_ir.replace(adds[1][0], adds[1][0].replace(adds[1][1], adds[0][1]), 1))
    rejected = subprocess.run([native_backend, invalid_cross_edge], env=native_env,
                              capture_output=True, timeout=10)
    assert rejected.returncode == 2 and not rejected.stdout

    for limit, expected in ((0, 0), (5, 19), (10, 29)):
        source = work / f"native-loop-nested-return-{limit}.nirmal"
        source.write_text(
            "ਕੰਮ run(limit: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਬਦਲ total = 0; ਬਦਲ i = 0; "
            "ਜਦਤੱਕ i < limit { ਜੇ i < 3 { total = total + 3; } "
            "ਨਹੀਂਤਾਂ ਜੇ i < 7 { total = total + 5; } ਨਹੀਂਤਾਂ { ਵਾਪਸ total; } "
            "i = i + 1; } ਵਾਪਸ total; }\n"
            f"ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {{ ਵਾਪਸ run({limit}); }}\n", encoding="utf-8",
        )
        direct = work / f"loop-nested-return-native-{limit}"
        reference = work / f"loop-nested-return-llvm-{limit}"
        run("build", source, "--native", "-o", direct, env=native_env)
        compile("build", source, reference, "-O2")
        execute(direct, expected)
        execute(reference, expected)

    early_returns = (
        "ਕੰਮ check(text: ਲਿਖਤ, marker: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { "
        "ਜੇ ਲੰਬਾਈ(text) < 3 || ਬਾਈਟ(text,0) != 37 || ਬਾਈਟ(text,1) != marker { ਵਾਪਸ 1; } "
        "ਰੱਖ digit = ਬਾਈਟ(text,2) - 48; "
        "ਜੇ digit < 0 { ਵਾਪਸ 2; } "
        "ਜੇ marker == 116 { ਵਾਪਸ digit + 40; } ਵਾਪਸ digit; }\n"
    )
    for name, value, marker, expected in (
        ("too-short", "%", 116, 1),
        ("wrong-marker", "%v2", 116, 1),
        ("negative-digit", "%t/", 116, 2),
        ("tagged", "%t2", 116, 42),
        ("untagged", "%v7", 118, 7),
    ):
        source = work / f"native-sequential-{name}.nirmal"
        source.write_text(
            early_returns + f'ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {{ ਵਾਪਸ check("{value}",{marker}); }}\n',
            encoding="utf-8",
        )
        direct = work / f"sequential-native-{name}"
        obj = work / f"sequential-{name}.o"
        linked = work / f"sequential-linked-{name}"
        reference = work / f"sequential-llvm-{name}"
        run("build", source, "--native", "-o", direct, env=native_env)
        run("emit-obj", source, "--native", "--entry", "ਮੁੱਖ", "-o", obj, env=native_env)
        run("link", obj, "-o", linked, env=native_env)
        compile("build", source, reference, "-O2")
        for candidate in (direct, linked, reference):
            execute(candidate, expected)

    for limit, expected in ((0, 1), (7, 42)):
        source = work / f"native-post-loop-conditional-{limit}.nirmal"
        source.write_text(
            "ਕੰਮ f(limit: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਬਦਲ i = 0; "
            "ਜਦਤੱਕ i < limit { i = i + 1; } "
            "ਜੇ i != 7 { ਵਾਪਸ 1; } ਵਾਪਸ i * 6; }\n"
            f"ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {{ ਵਾਪਸ f({limit}); }}\n", encoding="utf-8",
        )
        direct = work / f"post-loop-native-{limit}"
        reference = work / f"post-loop-llvm-{limit}"
        run("build", source, "--native", "-o", direct, env=native_env)
        compile("build", source, reference, "-O2")
        execute(direct, expected)
        execute(reference, expected)

    slot_probe = (
        "ਕੰਮ reserve(kind: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਜੇ kind < 0 { ਵਾਪਸ 1; } "
        "ਬਦਲ slots = 1; "
        "ਜੇ (kind >= 6 && kind < 17) || kind == 24 || kind == 29 || (kind >= 33 && kind <= 35) "
        "{ slots = slots + 1; } "
        "ਜੇ kind == 26 { slots = slots + 3; } ਵਾਪਸ slots + 40; }\n"
    )
    for kind, expected in ((-1, 1), (5, 41), (8, 42), (17, 41), (24, 42), (26, 44), (33, 42), (36, 41)):
        source = work / f"native-one-arm-{kind}.nirmal"
        source.write_text(slot_probe + f"ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {{ ਵਾਪਸ reserve({kind}); }}\n",
                          encoding="utf-8")
        direct = work / f"one-arm-native-{kind}"
        obj = work / f"one-arm-{kind}.o"
        linked = work / f"one-arm-linked-{kind}"
        reference = work / f"one-arm-llvm-{kind}"
        run("build", source, "--native", "-o", direct, env=native_env)
        run("emit-obj", source, "--native", "--entry", "ਮੁੱਖ", "-o", obj, env=native_env)
        run("link", obj, "-o", linked, env=native_env)
        compile("build", source, reference, "-O2")
        for candidate in (direct, linked, reference):
            execute(candidate, expected)

    nested_returns = (
        "ਕੰਮ classify(a: ਪੂਰਨ੩੨, b: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { "
        "ਜੇ a >= 0 { ਜੇ a > 5 { ਜੇ b > 1 { ਵਾਪਸ 42; } ਵਾਪਸ 7; } "
        "ਨਹੀਂਤਾਂ { ਜੇ b == 0 { ਵਾਪਸ 9; } ਵਾਪਸ 11; } } "
        "ਜੇ b < 0 { ਵਾਪਸ 13; } ਵਾਪਸ 17; }\n"
    )
    for a, b, expected in ((8, 2, 42), (8, 1, 7), (5, 0, 9), (5, 1, 11), (-1, -1, 13), (-1, 0, 17)):
        source = work / f"native-nested-returns-{expected}.nirmal"
        source.write_text(nested_returns + f"ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {{ ਵਾਪਸ classify({a},{b}); }}\n",
                          encoding="utf-8")
        direct = work / f"nested-return-native-{expected}"
        obj = work / f"nested-return-{expected}.o"
        linked = work / f"nested-return-linked-{expected}"
        reference = work / f"nested-return-llvm-{expected}"
        run("build", source, "--native", "-o", direct, env=native_env)
        run("emit-obj", source, "--native", "--entry", "ਮੁੱਖ", "-o", obj, env=native_env)
        run("link", obj, "-o", linked, env=native_env)
        compile("build", source, reference, "-O2")
        for candidate in (direct, linked, reference):
            execute(candidate, expected)

    for name, op, value, divisor, expected in (
        ("quotient", "/", 4294967338, 3, (4294967338 // 3) & 255),
        ("remainder", "%", -4294967303, 10, 253),
        ("minimum", "/", -9223372036854775808, 1, 0),
        ("zero", "/", 4294967338, 0, -signal.SIGILL),
        ("overflow", "/", -9223372036854775808, -1, -signal.SIGILL),
        ("remainder-overflow", "%", -9223372036854775808, -1, -signal.SIGILL),
    ):
        source = work / f"native-i64-div-{name}.nirmal"
        source.write_text(
            f"ਕੰਮ f(x: ਪੂਰਨ੬੪, y: ਪੂਰਨ੬੪) -> ਪੂਰਨ੬੪ {{ ਵਾਪਸ x {op} y; }}\n"
            f"ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {{ ਰੱਖ x: ਪੂਰਨ੬੪ = {value}; "
            f"ਰੱਖ y: ਪੂਰਨ੬੪ = {divisor}; ਵਾਪਸ ਜਾਂਚਬਦਲੀ(f(x,y) & 255); }}\n", encoding="utf-8",
        )
        direct = work / f"native-i64-div-{name}"
        reference = work / f"llvm-i64-div-{name}"
        run("build", source, "--native", "-o", direct, env=native_env)
        compile("build", source, reference, "-O2")
        execute(direct, expected)
        execute(reference, expected)

    joined_branches = (
        "ਕੰਮ select(index: ਪੂਰਨ੩੨, incoming: ਤਰਕ, wide: ਤਰਕ) -> ਪੂਰਨ੩੨ { ਬਦਲ result = 0; "
        "ਜੇ wide { ਜੇ incoming { result = 11; } ਨਹੀਂਤਾਂ { result = 13; } "
        "ਜੇ index == 4 { result = result + 31; } "
        "ਨਹੀਂਤਾਂ ਜੇ incoming { result = result + 17; } ਨਹੀਂਤਾਂ { result = result + 19; } "
        "ਵਾਪਸ result; } "
        "ਜੇ incoming { ਜੇ index == 0 { result = 2; } ਨਹੀਂਤਾਂ ਜੇ index == 1 { result = 3; } "
        "ਨਹੀਂਤਾਂ ਜੇ index == 2 { result = 5; } ਨਹੀਂਤਾਂ { result = 7; } } "
        "ਨਹੀਂਤਾਂ { ਜੇ index == 0 { result = 23; } ਨਹੀਂਤਾਂ ਜੇ index == 1 { result = 29; } "
        "ਨਹੀਂਤਾਂ ਜੇ index == 2 { result = 31; } ਨਹੀਂਤਾਂ { result = 37; } } ਵਾਪਸ result + 1; }\n"
    )
    for index, incoming, wide, expected in (
        (4, "ਸੱਚ", "ਸੱਚ", 42), (4, "ਝੂਠ", "ਸੱਚ", 44), (3, "ਸੱਚ", "ਸੱਚ", 28),
        (3, "ਝੂਠ", "ਸੱਚ", 32), (1, "ਸੱਚ", "ਝੂਠ", 4), (3, "ਝੂਠ", "ਝੂਠ", 38),
        (0, "ਝੂਠ", "ਝੂਠ", 24), (2, "ਸੱਚ", "ਝੂਠ", 6),
    ):
        source = work / f"native-joined-branches-{expected}.nirmal"
        source.write_text(joined_branches +
                          f"ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {{ ਵਾਪਸ select({index},{incoming},{wide}); }}\n",
                          encoding="utf-8")
        direct = work / f"joined-branches-native-{expected}"
        obj = work / f"joined-branches-{expected}.o"
        linked = work / f"joined-branches-linked-{expected}"
        reference = work / f"joined-branches-llvm-{expected}"
        run("build", source, "--native", "-o", direct, env=native_env)
        run("emit-obj", source, "--native", "--entry", "ਮੁੱਖ", "-o", obj, env=native_env)
        run("link", obj, "-o", linked, env=native_env)
        compile("build", source, reference, "-O2")
        for candidate in (direct, linked, reference):
            execute(candidate, expected)

    shared_join = (
        "ਕੰਮ width(kind: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਬਦਲ limit = 10; "
        "ਜੇ kind == 2 { limit = 9; } ਨਹੀਂਤਾਂ ਜੇ kind == 3 { limit = 11; } "
        "ਨਹੀਂਤਾਂ ਜੇ kind == 4 { limit = 12; } ਵਾਪਸ limit; }\n"
    )
    for kind, expected in ((0, 10), (2, 9), (3, 11), (4, 12), (5, 10)):
        source = work / f"native-shared-parent-join-{kind}.nirmal"
        source.write_text(shared_join + f"ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {{ ਵਾਪਸ width({kind}); }}\n",
                          encoding="utf-8")
        direct = work / f"shared-parent-join-native-{kind}"
        reference = work / f"shared-parent-join-llvm-{kind}"
        run("build", source, "--native", "-o", direct, env=native_env)
        compile("build", source, reference, "-O2")
        execute(direct, expected)
        execute(reference, expected)

    for flag, selector, expected in (("ਝੂਠ", 1, 3), ("ਸੱਚ", 1, 42), ("ਸੱਚ", 2, 17), ("ਸੱਚ", 3, 23)):
        source = work / f"native-join-in-one-arm-{expected}.nirmal"
        source.write_text(
            "ਕੰਮ f(flag: ਤਰਕ, selector: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਬਦਲ value = 3; "
            "ਜੇ flag { ਜੇ selector == 1 { value = 42; } "
            "ਨਹੀਂਤਾਂ ਜੇ selector == 2 { value = 17; } ਨਹੀਂਤਾਂ { value = 23; } } ਵਾਪਸ value; }\n"
            f"ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {{ ਵਾਪਸ f({flag},{selector}); }}\n", encoding="utf-8",
        )
        direct = work / f"join-in-one-arm-native-{expected}"
        reference = work / f"join-in-one-arm-llvm-{expected}"
        run("build", source, "--native", "-o", direct, env=native_env)
        compile("build", source, reference, "-O2")
        execute(direct, expected)
        execute(reference, expected)

    for flag, selector, expected in (("ਸੱਚ", 1, 42), ("ਸੱਚ", 2, 7), ("ਝੂਠ", 1, 3)):
        source = work / f"native-return-within-one-arm-{expected}.nirmal"
        source.write_text(
            "ਕੰਮ f(flag: ਤਰਕ, code: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਬਦਲ value = 3; "
            "ਜੇ flag { ਜੇ code == 1 { ਵਾਪਸ 42; } ਨਹੀਂਤਾਂ { value = 7; } } ਵਾਪਸ value; }\n"
            f"ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {{ ਵਾਪਸ f({flag},{selector}); }}\n", encoding="utf-8",
        )
        direct = work / f"return-within-one-arm-native-{expected}"
        reference = work / f"return-within-one-arm-llvm-{expected}"
        run("build", source, "--native", "-o", direct, env=native_env)
        compile("build", source, reference, "-O2")
        execute(direct, expected)
        execute(reference, expected)

    # The emitter numbers names across the module. High and colliding
    # names must still refer to distinct values within each function.
    private_ir = compile("emit-ir", source, None, "--entry", "ਮੁੱਖ", "--single-core").stdout
    def sparse_name(match):
        number = int(match[2], 36) * 1024 + 1024
        digits = b"0123456789abcdefghijklmnopqrstuvwxyz"
        encoded = b""
        while number:
            number, digit = divmod(number, 36)
            encoded = digits[digit:digit + 1] + encoded
        return match[1] + encoded
    normal_names = work / "native-normal-names.ll"
    sparse_names = work / "native-sparse-names.ll"
    normal_names.write_bytes(private_ir)
    sparse_names.write_bytes(re.sub(rb"(%[tvL]|^L)([0-9a-z]+)(?=[,):=\n ])", sparse_name, private_ir,
                                    flags=re.MULTILINE))
    normal = subprocess.run([native_backend, normal_names], env=native_env, capture_output=True, timeout=10)
    sparse = subprocess.run([native_backend, sparse_names], env=native_env, capture_output=True, timeout=10)
    assert normal.returncode == sparse.returncode == 0 and sparse.stdout == normal.stdout
    overlong_name = work / "native-overlong-name.ll"
    first_local = re.search(rb"%v[0-9a-z]+", private_ir).group(0)
    overlong_name.write_bytes(private_ir.replace(first_local, b"%vzzzzzzzz"))
    refused = subprocess.run([native_backend, overlong_name], env=native_env, capture_output=True, timeout=10)
    assert refused.returncode == 2 and not refused.stdout

    for flag, selector, expected in (("ਸੱਚ", 1, 23), ("ਸੱਚ", 2, 17), ("ਸੱਚ", 3, 42), ("ਝੂਠ", 2, 42)):
        source = work / f"native-parent-false-join-{flag}-{selector}.nirmal"
        source.write_text(
            "ਕੰਮ select(active: ਤਰਕ, key: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਬਦਲ value = 42; "
            "ਜੇ active { ਜੇ key == 1 { value = 23; } ਨਹੀਂਤਾਂ ਜੇ key == 2 { ਵਾਪਸ 17; } } ਵਾਪਸ value; }\n"
            f"ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {{ ਵਾਪਸ select({flag}, {selector}); }}\n", encoding="utf-8",
        )
        direct = source.with_suffix(".native")
        reference = source.with_suffix(".llvm")
        run("build", source, "--native", "-o", direct, env=native_env)
        compile("build", source, reference, "-O2")
        execute(direct, expected)
        execute(reference, expected)

    for first, second, early, expected in (
        ("ਸੱਚ", "ਝੂਠ", "ਝੂਠ", 42), ("ਝੂਠ", "ਝੂਠ", "ਝੂਠ", 17),
        ("ਸੱਚ", "ਸੱਚ", "ਸੱਚ", 23), ("ਸੱਚ", "ਸੱਚ", "ਝੂਠ", 8),
    ):
        source = work / f"native-forward-after-join-{expected}.nirmal"
        source.write_text(
            "ਕੰਮ choose(first: ਤਰਕ, second: ਤਰਕ, early: ਤਰਕ) -> ਪੂਰਨ੩੨ { ਬਦਲ value = 0; "
            "ਜੇ first { value = 42; } ਨਹੀਂਤਾਂ { value = 17; } "
            "ਜੇ second { ਜੇ early { ਵਾਪਸ 23; } ਵਾਪਸ 8; } ਨਹੀਂਤਾਂ { } ਵਾਪਸ value; }\n"
            f"ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {{ ਵਾਪਸ choose({first}, {second}, {early}); }}\n",
            encoding="utf-8",
        )
        direct = source.with_suffix(".native")
        reference = source.with_suffix(".llvm")
        run("build", source, "--native", "-o", direct, env=native_env)
        compile("build", source, reference, "-O2")
        execute(direct, expected)
        execute(reference, expected)

    for depth, value, expected in ((14, 42, 42), (14, 9, 10), (63, 63, 42), (64, 64, None)):
        source = work / f"native-branch-depth-{depth}-{value}.nirmal"
        source.write_text(
            "ਕੰਮ choose(value: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { "
            + "".join(f"ਜੇ value >= {level} {{ " for level in range(1, depth + 1))
            + "ਵਾਪਸ 42; "
            + "".join(f"}} ਨਹੀਂਤਾਂ {{ ਵਾਪਸ {level}; }} " for level in range(depth, 0, -1))
            + f"}}\nਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {{ ਵਾਪਸ choose({value}); }}\n",
            encoding="utf-8",
        )
        direct = source.with_suffix(".native")
        run("build", source, "--native", "-o", direct, ok=expected is not None, env=native_env)
        if expected is None:
            assert not direct.exists()
        else:
            reference = source.with_suffix(".llvm")
            compile("build", source, reference, "-O2")
            execute(direct, expected)
            execute(reference, expected)

    initial_text = "ਸਤਿ"
    updated_text = "ਸਤਿ ਸ੍ਰੀ ਅਕਾਲ"
    for flag in ("ਸੱਚ", "ਝੂਠ"):
        source = work / f"native-mutable-text-{flag}.nirmal"
        source.write_text(
            "ਕੰਮ choose(change: ਤਰਕ, update: ਲਿਖਤ) -> ਪੂਰਨ੩੨ { "
            f'ਬਦਲ value = "{initial_text}"; ਰੱਖ original = value; '
            'ਜੇ change { value = "ਅ"; value = update; } '
            "ਵਾਪਸ ਲੰਬਾਈ(original) + ਲੰਬਾਈ(value); }\n"
            f'ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {{ ਵਾਪਸ choose({flag}, "{updated_text}"); }}\n',
            encoding="utf-8",
        )
        expected = len(initial_text.encode()) + len((updated_text if flag == "ਸੱਚ" else initial_text).encode())
        direct = source.with_suffix(".native")
        reference = source.with_suffix(".llvm")
        run("build", source, "--native", "-o", direct, env=native_env)
        compile("build", source, reference, "-O2")
        execute(direct, expected)
        execute(reference, expected)

    uninitialized_text = work / "native-mutable-text-uninitialized.ll"
    text_ir = compile("emit-ir", source, None, "--entry", "ਮੁੱਖ", "--single-core").stdout
    changed_ir, removed = re.subn(rb"(?m)^store %x %t[0-9a-z]+,ptr %v[0-9a-z]+\n", b"", text_ir, count=1)
    assert removed == 1
    uninitialized_text.write_bytes(changed_ir)
    refused = subprocess.run([native_backend, uninitialized_text], env=native_env, capture_output=True, timeout=10)
    assert refused.returncode == 2 and not refused.stdout

    for outer, inner, start, expected in (
        (6, 7, 0, 42),
        (0, 7, 2147483647, 255),
        (6, 0, 2147483647, 255),
        (1, 1, 2147483647, -signal.SIGILL),
    ):
        source = work / f"native-inner-loop-{outer}-{inner}.nirmal"
        source.write_text(
            f"ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {{ ਬਦਲ total = {start}; ਬਦਲ i = 0; "
            f"ਜਦਤੱਕ i < {outer} {{ ਬਦਲ j = 0; ਜਦਤੱਕ j < {inner} && i < {outer} {{ "
            "total = total + 1; j = j + 1; } i = i + 1; } ਵਾਪਸ total & 255; }\n",
            encoding="utf-8",
        )
        direct = source.with_suffix(".native")
        reference = source.with_suffix(".llvm")
        run("build", source, "--native", "-o", direct, env=native_env)
        compile("build", source, reference, "-O2")
        execute(direct, expected)
        execute(reference, expected)

    for first, second, initial, expected in (
        (6, 6, 0, 42), (0, 6, 0, 30), (6, 0, 0, 12),
        (0, 1, 2147483647, -signal.SIGILL),
    ):
        source = work / f"native-sequential-loop-{first}-{second}.nirmal"
        source.write_text(
            f"ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {{ ਬਦਲ value = {initial}; ਬਦਲ i = 0; "
            f"ਜਦਤੱਕ i < {first} {{ value = value + 2; i = i + 1; }} ਬਦਲ j = 0; "
            f"ਜਦਤੱਕ j < {second} {{ value = value + 5; j = j + 1; }} ਵਾਪਸ value; }}\n",
            encoding="utf-8",
        )
        direct = source.with_suffix(".native")
        reference = source.with_suffix(".llvm")
        run("build", source, "--native", "-o", direct, env=native_env)
        compile("build", source, reference, "-O2")
        execute(direct, expected)
        execute(reference, expected)

    for active, fallback, count, initial, expected in (
        ("ਸੱਚ", "ਝੂਠ", 6, 0, 42), ("ਸੱਚ", "ਸੱਚ", 0, 0, 0),
        ("ਝੂਠ", "ਸੱਚ", 6, 0, 23), ("ਝੂਠ", "ਝੂਠ", 6, 0, 0),
        ("ਸੱਚ", "ਝੂਠ", 1, 2147483647, -signal.SIGILL),
    ):
        source = work / f"native-branch-loop-{active}-{fallback}-{count}.nirmal"
        source.write_text(
            "ਕੰਮ choose(active: ਤਰਕ, fallback: ਤਰਕ, count: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { "
            f"ਬਦਲ value = {initial}; ਜੇ active {{ ਬਦਲ i = 0; "
            "ਜਦਤੱਕ i < count { value = value + 7; i = i + 1; } "
            "} ਨਹੀਂਤਾਂ ਜੇ fallback { value = 23; } ਵਾਪਸ value; }\n"
            f"ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {{ ਵਾਪਸ choose({active}, {fallback}, {count}); }}\n",
            encoding="utf-8",
        )
        direct = source.with_suffix(".native")
        reference = source.with_suffix(".llvm")
        run("build", source, "--native", "-o", direct, env=native_env)
        compile("build", source, reference, "-O2")
        execute(direct, expected)
        execute(reference, expected)

    for skip, initial, expected in (
        (5, 0, 42), (11, 2147483647, 255), (10, 2147483647, -signal.SIGILL),
    ):
        source = work / f"native-loop-continue-{skip}.nirmal"
        source.write_text(
            f"ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {{ ਬਦਲ value = {initial}; ਬਦਲ i = 0; "
            f"ਜਦਤੱਕ i < 10 {{ i = i + 1; ਜੇ i < {skip} {{ ਜਾਰੀ; }} "
            "value = value + 7; } ਵਾਪਸ value & 255; }\n", encoding="utf-8",
        )
        direct = source.with_suffix(".native")
        reference = source.with_suffix(".llvm")
        run("build", source, "--native", "-o", direct, env=native_env)
        compile("build", source, reference, "-O2")
        execute(direct, expected)
        execute(reference, expected)

    for skip, initial, expected in (
        (4, 0, 42), (10, 2147483647, 255), (9, 2147483647, -signal.SIGILL),
    ):
        source = work / f"native-loop-continue-body-{skip}.nirmal"
        source.write_text(
            f"ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {{ ਬਦਲ value = {initial}; ਬਦਲ i = 0; "
            f"ਜਦਤੱਕ i < 10 {{ ਜੇ i < {skip} {{ i = i + 1; ਜਾਰੀ; }} "
            "value = value + 7; i = i + 1; } ਵਾਪਸ value & 255; }\n",
            encoding="utf-8",
        )
        direct = source.with_suffix(".native")
        reference = source.with_suffix(".llvm")
        run("build", source, "--native", "-o", direct, env=native_env)
        compile("build", source, reference, "-O2")
        execute(direct, expected)
        execute(reference, expected)

    for active, expected in (("ਸੱਚ", 42), ("ਝੂਠ", 0)):
        source = work / f"native-one-arm-loops-{active}.nirmal"
        source.write_text(
            "ਕੰਮ f(active: ਤਰਕ) -> ਪੂਰਨ੩੨ { ਬਦਲ value = 0; ਜੇ active { "
            "ਬਦਲ i = 0; ਜਦਤੱਕ i < 6 { value = value + 2; i = i + 1; } "
            "ਬਦਲ j = 0; ਜਦਤੱਕ j < 6 { value = value + 5; j = j + 1; } "
            "} ਵਾਪਸ value; }\n"
            f"ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {{ ਵਾਪਸ f({active}); }}\n", encoding="utf-8",
        )
        direct = source.with_suffix(".native")
        reference = source.with_suffix(".llvm")
        run("build", source, "--native", "-o", direct, env=native_env)
        compile("build", source, reference, "-O2")
        execute(direct, expected)
        execute(reference, expected)

    for active, initial, expected in (
        ("ਸੱਚ", 0, 42), ("ਝੂਠ", 2147483647, 0), ("ਸੱਚ", 2147483647, -signal.SIGILL),
    ):
        source = work / f"native-loop-header-guard-{active}-{initial}.nirmal"
        source.write_text(
            "ਕੰਮ f(active: ਤਰਕ, start: ਪੂਰਨ੩੨) -> ਪੂਰਨ੩੨ { ਬਦਲ value = 0; "
            "ਜੇ active { ਬਦਲ i = start; ਜਦਤੱਕ i + 1 <= 6 { value = value + 7; i = i + 1; } } "
            f"ਵਾਪਸ value; }}\nਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {{ ਵਾਪਸ f({active}, {initial}); }}\n",
            encoding="utf-8",
        )
        direct = source.with_suffix(".native")
        reference = source.with_suffix(".llvm")
        run("build", source, "--native", "-o", direct, env=native_env)
        compile("build", source, reference, "-O2")
        execute(direct, expected)
        execute(reference, expected)

    nested_tail = work / "native-tail-loop.nirmal"
    nested_tail.write_text(
        "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਬਦਲ i = 0; ਬਦਲ value = 0; ਜਦਤੱਕ i < 6 { "
        "i = i + 1; ਬਦਲ j = 0; ਜਦਤੱਕ j < 7 { j = j + 1; value = value + 1; } } "
        "ਵਾਪਸ value; }\n", encoding="utf-8",
    )
    tail_native = nested_tail.with_suffix(".native")
    tail_llvm = nested_tail.with_suffix(".llvm")
    run("build", nested_tail, "--native", "-o", tail_native, env=native_env)
    compile("build", nested_tail, tail_llvm, "-O2")
    execute(tail_native)
    execute(tail_llvm)

    relocated = work / "native-many-data-relocations.nirmal"
    relocated.write_text(
        "ਅਸੁਰੱਖਿਅਤ ਬਦਲ cell: [ਪੂਰਨ੩੨; 1];\n"
        "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਅਸੁਰੱਖਿਅਤ { "
        + "cell[0] = 42; " * 4200 + "ਵਾਪਸ cell[0]; } }\n",
        encoding="utf-8",
    )
    relocated_obj = relocated.with_suffix(".o")
    relocated_exe = relocated.with_suffix(".native")
    run("emit-obj", relocated, "--native", "--single-core", "--entry", "ਮੁੱਖ", "-o", relocated_obj,
        env=native_env)
    run("link", relocated_obj, "-o", relocated_exe, env=native_env)
    execute(relocated_exe)

    long_chain = work / "native-large-code.nirmal"
    count = 640
    long_chain.write_text(
        "".join(f"ਕੰਮ f{i}() -> ਪੂਰਨ੩੨ {{ ਵਾਪਸ f{i+1}(); }}\n" for i in range(count - 1)) +
        f"ਕੰਮ f{count-1}() -> ਪੂਰਨ੩੨ {{ ਵਾਪਸ 42; }}\n" +
        "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { ਵਾਪਸ f0(); }\n", encoding="utf-8",
    )
    large_obj = work / "native-large-code.o"
    large_exe = work / "native-large-code"
    run("emit-obj", long_chain, "--native", "--entry", "ਮੁੱਖ", "-o", large_obj, env=native_env)
    sections = subprocess.check_output(["readelf", "-SW", large_obj])
    text_section = re.search(rb"\.text\s+PROGBITS\s+\S+\s+\S+\s+([0-9a-f]+)", sections)
    assert text_section and int(text_section[1], 16) > 16384
    run("link", large_obj, "-o", large_exe, env=native_env)
    execute(large_exe)

    many_calls = work / "native-many-calls.nirmal"
    many_calls.write_text(
        "ਕੰਮ leaf() { }\n"
        + "".join(f"ਕੰਮ batch{i}() {{ " + "leaf(); " * 350 + "}\n" for i in range(7))
        + "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ { "
        + "".join(f"batch{i}(); " for i in range(7))
        + "ਵਾਪਸ 42; }\n",
        encoding="utf-8",
    )
    many_calls_exe = many_calls.with_suffix(".native")
    run("build", many_calls, "--native", "-o", many_calls_exe, env=native_env)
    execute(many_calls_exe)

    def base36(index):
        digits = "0123456789abcdefghijklmnopqrstuvwxyz"
        result = ""
        while index:
            index, digit = divmod(index, 36)
            result = digits[digit] + result
        return result or "0"

    dense_ir = work / "native-many-local-names.ll"
    arm_count = 1100
    operations = [
        f"%t{base36(i)}=add i32 {42 if i == 0 else '%t' + base36(i - 1)},0\n"
        for i in range(4500)
    ]
    edges = "".join(f"br label %L{base36(i)}\nL{base36(i)}:\n" for i in range(arm_count))
    prefix = "%x=type{ptr,i32}\ndefine i32 @nirmal_entry() noredzone nounwind {\nentry:\n"
    tail = good_text_ir[good_text_ir.index(b"define i32 @main("):]
    dense_ir.write_bytes((prefix + edges + "".join(operations) + "ret i32 %t"
                          + base36(len(operations) - 1) + "\n}\n").encode() + tail)
    assembled = subprocess.run([native_backend, dense_ir, "--emit-object", "--with-entry"],
                               env=native_env, capture_output=True, timeout=15)
    assert assembled.returncode == 0, assembled.stderr
    dense_obj = dense_ir.with_suffix(".o")
    dense_obj.write_bytes(assembled.stdout)
    dense_exe = dense_ir.with_suffix(".native")
    run("link", dense_obj, "-o", dense_exe, env=native_env)
    execute(dense_exe)

    over_limit = work / "native-code-over-limit.ll"
    large_ir = compile("emit-ir", long_chain, None, "--entry", "ਮੁੱਖ").stdout
    tail = large_ir[large_ir.index(b"define i32 @main("):]
    # The aggregate backend raises the code buffer from 1 to 16 MiB.
    # Retain the old 200k-store case as a positive execution check,
    # then go past the real cap (each store emits seven bytes).
    def store_fixture(count):
        return (b"%x=type{ptr,i32}\ndefine i32 @nirmal_entry() noredzone nounwind {\nentry:\n%v0=alloca i32\n"
                + b"store i32 42,ptr %v0\n" * count + b"ret i32 42\n}\n" + tail)

    over_limit.write_bytes(store_fixture(200000))
    large = subprocess.run([native_backend, over_limit], env=native_env, capture_output=True,
                           check=True, timeout=20)
    assert (1 << 20) < len(large.stdout) < (16 << 20)
    large_exe = work / "native-large-code"
    large_exe.write_bytes(large.stdout)
    large_exe.chmod(0o700)
    execute(large_exe)
    over_limit.write_bytes(store_fixture(2500000))
    refused = subprocess.run([native_backend, over_limit], env=native_env, capture_output=True, timeout=60)
    assert refused.returncode == 2 and not refused.stdout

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
    # Rebuild the Nirmal-written driver using the installed driver's
    # public CLI and its prebuilt platform support object.
    second=work/"generation2"
    second.mkdir()
    shutil.copy2(rebuilt,second/"nirmal-emitter")
    shutil.copy2(installed/"nirmal-host-io.o",second/"nirmal-host-io.o")
    shutil.copy2(installed/"nirmal-driver-posix.o",second/"nirmal-driver-posix.o")
    driver_source=work/"compiler.nirmal"
    shutil.copy2(root/"compiler/selfhost/compiler.nirmal",driver_source)
    shim=work/"@driver shim.o"
    shutil.copy2(installed/"nirmal-driver-posix.o",shim)
    compile("build",driver_source,second/"nirmal-self","-O2","--link-object",shim.name)
    def gen2(*args):
        p=subprocess.run([str(second/"nirmal-self"),*map(str,args)],cwd=work,env=env,capture_output=True,timeout=120)
        assert p.returncode==0,(args,p.returncode,p.stdout[-300:],p.stderr[-300:])
        return p
    gen2("--version")
    gen2("check",good,"--clang",clang)
    gen2("build",good,"--clang",clang,"-O2","-o",work/"generation2-app")
    assert execute(work/"generation2-app").stdout=="ਸਤਿ\n".encode()
    # Rebuild both Nirmal components again from generation2.
    third=work/"generation3"
    third.mkdir()
    gen2("build",local,"--single-core","--clang",clang,"-O2","-o",third/"nirmal-emitter")
    gen2("build",driver_source,"--clang",clang,"-O2","--link-object",second/"nirmal-driver-posix.o","-o",third/"nirmal-self")
    for name in ("nirmal-host-io.o","nirmal-driver-posix.o"):
        shutil.copy2(second/name,third/name)
    p=subprocess.run([str(third/"nirmal-self"),"build",str(good),"--clang",clang,"-o",str(work/"generation3-app")],cwd=work,env=env,capture_output=True,timeout=120)
    assert p.returncode==0,(p.stdout[-300:],p.stderr[-300:])
    assert execute(work/"generation3-app").stdout=="ਸਤਿ\n".encode()
    # Reject object options in check mode and response-file-like arguments
    # which aren't explicit .o paths. A missing object cannot publish.
    compile("check",good,None,"--link-object",shim.name,ok=False)
    compile("build",good,work/"missing-link","--link-object","missing.o",ok=False)
    assert not (work/"missing-link").exists()
    compile("build",good,work/"bad-link","--link-object","@untrusted-args",ok=False)
    assert not (work/"bad-link").exists()
    print("SELF_DRIVER_PASS modes=4 rust_runtime_dependency=0 self_rebuild=2 safety=pass generations=3")
