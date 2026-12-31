#!/usr/bin/env python3
# SPDX-License-Identifier: Apache-2.0
"""Build the actual Nirmal Android payload (NIR-CODE-04).

Compiles the real mobile sources (mobile.nirmal + hello.nirmal +
shell.nirmal, not the fixed native/ generator) with
nirmal_frontend.py into the AArch64 IR of aarch64_codegen.py and
wraps it as libnirmal_mobile.so: ELF64 ET_DYN, e_machine=183,
16 KiB page alignment, exported nirmal_mobile_*/nirmal_hello_*/
nirmal_shell_* symbols plus the relocated
nirmal_mobile_callback_table (R_AARCH64_RELATIVE entries the
loader applies), zero DT_NEEDED, globals in a separate RW page
after the table (W^X), DT_SONAME set so the NativeActivity glue
can link against it. Also builds static ET_EXEC forms of the
acceptance sources with their ਮੁੱਖ as main, ready for the first
qemu-aarch64 / device run; building them is not running them
(see payload README gates). Signing is separate (debug test key
in the payload script; release key owner-held, never here).

Usage: python3 compiler/cross/build_mobile_payload.py OUT_DIR
"""
import hashlib
import os
import struct
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import aarch64_codegen as a
import nirmal_frontend as fe

REPO = os.path.dirname(os.path.dirname(os.path.dirname(
    os.path.abspath(__file__))))
SONAME = "libnirmal_mobile.so"
PAGE_SIZE = 0x4000
PAYLOAD_SOURCES = ["mobile/mobile.nirmal", "mobile/hello.nirmal",
                   "mobile/shell.nirmal"]
CALLBACK_TABLE_BYTES = 8 * len(fe.CALLBACK_TABLE)


def _read(rel):
    with open(os.path.join(REPO, rel), encoding="utf-8") as fh:
        return fh.read()


def build_payload(mobile_source=None, extra_sources=None):
    """Real mobile sources -> (so_bytes, compile_info).

    All public functions must have export symbols (require_mapped).
    mobile_source overrides mobile.nirmal (mutation tests);
    extra_sources maps a payload path to replacement text.
    """
    extra_sources = extra_sources or {}
    sources = []
    for rel in PAYLOAD_SOURCES:
        if rel == "mobile/mobile.nirmal" and mobile_source is not None:
            text = mobile_source
        else:
            text = extra_sources.get(rel) or _read(rel)
        sources.append((rel, text))
    functions, globals_ = fe.compile_sources(
        sources, fe.MOBILE_EXPORTS, require_mapped=True)
    info = a.compile_program_ex(
        functions, globals_, text_vaddr=PAGE_SIZE,
        page_size=PAGE_SIZE, data_prefix=CALLBACK_TABLE_BYTES)
    if sorted(info["exports"]) != sorted(fe.MOBILE_EXPORTS.values()):
        raise ValueError("payload exports do not match MOBILE_EXPORTS")
    # Relocated NativeActivity callback table at the data page
    # base; globals follow it (data_prefix). Null slots stay 0.
    table = b""
    relocations = []
    for i, name in enumerate(fe.CALLBACK_TABLE):
        if name is None:
            table += struct.pack("<Q", 0)
        else:
            addend = PAGE_SIZE + info["exports"][name]
            table += struct.pack("<Q", addend)
            relocations.append((8 * i, a.R_AARCH64_RELATIVE, addend))
    info["callback_table"] = list(fe.CALLBACK_TABLE)
    info["relocations"] = relocations
    so = a.build_shared_object(
        info["code"], info["exports"], info["bss_size"],
        info["data_vaddr"], soname=SONAME, page_size=PAGE_SIZE,
        text_vaddr=PAGE_SIZE, data_bytes=table,
        relocations=relocations,
        data_symbols={"nirmal_mobile_callback_table":
                      (info["data_vaddr"], len(table))})
    return so, info


def build_test_exec(test_rel):
    """mobile.nirmal + an acceptance source -> static ET_EXEC bytes
    whose _start calls ਮੁੱਖ (main) and exits with its result."""
    functions, globals_ = fe.compile_sources(
        [(rel, _read(rel)) for rel in PAYLOAD_SOURCES] +
        [(test_rel, _read(test_rel))],
        {"ਮੁੱਖ": "main"})
    info = a.compile_program_ex(functions, globals_,
                                text_vaddr=0x401000)
    code = info["code"]
    wrapper = a.start_wrapper(info["offsets"]["main"] - len(code))
    exec_code = code + b"".join(struct.pack("<I", w) for w in wrapper)
    return a.build_static_exec(exec_code, len(code),
                               info["bss_size"], info["data_vaddr"])


def verify_artifacts(out_dir, artifacts):
    """Fail closed if any expected output is missing, truncated or
    corrupt on disk. artifacts is [(name, expected_bytes), ...];
    raises RuntimeError naming the first bad output. A build that
    silently omits android_test_aarch64 / mobile_test_aarch64 (or
    writes a short file) must never report success."""
    for name, blob in artifacts:
        path = os.path.join(out_dir, name)
        try:
            with open(path, "rb") as fh:
                on_disk = fh.read()
        except OSError as exc:
            raise RuntimeError(
                f"missing output {name}: {exc}") from exc
        if len(on_disk) != len(blob):
            raise RuntimeError(
                f"output {name} is {len(on_disk)} bytes, "
                f"expected {len(blob)}")
        if hashlib.sha256(on_disk).digest() != \
                hashlib.sha256(blob).digest():
            raise RuntimeError(f"output {name} hash mismatch")


def main(argv):
    out_dir = argv[1] if len(argv) > 1 else "/tmp/nirmal-mobile-payload"
    os.makedirs(out_dir, exist_ok=True)
    so, info = build_payload()
    artifacts = [(SONAME, so),
                 ("mobile_test_aarch64",
                  build_test_exec("mobile/mobile_test.nirmal")),
                 ("hello_mobile_aarch64",
                  build_test_exec("mobile/examples/hello_mobile.nirmal")),
                 ("android_test_aarch64",
                  build_test_exec("mobile/android_test.nirmal"))]
    for name, blob in artifacts:
        path = os.path.join(out_dir, name)
        with open(path, "wb") as fh:
            fh.write(blob)
        if name.endswith("_aarch64"):
            os.chmod(path, 0o755)
        print(f"{path} {len(blob)} bytes sha256 "
              f"{hashlib.sha256(blob).hexdigest()}")
    verify_artifacts(out_dir, artifacts)
    print(f"payload code {len(info['code'])} bytes, "
          f"bss {info['bss_size']} bytes at {info['data_vaddr']:#x}, "
          f"{len(info['exports'])} exports + callback table "
          f"({len(info['relocations'])} RELATIVE relocations), "
          f"16 KiB pages, no DT_NEEDED")
    print("exports:", ", ".join(sorted(info["exports"])))
    print("gates: built only; qemu/emulator/device runs are separate "
          "(mobile/android/payload/README.md)")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
