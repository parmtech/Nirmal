#!/usr/bin/env bash
# SPDX-License-Identifier: Apache-2.0
set -euo pipefail
export LC_ALL=C
cd "$(dirname "$0")/.."
compiler=${NIRMALC:-compiler/target/release/nirmal}
out=${NIRMAL_KERNEL_OUT:-kernel/build}
native_kit=
if [[ $# == 3 && $1 == --native-boot ]]; then
    native_kit=$(cd "$2" && pwd)
    out=$3
elif [[ $# -gt 1 || ( $# -eq 1 && $1 != --build-only ) ]]; then
    echo "usage: bash kernel/smoke.sh [--build-only | --native-boot KIT OUT]" >&2
    exit 2
fi
# The Multiboot entry has its own ABI and does not enable CPU CET.
kernel_c_flags=(-ffreestanding -fno-stack-protector -fno-pie -fno-builtin
                -fno-asynchronous-unwind-tables -mno-red-zone -mgeneral-regs-only)
if [[ -n "$native_kit" ]]; then kernel_c_flags+=(-fcf-protection=none); fi
mkdir -p "$out"
source kernel/memory.sh
source kernel/scheduler.sh
source kernel/migrate.sh
source kernel/user.sh
source kernel/console.sh
: > "$out/status.log"

# Both boot paths share the same images and assertions. A native entry
# returns through the kernel's SysV call, with no Linux start stub.
kernel_payload() {
    local opt=$1 source=$2 object=$3 argument rc=0
    shift 3
    if [[ -z "$native_kit" ]]; then
        "$compiler" emit-obj "$source" "$@" "-$opt" -o "$object"
        return
    fi
    local ir="${object%.o}.ll"
    local -a mode=()
    for argument in "$@"; do
        if [[ "$argument" == --entry ]]; then mode=(--kernel-entry); fi
    done
    "$native_kit/nirmal-emitter" "$source" --driver-strict "$@" > "$ir" || rc=$?
    [[ "$rc" == 42 ]]
    "$native_kit/nirmal-native" "$ir" --emit-object "${mode[@]}" > "$object"
}

boot_elf() {
    local base=$1
    if [[ -n "$native_kit" ]]; then
        "$native_kit/nirmal-link" --multiboot32 "$base.elf64" > "$base.elf"
    else
        objcopy -O elf32-i386 "$base.elf64" "$base.elf"
    fi
    readelf -hlW "$base.elf" > "$base.elf.txt"
}

link_kernel() {
    local base=$1
    shift
    if [[ -n "$native_kit" ]]; then
        local status=0
        "$native_kit/nirmal-link" --kernel64 "$@" > "$base.elf64" || status=$?
        if (( status != 0 )); then
            printf 'Native kernel link failed for %s (status %d)\n' "$base" "$status" >&2
            return "$status"
        fi
        readelf -hlW "$base.elf64" > "$base.elf64.txt"
    else
        ld -m elf_x86_64 -nostdlib -z noexecstack -z max-page-size=4096 --build-id=none -T kernel/layout.ld \
            -o "$base.elf64" "$@"
    fi
    boot_elf "$base"
}

build_image() {
    local name=$1 opt=$2
    local base="$out/$name-$opt"
    local -a exports=() asm_options=()
    if [[ "$name" == boot ]]; then
        exports=(--export ਸੁਨੇਹਾ=boot_byte)
    else
        asm_options=(--defsym VERIFY_TRAP=1)
    fi
    kernel_payload "$opt" "kernel/$name.nirmal" "$base.o" --entry ਮੁੱਖ "${exports[@]}"
    as --64 "${asm_options[@]}" kernel/start.s -o "$base-start.o"
    link_kernel "$base" "$base-start.o" "$base.o"
    for binary in "$base.o" "$base.elf64" "$base.elf"; do
        if [[ "$binary" != "$base.o" && -n "$native_kit" ]]; then continue; fi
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
        if [[ -z "$native_kit" ]]; then
            grep -Eq 'FUNC +GLOBAL.* nirmal_export_boot_byte$' "$base.elf64.txt"
            grep -Eq 'FUNC +GLOBAL.* nirmal_export_boot_byte$' "$base.elf.txt"
        fi
    fi
    if [[ -z "$native_kit" ]]; then
        grep -Eq 'GLOBAL.* _start$' "$base.elf64.txt"
        grep -Eq 'GLOBAL.* _start$' "$base.elf.txt"
    fi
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

# NIR-OS-04/02 + NIR-OS-06 payload: process isolation and
# storage partial-write/remount in-guest (kernel/qemu_isolation.nirmal).
# Module payloads build in driver-library mode; the entry and
# marker symbols are renamed to the start.s ABI, as the loader
# object does in kernel/user.sh. Fail closed if they move.
isolation_image() {
    local base="$out/isolation-native" status=0
    "$native_kit/nirmal-emitter" kernel/qemu_isolation.nirmal \
        kernel/process_isolation.nirmal kernel/storage_recovery.nirmal \
        kernel/handle_table.nirmal lib/storage/page.nirmal \
        kernel/volume_image.nirmal \
        --driver-strict --single-core --driver-library \
        > "$base.ll" || status=$?
    [[ "$status" == 42 ]]
    "$native_kit/nirmal-native" "$base.ll" --emit-object --driver-library \
        > "$base-raw.o"
    nm -g --defined-only "$base-raw.o" > "$base.symbols"
    grep -Eq ' T pub17281062m13392731$' "$base.symbols"
    grep -Eq ' T pub18808276m13392731$' "$base.symbols"
    objcopy --redefine-sym pub17281062m13392731=nirmal_entry \
        --redefine-sym pub18808276m13392731=nirmal_export_boot_byte \
        "$base-raw.o" "$base.o"
    as --64 kernel/start.s -o "$base-start.o"
    link_kernel "$base" "$base-start.o" "$base.o"
    echo "isolation-native linked, all symbols resolved" | tee -a "$out/status.log"
}

if [[ -n "$native_kit" ]]; then
    host_map
    # The C supervisors keep their O0 profile. Native Nirmal payloads
    # have one codegen profile and no LLVM optimization level.
    memory_images O0
    scheduler_images O0
    smp_image O0
    migration_images O0
    user_images O0
    console_images O0
    build_image boot native
    build_image trap native
    isolation_image
    python3 -B kernel/multiboot_test.py "$native_kit/nirmal-link" "$out" | tee -a "$out/status.log"
    memory_boots O0
    scheduler_boots O0
    smp_boot O0
    migration_boots O0
    user_boots O0
    python3 -B kernel/console_test.py O0 "$out" | tee -a "$out/status.log"
    printf 'NIRMAL_BOOT_OK\n' > "$out/expected.txt"
    boot_image boot-native boot-native 33
    cmp "$out/expected.txt" "$out/boot-native.serial"
    boot_image trap-native trap-native 35
    [[ ! -s "$out/trap-native.serial" ]]
    printf 'PROCESS_ISOLATION_OK\nSTORAGE_RECOVERY_OK\n' > "$out/expected-isolation.txt"
    boot_image isolation-native isolation-native 33
    cmp "$out/expected-isolation.txt" "$out/isolation-native.serial"
    echo "24 native-payload boots passed (memory, scheduler, SMP, migration, ring 3, console, storage, serial, overflow, process isolation + storage recovery)" |
        tee -a "$out/status.log"
    exit 0
fi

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
(cd "$out" && sha256sum {boot,trap,memory,badmap,rr,weighted,smp,migrate0,migrate1,process1,process2,console-ram,console-disk}-{O0,O2}.{elf,elf64} {user,shell,calc,greet}-{O0,O2}.elf64 > SHA256SUMS)
cat "$out/SHA256SUMS"
if [[ ${1:-} == --build-only ]]; then
    echo "QEMU boots skipped by --build-only" | tee -a "$out/status.log"
    exit 0
fi
qemu-system-x86_64 --version | tee -a "$out/status.log"
printf 'NIRMAL_BOOT_OK\n' > "$out/expected.txt"
for opt in O0 O2; do
    memory_boots "$opt"
    scheduler_boots "$opt"
    smp_boot "$opt"
    migration_boots "$opt"
    user_boots "$opt"
    python3 -B kernel/console_test.py "$opt" 2>&1 | tee -a "$out/status.log"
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
(cd "$out" && sha256sum -c SHA256SUMS)
echo "48 boots passed (sixteen console and storage boots, four user-mode boots, eight task migration boots, two SMP job boots, four scheduler runs, six memory configurations, two invalid maps, four serial markers, two overflow traps)" | tee -a "$out/status.log"
