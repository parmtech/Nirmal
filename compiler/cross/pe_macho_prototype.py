#!/usr/bin/env python3
# SPDX-License-Identifier: Apache-2.0
"""Reference prototype: minimal PE32+ (Windows x86-64) and Mach-O 64
(macOS x86-64 / ARM64) console executables, written from scratch with
only the Python standard library.

This is a *format feasibility prototype* for NIR-CODE-03/06/07. It is
NOT the Nirmal compiler and does not prove Nirmal-compiled binaries:
the machine code below is hand-assembled for one fixed sample program
(write a message to stdout, exit 0). Its purpose is to pin down, in
executable and testable form, the exact container/ABI facts a future
Nirmal target backend + linker must emit:

* PE32+: DOS stub, COFF header, optional header (console subsystem),
  .text/.rdata sections, KERNEL32 import directory (GetStdHandle,
  WriteFile, ExitProcess), Win64 calling convention (RCX/RDX/R8/R9 +
  32-byte shadow space). No base-relocation (.reloc) section is
  emitted, so DYNAMIC_BASE/ASLR is deliberately NOT claimed.
* Mach-O 64: __PAGEZERO/__TEXT/__LINKEDIT, LC_MAIN entry, LC_UUID,
  LC_BUILD_VERSION, LC_LOAD_DYLINKER, LC_LOAD_DYLIB libSystem, and an
  ad-hoc LC_CODE_SIGNATURE (SHA-256 CodeDirectory) which ARM64 macOS
  requires before it will execute a binary at all. The sample uses
  raw BSD syscalls (write/exit) so no dyld bind opcodes are needed;
  a real backend must emit binds/rebase for libSystem calls instead
  of relying on the syscall ABI, which Apple does not guarantee.

Structural validity is checked by the companion test file. Running
these binaries on real Windows/macOS hardware is NOT proven here.
"""
import hashlib
import struct
import sys

MESSAGE = "Sat Sri Akal from Nirmal cross-target prototype\n".encode("utf-8")


def align(value, boundary):
    return (value + boundary - 1) // boundary * boundary


