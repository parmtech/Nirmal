# SPDX-License-Identifier: Apache-2.0
"""Check that native Multiboot images preserve the linked memory layout."""

from pathlib import Path
import struct
import subprocess
import sys
import tempfile


def check_layout(original, image):
    assert original[:7] == b"\x7fELF\x02\x01\x01"
    assert image[:7] == b"\x7fELF\x01\x01\x01"
    assert struct.unpack_from("<HHI", image, 16) == (2, 3, 1)
    assert struct.unpack_from("<Q", original, 24)[0] == struct.unpack_from("<I", image, 24)[0]
    assert struct.unpack_from("<II", image, 28) == (52, 0)
    assert struct.unpack_from("<HHHHHH", image, 40) == (52, 32, 2, 0, 0, 0)
    for segment in range(2):
        kind, flags, offset, virtual, physical, size, memory, align = struct.unpack_from(
            "<II6Q", original, 64 + segment * 56
        )
        assert struct.unpack_from("<8I", image, 52 + segment * 32) == (
            kind, offset, virtual, physical, size, memory, flags, align
        )
        assert len(image) >= offset + size
        assert original[offset : offset + size] == image[offset : offset + size]
    assert len(image) == offset + size


def check_rejection(linker, original):
    fields = (
        (4, "B", 1),  # wrong input class
        (24, "Q", 0x200000),  # entry point outside executable memory
        (32, "Q", 1024),  # unexpected program header location
        (56, "H", 3),  # extra segment
        (68, "I", 7),  # writable code segment
        (80, "Q", 0x100001),  # misaligned virtual address
        (88, "Q", 0x101000),  # physical address mismatch
        (104, "Q", 1),  # file size larger than memory size
        (152, "Q", len(original)),  # data beyond the end of the file
        (160, "Q", 0x200000),  # BSS overruns the bootstrap mapping
        (4104, "I", 0),  # Multiboot checksum mismatch
    )
    with tempfile.TemporaryDirectory() as scratch:
        bad = Path(scratch) / "invalid.elf64"
        command = [linker, "--multiboot32", bad]
        for end in (0, 63, 175, 4095, 4107):
            bad.write_bytes(original[:end])
            result = subprocess.run(command, capture_output=True)
            assert result.returncode == 2 and not result.stdout, end
        for offset, kind, value in fields:
            changed = bytearray(original)
            struct.pack_into("<" + kind, changed, offset, value)
            bad.write_bytes(changed)
            result = subprocess.run(command, capture_output=True)
            assert result.returncode == 2 and not result.stdout, offset
        bad.write_bytes(original)
        with open("/dev/full", "wb") as full:
            assert subprocess.run(command, stdout=full).returncode == 1


def main():
    linker, directory = sys.argv[1:]
    checked = 0
    for image in sorted(Path(directory).glob("*.elf")):
        original = image.with_suffix(".elf64").read_bytes()
        check_layout(original, image.read_bytes())
        checked += 1
    assert checked
    check_rejection(linker, (Path(directory) / "boot-native.elf64").read_bytes())
    print(f"Native Multiboot metadata and segments match for {checked} images. Rejections passed.")


if __name__ == "__main__":
    main()
