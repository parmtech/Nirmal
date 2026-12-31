#!/usr/bin/env python3
"""Structural test for the pure-Nirmal Mach-O writer.

The images under test are produced by compiler/native/
mach_o_arm64_test.nirmal (built with the pure kit, hex-transported
like aarch64_elf_test) and passed in via environment variables:

  MACH_O_MACOS=/path/to/macos-arm64 MACH_O_IOS=/path/to/ios-arm64 \
      python3 -m unittest compiler.cross.test_mach_o_arm64

Without those variables the tests skip: this file is the checker,
not the builder, and it must never fabricate an image to check.
It verifies headers, load commands, segment layout, LC_MAIN,
LC_BUILD_VERSION platform/min-OS/SDK, function-starts ULEB128 and
the ad-hoc SHA-256 CodeDirectory page hashes, plus tamper
detection. It does NOT prove execution on macOS/iOS hardware.
"""
import hashlib
import os
import struct
import unittest

PAGE = 16384


def parse(data):
    magic, cpu, _sub, filetype, ncmds, sizeofcmds, flags, _res = \
        struct.unpack_from("<IIIIIIII", data, 0)
    cmds = []
    off = 32
    for _ in range(ncmds):
        cmd, size = struct.unpack_from("<II", data, off)
        cmds.append((cmd, off, size))
        off += size
    return magic, cpu, filetype, sizeofcmds, flags, cmds, off


