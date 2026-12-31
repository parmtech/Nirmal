#!/usr/bin/env python3
# SPDX-License-Identifier: Apache-2.0
"""Nirmal mobile APK packaging core (stdlib only, no Android SDK).

Builds a deterministic UNSIGNED NativeActivity APK:
  AndroidManifest.xml          binary AXML encoded here
  lib/arm64-v8a/lib<name>.so   stored, 16384-aligned (16 KiB
                               page zipalign rule, Android 15+)
Extra arm64 libraries (e.g. the payload .so beside the shell
.so named in the manifest) are stored 16384-aligned too.

Signing is deliberately NOT done here: it needs Android SDK
build-tools (zipalign/apksigner) and an owner-held keystore,
neither of which this repo may invent. `verify` therefore reports
UNSIGNED as a blocker, never as installable. Attribute resource
IDs below are the public android.R.attr values; re-verify against
aapt2 output before any device claim.
"""
import argparse
import hashlib
import re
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


_PACKAGE_RE = re.compile(r"^[a-z][a-z0-9_]*(\.[a-z][a-z0-9_]*)+$")
_LIB_RE = re.compile(r"^[A-Za-z][A-Za-z0-9_]*$")


def _validate_manifest_inputs(package, label, lib_name, version_code,
                              version_name, min_sdk, target_sdk):
    """Fail closed with the exact packaging error, never guess."""
    if not isinstance(package, str) or not _PACKAGE_RE.match(package):
        raise ValueError(f"invalid package name {package!r}: expected "
                         "dot-separated lowercase segments")
    if not label or len(label) >= 128:
        raise ValueError("invalid label: expected 1..127 characters")
    if not isinstance(lib_name, str) or not _LIB_RE.match(lib_name):
        raise ValueError(f"invalid lib_name {lib_name!r}: expected a "
                         "plain library stem without lib/.so")
    if not isinstance(version_code, int) or version_code <= 0:
        raise ValueError(f"invalid version_code {version_code!r}")
    if not version_name or len(version_name) >= 128:
        raise ValueError("invalid version_name: expected 1..127 chars")
    if not isinstance(min_sdk, int) or min_sdk < 1:
        raise ValueError(f"invalid min_sdk {min_sdk!r}")
    if not isinstance(target_sdk, int) or target_sdk < min_sdk:
        raise ValueError(f"target_sdk {target_sdk!r} below min_sdk "
                         f"{min_sdk!r}")


def validate_so(so_bytes, name="library"):
    """Return error strings for a non-AArch64/16 KiB .so ([] = ok).

    Checks ELF64 little-endian ET_DYN e_machine=183 and that every
    PT_LOAD segment is 16384-aligned in p_align and congruent
    (p_vaddr % 16384 == p_offset % 16384), the loader rule for
    16 KiB page devices.
    """
    errors = []
    if len(so_bytes) < 64 or so_bytes[:4] != b"\x7fELF":
        return [f"{name}: not an ELF file"]
    if so_bytes[4] != 2 or so_bytes[5] != 1:
        errors.append(f"{name}: not ELF64 little-endian")
    e_type, e_machine = struct.unpack_from("<HH", so_bytes, 16)
    if e_type != 3:
        errors.append(f"{name}: e_type={e_type}, expected ET_DYN (3)")
    if e_machine != 183:
        errors.append(f"{name}: e_machine={e_machine}, expected "
                      "AArch64 (183)")
    e_phoff = struct.unpack_from("<Q", so_bytes, 32)[0]
    e_phentsize, e_phnum = struct.unpack_from("<HH", so_bytes, 54)
    if e_phnum == 0 or e_phentsize < 56 or \
            e_phoff + e_phnum * e_phentsize > len(so_bytes):
        errors.append(f"{name}: missing/truncated program headers")
        return errors
    loads = 0
    for i in range(e_phnum):
        p_type, _flags, p_off, p_vaddr, _paddr, p_filesz, _memsz, \
            p_align = struct.unpack_from(
                "<IIQQQQQQ", so_bytes, e_phoff + i * e_phentsize)
        if p_type != 1:
            continue
        loads += 1
        if p_align < 16384:
            errors.append(f"{name}: PT_LOAD p_align={p_align}, "
                          "expected >= 16384 (16 KiB pages)")
        if p_vaddr % 16384 != p_off % 16384:
            errors.append(f"{name}: PT_LOAD vaddr/offset not "
                          "congruent modulo 16384")
        if p_off + p_filesz > len(so_bytes):
            errors.append(f"{name}: PT_LOAD extends past end of file")
    if loads == 0:
        errors.append(f"{name}: no PT_LOAD segments")
    return errors