# ---------------------------------------------------------------- PE32+
def build_pe_x86_64(message=MESSAGE):
    """Windows x86-64 PE32+ console executable importing KERNEL32."""
    image_base = 0x140000000
    text_rva, text_off = 0x1000, 0x200
    rdata_rva, rdata_off = 0x2000, 0x400

    # --- .rdata layout: import descriptor, ILT, IAT, names, message
    imports = [b"GetStdHandle", b"WriteFile", b"ExitProcess"]
    desc_rva = rdata_rva
    ilt_rva = desc_rva + 40                      # 1 descriptor + null
    iat_rva = ilt_rva + 8 * (len(imports) + 1)
    cursor = iat_rva + 8 * (len(imports) + 1)
    name_rvas = []
    for name in imports:
        name_rvas.append(cursor)
        cursor += 2 + len(name) + 1
        cursor = align(cursor, 2)
    dll_name_rva = cursor
    cursor += len(b"KERNEL32.dll") + 1
    msg_rva = align(cursor, 2)
    rdata_size = msg_rva - rdata_rva + len(message)

    rdata = bytearray(rdata_size)
    def put_rva(rva, data):
        rdata[rva - rdata_rva:rva - rdata_rva + len(data)] = data
    put_rva(desc_rva, struct.pack("<IIIII", ilt_rva, 0, 0, dll_name_rva, iat_rva))
    for i, rva in enumerate(name_rvas):
        put_rva(ilt_rva + 8 * i, struct.pack("<Q", rva))
        put_rva(iat_rva + 8 * i, struct.pack("<Q", rva))
        put_rva(rva, struct.pack("<H", 0) + imports[i] + b"\0")
    put_rva(dll_name_rva, b"KERNEL32.dll\0")
    put_rva(msg_rva, message)

    # --- .text: Win64 ABI. Entry stack is 16-byte aligned per loader
    # contract for the image entry point; reserve shadow space (32)
    # plus locals, keeping rsp 16-byte aligned at each call.
    code = bytearray()
    patches = []  # (offset_of_disp32, target_rva)
    def emit(b):
        code.extend(b)
    def emit_rip(opcode, target_rva):
        emit(opcode)
        patches.append((len(code), target_rva))
        emit(b"\0\0\0\0")
    emit(b"\x48\x83\xec\x38")                    # sub rsp, 0x38
    emit(b"\xb9\xf5\xff\xff\xff")                # mov ecx, -11 (STD_OUTPUT_HANDLE)
    emit_rip(b"\xff\x15", iat_rva)               # call [GetStdHandle]
    emit(b"\x48\x89\xc1")                        # mov rcx, rax
    emit_rip(b"\x48\x8d\x15", msg_rva)           # lea rdx, [message]
    emit(b"\x41\xb8" + struct.pack("<I", len(message)))  # mov r8d, len
    emit(b"\x4c\x8d\x4c\x24\x28")                # lea r9, [rsp+0x28] (&written)
    emit(b"\x48\xc7\x44\x24\x20\x00\x00\x00\x00")  # mov qword [rsp+0x20], 0 (lpOverlapped)
    emit_rip(b"\xff\x15", iat_rva + 8)           # call [WriteFile]
    emit(b"\x31\xc9")                            # xor ecx, ecx
    emit_rip(b"\xff\x15", iat_rva + 16)          # call [ExitProcess]
    emit(b"\xcc")                                # int3 (unreachable)
    for at, target in patches:
        disp = target - (text_rva + at + 4)
        code[at:at + 4] = struct.pack("<i", disp)

    # --- headers
    e_lfanew = 0x80
    opt_size = 240
    headers = bytearray(text_off)
    headers[0:2] = b"MZ"
    struct.pack_into("<I", headers, 0x3C, e_lfanew)
    headers[e_lfanew:e_lfanew + 4] = b"PE\0\0"
    coff = e_lfanew + 4
    struct.pack_into("<HHIIIHH", headers, coff,
                     0x8664,          # Machine: AMD64
                     2,               # NumberOfSections
                     0, 0, 0,         # timestamp / symtab (reproducible)
                     opt_size,
                     0x0022)          # EXECUTABLE_IMAGE | LARGE_ADDRESS_AWARE
    opt = coff + 20
    struct.pack_into("<HBB", headers, opt, 0x20B, 0, 0)   # PE32+ magic
    struct.pack_into("<III", headers, opt + 4,
                     align(len(code), 0x200), align(rdata_size, 0x200), 0)
    struct.pack_into("<III", headers, opt + 16, text_rva, text_rva, rdata_rva)
    struct.pack_into("<Q", headers, opt + 24, image_base)
    struct.pack_into("<II", headers, opt + 32, 0x1000, 0x200)  # sect/file align
    struct.pack_into("<HHHHHH", headers, opt + 40, 6, 0, 0, 0, 6, 0)
    struct.pack_into("<I", headers, opt + 56, 0x3000)     # SizeOfImage
    struct.pack_into("<I", headers, opt + 60, text_off)   # SizeOfHeaders
    struct.pack_into("<H", headers, opt + 68, 3)          # Subsystem: console
    struct.pack_into("<H", headers, opt + 70, 0x0100)     # NX_COMPAT only; no ASLR claim
    struct.pack_into("<QQQQ", headers, opt + 72,
                     0x100000, 0x1000, 0x100000, 0x1000)  # stack/heap reserve+commit
    struct.pack_into("<II", headers, opt + 104, 0, 16)    # loader flags, #dirs
    # Data directory 1 = imports.
    struct.pack_into("<II", headers, opt + 112 + 8, desc_rva, 40)
    sect = opt + opt_size
    for i, (name, vsize, rva, raw_size, raw_off, chars) in enumerate([
            (b".text", len(code), text_rva, align(len(code), 0x200), text_off,
             0x60000020),   # CODE | EXECUTE | READ
            (b".rdata", rdata_size, rdata_rva, align(rdata_size, 0x200), rdata_off,
             0x40000040)]):  # INITIALIZED_DATA | READ
        at = sect + 40 * i
        headers[at:at + len(name)] = name
        struct.pack_into("<IIIIIIHHI", headers, at + 8,
                         vsize, rva, raw_size, raw_off, 0, 0, 0, 0, chars)

    out = bytearray(rdata_off + align(rdata_size, 0x200))
    out[0:len(headers)] = headers
    out[text_off:text_off + len(code)] = code
    out[rdata_off:rdata_off + rdata_size] = rdata
    return bytes(out)


# ---------------------------------------------------------------- Mach-O
MH_MAGIC_64 = 0xFEEDFACF
CPU_X86_64, CPU_ARM64 = 0x01000007, 0x0100000C


