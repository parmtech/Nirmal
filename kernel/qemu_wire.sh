#!/usr/bin/env bash
# SPDX-License-Identifier: Apache-2.0
# QEMU wiring proof (NIR-OS-01 slice): build the Nirmal payload
# (GDT/IDT builders + handle table + IPC queue composed in
# kernel/qemu_wire.nirmal), link it with the Multiboot shim
# kernel/qemu_wire.s, boot it in QEMU, and require the exact
# serial markers plus isa-debug-exit status 33 on every run.
# Prints each run's wall time (QEMU process start to exit; the
# final marker is written immediately before the exit) and the
# median. Usage: bash kernel/qemu_wire.sh [runs]   (default 9)
# NIRMALC selects the compiler, as in kernel/smoke.sh.
set -euo pipefail
export LC_ALL=C
cd "$(dirname "$0")/.."
runs=${1:-9}
compiler=${NIRMALC:-compiler/target/release/nirmal}
out=${NIRMAL_QEMU_WIRE_OUT:-kernel/build-qemu-wire}
mkdir -p "$out"

# Qualified export names: the payload is a module, and plain
# export names do not resolve across modules (measured).
"$compiler" emit-obj \
    kernel/qemu_wire.nirmal \
    lib/freestanding/gdt.nirmal \
    lib/freestanding/idt_gate.nirmal \
    kernel/handle_table.nirmal \
    kernel/ipc_endpoint.nirmal \
    --single-core --entry ਕਿਊਮੂਤਾਰ::ਮੁੱਖ \
    --export ਕਿਊਮੂਤਾਰ::ਆਈਡੀਟੀਬਣਾਓ=idt_build \
    --export ਕਿਊਮੂਤਾਰ::ਹੈਂਡਲਆਈਪੀਸੀਪਰਖ=handle_ipc \
    --export ਕਿਊਮੂਤਾਰ::ਜੀਡੀਟੀਸ਼ਬਦਲਓ=gdt_word \
    --export ਕਿਊਮੂਤਾਰ::ਆਈਡੀਟੀਸ਼ਬਦਲਓ=idt_word \
    -O2 -o "$out/payload.o"
if [[ -n "$(nm -u "$out/payload.o")" ]]; then
    echo "payload has undefined symbols" >&2
    nm -u "$out/payload.o" >&2
    exit 1
fi
as --64 kernel/qemu_wire.s -o "$out/shim.o"
ld -m elf_x86_64 -nostdlib -z noexecstack -z max-page-size=4096 \
    --build-id=none -T kernel/layout.ld \
    -o "$out/qemu_wire.elf64" "$out/shim.o" "$out/payload.o"
objcopy -O elf32-i386 "$out/qemu_wire.elf64" "$out/qemu_wire.elf"
echo "built $out/qemu_wire.elf ($(stat -c%s "$out/qemu_wire.elf") bytes)"

printf 'NIRMAL_QEMU_WIRE_BOOT\nHANDLE_IPC_OK\nGDT_IDT_OK\nINT_OK\nNIRMAL_OS_QEMU_OK\n' \
    > "$out/expected.txt"
python3 - "$out" "$runs" <<'PY'
import pathlib, statistics, subprocess, sys, time
out, runs = pathlib.Path(sys.argv[1]), int(sys.argv[2])
expected = (out / "expected.txt").read_bytes()
times = []
for i in range(1, runs + 1):
    serial = out / f"run{i}.serial"
    serial.write_bytes(b"")
    t0 = time.perf_counter()
    proc = subprocess.run(
        ["qemu-system-x86_64", "-machine", "pc,accel=tcg",
         "-cpu", "qemu64", "-m", "64M", "-smp", "1",
         "-display", "none", "-monitor", "none", "-no-reboot",
         "-nic", "none",
         "-device", "isa-debug-exit,iobase=0xf4,iosize=0x04",
         "-serial", f"file:{serial}",
         "-kernel", str(out / "qemu_wire.elf")],
        capture_output=True, timeout=15)
    dt = (time.perf_counter() - t0) * 1000
    times.append(dt)
    got = serial.read_bytes()
    ok = proc.returncode == 33 and got == expected
    print(f"run {i}: {dt:.1f} ms status={proc.returncode} "
          f"serial={'exact' if got == expected else repr(got)}")
    if not ok:
        print(proc.stderr.decode(errors="replace"), file=sys.stderr)
        sys.exit(1)
print(f"boot-to-exit median of {runs}: {statistics.median(times):.1f} ms "
      f"(min {min(times):.1f}, max {max(times):.1f})")
print("QEMU_WIRE_PASS")
PY
