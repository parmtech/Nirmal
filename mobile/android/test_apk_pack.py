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


def fake_aarch64_so():
    e = bytearray(256)
    e[0:4] = b"\x7fELF"
    e[4], e[5], e[6] = 2, 1, 1          # ELF64, little-endian, version
    struct.pack_into("<HH", e, 16, 3, 183)  # ET_DYN, AArch64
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
            self.assertTrue(any("aligned4096=True" in ln for ln in lines))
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
            ok, lines = apk_pack.verify_apk(self.build(tmp, so=bytes(so)))
            self.assertFalse(ok)
            self.assertTrue(any("so_e_machine=62" in ln for ln in lines))

    def test_entries_exact(self):
        with tempfile.TemporaryDirectory() as tmp:
            with zipfile.ZipFile(self.build(tmp)) as zf:
                self.assertEqual(
                    zf.namelist(),
                    ["lib/arm64-v8a/libnirmal_mobile.so",
                     "AndroidManifest.xml"])


if __name__ == "__main__":
    unittest.main(verbosity=2)
