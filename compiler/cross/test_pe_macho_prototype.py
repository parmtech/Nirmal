#!/usr/bin/env python3
# SPDX-License-Identifier: Apache-2.0
"""Structural tests for pe_macho_prototype. Stdlib only.

These tests prove container/ABI structure and internal consistency
(imports, entry point, code-signature hashes, determinism). They do
NOT prove the binaries run on Windows/macOS; that needs native hosts
(NIR-CODE-06/07 acceptance) and is recorded as blocked evidence.
"""
import hashlib
import struct
import sys
import unittest

sys.path.insert(0, __file__.rsplit("/", 1)[0])
from pe_macho_prototype import MESSAGE, build_macho, build_pe_x86_64


def parse_pe(data):
    assert data[:2] == b"MZ"
    e_lfanew = struct.unpack_from("<I", data, 0x3C)[0]
    assert data[e_lfanew:e_lfanew + 4] == b"PE\0\0"
    machine, nsects = struct.unpack_from("<HH", data, e_lfanew + 4)
    opt = e_lfanew + 24
    magic = struct.unpack_from("<H", data, opt)[0]
    entry_rva = struct.unpack_from("<I", data, opt + 16)[0]
    subsystem = struct.unpack_from("<H", data, opt + 68)[0]
    import_rva, import_size = struct.unpack_from("<II", data, opt + 120)
    sections = []
    for i in range(nsects):
        at = opt + 240 + 40 * i
        name = data[at:at + 8].split(b"\0")[0].decode()
        vsize, rva, raw_size, raw_off = struct.unpack_from("<IIII", data, at + 8)
        sections.append((name, vsize, rva, raw_size, raw_off))
    def rva_to_off(rva):
        for _n, _vs, srva, raw_size, raw_off in sections:
            if srva <= rva < srva + raw_size:
                return raw_off + (rva - srva)
        raise AssertionError("RVA %#x outside sections" % rva)
    def cstr(rva):
        off = rva_to_off(rva)
        return data[off:data.index(b"\0", off)].decode()
    imports = {}
    desc = rva_to_off(import_rva)
    while True:
        ilt, _ts, _fwd, dll_rva, iat = struct.unpack_from("<IIIII", data, desc)
        if ilt == 0 and dll_rva == 0:
            break
        names, i = [], 0
        while True:
            thunk = struct.unpack_from("<Q", data, rva_to_off(ilt) + 8 * i)[0]
            if thunk == 0:
                break
            assert not thunk >> 63, "ordinal imports not expected"
            names.append(cstr(thunk + 2))
            i += 1
        imports[cstr(dll_rva)] = names
        desc += 20
    return dict(machine=machine, magic=magic, entry_rva=entry_rva,
                subsystem=subsystem, sections=sections, imports=imports,
                entry_off=rva_to_off(entry_rva))


def parse_macho(data):
    magic, cputype, _sub, filetype, ncmds, sizeofcmds, flags, _r = \
        struct.unpack_from("<IIIIIIII", data, 0)
    assert magic == 0xFEEDFACF
    cmds, at = {}, 32
    segments = {}
    for _ in range(ncmds):
        cmd, size = struct.unpack_from("<II", data, at)
        cmds.setdefault(cmd, []).append(data[at:at + size])
        if cmd == 0x19:  # LC_SEGMENT_64
            name = data[at + 8:at + 24].split(b"\0")[0].decode()
            vmaddr, vmsize, fileoff, filesize = struct.unpack_from("<QQQQ", data, at + 24)
            segments[name] = dict(vmaddr=vmaddr, vmsize=vmsize,
                                  fileoff=fileoff, filesize=filesize)
        at += size
    assert at == 32 + sizeofcmds
    entry_off = struct.unpack_from("<Q", cmds[0x80000028][0], 8)[0]  # LC_MAIN
    sig_off, sig_size = struct.unpack_from("<II", cmds[0x1D][0], 8)
    return dict(cputype=cputype, filetype=filetype, flags=flags, cmds=cmds,
                segments=segments, entry_off=entry_off,
                sig_off=sig_off, sig_size=sig_size)


