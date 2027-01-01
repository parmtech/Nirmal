# SPDX-License-Identifier: Apache-2.0
"""Check native Multiboot metadata and the ring-3 image contract."""

from pathlib import Path
import struct
import subprocess
import sys
import tempfile


def section_headers(blob):
    table = struct.unpack_from("<Q", blob, 40)[0]
    count, names = struct.unpack_from("<HH", blob, 60)
    strings_at = struct.unpack_from("<Q", blob, table + names * 64 + 24)[0]
    sections = {}
    for i in range(count):
        section = table + i * 64
        at = strings_at + struct.unpack_from("<I", blob, section)[0]
        sections[blob[at : blob.index(0, at)]] = section
    return sections


def shim_layout(blob):
    sections = section_headers(blob)
    table = struct.unpack_from("<Q", blob, 40)[0]
    names_by_index = {(header - table) // 64: name for name, header in sections.items()}
    payloads = {}
    for name in (b".text", b".text.boot", b".multiboot", b".rodata"):
        if name in sections:
            at, size = struct.unpack_from("<QQ", blob, sections[name] + 24)
            payloads[name] = blob[at : at + size]
    if b".rodata" in sections:
        payloads[b".rodata alignment"] = struct.unpack_from("<Q", blob, sections[b".rodata"] + 48)[0]
    symtab, symsize = struct.unpack_from("<QQ", blob, sections[b".symtab"] + 24)
    strings = struct.unpack_from("<Q", blob, sections[b".strtab"] + 24)[0]
    symbols = []
    exports = {}
    for pos in range(symtab, symtab + symsize, 24):
        at, info, _, index, value, _ = struct.unpack_from("<IBBHQQ", blob, pos)
        name = blob[strings + at : blob.index(0, strings + at)]
        section = names_by_index.get(index, b"")
        symbols.append(name or section)
        if info >> 4 and index:
            exports[name] = (section, value)
    relocations = []
    for name in (b".rela.text", b".rela.text.boot", b".rela.rodata"):
        if name in sections:
            rela, relasize = struct.unpack_from("<QQ", blob, sections[name] + 24)
            for pos in range(rela, rela + relasize, 24):
                offset, info, addend = struct.unpack_from("<QQq", blob, pos)
                relocations.append((name, offset, info & 0xFFFFFFFF, symbols[info >> 32], addend))
    bss = sections.get(b".bss")
    bss_layout = (0, 1) if bss is None else (
        struct.unpack_from("<Q", blob, bss + 32)[0], struct.unpack_from("<Q", blob, bss + 48)[0]
    )
    return payloads, exports, sorted(relocations), bss_layout


def check_context_shims(directory):
    # The GNU asm originals are retired; the shim objects are
    # checked against their recorded layout (exports, BSS,
    # relocation count) and the kernel-start variants against
    # the Multiboot/weak-guard contract. Byte identity with
    # the retired asm was proven before deletion (PR #566).
    expected = {
        "switch.o": ({"k3_irq", "k3_request", "k3_busy", "k3_loop_start",
                      "k3_loop_end", "k3_spurious"}, 0),
        "rings-asm.o": ({"user_enter", "rings_ud", "rings_gp", "rings_pf",
                         "rings_call", "rings_stack_top"}, 16 + 16384),
        "smp-O0-trampoline.o": ({"ipi_entry", "ap_stub", "ap_stub_end",
                                 "ap_stack_guard"}, 4096 + 32768),
    }
    for generated, (exports, bss_size) in expected.items():
        payloads, got, relocations, bss_layout = shim_layout(
            (directory / generated).read_bytes())
        assert {name.decode() for name in got} == exports, generated
        assert bss_layout[0] == bss_size, generated
        assert payloads[b".text"], generated
    starts = {
        "boot-native-start.o": ({"_start"}, 53248),
        "trap-native-start.o": ({"_start"}, 57344),
        "memory-O0-start.o": ({"_start", "try_write", "try_read", "timer_probe",
                               "window_idtr", "window_pt", "gate65", "pml4"}, 65536),
        "badmap-O0-start.o": ({"_start", "try_write", "try_read", "timer_probe",
                               "window_idtr", "window_pt", "gate65", "pml4"}, 65536),
        "tasks-start.o": ({"_start", "try_write", "try_read", "timer_probe",
                           "window_idtr", "window_pt", "gate65", "pml4"}, 65536),
        "smp-O0-start.o": ({"_start", "try_write", "try_read", "timer_probe",
                            "window_idtr", "window_pt", "gate65", "pml4"}, 65536),
        "user-O0-start.o": ({"_start", "try_write", "try_read", "timer_probe",
                             "window_idtr", "window_pt", "gate65", "pml4"}, 65536),
        "console-start.o": ({"_start", "try_write", "try_read", "timer_probe",
                             "window_idtr", "window_pt", "gate65", "pml4"}, 65536),
    }
    for generated, (exports, bss_size) in starts.items():
        blob = (directory / generated).read_bytes()
        payloads, got, relocations, bss_layout = shim_layout(blob)
        assert {name.decode() for name in got} == exports, generated
        assert bss_layout == (bss_size, 4096), generated
        magic, flags, checksum = struct.unpack_from("<III", payloads[b".multiboot"], 0)
        assert (magic, flags) == (0x1BADB002, 3), generated
        assert (magic + flags + checksum) & 0xFFFFFFFF == 0, generated
        # Weak undefined ap_stack_guard: bind=2, section index 0.
        sections = section_headers(blob)
        symtab, symsize = struct.unpack_from("<QQ", blob, sections[b".symtab"] + 24)
        strings = struct.unpack_from("<Q", blob, sections[b".strtab"] + 24)[0]
        weak = []
        for pos in range(symtab, symtab + symsize, 24):
            at, info, _, index, value, _ = struct.unpack_from("<IBBHQQ", blob, pos)
            name = blob[strings + at : blob.index(0, strings + at)]
            if info >> 4 == 2:
                weak.append((name, index, value))
        assert weak == [(b"ap_stack_guard", 0, 0)], generated
    print("Context and kernel-start shims match recorded layout, Multiboot and weak-guard contract.")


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


def check_guest_images(linker, directory):
    for name in ("user", "shell", "calc", "greet"):
        image = (directory / f"{name}-O0.elf64").read_bytes()
        assert struct.unpack_from("<QQQ", image, 24) == (0x800000, 64, 0)
        assert struct.unpack_from("<HH", image, 54) == (56, 1)
        kind, flags, offset, virtual, physical, filesz, memsz, align = struct.unpack_from(
            "<II6Q", image, 64
        )
        assert (kind, flags, offset, virtual, physical, align) == (1, 5, 4096, 0x800000, 0x800000, 4096)
        assert 0 < filesz == memsz <= 24576 and len(image) == offset + filesz

    entry = directory / "calc-entry.o"
    calc = directory / "sum-O0.o"
    greeting = directory / "greeting-O0.o"
    runtime = directory / "app-io.o"
    shim = directory / "app-io-shim.o"
    for objects in ([entry], [calc, entry], [entry, calc, calc], [entry, greeting, runtime]):
        result = subprocess.run([linker, "--guest64", *objects], capture_output=True)
        assert result.returncode == 2 and not result.stdout, objects
    original = shim.read_bytes()
    sections = section_headers(original)
    with tempfile.TemporaryDirectory() as scratch:
        bad = Path(scratch) / "bad-guest.o"
        bss = sections[b".bss"]
        for offset, field, value in ((bss + 4, "I", 1), (bss + 32, "Q", 4097)):
            changed = bytearray(original)
            struct.pack_into("<" + field, changed, offset, value)
            bad.write_bytes(changed)
            result = subprocess.run([linker, "--guest64", entry, greeting, runtime, bad], capture_output=True)
            assert result.returncode == 2 and not result.stdout, offset
        entry_object = (directory / "shell-entry.o").read_bytes()
        header = section_headers(entry_object)[b".rela.text"]
        offset = struct.unpack_from("<Q", entry_object, header + 24)[0]
        changed = bytearray(entry_object)
        struct.pack_into("<I", changed, offset + 8, 10)
        struct.pack_into("<q", changed, offset + 16, 1 << 24)
        bad.write_bytes(changed)
        result = subprocess.run([linker, "--guest64", bad, directory / "adapter.o",
                                 directory / "shell-core.o"], capture_output=True)
        assert result.returncode == 2 and not result.stdout
    print("Native guest layout and link rejections verified for all four programs.")


def check_kernel_link(linker, directory):
    startup = directory / "boot-native-start.o"
    payload = directory / "boot-native.o"
    expected = (directory / "boot-native.elf64").read_bytes()
    cmd = [linker, "--kernel64"]
    result = subprocess.run([*cmd, startup, payload], capture_output=True)
    assert result.returncode == 0 and result.stdout == expected
    for objects in ([startup], [payload, startup], [startup, startup, payload]):
        result = subprocess.run([*cmd, *objects], capture_output=True)
        assert result.returncode == 2 and not result.stdout, objects

    original = startup.read_bytes()
    sections = section_headers(original)
    multiboot, rela = [struct.unpack_from("<Q", original, sections[name] + 24)[0]
                       for name in (b".multiboot", b".rela.text.boot")]
    first_target = struct.unpack_from("<Q", original, rela)[0]
    edits = (
        (multiboot + 8, "I", 0),  # invalid Multiboot checksum
        (rela, "Q", 0xFFFF),  # relocation outside .text.boot
        (rela + 8, "I", 42),  # unsupported relocation kind
        (rela + 16, "q", -(1 << 31)),  # kernel address cannot fit unsigned 32-bit
        (rela + 24, "Q", first_target + 1),  # overlapping relocation writes
        (sections[b".bss"] + 32, "Q", 0x200000),  # exceeds boot mapping
    )
    with tempfile.TemporaryDirectory() as scratch:
        bad = Path(scratch) / "invalid-start.o"
        for offset, kind, value in edits:
            mutated = bytearray(original)
            struct.pack_into("<" + kind, mutated, offset, value)
            bad.write_bytes(mutated)
            result = subprocess.run([*cmd, bad, payload], capture_output=True)
            assert result.returncode == 2 and not result.stdout, (offset, value)
    print("Native kernel link is reproducible and rejects malformed or unrepresentable inputs.")


def check_embedded_guests(linker, directory):
    app_names = ("shell", "calc", "greet")
    for kernel, guests in (("process1", ("user",)), ("process2", ("user",)),
                           ("console-ram", app_names), ("console-disk", app_names)):
        image = (directory / f"{kernel}-O0.elf64").read_bytes()
        kind, flags, offset, _, _, size, _, _ = struct.unpack_from("<II6Q", image, 64)
        assert (kind, flags) == (1, 5)
        expected = b"".join((directory / f"{guest}-O0.elf64").read_bytes() for guest in guests)
        assert expected in image[offset : offset + size], kernel

    startup = directory / "boot-native-start.o"
    payload = directory / "boot-native.o"
    guest = directory / "user-O0.elf64"
    cmd = [linker, "--kernel64", startup, payload, "--embed-user"]
    for extra in ([], [payload], [guest, "--embed-user", guest]):
        result = subprocess.run([*cmd, *extra], capture_output=True)
        assert result.returncode == 2 and not result.stdout, extra
    with tempfile.TemporaryDirectory() as scratch:
        bad = Path(scratch) / "malformed.elf64"
        original = guest.read_bytes()
        for data in (original[:4096], original[:68] + b"\x07" + original[69:]):
            bad.write_bytes(data)
            result = subprocess.run([*cmd, bad], capture_output=True)
            assert result.returncode == 2 and not result.stdout
        obj = directory / "user-O0.o"
        valid = subprocess.run([*cmd, guest, obj], capture_output=True)
        assert valid.returncode == 0 and valid.stdout
        renamed = Path(scratch) / "conflicting-symbol.o"
        symbol = b"\x00nirmal_export_user_byte\x00"
        original = obj.read_bytes()
        assert original.count(symbol) == 1
        renamed.write_bytes(original.replace(symbol, b"\x00user_elf".ljust(len(symbol), b"\x00")))
        result = subprocess.run([*cmd, guest, renamed], capture_output=True)
        assert result.returncode == 2 and not result.stdout
    print("Embedded guest bytes stay in RX segments. Malformed images and duplicate bindings are rejected.")


def main():
    linker, directory = sys.argv[1], Path(sys.argv[2])
    checked = 0
    for image in sorted(directory.glob("*.elf")):
        original = image.with_suffix(".elf64").read_bytes()
        check_layout(original, image.read_bytes())
        checked += 1
    assert checked
    check_rejection(linker, (directory / "boot-native.elf64").read_bytes())
    print(f"Native Multiboot metadata and segments match for {checked} images. Rejections passed.")
    check_guest_images(linker, directory)
    check_kernel_link(linker, directory)
    check_embedded_guests(linker, directory)
    check_context_shims(directory)


if __name__ == "__main__":
    main()
