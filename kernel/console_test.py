# SPDX-License-Identifier: Apache-2.0
"""Talk to a live QEMU serial port. All writable images are private fixtures."""
import os
import select
import subprocess
import sys
import tempfile
import time
from pathlib import Path

from volume_init import initialize
from terminal import qemu_command

out = Path("kernel/build")
prompt = "ਨਿਰਮਲ> "
ask = "ਤੁਹਾਡਾ ਨਾਂ? "
invalid_name = "ਨਾਂ ਪੜ੍ਹਿਆ ਨਹੀਂ ਗਿਆ | UTF-8, 255 bytes\n"
bye = "ਸਤਿ ਸ੍ਰੀ ਅਕਾਲ\n"
ok = "ਠੀਕ\n"
empty = "ਖਾਲੀ\n"
bad = "ਗਲਤ ਹੁਕਮ | ਮਦਦ\n"
path = 'ਕੰਮ/ਮੇਰਾ ਨਾਂ'
old = "ਸਤਿ ਸ੍ਰੀ ਅਕਾਲ"
new = "ਪੰਜਾਬੀ ੧੨੩"
listing = "ਕੰਮ/\n" + path + "\n"


def boot(opt, label, disk, commands, changes, apps, *, reader=False, editor=False):
    name = f"shell-{label}-{opt}"
    command = qemu_command(opt, disk)
    if reader and editor:
        raise ValueError("choose only one protocol")
    wire_mode = reader or editor
    if wire_mode:
        role = "editor" if editor else "reader"
        command[command.index("-kernel") + 1] = str(out / f"console-{role}-{opt}.elf")
    data = bytearray()
    expected = (out / f"memory-{opt}-96.serial").read_bytes()
    deadline = time.monotonic() + 15
    status = 65 if commands is None else 45
    with (out / f"{name}.stderr").open("wb") as err:
        proc = subprocess.Popen(command, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=err)
        try:
            def receive():
                remaining = deadline - time.monotonic()
                if remaining <= 0 or not select.select([proc.stdout], [], [], remaining)[0]:
                    raise TimeoutError(name)
                block = os.read(proc.stdout.fileno(), 4096)
                data.extend(block)
                if len(data) > 32768:
                    raise ValueError("excess serial output")
                return block

            if commands is None:
                expected += b"NIRMAL_VOLUME_REJECTED\n"
            else:
                expected += (b"NIRMAL_EDITOR_V3\n" if editor else b"NIRMAL_READER_V3\n" if reader else
                             ("ਨਿਰਮਲ K5.1 | ਮਦਦ | help\n" + prompt).encode())
                for i, (line, reply) in enumerate(commands):
                    while len(data) < len(expected) and receive():
                        pass
                    if data != expected:
                        # A failed guest may still be writing the diagnostic.
                        while not wire_mode and not data.endswith(prompt.encode()) and receive():
                            pass
                        tail = expected[-120:].decode(errors="replace")
                        raise ValueError(f"{name} before command {i+1}, expected {tail!r}")
                    wire = line.encode() if isinstance(line, str) else line
                    proc.stdin.write(wire + b"\n")
                    proc.stdin.flush()
                    if wire_mode:
                        expected += reply.encode()
                        continue
                    # The invalid NUL and overflow tests discard the rest of the line.
                    expected += wire.split(b"\0", 1)[0][:255] + b"\n" + reply.encode()
                    if i+1 != len(commands) and reply != ask:
                        expected += prompt.encode()
                summary = (f"NIRMAL_SHELL_OK lines={len(commands)} changes={changes} "
                           f"apps={apps} frames_restored=1")
                expected += (summary + "\n").encode()
            while receive():
                pass
            actual = proc.wait(timeout=max(0.1, deadline-time.monotonic()))
            if actual != status or data != expected:
                raise ValueError(f"{name} status {actual}/{status}, expected tail {expected[-160:]!r}")
        except BaseException:
            print(name, "serial tail", bytes(data[-650:]).decode(errors="replace"), flush=True)
            proc.kill()
            proc.wait()
            raise
        finally:
            proc.stdin.close()
            proc.stdout.close()
            (out / f"{name}.serial").write_bytes(data)
            (out / f"{name}.expected").write_bytes(expected)
    if opt == "O2" and data != (out / f"shell-{label}-O0.serial").read_bytes():
        raise ValueError(f"{name} transcript differed between optimization levels")
    print(f"{name} PASS exit={status} " + (summary if commands else "unmarked disk refused"), flush=True)