def build_manifest(package, label, lib_name, version_code=1,
                   version_name="0.1.0", min_sdk=26, target_sdk=34):
    """Return binary AndroidManifest.xml bytes for a NativeActivity app."""
    _validate_manifest_inputs(package, label, lib_name, version_code,
                              version_name, min_sdk, target_sdk)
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


ALIGNMENT = 16384


def _aligned_extra(name_len, offset=0, alignment=ALIGNMENT):
    """Zip extra field padding so stored data starts aligned.

    Local header is 30 bytes + name + extra at the given file
    offset; pad extra (a dummy 0xFFFF field) until the data
    offset is a multiple of alignment.
    """
    base = offset + 30 + name_len
    pad = (-base) % alignment
    if pad < 4:  # need room for extra-field header itself
        pad += alignment
    return struct.pack("<HH", 0xFFFF, pad - 4) + b"\x00" * (pad - 4)


def build_apk(so_bytes, out_path, package="au.parmtech.nirmal.hello",
              label="Nirmal Hello", lib_name="nirmal_mobile",
              extra_libs=(), version_code=1, version_name="0.1.0",
              min_sdk=26, target_sdk=34):
    """Build a deterministic UNSIGNED APK or raise ValueError.

    so_bytes is the library named by the manifest lib_name;
    extra_libs is [(stem, bytes), ...] for companion libraries.
    Every library is validated (AArch64 ET_DYN, 16 KiB PT_LOAD)
    before anything is written. Signing is separate and is never
    done here.
    """
    manifest = build_manifest(package, label, lib_name, version_code,
                              version_name, min_sdk, target_sdk)
    libs = [(lib_name, so_bytes)]
    seen = {lib_name}
    for stem, blob in extra_libs:
        if not _LIB_RE.match(stem or ""):
            raise ValueError(f"invalid extra lib stem {stem!r}")
        if stem in seen:
            raise ValueError(f"duplicate library lib{stem}.so")
        seen.add(stem)
        libs.append((stem, blob))
    errors = []
    for stem, blob in libs:
        errors += validate_so(blob, f"lib{stem}.so")
    if errors:
        raise ValueError("packaging rejected: " + "; ".join(errors))
    fixed = (1980, 1, 1, 0, 0, 0)  # deterministic timestamps
    offset = 0
    with zipfile.ZipFile(out_path, "w") as zf:
        for stem, blob in libs:
            name = f"lib/arm64-v8a/lib{stem}.so"
            info = zipfile.ZipInfo(name, date_time=fixed)
            info.compress_type = zipfile.ZIP_STORED
            info.external_attr = 0o755 << 16
            info.extra = _aligned_extra(len(name), offset)
            zf.writestr(info, blob)
            offset += 30 + len(name) + len(info.extra) + len(blob)
        info = zipfile.ZipInfo("AndroidManifest.xml", date_time=fixed)
        info.compress_type = zipfile.ZIP_DEFLATED
        info.external_attr = 0o644 << 16
        zf.writestr(info, manifest)
    return out_path


