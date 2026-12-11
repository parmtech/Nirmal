# SPDX-License-Identifier: Apache-2.0
"""Create a fresh, exclusive 1 MiB Nirmal QEMU test volume."""

import argparse
import os
import struct
import zlib
from pathlib import Path


def initialize(path):
    marker = b"NIRMAL-K5-PRIVATE-QEMU-IDE-v1:2048x512\n".ljust(512, b"\0")
    # Bank zero starts at generation one with an empty, zeroed filesystem.
    head = struct.pack("<8sIIQ", b"NK5BANK1", 0, zlib.crc32(bytes(4096)), 1)
    head = head.ljust(508, b"\0")
    with path.open("xb") as image:
        image.write(marker)
        image.write(head + struct.pack("<I", zlib.crc32(head)))
        image.truncate(2048 * 512)
        image.flush()
        os.fsync(image.fileno())


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("path", type=Path, help="path to a new image file")
    try:
        initialize(parser.parse_args().path)
    except OSError as error:
        parser.error(str(error))