def _macho_code(arch, msg_addr_delta, message):
    """Hand-assembled write(1, msg, len); exit(0) via BSD syscalls."""
    if arch == "x86_64":
        code = bytearray()
        code += b"\xb8\x04\x00\x00\x02"          # mov eax, 0x2000004 (write)
        code += b"\xbf\x01\x00\x00\x00"          # mov edi, 1
        code += b"\x48\x8d\x35"                  # lea rsi, [rip+disp32]
        disp_at = len(code)
        code += b"\0\0\0\0"
        code += b"\xba" + struct.pack("<I", len(message))  # mov edx, len
        code += b"\x0f\x05"                      # syscall
        code += b"\xb8\x01\x00\x00\x02"          # mov eax, 0x2000001 (exit)
        code += b"\x31\xff"                      # xor edi, edi
        code += b"\x0f\x05"                      # syscall
        # msg sits immediately after the code.
        disp = len(code) - (disp_at + 4)
        code[disp_at:disp_at + 4] = struct.pack("<i", disp)
        return bytes(code)
    # ARM64: x16 = syscall number, svc #0x80. Message after code,
    # addressed PC-relative with adr (range +-1MB, ample here).
    insns = [
        0xD2800020,                              # mov x0, #1
        0,                                       # adr x1, msg (patched)
        0xD2800000 | (len(message) << 5) | 2,    # mov x2, #len
        0xD2800080 | (4 << 5) | 16,              # mov x16, #4 (write)
        0xD4001001,                              # svc #0x80
        0xD2800000,                              # mov x0, #0
        0xD2800080 | (1 << 5) | 16,              # mov x16, #1 (exit)
        0xD4001001,                              # svc #0x80
    ]
    adr_at = 4
    msg_at = 4 * len(insns)
    delta = msg_at - adr_at
    immlo, immhi = delta & 3, (delta >> 2) & 0x7FFFF
    insns[1] = 0x10000000 | (immlo << 29) | (immhi << 5) | 1  # adr x1
    return b"".join(struct.pack("<I", i) for i in insns)


def _adhoc_signature(file_bytes, page_size, ident=b"nirmal-hello"):
    """Minimal ad-hoc code signature: SuperBlob + SHA-256 CodeDirectory
    (version 0x20100, no special slots). Returns blob bytes; the blob
    is appended at the end of the file, so codeLimit == len(file_bytes).
    """
    code_limit = len(file_bytes)
    n_slots = (code_limit + page_size - 1) // page_size
    ident_off = 44                               # header size at v0x20100
    hash_off = ident_off + len(ident) + 1
    cd_len = hash_off + 32 * n_slots
    cd = bytearray(cd_len)
    struct.pack_into(">IIIIIIIII", cd, 0,
                     0xFADE0C02, cd_len, 0x20100,
                     0x2,                        # flags: CS_ADHOC
                     hash_off, ident_off, 0, n_slots, code_limit)
    cd[36] = 32                                  # hashSize
    cd[37] = 2                                   # hashType: SHA-256
    cd[38] = 0                                   # platform
    cd[39] = page_size.bit_length() - 1          # pageSize log2
    # scatterOffset / teamOffset (v>=0x20100) stay 0 at bytes 40..43.
    cd[ident_off:ident_off + len(ident)] = ident
    for i in range(n_slots):
        page = file_bytes[i * page_size:(i + 1) * page_size]
        page = page + b"\0" * (page_size - len(page))
        cd[hash_off + 32 * i:hash_off + 32 * (i + 1)] = hashlib.sha256(page).digest()
    blob = struct.pack(">III", 0xFADE0CC0, 20 + cd_len, 1)
    blob += struct.pack(">II", 0, 20)            # index: CSSLOT_CODEDIRECTORY
    return blob + bytes(cd)


