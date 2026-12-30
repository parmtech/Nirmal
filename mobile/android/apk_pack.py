#!/usr/bin/env python3
# SPDX-License-Identifier: Apache-2.0
"""Nirmal mobile APK packaging core (stdlib only, no Android SDK).

Builds a deterministic UNSIGNED NativeActivity APK:
  AndroidManifest.xml          binary AXML encoded here
  lib/arm64-v8a/lib<name>.so   stored, 4096-aligned (zipalign rule)

Signing is deliberately NOT done here: it needs Android SDK
build-tools (zipalign/apksigner) and an owner-held keystore,
neither of which this repo may invent. `verify` therefore reports
UNSIGNED as a blocker, never as installable. Attribute resource
IDs below are the public android.R.attr values; re-verify against
aapt2 output before any device claim.
"""
import argparse
import hashlib
import struct
import sys
import zipfile

ANDROID_NS = "http://schemas.android.com/apk/res/android"
# Public android.R.attr resource IDs for the attributes we emit.
ATTR_IDS = {
    "label": 0x01010001,
    "name": 0x01010003,
    "hasCode": 0x0101000C,
    "exported": 0x01010010,
    "value": 0x01010024,
    "minSdkVersion": 0x0101020C,
    "versionCode": 0x0101021B,
    "versionName": 0x0101021C,
    "targetSdkVersion": 0x01010270,
}
TYPE_STRING, TYPE_INT, TYPE_BOOL = 0x03, 0x10, 0x12
NO_INDEX = 0xFFFFFFFF


class StringPool:
    def __init__(self):
        self.strings = []
        self.index = {}

    def add(self, s):
        if s not in self.index:
            self.index[s] = len(self.strings)
            self.strings.append(s)
        return self.index[s]

    def chunk(self):
        offsets, blob = [], b""
        for s in self.strings:
            raw = s.encode("utf-8")
            if len(raw) >= 128 or len(s) >= 128:
                raise ValueError("foundation encoder: strings must be <128 chars")
            offsets.append(len(blob))
            blob += bytes([len(s), len(raw)]) + raw + b"\x00"
        while len(blob) % 4:
            blob += b"\x00"
        header_size = 28
        strings_start = header_size + 4 * len(self.strings)
        size = strings_start + len(blob)
        out = struct.pack("<HHIIIIII", 0x0001, header_size, size,
                          len(self.strings), 0, 0x100, strings_start, 0)
        out += b"".join(struct.pack("<I", o) for o in offsets)
        return out + blob


def _node(chunk_type, body):
    return struct.pack("<HHIii", chunk_type, 16, 16 + len(body), 0, -1) + body


def _attr(pool, ns, name, value):
    name_idx = pool.add(name)
    if isinstance(value, bool):
        raw, dtype, data = NO_INDEX, TYPE_BOOL, (0xFFFFFFFF if value else 0)
    elif isinstance(value, int):
        raw, dtype, data = NO_INDEX, TYPE_INT, value & 0xFFFFFFFF
    else:
        raw = pool.add(str(value))
        dtype, data = TYPE_STRING, raw
    return struct.pack("<IIIHBBI", ns, name_idx, raw, 8, 0, dtype, data)


def _start(pool, ns_idx, name, attrs):
    body = struct.pack("<IIHHHHHH", ns_idx, pool.add(name), 20, 20,
                       len(attrs), 0, 0, 0)
    return _node(0x0102, body + b"".join(attrs))


def _end(pool, ns_idx, name):
    return _node(0x0103, struct.pack("<II", ns_idx, pool.add(name)))


