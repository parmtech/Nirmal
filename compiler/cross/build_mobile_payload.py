#!/usr/bin/env python3
# SPDX-License-Identifier: Apache-2.0
"""Build the actual Nirmal Android payload (NIR-CODE-04).

Compiles mobile/mobile.nirmal with nirmal_frontend.py into the
AArch64 IR of aarch64_codegen.py and wraps it as
libnirmal_mobile.so: ELF64 ET_DYN, e_machine=183, 15 exported
nirmal_mobile_* symbols, zero DT_NEEDED, globals in a separate RW
BSS page (W^X), DT_SONAME set so the NativeActivity shell can link
against it. Also builds static ET_EXEC forms of the acceptance
sources (mobile_test.nirmal, examples/hello_mobile.nirmal) with
their ਮੁੱਖ as main, ready for the first qemu-aarch64 / device run;
building them is not running them (see payload README gates).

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


def _read(rel):
    with open(os.path.join(REPO, rel), encoding="utf-8") as fh:
        return fh.read()


def build_payload(mobile_source=None):
    """mobile.nirmal -> (so_bytes, compile_info). All public
    functions must have export symbols (require_mapped)."""
    source = mobile_source if mobile_source is not None \
        else _read("mobile/mobile.nirmal")
    functions, globals_ = fe.compile_sources(
        [("mobile/mobile.nirmal", source)],
        fe.MOBILE_EXPORTS, require_mapped=True)
    info = a.compile_program_ex(functions, globals_)
    if sorted(info["exports"]) != sorted(fe.MOBILE_EXPORTS.values()):
        raise ValueError("payload exports do not match MOBILE_EXPORTS")
    so = a.build_shared_object(info["code"], info["exports"],
                               info["bss_size"], info["data_vaddr"],
                               soname=SONAME)
    return so, info


def build_test_exec(test_rel):
    """mobile.nirmal + an acceptance source -> static ET_EXEC bytes
    whose _start calls ਮੁੱਖ (main) and exits with its result."""
    functions, globals_ = fe.compile_sources(
        [("mobile/mobile.nirmal", _read("mobile/mobile.nirmal")),
         (test_rel, _read(test_rel))],
        {"ਮੁੱਖ": "main"})
    info = a.compile_program_ex(functions, globals_,
                                text_vaddr=0x401000)
    code = info["code"]
    wrapper = a.start_wrapper(info["offsets"]["main"] - len(code))
    exec_code = code + b"".join(struct.pack("<I", w) for w in wrapper)
    return a.build_static_exec(exec_code, len(code),
                               info["bss_size"], info["data_vaddr"])


def main(argv):
    out_dir = argv[1] if len(argv) > 1 else "/tmp/nirmal-mobile-payload"
    os.makedirs(out_dir, exist_ok=True)
    so, info = build_payload()
    artifacts = [(SONAME, so),
                 ("mobile_test_aarch64",
                  build_test_exec("mobile/mobile_test.nirmal")),
                 ("hello_mobile_aarch64",
                  build_test_exec("mobile/examples/hello_mobile.nirmal"))]
    for name, blob in artifacts:
        path = os.path.join(out_dir, name)
        with open(path, "wb") as fh:
            fh.write(blob)
        print(f"{path} {len(blob)} bytes sha256 "
              f"{hashlib.sha256(blob).hexdigest()}")
    print(f"payload code {len(info['code'])} bytes, "
          f"bss {info['bss_size']} bytes at {info['data_vaddr']:#x}, "
          f"{len(info['exports'])} exports, no DT_NEEDED")
    print("exports:", ", ".join(sorted(info["exports"])))
    print("gates: built only; qemu/emulator/device runs are separate "
          "(mobile/android/payload/README.md)")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
