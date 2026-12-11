#!/usr/bin/env bash
# SPDX-License-Identifier: Apache-2.0
set -euo pipefail
export LC_ALL=C
cd "$(dirname "$0")/.."
compiler=${NIRMALC:-compiler/target/release/nirmal}
out=kernel/build
mkdir -p "$out"
source kernel/memory.sh
source kernel/scheduler.sh
source kernel/migrate.sh
source kernel/user.sh
source kernel/console.sh
if [[ $# -gt 1 || ( $# -eq 1 && $1 != --build-only ) ]]; then
    echo "usage: bash kernel/smoke.sh [--build-only]" >&2
    exit 2
fi
: > "$out/status.log"

build_image() {
    local name=$1 opt=$2
    local base="$out/$name-$opt"
    local -a exports=() asm_options=()
    if [[ "$name" == boot ]]; then
        exports=(--export ਸੁਨੇਹਾ=boot_byte)
    else
        asm_options=(--defsym VERIFY_TRAP=1)
    fi
    "$compiler" emit-obj "kernel/$name.nirmal" --entry ਮੁੱਖ "${exports[@]}" "-$opt" -o "$base.o"
    as --64 "${asm_options[@]}" kernel/start.s -o "$base-start.o"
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
    if [[ "$name" == boot ]]; then
        grep -Eq 'FUNC +GLOBAL.* nirmal_export_boot_byte$' "$base.o.txt"
        grep -Eq 'FUNC +GLOBAL.* nirmal_export_boot_byte$' "$base.elf.txt"
    fi
    grep -Eq 'GLOBAL.* _start$' "$base.elf.txt"
    objdump -dr "$base.o" > "$base.disasm"
    echo "$name-$opt linked, all symbols resolved" | tee -a "$out/status.log"
}

boot_image() {
    local name=$1 run=$2 expected=$3 mib=${4:-64} cpus=${5:-1} status=0
    local serial="$out/$run.serial"
    : > "$serial"
    timeout -k 2s 15s qemu-system-x86_64 \
        -machine pc,accel=tcg -cpu qemu64 -m "${mib}M" -smp "$cpus" \
        -display none -monitor none -no-reboot -nic none \
        -device isa-debug-exit,iobase=0xf4,iosize=0x04 \
        -serial "file:$serial" -kernel "$out/$name.elf" \
        2> "$out/$run.stderr" || status=$?
    echo "$run QEMU status $status (expected $expected)" | tee -a "$out/status.log"
    if [[ "$status" != "$expected" ]]; then
        cat "$out/$run.stderr" >&2
        cat "$serial" | tee -a "$out/status.log" >&2
        return 1
    fi
}

host_map
for opt in O0 O2; do
    memory_images "$opt"
    scheduler_images "$opt"
    smp_image "$opt"
    migration_images "$opt"
    user_images "$opt"
    console_images "$opt"
    build_image boot "$opt"
    build_image trap "$opt"
done
(cd "$out" && sha256sum {boot,trap,memory,badmap,rr,weighted,smp,migrate0,migrate1,process1,process2,console-ram,console-disk,console-reader,console-editor}-{O0,O2}.{elf,elf64} {user,shell,calc,greet,reader,editor}-{O0,O2}.elf64 > SHA256SUMS)
cat "$out/SHA256SUMS"
if [[ ${1:-} == --build-only ]]; then
    echo "QEMU boots skipped by --build-only" | tee -a "$out/status.log"
    exit 0
fi
cargo build --manifest-path compiler/Cargo.toml --offline --locked --release --example nirmal-reader
qemu-system-x86_64 --version | tee -a "$out/status.log"
printf 'NIRMAL_BOOT_OK\n' > "$out/expected.txt"
for opt in O0 O2; do
    memory_boots "$opt"
    scheduler_boots "$opt"
    smp_boot "$opt"
    migration_boots "$opt"
    user_boots "$opt"
    python3 -B kernel/console_test.py "$opt" 2>&1 | tee -a "$out/status.log"
    python3 -B kernel/reader_test.py "$opt" 2>&1 | tee -a "$out/status.log"
    python3 -B kernel/editor_test.py "$opt" 2>&1 | tee -a "$out/status.log"
    for attempt in 1 2; do
        run="boot-$opt-$attempt"
        boot_image "boot-$opt" "$run" 33
        cmp "$out/expected.txt" "$out/$run.serial"
        echo "$run PASS exact serial match NIRMAL_BOOT_OK + LF" | tee -a "$out/status.log"
    done
    boot_image "trap-$opt" "trap-$opt" 35
    [[ ! -s "$out/trap-$opt.serial" ]]
    echo "trap-$opt PASS checked-overflow #UD with empty serial output" | tee -a "$out/status.log"
done
(cd "$out" && sha256sum reader-demo.img editor-demo.img >> SHA256SUMS && sha256sum -c SHA256SUMS)
echo "64 boots passed (eight Punjabi editor checks, eight Punjabi reader checks, sixteen console and storage boots, four user-mode boots, eight task migration boots, two SMP job boots, four scheduler runs, six memory configurations, two invalid maps, four serial markers, two overflow traps)" | tee -a "$out/status.log"