def build_manifest(package, label, lib_name, version_code=1,
                   version_name="0.1.0", min_sdk=26, target_sdk=34):
    """Return binary AndroidManifest.xml bytes for a NativeActivity app."""
    pool = StringPool()
    ns = pool.add(ANDROID_NS)
    prefix = pool.add("android")
    # Pre-register every string so the pool is complete before use;
    # attribute names must keep stable indices for the resource map.
    for s in [package, label, lib_name, version_name, "manifest", "uses-sdk",
              "application", "activity", "meta-data", "intent-filter",
              "action", "category", "android.app.NativeActivity",
              "android.app.lib_name", "android.intent.action.MAIN",
              "android.intent.category.LAUNCHER"]:
        pool.add(s)
    for name in ATTR_IDS:
        pool.add(name)

    def a(name, value):        # android:-namespaced attribute
        return _attr(pool, ns, name, value)

    def plain(name, value):    # unnamespaced attribute (package)
        return _attr(pool, NO_INDEX, name, value)

    chunks = []
    chunks.append(_node(0x0100, struct.pack("<II", prefix, ns)))
    chunks.append(_start(pool, NO_INDEX, "manifest", [
        plain("package", package),
        a("versionCode", version_code),
        a("versionName", version_name),
    ]))
    chunks.append(_start(pool, NO_INDEX, "uses-sdk", [
        a("minSdkVersion", min_sdk),
        a("targetSdkVersion", target_sdk),
    ]))
    chunks.append(_end(pool, NO_INDEX, "uses-sdk"))
    chunks.append(_start(pool, NO_INDEX, "application", [
        a("label", label),
        a("hasCode", False),
    ]))
    chunks.append(_start(pool, NO_INDEX, "activity", [
        a("name", "android.app.NativeActivity"),
        a("exported", True),
        a("label", label),
    ]))
    chunks.append(_start(pool, NO_INDEX, "meta-data", [
        a("name", "android.app.lib_name"),
        a("value", lib_name),
    ]))
    chunks.append(_end(pool, NO_INDEX, "meta-data"))
    chunks.append(_start(pool, NO_INDEX, "intent-filter", []))
    chunks.append(_start(pool, NO_INDEX, "action", [
        a("name", "android.intent.action.MAIN")]))
    chunks.append(_end(pool, NO_INDEX, "action"))
    chunks.append(_start(pool, NO_INDEX, "category", [
        a("name", "android.intent.category.LAUNCHER")]))
    chunks.append(_end(pool, NO_INDEX, "category"))
    chunks.append(_end(pool, NO_INDEX, "intent-filter"))
    chunks.append(_end(pool, NO_INDEX, "activity"))
    chunks.append(_end(pool, NO_INDEX, "application"))
    chunks.append(_end(pool, NO_INDEX, "manifest"))
    chunks.append(_node(0x0101, struct.pack("<II", prefix, ns)))

    pool_chunk = pool.chunk()
    # Resource map: one ID per string-pool index, 0 where not an attr.
    ids = [ATTR_IDS.get(s, 0) for s in pool.strings]
    res_map = struct.pack("<HHI", 0x0180, 8, 8 + 4 * len(ids))
    res_map += b"".join(struct.pack("<I", i) for i in ids)
    body = pool_chunk + res_map + b"".join(chunks)
    return struct.pack("<HHI", 0x0003, 8, 8 + len(body)) + body


def _aligned_extra(name_len, alignment=4096):
    """Zip extra field padding so stored data starts aligned.

    Local header is 30 bytes + name + extra; pad extra (a dummy
    0xFFFF field) until the data offset is a multiple of alignment.
    The caller must place this entry first so its offset is known.
    """
    base = 30 + name_len
    pad = (-base) % alignment
    if pad < 4:  # need room for extra-field header itself
        pad += alignment
    return struct.pack("<HH", 0xFFFF, pad - 4) + b"\x00" * (pad - 4)


