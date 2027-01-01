# SPDX-License-Identifier: Apache-2.0
# Build three ring-3 programs, then embed their ELF files in the K5 images.
console_images() {
    local opt=$1 unit base mode volume image
    local -a ccflags=(-std=c11 -Wall -Wextra -Werror)
    local -a ldflags=(-m elf_x86_64 -nostdlib -z noexecstack -z max-page-size=4096 --build-id=none)
    local -a defs=() disk=() app_io=("$out/app-io.o")
    local -a loader_objects=("$out/loader-$opt.o")
    local -a apps=("$out/apps-$opt.o")
    if [[ -n "$native_kit" ]]; then loader_objects+=("$out/loader-memory-$opt.o"); fi
    kernel_payload "$opt" kernel/shell.nirmal "$out/words-$opt.o" --single-core --export ਸਮਝੋ=op
    kernel_payload "$opt" kernel/calc.nirmal "$out/sum-$opt.o" --entry ਮੁੱਖ
    kernel_payload "$opt" kernel/greet.nirmal "$out/greeting-$opt.o" --entry ਮੁੱਖ
    if [[ -n "$native_kit" ]]; then
        local status=0
        "$native_kit/nirmal-emitter" compiler/native/utf8-memory.nirmal kernel/app_io.nirmal \
            --driver-strict --single-core --driver-library \
            --extern-symbol console_request=console_request --extern-symbol console_address=console_address \
            --extern-symbol console_lines=console_lines --extern-symbol console_input_error=console_input_error \
            > "$out/app-io.ll" || status=$?
        [[ "$status" == 42 ]]
        "$native_kit/nirmal-native" "$out/app-io.ll" --emit-object --emitter-runtime > "$out/app-io.o"
        "$native_kit/nirmal-native" --write-guest-console > "$out/app-io-shim.o"
        "$native_kit/nirmal-native" --write-guest-start > "$out/calc-entry.o"
        app_io+=("$out/app-io-shim.o")
    else
        cc "${ccflags[@]}" "${kernel_c_flags[@]}" -Os -c kernel/app_io.c -o "$out/app-io.o"
        as --64 kernel/calc.s -o "$out/calc-entry.o"
    fi
    cc "${ccflags[@]}" "${kernel_c_flags[@]}" -Os -c kernel/shell.c -o "$out/adapter.o"
    if [[ -n "$native_kit" ]]; then
        "$native_kit/nirmal-native" --write-shell-start > "$out/shell-entry.o"
        "$native_kit/nirmal-link" --guest64 "$out/shell-entry.o" "$out/adapter.o" "$out/words-$opt.o" > "$out/shell-$opt.elf64"
        "$native_kit/nirmal-link" --guest64 "$out/calc-entry.o" "$out/sum-$opt.o" > "$out/calc-$opt.elf64"
        "$native_kit/nirmal-link" --guest64 "$out/calc-entry.o" "$out/greeting-$opt.o" "${app_io[@]}" > "$out/greet-$opt.elf64"
        objdump -dr "$out/shell-entry.o" "$out/adapter.o" "$out/words-$opt.o" > "$out/shell-$opt.disasm"
        objdump -dr "$out/calc-entry.o" "$out/sum-$opt.o" > "$out/calc-$opt.disasm"
        objdump -dr "$out/calc-entry.o" "$out/greeting-$opt.o" "${app_io[@]}" > "$out/greet-$opt.disasm"
    else
        as --64 kernel/shell.s -o "$out/shell-entry.o"
        ld "${ldflags[@]}" -T kernel/shell.ld -o "$out/shell-$opt.elf64" \
            "$out/shell-entry.o" "$out/adapter.o" "$out/words-$opt.o"
        ld "${ldflags[@]}" -T kernel/user.ld -o "$out/calc-$opt.elf64" \
            "$out/calc-entry.o" "$out/sum-$opt.o"
        ld "${ldflags[@]}" -T kernel/shell.ld -o "$out/greet-$opt.elf64" \
            "$out/calc-entry.o" "$out/greeting-$opt.o" "${app_io[@]}"
    fi
    for unit in shell calc greet; do
        base="$out/$unit-$opt"
        if [[ -z "$native_kit" ]]; then
            nm -u "$base.elf64" > "$base.undefined"
            test ! -s "$base.undefined"
            objdump -dr "$base.elf64" > "$base.disasm"
        fi
        readelf -hlsW "$base.elf64" > "$base.txt"
        "$out/loader-$opt-test" "$base.elf64" | tee -a "$out/status.log"
    done
    if [[ -n "$native_kit" ]]; then
        apps=(--embed-shell "$out/shell-$opt.elf64" --embed-calc "$out/calc-$opt.elf64"
              --embed-greet "$out/greet-$opt.elf64")
    else
        as --64 -o "$out/apps-$opt.o" - <<ASM
.section .rodata, "a"
.global shell_elf, shell_end, calc_elf, calc_end, greet_elf, greet_end
shell_elf:
.incbin "$out/shell-$opt.elf64"
shell_end:
calc_elf:
.incbin "$out/calc-$opt.elf64"
calc_end:
greet_elf:
.incbin "$out/greet-$opt.elf64"
greet_end:
.section .note.GNU-stack,"",@progbits
ASM
    fi
    for unit in files volume; do
        cc "${ccflags[@]}" "${kernel_c_flags[@]}" "-$opt" -c "kernel/$unit.c" -o "$out/$unit-$opt.o"
    done
    cc "${ccflags[@]}" -O2 -no-pie kernel/files_test.c "$out/files-$opt.o" -o "$out/files-$opt-test"
    "$out/files-$opt-test" | tee -a "$out/status.log"
    cc "${ccflags[@]}" -O2 -no-pie -DHOST_SHELL kernel/shell_test.c kernel/shell.c \
        "$out/files-$opt.o" "$out/words-$opt.o" -o "$out/shell-$opt-test"
    "$out/shell-$opt-test" | tee -a "$out/status.log"
    cc "${ccflags[@]}" "-$opt" kernel/volume_poll_test.c -o "$out/poll-$opt-test"
    "$out/poll-$opt-test"
    cc "${ccflags[@]}" "-$opt" -DVOLUME_TEST kernel/volume.c kernel/volume_test.c -o "$out/volume-$opt-test"
    volume=$(mktemp -d)
    python3 kernel/volume_init.py "$volume/test.img"
    "$out/volume-$opt-test" "$volume/test.img" | tee -a "$out/status.log"
    rm "$volume/test.img"
    rmdir "$volume"
    as --64 --defsym K2_MEMORY=1 --defsym K5_CONSOLE=1 kernel/start.s -o "$out/console-start.o"
    for mode in ram disk; do
        base="$out/console-$mode-$opt"
        if [[ $mode == disk ]]; then defs=(-DDISK); disk=("$out/volume-$opt.o"); fi
        cc "${ccflags[@]}" "${kernel_c_flags[@]}" "${defs[@]}" "-$opt" -c kernel/console.c -o "$base.o"
        local -a rings_objects=("$out/rings-$opt.o")
        if [[ -n "$native_kit" ]]; then
            rings_objects+=("$out/rings-tables-$opt.o")
        fi
        link_kernel "$base" "$out/console-start.o" \
            "${apps[@]}" "$out/rings-asm.o" "${rings_objects[@]}" "$out/guest-$opt.o" \
            "$base.o" "$out/files-$opt.o" "${disk[@]}" "${loader_objects[@]}" \
            "$out/frames-$opt.o" "$out/map-$opt.o" "${memory_objects[@]}" "$out/timer-$opt.o"
        if [[ -z "$native_kit" ]]; then
            for image in "$base.elf64" "$base.elf"; do
                nm -u "$image" > "$image.undefined"
                test ! -s "$image.undefined"
                readelf -hlsW "$image" > "$image.txt"
                grep -Eq 'GLOBAL.* console_probe$' "$image.txt"
                if grep -Eq 'GLOBAL.* (nirmal_export_op|shell_main)$' "$image.txt"; then return 1; fi
            done
        fi
        echo "console-$mode-$opt linked, all symbols resolved" | tee -a "$out/status.log"
    done
}