def test(opt):
    long_name = "ਕ" * 85  # 255 bytes, spans two PRINT calls
    boot(opt, "ram", None, [
        ("ਜਾਣਕਾਰੀ", "Nirmal K5.1 | x86_64 | ring 3 | RAM | 16\n"),
        ("ਫਾਈਲਾਂ ਵਿਖਾਓ", empty),
        ('ਫਾਈਲ ਬਣਾਓ "ਮੇਰਾ ਕੰਮ"', ok),
        ('ਫ਼ਾਈਲ ਬਣਾਓ "ਮੇਰਾ ਕੰਮ"', "ਪਹਿਲਾਂ ਹੀ ਹੈ\n"),
        ('ਲਿਖੋ "ਮੇਰਾ ਕੰਮ" "ਪੰਜਾਬੀ ੧੨੩"', ok),
        ('ਫਾਈਲ ਖੋਲ੍ਹੋ "ਮੇਰਾ ਕੰਮ"', new + "\n"),
        ('rm "ਮੇਰਾ ਕੰਮ"'.encode() + b'\0ignored', bad),
        ('rm "ਮੇਰਾ ਕੰਮ"'.encode() + b' '*256, bad),
        ('ਪੜ੍ਹੋ "ਮੇਰਾ ਕੰਮ"', new + "\n"),
        ('ਪ੍ਰੋਗਰਾਮ ਚਲਾਓ "ਹਿਸਾਬ"', "5050\n"),
        ('run "calc"', "5050\n"),
        ('ਚਲਾਓ "ਸਲਾਮ"', ask), ("ਟੋਂਗ", "ਸਤਿ ਸ੍ਰੀ ਅਕਾਲ, ਟੋਂਗ!\n"),
        ('run "greet"', ask), ("", "ਸਤਿ ਸ੍ਰੀ ਅਕਾਲ, ਦੋਸਤ!\n"),
        ('run "greet"', ask), (long_name, f"ਸਤਿ ਸ੍ਰੀ ਅਕਾਲ, {long_name}!\n"),
        ('run "greet"', ask), (b"\xff", invalid_name),
        ('run "greet"', ask), ("x"*256, invalid_name),
        ('ਪੜ੍ਹੋ "ਮੇਰਾ ਕੰਮ"', new + "\n"),
        ('ਮਿਟਾਓ "ਮੇਰਾ ਕੰਮ"', ok),
        ("ls", empty), ("ਬੰਦ ਕਰੋ", bye)
    ], 3, 7)
    with tempfile.TemporaryDirectory() as tmp:
        disk = Path(tmp) / "test.img"
        initialize(disk)
        boot(opt, "save", disk, [
            ("info", "Nirmal K5.1 | x86_64 | ring 3 | IDE | 16\n"),
            ('ਫੋਲਡਰ ਬਣਾਓ "ਕੰਮ"', ok),
            (f'ਫ਼ਾਈਲ ਬਣਾਓ "{path}"', ok),
            (f'ਲਿਖੋ "{path}" "{old}"', ok),
            (f'ਲਿਖੋ "{path}" "{new}"', ok),
            ("ਬਾਹਰ", bye)
        ], 4, 0)
        snapshot = disk.read_bytes()
        if new.encode() not in snapshot or old.encode() not in snapshot:
            raise ValueError("missing committed bank payload")
        boot(opt, "reload", disk, [
            ("ਫਾਈਲਾਂ ਦਿਖਾਓ", listing),
            (f'ਖੋਲ੍ਹੋ "{path}"', new + "\n"),
            ('ਮਿਟਾਓ "ਕੰਮ"', "ਫੋਲਡਰ ਖਾਲੀ ਨਹੀਂ\n"),
            ('ਚਲਾਓ "ਹਿਸਾਬ"', "5050\n"),
            ("exit", bye)
        ], 0, 1)
        if disk.read_bytes() != snapshot:
            raise ValueError("read-only session modified the disk")
        # Corrupt only the latest version in this disposable test image.
        broken = bytearray(snapshot)
        broken[broken.index(new.encode())] ^= 1
        disk.write_bytes(broken)
        boot(opt, "recover", disk, [
            (f'ਪੜ੍ਹੋ "{path}"', old + "\n"),
            (f'ਮਿਟਾਓ "{path}"', ok),
            ('rm "ਕੰਮ"', ok),
            ("ls", empty), ("exit", bye)
        ], 2, 0)
        if disk.read_bytes() == broken:
            raise ValueError("recovery did not commit the changes")
        boot(opt, "verify", disk, [
            ("ls", empty), (f'ਪੜ੍ਹੋ "{path}"', "ਨਹੀਂ ਮਿਲਿਆ\n"),
            ('new "cycle"', ok),
            *[(f'write "cycle" "{i}"', ok) for i in range(12)],
            ('cat "cycle"', "11\n"), ('rm "cycle"', ok), ("exit", bye)
        ], 14, 0)
        boot(opt, "tree-save", disk, [
            ('ਫੋਲਡਰ ਬਣਾਓ "ਕੰਮ"', ok),
            ('ਫੋਲਡਰ ਬਣਾਓ "ਕੰਮ/a"', ok),
            ('ਬਣਾਓ "x"', ok), (f'ਲਿਖੋ "x" "{old}"', ok),
            ('ਨਾਂ ਬਦਲੋ "x" "ਨੋਟ"', ok),
            ('ਲਿਜਾਓ "ਨੋਟ" "ਕੰਮ/a/ਨੋਟ"', ok),
            ('ਕਾਪੀ ਕਰੋ "ਕੰਮ" "ਨਕਲ"', ok),
            (f'ਲਿਖੋ "ਕੰਮ/a/ਨੋਟ" "{new}"', ok),
            ('mv "ਕੰਮ" "ਨਕਲ"', "ਪਹਿਲਾਂ ਹੀ ਹੈ\n"),
            ('cp "ਕੰਮ" "ਕੰਮ/b"', bad),
            ('cat "ਨਕਲ/a/ਨੋਟ"', old + "\n"), ("exit", bye)
        ], 8, 0)
        boot(opt, "tree-reload", disk, [
            ('ਪੜ੍ਹੋ "ਨਕਲ/a/ਨੋਟ"', old + "\n"),
            ('ਪੜ੍ਹੋ "ਕੰਮ/a/ਨੋਟ"', new + "\n"),
            ('cat "ਨੋਟ"', "ਨਹੀਂ ਮਿਲਿਆ\n"),
            ('mv "ਕੰਮ" "d"', ok),
            ('cp "d/a/ਨੋਟ" "file"', ok),
            ('cat "file"', new + "\n"),
            ('cat "ਕੰਮ/a/ਨੋਟ"', "ਨਹੀਂ ਮਿਲਿਆ\n"),
            ('ਨਕਲ ਕਰੋ "ਨਕਲ" "d/a"', "ਪਹਿਲਾਂ ਹੀ ਹੈ\n"),
            ('ਚਲਾਓ "ਸਲਾਮ"', ask), ("ਟੋਂਗ", "ਸਤਿ ਸ੍ਰੀ ਅਕਾਲ, ਟੋਂਗ!\n"),
            ("ਬੰਦ ਕਰੋ", bye)
        ], 2, 1)
        unmarked = bytes(1024 * 1024)
        disk.write_bytes(unmarked)
        boot(opt, "refuse", disk, None, 0, 0)
        if disk.read_bytes() != unmarked:
            raise ValueError("unmarked image was modified")
    if os.getenv("GITHUB_ACTIONS"):
        print(f"::notice title=shell-{opt}::8 boots passed, UTF-8 serial commands, "
              "ring 3 calculator and text I/O, tree reload, damaged bank recovery and unmarked disk refusal")


if __name__ == "__main__":
    test(sys.argv[1])