def verify_adhoc_signature(data, sig_off, sig_size, page):
    blob = data[sig_off:sig_off + sig_size]
    magic, length, count = struct.unpack_from(">III", blob, 0)
    assert (magic, length, count) == (0xFADE0CC0, sig_size, 1)
    slot, cd_off = struct.unpack_from(">II", blob, 12)
    assert slot == 0
    cd = blob[cd_off:]
    cd_magic, cd_len, version, flags, hash_off, ident_off, n_special, \
        n_code, code_limit = struct.unpack_from(">IIIIIIIII", cd, 0)
    assert cd_magic == 0xFADE0C02 and version == 0x20100
    assert flags & 0x2, "CS_ADHOC required"
    assert n_special == 0 and code_limit == sig_off
    assert cd[36] == 32 and cd[37] == 2  # SHA-256
    assert (1 << cd[39]) == page
    assert n_code == (code_limit + page - 1) // page
    for i in range(n_code):
        chunk = data[i * page:(i + 1) * page]
        chunk += b"\0" * (page - len(chunk))
        want = cd[hash_off + 32 * i:hash_off + 32 * (i + 1)]
        assert hashlib.sha256(chunk).digest() == want, "page %d hash" % i
    return True


class PeTest(unittest.TestCase):
    def test_structure(self):
        data = build_pe_x86_64()
        pe = parse_pe(data)
        self.assertEqual(pe["machine"], 0x8664)
        self.assertEqual(pe["magic"], 0x20B)          # PE32+
        self.assertEqual(pe["subsystem"], 3)          # console
        self.assertEqual([s[0] for s in pe["sections"]], [".text", ".rdata"])
        self.assertEqual(pe["imports"], {"KERNEL32.dll":
                         ["GetStdHandle", "WriteFile", "ExitProcess"]})
        self.assertIn(MESSAGE, data)
        # Entry code reserves shadow space and calls through the IAT.
        self.assertEqual(data[pe["entry_off"]:pe["entry_off"] + 4],
                         b"\x48\x83\xec\x38")          # sub rsp, 0x38

    def test_deterministic_and_negative(self):
        self.assertEqual(build_pe_x86_64(), build_pe_x86_64())
        bad = bytearray(build_pe_x86_64())
        bad[0] = ord("X")
        with self.assertRaises(AssertionError):
            parse_pe(bytes(bad))


class MachOTest(unittest.TestCase):
    def check(self, arch, cputype, page):
        data = build_macho(arch)
        m = parse_macho(data)
        self.assertEqual(m["cputype"], cputype)
        self.assertEqual(m["filetype"], 2)            # MH_EXECUTE
        self.assertTrue(m["flags"] & 0x200000)        # MH_PIE
        self.assertEqual(set(m["segments"]),
                         {"__PAGEZERO", "__TEXT", "__LINKEDIT"})
        text = m["segments"]["__TEXT"]
        self.assertLess(m["entry_off"], text["fileoff"] + text["filesize"])
        self.assertIn(MESSAGE, data)
        # libSystem + dyld load commands present.
        self.assertIn(b"/usr/lib/libSystem.B.dylib", data)
        self.assertIn(b"/usr/lib/dyld", data)
        self.assertTrue(verify_adhoc_signature(
            data, m["sig_off"], m["sig_size"], page))
        self.assertEqual(m["sig_off"] + m["sig_size"], len(data))
        return data, m

    def test_x86_64(self):
        data, m = self.check("x86_64", 0x01000007, 4096)
        # mov eax, 0x2000004 (BSD write) at entry.
        self.assertEqual(data[m["entry_off"]:m["entry_off"] + 5],
                         b"\xb8\x04\x00\x00\x02")

    def test_arm64(self):
        data, m = self.check("arm64", 0x0100000C, 16384)
        first = struct.unpack_from("<I", data, m["entry_off"])[0]
        self.assertEqual(first, 0xD2800020)           # mov x0, #1

    def test_deterministic_and_tamper_detected(self):
        for arch, page in (("x86_64", 4096), ("arm64", 16384)):
            data = build_macho(arch)
            self.assertEqual(data, build_macho(arch))
            m = parse_macho(data)
            bad = bytearray(data)
            bad[m["entry_off"]] ^= 0xFF
            with self.assertRaises(AssertionError):
                verify_adhoc_signature(bytes(bad), m["sig_off"],
                                       m["sig_size"], page)


if __name__ == "__main__":
    unittest.main(verbosity=2)
