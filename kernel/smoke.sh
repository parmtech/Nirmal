#!/usr/bin/env bash
# SPDX-License-Identifier: Apache-2.0
set -euo pipefail
export LC_ALL=C
cd "$(dirname "$0")/.."
compiler=${NIRMALC:-compiler/target/release/nirmal}
out=kernel/build
mkdir -p "$out"
: > "$out/status.log"

build_image() {
    local name=$1
    shift
    local base="$out/$name"
    "$compiler" emit-obj "kernel/$name.nirmal" --entry ਮੁੱਖ -O2 -o "$base.o"
    as --64 "$@" kernel/start.s -o "$base-start.o"
    ld -m elf_x86_64 -nostdlib -z noexecstack --build-id=none -T kernel/layout.ld \
        -o "$base.elf64" "$base-start.o" "$base.o"
    # Only the loader-facing ELF metadata changes. All relocations have already
    # been applied by the 64-bit linker, including the long-mode code.
    objcopy -O elf32-i386 "$base.elf64" "$base.elf"
    for binary in "$base.o" "$base.elf64" "$base.elf"; do
        nm -u "$binary" > "$binary.undefined"
        if [[ -s "$binary.undefined" ]]; then
            cat "$binary.undefined" >&2
            return 1
        fi
        readelf -hlsW "$binary" > "$binary.txt"
    done
    grep -Eq 'Machine:.*X86-64' "$base.o.txt"
    grep -Eq 'Machine:.*X86-64' "$base.elf64.txt"
    grep -Eq 'Machine:.*Intel 80386' "$base.elf.txt"
    grep -Eq 'Class:.*ELF32' "$base.elf.txt"
    grep -Eq 'GLOBAL.* nirmal_entry$' "$base.o.txt"
    grep -Eq 'GLOBAL.* _start$' "$base.elf.txt"
    objdump -dr "$base.o" > "$base.disasm"
    echo "$name linked, all symbols resolved" | tee -a "$out/status.log"
}

boot_image() {
    local name=$1 run=$2 expected=$3 status=0
    local serial="$out/$run.serial"
    : > "$serial"
    timeout -k 2s 15s qemu-system-x86_64 \
        -machine pc,accel=tcg -cpu qemu64 -m 64M -smp 1 \
        -display none -monitor none -no-reboot -nic none \
        -device isa-debug-exit,iobase=0xf4,iosize=0x04 \
        -serial "file:$serial" -kernel "$out/$name.elf" \
        2> "$out/$run.stderr" || status=$?
    echo "$run QEMU status $status (expected $expected)" | tee -a "$out/status.log"
    if [[ "$status" != "$expected" ]]; then
        cat "$out/$run.stderr" >&2
        return 1
    fi
}

build_image boot
build_image trap --defsym VERIFY_TRAP=1
(cd "$out" && sha256sum boot.elf trap.elf boot.elf64 trap.elf64 > SHA256SUMS)
cat "$out/SHA256SUMS"
qemu-system-x86_64 --version | tee -a "$out/status.log"
printf 'NIRMAL_BOOT_OK\n' > "$out/expected.txt"
for run in boot-1 boot-2; do
    boot_image boot "$run" 33
    cmp "$out/expected.txt" "$out/$run.serial"
    cat "$out/$run.serial"
done
boot_image trap trap 35
[[ ! -s "$out/trap.serial" ]]
(cd "$out" && sha256sum -c SHA256SUMS)
echo "Both serial boots and checked-overflow #UD passed" | tee -a "$out/status.log"