def check_image(case, data, platform, minos, sdk):
    magic, cpu, filetype, sizeofcmds, flags, cmds, end = parse(data)
    case.assertEqual(magic, 0xFEEDFACF)          # MH_MAGIC_64
    case.assertEqual(cpu, 0x0100000C)            # CPU_TYPE_ARM64
    case.assertEqual(filetype, 2)                # MH_EXECUTE
    case.assertEqual(flags, 0x200085)            # NOUNDEFS|DYDLINK|TWOLEVEL|PIE
    case.assertEqual(end, 32 + sizeofcmds)
    case.assertLessEqual(end, PAGE)

    segs, entry, sig, func_starts = {}, None, None, None
    for cmd, off, size in cmds:
        if cmd == 0x19:                          # LC_SEGMENT_64
            name = data[off + 8:off + 24].split(b"\0")[0].decode()
            vmaddr, vmsize, fileoff, filesize = \
                struct.unpack_from("<QQQQ", data, off + 24)
            maxprot, initprot, nsects, _ = \
                struct.unpack_from("<IIII", data, off + 56)
            segs[name] = (vmaddr, vmsize, fileoff, filesize,
                          maxprot, initprot, nsects)
        elif cmd == 0x32:                        # LC_BUILD_VERSION
            got = struct.unpack_from("<III", data, off + 8)
            case.assertEqual(got, (platform, minos, sdk))
        elif cmd == 0x80000028:                  # LC_MAIN
            entry, stack = struct.unpack_from("<QQ", data, off + 8)
            case.assertEqual(stack, 0)
        elif cmd == 0x0E:                        # LC_LOAD_DYLINKER
            name_off, = struct.unpack_from("<I", data, off + 8)
            case.assertEqual(
                data[off + name_off:off + size].split(b"\0")[0],
                b"/usr/lib/dyld")
        elif cmd == 0x0C:                        # LC_LOAD_DYLIB
            name_off, = struct.unpack_from("<I", data, off + 8)
            case.assertEqual(
                data[off + name_off:off + size].split(b"\0")[0],
                b"/usr/lib/libSystem.B.dylib")
        elif cmd == 0x26:                        # LC_FUNCTION_STARTS
            func_starts = struct.unpack_from("<II", data, off + 8)
        elif cmd == 0x1D:                        # LC_CODE_SIGNATURE
            sig = struct.unpack_from("<II", data, off + 8)

    case.assertEqual(segs["__PAGEZERO"][:2], (0, 0x100000000))
    text = segs["__TEXT"]
    case.assertEqual(text[0], 0x100000000)
    case.assertEqual(text[4:], (5, 5, 1))        # r-x, one section
    case.assertEqual(text[1] % PAGE, 0)
    linkedit = segs["__LINKEDIT"]
    case.assertEqual(linkedit[4:], (1, 1, 0))    # r--, no sections
    case.assertEqual(linkedit[2], text[1])       # fileoff after __TEXT
    case.assertEqual(linkedit[2] + linkedit[3], len(data))

    case.assertIsNotNone(entry)
    case.assertEqual(entry % 4, 0)
    case.assertGreaterEqual(entry, PAGE)
    case.assertLess(entry, text[3])

    # Function starts: one ULEB128 delta (the entry), 0-terminated.
    fo, fs = func_starts
    value, shift, pos = 0, 0, fo
    while data[pos] & 0x80:
        value |= (data[pos] & 0x7F) << shift
        shift += 7
        pos += 1
    value |= data[pos] << shift
    case.assertEqual(value, entry)
    case.assertEqual(data[pos + 1], 0)
    case.assertEqual(fs, pos + 2 - fo)

    # Ad-hoc code signature: SuperBlob -> CodeDirectory, SHA-256
    # page hashes over every byte before the signature.
    sig_off, sig_size = sig
    case.assertEqual(sig_off % 16, 0)
    case.assertEqual(sig_off + sig_size, len(data))
    sb_magic, sb_len, sb_count = struct.unpack_from(">III", data, sig_off)
    case.assertEqual((sb_magic, sb_len, sb_count),
                     (0xFADE0CC0, sig_size, 1))
    slot_type, slot_off = struct.unpack_from(">II", data, sig_off + 12)
    case.assertEqual(slot_type, 0)               # CSSLOT_CODEDIRECTORY
    cd = sig_off + slot_off
    (cd_magic, cd_len, cd_version, cd_flags, hash_off, ident_off,
     n_special, n_code, code_limit) = \
        struct.unpack_from(">IIIIIIIII", data, cd)
    case.assertEqual(cd_magic, 0xFADE0C02)
    case.assertEqual(cd_version, 0x20400)
    case.assertEqual(cd_flags, 0x2)              # CS_ADHOC
    case.assertEqual(n_special, 0)
    case.assertEqual(code_limit, sig_off)
    case.assertEqual(data[cd + 36], 32)          # hashSize
    case.assertEqual(data[cd + 37], 2)           # hashType SHA-256
    case.assertEqual(data[cd + 39], 14)          # pageSize 2^14
    case.assertEqual(
        data[cd + ident_off:cd + ident_off + 13], b"nirmal-apple\0")
    case.assertEqual(n_code, (code_limit + PAGE - 1) // PAGE)
    for i in range(n_code):
        page = data[i * PAGE:min((i + 1) * PAGE, code_limit)]
        stored = data[cd + hash_off + i * 32:cd + hash_off + (i + 1) * 32]
        case.assertEqual(hashlib.sha256(page).digest(), stored,
                         f"page hash slot {i}")
    return sig_off


class MachOArm64Test(unittest.TestCase):
    def load(self, env):
        path = os.environ.get(env)
        if not path:
            self.skipTest(f"{env} not set: no Nirmal-built image to check")
        with open(path, "rb") as fh:
            return fh.read()

    def test_macos_image(self):
        data = self.load("MACH_O_MACOS")
        check_image(self, data, platform=1,
                    minos=11 << 16, sdk=14 << 16)

    def test_ios_image(self):
        data = self.load("MACH_O_IOS")
        check_image(self, data, platform=2,
                    minos=14 << 16, sdk=17 << 16)

    def test_tamper_breaks_page_hash(self):
        data = bytearray(self.load("MACH_O_MACOS"))
        data[PAGE] ^= 0xFF                       # flip a code byte
        with self.assertRaises(AssertionError):
            check_image(self, bytes(data), platform=1,
                        minos=11 << 16, sdk=14 << 16)


if __name__ == "__main__":
    unittest.main()