def build_apk(so_bytes, out_path, package="au.parmtech.nirmal.hello",
              label="Nirmal Hello", lib_name="nirmal_mobile"):
    manifest = build_manifest(package, label, lib_name)
    so_name = f"lib/arm64-v8a/lib{lib_name}.so"
    fixed = (1980, 1, 1, 0, 0, 0)  # deterministic timestamps
    with zipfile.ZipFile(out_path, "w") as zf:
        info = zipfile.ZipInfo(so_name, date_time=fixed)
        info.compress_type = zipfile.ZIP_STORED
        info.external_attr = 0o755 << 16
        info.extra = _aligned_extra(len(so_name))
        zf.writestr(info, so_bytes)
        info = zipfile.ZipInfo("AndroidManifest.xml", date_time=fixed)
        info.compress_type = zipfile.ZIP_DEFLATED
        info.external_attr = 0o644 << 16
        zf.writestr(info, manifest)
    return out_path


def verify_apk(path):
    """Return (ok, report lines). Unsigned is reported, not hidden."""
    lines, ok = [], True
    with open(path, "rb") as fh:
        data = fh.read()
    lines.append(f"sha256={hashlib.sha256(data).hexdigest()} bytes={len(data)}")
    with zipfile.ZipFile(path) as zf:
        names = zf.namelist()
        lines.append(f"entries={names}")
        so_names = [n for n in names if n.startswith("lib/arm64-v8a/")]
        if len(so_names) != 1:
            ok = False
            lines.append("FAIL: expected exactly one lib/arm64-v8a/*.so")
        if "AndroidManifest.xml" not in names:
            ok = False
            lines.append("FAIL: AndroidManifest.xml missing")
        signed = any(n.startswith("META-INF/") for n in names)
        lines.append("signed=v1" if signed else
                     "UNSIGNED: needs SDK apksigner + owner keystore (blocker)")
        if so_names:
            info = zf.getinfo(so_names[0])
            data_offset = (info.header_offset + 30 + len(info.filename)
                           + len(info.extra))
            aligned = data_offset % 4096 == 0
            lines.append(f"so_data_offset={data_offset} aligned4096={aligned}")
            ok = ok and aligned and info.compress_type == zipfile.ZIP_STORED
            so = zf.read(so_names[0])
            if so[:4] != b"\x7fELF" or so[4] != 2 or so[5] != 1:
                ok = False
                lines.append("FAIL: .so is not ELF64 little-endian")
            else:
                machine = struct.unpack("<H", so[18:20])[0]
                lines.append(f"so_e_machine={machine} (183=AArch64)")
                ok = ok and machine == 183
                if b"ANativeActivity_onCreate" not in so:
                    ok = False
                    lines.append("FAIL: ANativeActivity_onCreate not exported")
        if "AndroidManifest.xml" in names:
            man = zf.read("AndroidManifest.xml")
            magic, _, size = struct.unpack("<HHI", man[:8])
            good = magic == 0x0003 and size == len(man)
            for needle in (b"android.app.NativeActivity",
                           b"android.app.lib_name",
                           b"android.intent.action.MAIN"):
                good = good and needle in man
            lines.append(f"manifest_axml_ok={good} bytes={len(man)}")
            ok = ok and good
    lines.append("VERIFY_OK" if ok else "VERIFY_FAIL")
    return ok, lines


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__)
    sub = ap.add_subparsers(dest="cmd", required=True)
    b = sub.add_parser("build")
    b.add_argument("--so", required=True)
    b.add_argument("--out", required=True)
    b.add_argument("--package", default="au.parmtech.nirmal.hello")
    b.add_argument("--label", default="Nirmal Hello")
    b.add_argument("--lib-name", default="nirmal_mobile")
    v = sub.add_parser("verify")
    v.add_argument("--apk", required=True)
    args = ap.parse_args(argv)
    if args.cmd == "build":
        with open(args.so, "rb") as fh:
            so = fh.read()
        build_apk(so, args.out, args.package, args.label, args.lib_name)
        print(f"built unsigned APK: {args.out}")
    ok, lines = verify_apk(args.out if args.cmd == "build" else args.apk)
    print("\n".join(lines))
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
