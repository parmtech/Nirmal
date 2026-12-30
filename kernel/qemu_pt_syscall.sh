#!/usr/bin/env bash
# SPDX-License-Identifier: Apache-2.0
# QEMU page-table + ring-3 syscall proof (NIR-OS-02/03/04):
# build the Nirmal payload (page-table/GDT/IDT/syscall-ABI
# builders composed in kernel/qemu_pt_syscall.nirmal), link the
# Multiboot shim kernel/qemu_pt_syscall.s, boot in QEMU, and
# require the exact serial markers (the rdtsc cycle line is
# parsed, not exact) plus isa-debug-exit status 33 every run.
# Prints wall time and in-guest cycles per int 0x80 call
# (median of runs). Usage: bash kernel/qemu_pt_syscall.sh [runs]
set -euo pipefail
export LC_ALL=C
cd "$(dirname "$0")/.."
runs=${1:-9}
compiler=${NIRMALC:-compiler/target/release/nirmal}
out=${NIRMAL_QEMU_PT_OUT:-kernel/build-qemu-pt-syscall}
mkdir -p "$out"
"$compiler" emit-obj \
    kernel/qemu_pt_syscall.nirmal \
    lib/freestanding/gdt.nirmal \
    lib/freestanding/idt_gate.nirmal \
    lib/freestanding/pagetable.nirmal \
    lib/freestanding/syscall_abi.nirmal \
    --single-core --entry ਪੰਨਾਸਿਸਕਾਲ::ਮੁੱਖ \
    --export ਪੰਨਾਸਿਸਕਾਲ::ਜੀਡੀਟੀਬਣਾਓ=gdt_build \
    --export ਪੰਨਾਸਿਸਕਾਲ::ਆਈਡੀਟੀਬਣਾਓ=idt_build \
    --export ਪੰਨਾਸਿਸਕਾਲ::ਪੰਨਾਬਣਾਓ=pt_build \
    --export ਪੰਨਾਸਿਸਕਾਲ::ਸਿਸਕਾਲਫੈਸਲਾ=syscall_decide \
    --export ਪੰਨਾਸਿਸਕਾਲ::ਜੀਡੀਟੀਸ਼ਬਦਲਓ=gdt_word \
    --export ਪੰਨਾਸਿਸਕਾਲ::ਆਈਡੀਟੀਸ਼ਬਦਲਓ=idt_word \
    --export ਪੰਨਾਸਿਸਕਾਲ::ਪੰਨਾਸ਼ਬਦਲਓ=pt_word \
    --export ਪੰਨਾਸਿਸਕਾਲ::ਪੰਨਾਐਨਐਕਸਲਓ=pt_nx \
    -O2 -o "$out/payload.o"
# memset is provided by the shim; anything else undefined fails.
undef=$(nm -u "$out/payload.o" | awk '{print $NF}' | grep -vx memset || true)
if [[ -n "$undef" ]]; then
    echo "payload has undefined symbols: $undef" >&2; exit 1
fi
as --64 kernel/qemu_pt_syscall.s -o "$out/shim.o"
ld -m elf_x86_64 -nostdlib -z noexecstack -z max-page-size=4096 \
    --build-id=none -T kernel/layout.ld \
    -o "$out/qemu_pt_syscall.elf64" "$out/shim.o" "$out/payload.o"
objcopy -O elf32-i386 "$out/qemu_pt_syscall.elf64" "$out/qemu_pt_syscall.elf"
echo "built $out/qemu_pt_syscall.elf ($(stat -c%s "$out/qemu_pt_syscall.elf") bytes)"
python3 - "$out" "$runs" <<'PY'
import pathlib, re, statistics, subprocess, sys, time
out, runs = pathlib.Path(sys.argv[1]), int(sys.argv[2])
pat = re.compile(
    rb"NIRMAL_PT_SYSCALL_BOOT\nGDT_IDT_TSS_OK\nPAGETABLE_CR3_OK\n"
    rb"USER_PRINT_OK\nUSER_ISOLATION_PF_OK\n"
    rb"SYSCALL_10000_CYCLES=(\d+)\nNIRMAL_PT_SYSCALL_OK\n\Z")
times, cycles = [], []
for i in range(1, runs + 1):
    serial = out / f"run{i}.serial"; serial.write_bytes(b"")
    t0 = time.perf_counter()
    proc = subprocess.run(
        ["qemu-system-x86_64", "-machine", "pc,accel=tcg",
         "-cpu", "qemu64", "-m", "64M", "-smp", "1",
         "-display", "none", "-monitor", "none", "-no-reboot",
         "-nic", "none",
         "-device", "isa-debug-exit,iobase=0xf4,iosize=0x04",
         "-serial", f"file:{serial}",
         "-kernel", str(out / "qemu_pt_syscall.elf")],
        capture_output=True, timeout=15)
    dt = (time.perf_counter() - t0) * 1000; times.append(dt)
    got = serial.read_bytes(); m = pat.match(got)
    ok = proc.returncode == 33 and m is not None
    if m: cycles.append(int(m.group(1)))
    print(f"run {i}: {dt:.1f} ms status={proc.returncode} "
          f"serial={'exact' if m else repr(got)}"
          + (f" cycles={m.group(1).decode()}" if m else ""))
    if not ok:
        print(proc.stderr.decode(errors="replace"), file=sys.stderr); sys.exit(1)
print(f"boot-to-exit median of {runs}: {statistics.median(times):.1f} ms "
      f"(min {min(times):.1f}, max {max(times):.1f})")
print(f"int80 cycles/call median of {runs}: "
      f"{statistics.median(cycles)/10000:.1f} "
      f"(min {min(cycles)/10000:.1f}, max {max(cycles)/10000:.1f}; "
      f"TCG virtual rdtsc, not host ns)")
print("QEMU_PT_SYSCALL_PASS")
PY
