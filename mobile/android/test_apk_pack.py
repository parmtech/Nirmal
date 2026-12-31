#!/usr/bin/env python3
# SPDX-License-Identifier: Apache-2.0
"""Acceptance tests for the APK packaging core. Run: python3 -m
unittest mobile.android.test_apk_pack (or this file directly).
Uses a synthetic AArch64 ELF header; the real .so is checked by
build_sample.sh + apk_pack verify."""
import os
import struct
import sys
import tempfile
import unittest
import zipfile

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import apk_pack


def fake_aarch64_so(align=16384):
    e = bytearray(256)
    e[0:4] = b"\x7fELF"
    e[4], e[5], e[6] = 2, 1, 1          # ELF64, little-endian, version
    struct.pack_into("<HH", e, 16, 3, 183)  # ET_DYN, AArch64
    struct.pack_into("<Q", e, 32, 64)       # e_phoff
    struct.pack_into("<HH", e, 54, 56, 1)   # e_phentsize, e_phnum
    # one PT_LOAD R+X, offset/vaddr congruent, p_align as given
    struct.pack_into("<IIQQQQQQ", e, 64, 1, 5, 0, 0, 0,
                     256, 256, align)
    return bytes(e) + b"ANativeActivity_onCreate\x00"


class ApkPackTest(unittest.TestCase):
    def build(self, tmp, name="app.apk", so=None):
        path = os.path.join(tmp, name)
        apk_pack.build_apk(so or fake_aarch64_so(), path)
        return path

    def test_manifest_axml_shape(self):
        man = apk_pack.build_manifest("au.parmtech.nirmal.hello",
                                      "Nirmal Hello", "nirmal_mobile")
        magic, header, size = struct.unpack("<HHI", man[:8])
        self.assertEqual((magic, header, size), (0x0003, 8, len(man)))
        for needle in (b"au.parmtech.nirmal.hello", b"Nirmal Hello",
                       b"nirmal_mobile", b"android.app.NativeActivity",
                       b"android.intent.category.LAUNCHER"):
            self.assertIn(needle, man)

    def test_build_verify_unsigned_and_aligned(self):
        with tempfile.TemporaryDirectory() as tmp:
            ok, lines = apk_pack.verify_apk(self.build(tmp))
            self.assertTrue(ok, lines)
            self.assertTrue(any("UNSIGNED" in ln for ln in lines))
            self.assertTrue(any("aligned16384=True" in ln for ln in lines))
            self.assertTrue(any("so_e_machine=183" in ln for ln in lines))

    def test_deterministic_bytes(self):
        with tempfile.TemporaryDirectory() as tmp:
            with open(self.build(tmp, "a.apk"), "rb") as fh:
                a = fh.read()
            with open(self.build(tmp, "b.apk"), "rb") as fh:
                b = fh.read()
            self.assertEqual(a, b)

    def test_wrong_machine_rejected(self):
        so = bytearray(fake_aarch64_so())
        struct.pack_into("<H", so, 18, 62)  # x86-64 must not pass
        with tempfile.TemporaryDirectory() as tmp:
            with self.assertRaises(ValueError):
                self.build(tmp, so=bytes(so))
            # verify also fails closed on a hand-zipped bad APK
            path = os.path.join(tmp, "bad.apk")
            with zipfile.ZipFile(path, "w") as zf:
                zf.writestr("lib/arm64-v8a/libnirmal_mobile.so",
                            bytes(so))
                zf.writestr("AndroidManifest.xml",
                            apk_pack.build_manifest(
                                "au.parmtech.nirmal.hello",
                                "Nirmal Hello", "nirmal_mobile"))
            ok, lines = apk_pack.verify_apk(path)
            self.assertFalse(ok)
            self.assertTrue(any("e_machine=62" in ln for ln in lines),
                            lines)

    def test_4k_aligned_so_rejected(self):
        with tempfile.TemporaryDirectory() as tmp:
            with self.assertRaises(ValueError) as ctx:
                self.build(tmp, so=fake_aarch64_so(align=4096))
            self.assertIn("16384", str(ctx.exception))

    def test_manifest_input_errors(self):
        for kwargs in ({"package": "Bad Package"},
                       {"package": "single"},
                       {"label": ""},
                       {"lib_name": "libnirmal_mobile.so"},
                       {"version_code": 0},
                       {"min_sdk": 35, "target_sdk": 34}):
            base = {"package": "au.parmtech.nirmal.hello",
                    "label": "Nirmal Hello",
                    "lib_name": "nirmal_mobile"}
            base.update(kwargs)
            with self.assertRaises(ValueError, msg=str(kwargs)):
                apk_pack.build_manifest(**base)

    def test_extra_libs_aligned_and_duplicate_rejected(self):
        with tempfile.TemporaryDirectory() as tmp:
            path = os.path.join(tmp, "two.apk")
            apk_pack.build_apk(
                fake_aarch64_so(), path, lib_name="nirmal_shell",
                extra_libs=[("nirmal_mobile", fake_aarch64_so())])
            ok, lines = apk_pack.verify_apk(path)
            self.assertTrue(ok, lines)
            aligned = [ln for ln in lines if "aligned16384=True" in ln]
            self.assertEqual(len(aligned), 2, lines)
            with self.assertRaises(ValueError):
                apk_pack.build_apk(
                    fake_aarch64_so(), path, lib_name="nirmal_shell",
                    extra_libs=[("nirmal_shell", fake_aarch64_so())])

    def test_corrupt_apk_fails_not_raises(self):
        with tempfile.TemporaryDirectory() as tmp:
            path = os.path.join(tmp, "junk.apk")
            with open(path, "wb") as fh:
                fh.write(b"not a zip at all")
            ok, lines = apk_pack.verify_apk(path)
            self.assertFalse(ok)
            self.assertTrue(any("VERIFY_FAIL" in ln for ln in lines))
            ok, lines = apk_pack.verify_apk(
                os.path.join(tmp, "missing.apk"))
            self.assertFalse(ok)

    def test_truncated_manifest_fails(self):
        with tempfile.TemporaryDirectory() as tmp:
            path = os.path.join(tmp, "trunc.apk")
            with zipfile.ZipFile(path, "w") as zf:
                zf.writestr("AndroidManifest.xml", b"\x03\x00")
            ok, lines = apk_pack.verify_apk(path)
            self.assertFalse(ok)
            self.assertTrue(any("manifest truncated" in ln
                                for ln in lines), lines)

    def stored_apk(self, tmp, manifest=None, name="stored.apk"):
        # Stored-manifest APK (the Nirmal builder's layout) so a
        # single manifest byte can be mutated in place.
        path = os.path.join(tmp, name)
        so = fake_aarch64_so()
        man = manifest if manifest is not None else \
            apk_pack.build_manifest("au.parmtech.nirmal.hello",
                                    "Nirmal Hello", "nirmal_mobile")
        with zipfile.ZipFile(path, "w") as zf:
            info = zipfile.ZipInfo(
                "lib/arm64-v8a/libnirmal_mobile.so",
                date_time=(1980, 1, 1, 0, 0, 0))
            info.compress_type = zipfile.ZIP_STORED
            info.external_attr = 0o755 << 16
            info.extra = apk_pack._aligned_extra(len(info.filename), 0)
            zf.writestr(info, so)
            info = zipfile.ZipInfo("AndroidManifest.xml",
                                   date_time=(1980, 1, 1, 0, 0, 0))
            info.compress_type = zipfile.ZIP_STORED
            info.external_attr = 0o644 << 16
            zf.writestr(info, man)
        return path

    def mutated(self, tmp, mutate, name="mut.apk"):
        with open(self.stored_apk(tmp), "rb") as fh:
            data = bytearray(fh.read())
        mutate(data)
        path = os.path.join(tmp, name)
        with open(path, "wb") as fh:
            fh.write(data)
        return path

    def test_mutated_crc_fails(self):
        with tempfile.TemporaryDirectory() as tmp:
            ok, lines = apk_pack.verify_apk(self.stored_apk(tmp))
            self.assertTrue(ok, lines)  # valid stored APK passes
            # .so data byte flip: stored CRC no longer matches.
            path = self.mutated(tmp, lambda d: d.__setitem__(
                16384 + 200, d[16384 + 200] ^ 0xFF), "data.apk")
            ok, lines = apk_pack.verify_apk(path)
            self.assertFalse(ok, lines)
            # Local-header CRC field flip (central left intact):
            # local/central disagreement must fail, not be ignored.
            path = self.mutated(tmp, lambda d: d.__setitem__(
                14, d[14] ^ 0xFF), "localcrc.apk")
            ok, lines = apk_pack.verify_apk(path)
            self.assertFalse(ok, lines)
            self.assertTrue(any("local/central" in ln
                                for ln in lines), lines)

    def test_mutated_date_fails(self):
        with tempfile.TemporaryDirectory() as tmp:
            # Local DOS date 1980-01-01 (33) -> 34, central intact.
            path = self.mutated(tmp, lambda d: d.__setitem__(12, 34))
            ok, lines = apk_pack.verify_apk(path)
            self.assertFalse(ok, lines)
            self.assertTrue(any("local/central" in ln
                                for ln in lines), lines)

    def test_mutated_attr_id_fails(self):
        man = bytearray(apk_pack.build_manifest(
            "au.parmtech.nirmal.hello", "Nirmal Hello",
            "nirmal_mobile"))
        pool_size = struct.unpack_from("<I", man, 8 + 4)[0]
        resmap = 8 + pool_size
        self.assertEqual(
            struct.unpack_from("<H", man, resmap)[0], 0x0180)
        # Find the pool index of the attribute name "label"
        # (the label value is a different pool entry); its
        # resource-map ID must stay android.R.attr.label.
        strings, errors = apk_pack._pool_strings(man, 8, pool_size)
        self.assertEqual(errors, [])
        at = resmap + 8 + strings.index("label") * 4
        self.assertEqual(struct.unpack_from("<I", man, at)[0],
                         apk_pack.ATTR_IDS["label"])
        man[at] ^= 0xFF
        with tempfile.TemporaryDirectory() as tmp:
            ok, lines = apk_pack.verify_apk(
                self.stored_apk(tmp, bytes(man)))
            self.assertFalse(ok, lines)
            self.assertTrue(any("attr" in ln for ln in lines), lines)

    def test_mutated_pool_fails(self):
        man = bytearray(apk_pack.build_manifest(
            "au.parmtech.nirmal.hello", "Nirmal Hello",
            "nirmal_mobile"))
        at = man.index(b"nirmal_mobile")
        # UTF-8 pool entry is [char_len, byte_len, bytes, NUL];
        # corrupt the char-length prefix only.
        self.assertEqual(man[at - 2], len("nirmal_mobile"))
        man[at - 2] = 99
        with tempfile.TemporaryDirectory() as tmp:
            ok, lines = apk_pack.verify_apk(
                self.stored_apk(tmp, bytes(man)))
            self.assertFalse(ok, lines)
            self.assertTrue(any("pool" in ln for ln in lines), lines)

    def test_deflated_manifest_and_v2_reported(self):
        # Python build_apk deflates the manifest (method 8,
        # the stream deflate.nirmal inflates); a v2 signing
        # block before the central directory is reported as
        # signed=v2, never as unsigned.
        with tempfile.TemporaryDirectory() as tmp:
            path = self.build(tmp)
            with zipfile.ZipFile(path) as zf:
                info = zf.getinfo("AndroidManifest.xml")
                self.assertEqual(info.compress_type,
                                 zipfile.ZIP_DEFLATED)
                self.assertLess(info.compress_size, info.file_size)
            with open(path, "rb") as fh:
                data = fh.read()
            eocd = data.rfind(b"PK\x05\x06")
            cd_at = struct.unpack_from("<I", data, eocd + 16)[0]
            block = b"\x00" * 16 + b"APK Sig Block 42"
            signed = bytearray(data[:cd_at] + block + data[cd_at:])
            struct.pack_into("<I", signed, eocd + len(block) + 16,
                             cd_at + len(block))
            spath = os.path.join(tmp, "v2.apk")
            with open(spath, "wb") as fh:
                fh.write(signed)
            ok, lines = apk_pack.verify_apk(spath)
            self.assertTrue(ok, lines)
            self.assertTrue(any("signed=v2" in ln for ln in lines),
                            lines)

    def test_entries_exact(self):
        with tempfile.TemporaryDirectory() as tmp:
            with zipfile.ZipFile(self.build(tmp)) as zf:
                self.assertEqual(
                    zf.namelist(),
                    ["lib/arm64-v8a/libnirmal_mobile.so",
                     "AndroidManifest.xml"])


if __name__ == "__main__":
    unittest.main(verbosity=2)
