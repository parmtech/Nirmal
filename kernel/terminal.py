# SPDX-License-Identifier: Apache-2.0
"""Run the compiled Nirmal console on QEMU's serial port."""
import argparse
import shutil
import subprocess
import sys
from pathlib import Path

from volume_init import initialize

BUILD = Path(__file__).resolve().parent / "build"


def qemu_command(opt, disk=None, build=BUILD):
    mode = "disk" if disk is not None else "ram"
    image = build / f"console-{mode}-{opt}.elf"
    if not image.is_file():
        raise FileNotFoundError(f"Missing {image}. Extract the build or run bash kernel/smoke.sh --build-only.")
    qemu = shutil.which("qemu-system-x86_64")
    if not qemu:
        raise FileNotFoundError("Install qemu-system-x86_64 and SeaBIOS to launch the console.")
    cmd = [qemu, "-machine", "pc,accel=tcg", "-cpu", "qemu64", "-m", "96M", "-smp", "1",
           "-display", "none", "-monitor", "none", "-no-reboot", "-nic", "none",
           "-serial", "stdio", "-device", "isa-debug-exit,iobase=0xf4,iosize=0x04",
           "-kernel", str(image)]
    if disk is not None:
        # Restrict the host side to a plain 1 MiB file. The guest independently
        # checks the device, opt-in marker and both snapshots before any write.
        if disk.is_symlink() or not disk.is_file() or disk.stat().st_size != 1048576:
            raise ValueError("Expected a 1 MiB regular image file.")
        name = str(disk.resolve()).replace(",", ",,")
        cmd.extend(["-drive", f"file={name},format=raw,if=ide,index=0"])
    return cmd


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    group = ap.add_mutually_exclusive_group()
    group.add_argument("--new", type=Path, help="create a new 1 MiB volume without overwriting files")
    group.add_argument("--disk", type=Path, help="open an existing Nirmal K5 image for reading and writing")
    ap.add_argument("--opt", choices=["O0", "O2"], default="O2")
    args = ap.parse_args()
    try:
        if args.new:
            qemu_command(args.opt)
            initialize(args.new)
        cmd = qemu_command(args.opt, args.new or args.disk)
        # Keep QEMU directly attached to the terminal for interactive use.
        status = subprocess.run(cmd, check=False).returncode
        return 0 if status == 45 else 1
    except (OSError, ValueError) as exc:
        ap.error(str(exc))


if __name__ == "__main__":
    sys.exit(main())