def _local_central_errors(data, zf):
    """Local headers must agree with the central directory.

    zipfile trusts the central directory alone, so a mutated
    local CRC/date/method/size would otherwise pass silently.
    Fields a streaming writer leaves in a data descriptor
    (flag bit 3) are skipped there, as zipalign/apksigner keep
    local and central copies of the rest identical.
    """
    errors = []
    for info in zf.infolist():
        at = info.header_offset
        if at + 30 > len(data) or data[at:at + 4] != b"PK\x03\x04":
            errors.append(f"{info.filename}: local header missing")
            continue
        (_ver, flags, method, mtime, mdate, crc, csize, usize,
         name_len, extra_len) = struct.unpack_from(
            "<HHHHHIIIHH", data, at + 4)
        name = data[at + 30:at + 30 + name_len]
        try:
            local_name = name.decode("utf-8" if flags & 0x800
                                     else "cp437")
        except UnicodeDecodeError:
            local_name = None
        central_date = ((info.date_time[0] - 1980) << 9
                        | info.date_time[1] << 5 | info.date_time[2])
        central_time = (info.date_time[3] << 11
                        | info.date_time[4] << 5
                        | info.date_time[5] // 2)
        mismatch = []
        if local_name != info.filename:
            mismatch.append("name")
        if method != info.compress_type:
            mismatch.append("method")
        if (mtime, mdate) != (central_time, central_date):
            mismatch.append("date/time")
        if not flags & 0x08:  # no data descriptor: fields are real
            if crc != info.CRC:
                mismatch.append("crc")
            if csize != info.compress_size:
                mismatch.append("compressed size")
            if usize != info.file_size:
                mismatch.append("size")
        if mismatch:
            errors.append(f"{info.filename}: local/central "
                          f"mismatch ({', '.join(mismatch)})")
    return errors


def _pool_strings(man, at, size):
    """Decode an AXML string pool chunk; (strings, errors).

    Structural only: offsets in range, length prefixes exact,
    NUL terminators present, valid UTF-8/UTF-16LE text. A
    mutated offset or length prefix is an error, never a
    silently different string.
    """
    if size < 28:
        return None, ["manifest pool chunk truncated"]
    (_t, header, _s, count, _styles, flags, strings_start,
     _styles_start) = struct.unpack_from("<HHIIIIII", man, at)
    if header < 28 or strings_start > size or \
            header + 4 * count > size:
        return None, ["manifest pool header out of range"]
    utf8 = bool(flags & 0x100)
    strings = []
    for i in range(count):
        off = struct.unpack_from("<I", man, at + header + 4 * i)[0]
        pos = at + strings_start + off
        end = at + size
        if pos >= end:
            return None, [f"manifest pool string {i} offset "
                          "out of range"]
        try:
            if utf8:
                def _len8(p):
                    first = man[p]
                    if first & 0x80:
                        return ((first & 0x7F) << 8) | man[p + 1], p + 2
                    return first, p + 1
                chars, pos = _len8(pos)
                nbytes, pos = _len8(pos)
                raw = man[pos:pos + nbytes]
                if len(raw) != nbytes or pos + nbytes >= end or \
                        man[pos + nbytes] != 0:
                    return None, [f"manifest pool string {i} "
                                  "length/terminator mismatch"]
                text = raw.decode("utf-8")
                if len(text) != chars:
                    return None, [f"manifest pool string {i} "
                                  "char-length mismatch"]
            else:
                def _len16(p):
                    first = struct.unpack_from("<H", man, p)[0]
                    if first & 0x8000:
                        second = struct.unpack_from(
                            "<H", man, p + 2)[0]
                        return ((first & 0x7FFF) << 16) | second, p + 4
                    return first, p + 2
                chars, pos = _len16(pos)
                raw = man[pos:pos + 2 * chars]
                if len(raw) != 2 * chars or \
                        pos + 2 * chars + 2 > end or \
                        man[pos + 2 * chars:pos + 2 * chars + 2] \
                        != b"\x00\x00":
                    return None, [f"manifest pool string {i} "
                                  "length/terminator mismatch"]
                text = raw.decode("utf-16-le")
                if len(text) != chars:
                    return None, [f"manifest pool string {i} "
                                  "char-length mismatch"]
        except (IndexError, UnicodeDecodeError, struct.error):
            return None, [f"manifest pool string {i} undecodable"]
        strings.append(text)
    return strings, []


def _axml_errors(man):
    """Chunk/pool/resource-map/attribute structure of a manifest.

    Catches mutated pool offsets/lengths and mutated attribute
    resource IDs, which substring checks cannot see. Known
    android: attributes must carry their public ATTR_IDS value
    in the resource map; unknown names (aapt2 emits more) are
    left alone.
    """
    if len(man) < 8:
        return ["manifest truncated"]
    magic, header, size = struct.unpack_from("<HHI", man, 0)
    if magic != 0x0003 or header != 8 or size != len(man):
        return ["manifest AXML header mismatch"]
    errors, pool, res_ids = [], None, None
    at = 8
    while at < len(man):
        if at + 8 > len(man):
            errors.append("manifest chunk header truncated")
            break
        ctype, cheader, csize = struct.unpack_from("<HHI", man, at)
        if csize < 8 or cheader > csize or at + csize > len(man):
            errors.append(f"manifest chunk {ctype:#x} size "
                          "out of range")
            break
        if ctype == 0x0001:  # string pool
            pool, pool_errors = _pool_strings(man, at, csize)
            errors += pool_errors
        elif ctype == 0x0180:  # resource map
            if (csize - 8) % 4:
                errors.append("manifest resource map size invalid")
            else:
                res_ids = [struct.unpack_from("<I", man, at + 8 + 4 * i)[0]
                           for i in range((csize - 8) // 4)]
                if pool is not None and len(res_ids) > len(pool):
                    errors.append("manifest resource map longer "
                                  "than pool")
        elif ctype == 0x0102:  # start element
            if csize < 36 or pool is None:
                errors.append("manifest element before pool or "
                              "truncated")
            else:
                (_ns, _name, attr_start, attr_size, attr_count,
                 _id, _class, _style) = struct.unpack_from(
                    "<IIHHHHHH", man, at + 16)
                base = at + 16 + attr_start
                if attr_size < 20 or \
                        base + attr_count * attr_size > at + csize:
                    errors.append("manifest attr table out of range")
                else:
                    for i in range(attr_count):
                        ans, aname, araw = struct.unpack_from(
                            "<III", man, base + i * attr_size)
                        if aname >= len(pool) or \
                                (ans != NO_INDEX and ans >= len(pool)) or \
                                (araw != NO_INDEX and araw >= len(pool)):
                            errors.append(
                                "manifest attr pool index out of range")
                            continue
                        name = pool[aname]
                        if ans != NO_INDEX and pool[ans] == ANDROID_NS \
                                and name in ATTR_IDS:
                            got = res_ids[aname] if res_ids and \
                                aname < len(res_ids) else None
                            if got != ATTR_IDS[name]:
                                errors.append(
                                    f"manifest attr {name} resource "
                                    f"id {got!r}, expected "
                                    f"{ATTR_IDS[name]:#x}")
        at += csize
    if pool is None and not errors:
        errors.append("manifest pool missing")
    return errors


def verify_apk(path):
    """Return (ok, report lines). Unsigned is reported, not hidden.

    Corrupt zip/manifest/ELF inputs produce FAIL lines with the
    exact reason instead of raising.
    """
    lines, ok = [], True
    try:
        with open(path, "rb") as fh:
            data = fh.read()
    except OSError as exc:
        return False, [f"FAIL: cannot read APK: {exc}", "VERIFY_FAIL"]
    lines.append(f"sha256={hashlib.sha256(data).hexdigest()} bytes={len(data)}")
    try:
        zf = zipfile.ZipFile(path)
        names = zf.namelist()
    except (zipfile.BadZipFile, OSError) as exc:
        lines.append(f"FAIL: not a zip/APK: {exc}")
        lines.append("VERIFY_FAIL")
        return False, lines
    with zf:
        lines.append(f"entries={names}")
        if len(names) != len(set(names)):
            ok = False
            lines.append("FAIL: duplicate zip entries")
        for err in _local_central_errors(data, zf):
            ok = False
            lines.append(f"FAIL: {err}")
        so_names = [n for n in names if n.startswith("lib/arm64-v8a/")
                    and n.endswith(".so")]
        stray = [n for n in names if n.startswith("lib/")
                 and n not in so_names]
        if stray:
            ok = False
            lines.append(f"FAIL: non-arm64-v8a library entries {stray}")
        if not so_names:
            ok = False
            lines.append("FAIL: no lib/arm64-v8a/*.so")
        if "AndroidManifest.xml" not in names:
            ok = False
            lines.append("FAIL: AndroidManifest.xml missing")
        signed = any(n.startswith("META-INF/") for n in names)
        # APK Signature Scheme v2 block ends with its magic
        # immediately before the central directory. Presence
        # is reported only; apksigner verifies cryptography.
        eocd = data.rfind(b"PK\x05\x06")
        cd_at = (struct.unpack_from("<I", data, eocd + 16)[0]
                 if eocd >= 0 and eocd + 22 <= len(data) else 0)
        v2 = (16 <= cd_at <= len(data)
              and data[cd_at - 16:cd_at] == b"APK Sig Block 42")
        lines.append("signed=v2" if v2 else
                     "signed=v1" if signed else
                     "UNSIGNED: needs SDK apksigner + owner keystore "
                     "(separate step, blocker for install)")
        on_create = False
        for so_name in so_names:
            info = zf.getinfo(so_name)
            # local header extra can differ from central extra
            # (zipalign pads only the local header)
            if info.header_offset + 30 <= len(data) and \
                    data[info.header_offset:info.header_offset + 4] \
                    == b"PK\x03\x04":
                name_len, extra_len = struct.unpack_from(
                    "<HH", data, info.header_offset + 26)
                data_offset = (info.header_offset + 30 + name_len
                               + extra_len)
            else:
                data_offset = (info.header_offset + 30
                               + len(info.filename) + len(info.extra))
            aligned = data_offset % ALIGNMENT == 0
            lines.append(f"{so_name} data_offset={data_offset} "
                         f"aligned16384={aligned} "
                         f"stored={info.compress_type == zipfile.ZIP_STORED}")
            if not aligned or info.compress_type != zipfile.ZIP_STORED:
                ok = False
                lines.append(f"FAIL: {so_name} not stored "
                             "16384-aligned")
            try:
                so = zf.read(so_name)
            except (zipfile.BadZipFile, RuntimeError) as exc:
                ok = False
                lines.append(f"FAIL: {so_name} unreadable: {exc}")
                continue
            for err in validate_so(so, so_name):
                ok = False
                lines.append(f"FAIL: {err}")
            if len(so) >= 20:
                machine = struct.unpack_from("<H", so, 18)[0]
                lines.append(f"{so_name} so_e_machine={machine} "
                             "(183=AArch64)")
            on_create = on_create or b"ANativeActivity_onCreate" in so
        if so_names and not on_create:
            ok = False
            lines.append("FAIL: ANativeActivity_onCreate not exported "
                         "by any library")
        if "AndroidManifest.xml" in names:
            try:
                man = zf.read("AndroidManifest.xml")
            except (zipfile.BadZipFile, RuntimeError) as exc:
                ok = False
                lines.append(f"FAIL: manifest unreadable: {exc}")
                man = b""
            if len(man) < 8:
                ok = False
                lines.append("FAIL: manifest truncated")
            else:
                magic, _header, size = struct.unpack_from("<HHI", man, 0)
                good = magic == 0x0003 and size == len(man)
                for needle in (b"android.app.NativeActivity",
                               b"android.app.lib_name",
                               b"android.intent.action.MAIN",
                               b"android.intent.category.LAUNCHER"):
                    # our encoder writes UTF-8 pools; aapt2 writes
                    # UTF-16LE pools. Accept either encoding.
                    good = good and (needle in man or
                                     needle.decode().encode(
                                         "utf-16-le") in man)
                # manifest lib_name must name a packaged library
                stems = [n.rsplit("/lib", 1)[-1][:-3] for n in so_names]
                lib_ok = any(
                    bytes([len(stem), len(stem)]) + stem.encode() in man
                    or stem.encode("utf-16-le") in man
                    for stem in stems)
                lines.append(f"manifest_axml_ok={good} "
                             f"lib_name_packaged={lib_ok} "
                             f"bytes={len(man)}")
                ok = ok and good and lib_ok
                for err in _axml_errors(man):
                    ok = False
                    lines.append(f"FAIL: {err}")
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
    try:
        return _run(args)
    except (ValueError, OSError) as exc:
        print(f"packaging error: {exc}", file=sys.stderr)
        return 2


def _run(args):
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