def build_macho(arch, message=MESSAGE):
    if arch not in ("x86_64", "arm64"):
        raise ValueError(arch)
    page = 16384 if arch == "arm64" else 4096
    vm_base = 0x100000000
    code = _macho_code(arch, 0, message)

    # Load commands are laid out first so the entry offset is known.
    def seg64(name, vmaddr, vmsize, fileoff, filesize, maxprot, initprot, sects):
        cmd = struct.pack("<II16sQQQQIIII", 0x19, 72 + 80 * len(sects),
                          name.encode().ljust(16, b"\0"), vmaddr, vmsize,
                          fileoff, filesize, maxprot, initprot, len(sects), 0)
        for sname, addr, size, off, align_log2, flags in sects:
            cmd += struct.pack("<16s16sQQIIIIIIII",
                               sname.encode().ljust(16, b"\0"),
                               name.encode().ljust(16, b"\0"),
                               addr, size, off, align_log2, 0, 0, flags, 0, 0, 0)
        return cmd

    def dylib_cmd(cmd_id, path, extra=b""):
        raw = path.encode() + b"\0"
        size = align(24 + len(extra) + len(raw), 8)
        body = struct.pack("<IIIIII", cmd_id, size, 24 + len(extra), 2, 0, 0)
        body += extra + raw
        return body.ljust(size, b"\0")

    # Placeholder sizes first (entry offset depends on sizeofcmds).
    ncmds = 9
    # __PAGEZERO, __TEXT(+1 sect), __LINKEDIT, dyld, uuid, build_version,
    # main, libSystem, code_signature.
    sizeofcmds = (72 + (72 + 80) + 72
                  + len(dylib_cmd(0xE, "/usr/lib/dyld"))       # LC_LOAD_DYLINKER
                  + 24                                          # LC_UUID
                  + 32                                          # LC_BUILD_VERSION
                  + 24                                          # LC_MAIN
                  + len(dylib_cmd(0xC, "/usr/lib/libSystem.B.dylib"))
                  + 16)                                         # LC_CODE_SIGNATURE
    header_size = 32
    entry_off = header_size + sizeofcmds
    entry_off = align(entry_off, 16 if arch == "arm64" else 1)
    text_filesize = page
    sig_off = page                               # __LINKEDIT starts here
    # Signature length is known before hashing: it covers sig_off bytes.
    sig_len = len(_adhoc_signature(b"\0" * sig_off, page))

    cmds = bytearray()
    cmds += seg64("__PAGEZERO", 0, vm_base, 0, 0, 0, 0, [])
    cmds += seg64("__TEXT", vm_base, page, 0, text_filesize, 5, 5,
                  [("__text", vm_base + entry_off, len(code), entry_off,
                    4 if arch == "arm64" else 0, 0x80000400)])  # S_ATTR_PURE/SOME_INSTRUCTIONS
    cmds += seg64("__LINKEDIT", vm_base + page, page, sig_off, sig_len, 1, 1, [])
    cmds += dylib_cmd(0xE, "/usr/lib/dyld")
    uuid = hashlib.sha256(b"nirmal-cross-" + arch.encode()).digest()[:16]
    cmds += struct.pack("<II", 0x1B, 24) + uuid                  # LC_UUID
    cmds += struct.pack("<IIIIIIII", 0x32, 32, 1,           # LC_BUILD_VERSION, macOS
                        11 << 16, 14 << 16, 1, 3, 0)        # minos 11.0 sdk 14.0, tool ld
    cmds += struct.pack("<IIQQ", 0x28 | 0x80000000, 24, entry_off, 0)  # LC_MAIN
    cmds += dylib_cmd(0xC, "/usr/lib/libSystem.B.dylib")
    cmds += struct.pack("<IIII", 0x1D, 16, sig_off, sig_len)  # LC_CODE_SIGNATURE
    assert len(cmds) == sizeofcmds, (len(cmds), sizeofcmds)

    header = struct.pack("<IIIIIIII", MH_MAGIC_64,
                         CPU_ARM64 if arch == "arm64" else CPU_X86_64,
                         0 if arch == "arm64" else 3,
                         2,                              # MH_EXECUTE
                         ncmds, sizeofcmds,
                         0x00200085,                     # NOUNDEFS|DYLDLINK|TWOLEVEL|PIE
                         0)
    out = bytearray(sig_off)
    out[0:32] = header
    out[32:32 + len(cmds)] = cmds
    out[entry_off:entry_off + len(code)] = code
    out[entry_off + len(code):entry_off + len(code) + len(message)] = message
    out += _adhoc_signature(bytes(out), page)
    return bytes(out)


TARGETS = {
    "windows-x86_64": ("hello.exe", lambda: build_pe_x86_64()),
    "macos-x86_64": ("hello-macos-x86_64", lambda: build_macho("x86_64")),
    "macos-arm64": ("hello-macos-arm64", lambda: build_macho("arm64")),
}

if __name__ == "__main__":
    outdir = sys.argv[1] if len(sys.argv) > 1 else "."
    import os
    os.makedirs(outdir, exist_ok=True)
    for target, (name, build) in TARGETS.items():
        data = build()
        path = os.path.join(outdir, name)
        with open(path, "wb") as fh:
            fh.write(data)
        print("%s %s %d bytes sha256=%s" % (target, path, len(data),
                                            hashlib.sha256(data).hexdigest()))
