# SPDX-License-Identifier: Apache-2.0
# Build the shell and apps, plus separate ring-3 reader and editor guests.
console_images() {
    local opt=$1 unit base mode volume image apps files
    local -a ccflags=(-std=c11 -Wall -Wextra -Werror)
    local -a bare=(-ffreestanding -fno-stack-protector -fno-pie -fno-builtin
                   -fno-asynchronous-unwind-tables -mno-red-zone -mgeneral-regs-only)
    local -a ldflags=(-m elf_x86_64 -nostdlib -z noexecstack -z max-page-size=4096 --build-id=none)
    local -a defs=() disk=() extra=()
    "$compiler" emit-obj kernel/shell.nirmal --single-core --export ਸਮਝੋ=op "-$opt" -o "$out/words-$opt.o"
    "$compiler" emit-obj kernel/reader.nirmal --single-core --export ਸਮਝੋ=decode \
        --export ਯਾਦ=remember --export ਵੇਖੋ=recent --export ਭੁੱਲੋ=forget "-$opt" -o "$out/decode-$opt.o"
    "$compiler" emit-obj kernel/editor.nirmal --export ਬਦਲੋ=edit --export ਮਾਪੋ=pathlen "-$opt" -o "$out/edit-$opt.o"
    "$compiler" emit-obj kernel/calc.nirmal --entry ਮੁੱਖ "-$opt" -o "$out/sum-$opt.o"
    "$compiler" emit-obj kernel/greet.nirmal --entry ਮੁੱਖ "-$opt" -o "$out/greeting-$opt.o"
    cc "${ccflags[@]}" "${bare[@]}" -Os -c kernel/app_io.c -o "$out/app-io.o"
    cc "${ccflags[@]}" "${bare[@]}" -Os -c kernel/shell.c -o "$out/adapter.o"
    cc "${ccflags[@]}" "${bare[@]}" -Os -c kernel/reader.c -o "$out/reader-adapter.o"
    cc "${ccflags[@]}" "${bare[@]}" -Os -DEDITOR -c kernel/reader.c -o "$out/editor-adapter.o"
    for unit in shell calc; do
        as --64 "kernel/$unit.s" -o "$out/$unit-entry.o"
    done
    ld "${ldflags[@]}" -T kernel/shell.ld -o "$out/shell-$opt.elf64" \
        "$out/shell-entry.o" "$out/adapter.o" "$out/words-$opt.o"
    ld "${ldflags[@]}" -T kernel/shell.ld -o "$out/reader-$opt.elf64" \
        "$out/shell-entry.o" "$out/reader-adapter.o" "$out/decode-$opt.o"
    ld "${ldflags[@]}" -T kernel/shell.ld -o "$out/editor-$opt.elf64" \
        "$out/shell-entry.o" "$out/editor-adapter.o" "$out/decode-$opt.o" "$out/edit-$opt.o"
    ld "${ldflags[@]}" -T kernel/user.ld -o "$out/calc-$opt.elf64" \
        "$out/calc-entry.o" "$out/sum-$opt.o"
    ld "${ldflags[@]}" -T kernel/shell.ld -o "$out/greet-$opt.elf64" \
        "$out/calc-entry.o" "$out/greeting-$opt.o" "$out/app-io.o"
    for unit in shell calc greet reader editor; do
        base="$out/$unit-$opt"
        nm -u "$base.elf64" > "$base.undefined"
        test ! -s "$base.undefined"
        readelf -hlsW "$base.elf64" > "$base.txt"
        objdump -dr "$base.elf64" > "$base.disasm"
        "$out/loader-$opt-test" "$base.elf64" | tee -a "$out/status.log"
    done
    for unit in decode remember recent forget; do
        grep -Eq "FUNC +GLOBAL.* nirmal_export_${unit}$" "$out/reader-$opt.txt"
        grep -Eq "FUNC +GLOBAL.* nirmal_export_${unit}$" "$out/editor-$opt.txt"
    done
    for unit in edit pathlen; do
        grep -Eq "FUNC +GLOBAL.* nirmal_export_${unit}$" "$out/editor-$opt.txt"
        if grep -Eq " nirmal_export_${unit}$" "$out/reader-$opt.txt"; then return 1; fi
    done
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
    for unit in reader editor; do
        as --64 -o "$out/$unit-app-$opt.o" - <<ASM
.section .rodata, "a"
.global shell_elf, shell_end
shell_elf:
.incbin "$out/$unit-$opt.elf64"
shell_end:
.section .note.GNU-stack,"",@progbits
ASM
    done
    for unit in files volume; do
        cc "${ccflags[@]}" "${bare[@]}" "-$opt" -c "kernel/$unit.c" -o "$out/$unit-$opt.o"
        cc "${ccflags[@]}" "${bare[@]}" "-$opt" -DREADER -ffunction-sections \
            -c "kernel/$unit.c" -o "$out/reader-$unit-$opt.o"
    done
    cc "${ccflags[@]}" -O2 -no-pie kernel/files_test.c "$out/files-$opt.o" -o "$out/files-$opt-test"
    "$out/files-$opt-test" | tee -a "$out/status.log"
    cc "${ccflags[@]}" -O2 -no-pie -DHOST_SHELL kernel/shell_test.c kernel/shell.c \
        "$out/files-$opt.o" "$out/words-$opt.o" -o "$out/shell-$opt-test"
    "$out/shell-$opt-test" | tee -a "$out/status.log"
    cc "${ccflags[@]}" -O2 -no-pie -DHOST_READER kernel/reader_test.c kernel/reader.c \
        "$out/files-$opt.o" "$out/decode-$opt.o" -o "$out/reader-$opt-test"
    "$out/reader-$opt-test" | tee -a "$out/status.log"
    cc "${ccflags[@]}" -O2 -no-pie -DHOST_READER -DEDITOR -ffunction-sections -Wl,--gc-sections \
        kernel/editor_test.c kernel/reader.c "$out/files-$opt.o" "$out/decode-$opt.o" \
        "$out/edit-$opt.o" -o "$out/editor-$opt-test"
    "$out/editor-$opt-test" | tee -a "$out/status.log"
    cc "${ccflags[@]}" "-$opt" -DVOLUME_TEST kernel/volume.c kernel/volume_test.c -o "$out/volume-$opt-test"
    volume=$(mktemp -d)
    python3 kernel/volume_init.py "$volume/test.img"
    "$out/volume-$opt-test" "$volume/test.img" | tee -a "$out/status.log"
    rm "$volume/test.img"
    rmdir "$volume"
    as --64 --defsym K2_MEMORY=1 --defsym K5_CONSOLE=1 kernel/start.s -o "$out/console-start.o"
    for mode in ram disk reader editor; do
        base="$out/console-$mode-$opt"
        apps="$out/apps-$opt.o"
        files="$out/files-$opt.o"
        defs=(); disk=(); extra=()
        if [[ $mode == disk ]]; then
            defs=(-DDISK)
            disk=("$out/volume-$opt.o")
        elif [[ $mode == editor ]]; then
            defs=(-DDISK -DEDITOR)
            apps="$out/editor-app-$opt.o"
            disk=("$out/volume-$opt.o")
        elif [[ $mode == reader ]]; then
            defs=(-DDISK -DREADER)
            apps="$out/reader-app-$opt.o"
            files="$out/reader-files-$opt.o"
            disk=("$out/reader-volume-$opt.o")
            extra=(--gc-sections)
        fi
        cc "${ccflags[@]}" "${bare[@]}" "${defs[@]}" "-$opt" -c kernel/console.c -o "$base.o"
        ld "${ldflags[@]}" "${extra[@]}" -T kernel/layout.ld -o "$base.elf64" "$out/console-start.o" \
            "$apps" "$out/rings-asm.o" "$out/rings-$opt.o" "$out/guest-$opt.o" \
            "$base.o" "$files" "${disk[@]}" "$out/loader-$opt.o" \
            "$out/frames-$opt.o" "$out/map-$opt.o" "$out/memory-$opt.o" "$out/timer-$opt.o"
        objcopy -O elf32-i386 "$base.elf64" "$base.elf"
        for image in "$base.elf64" "$base.elf"; do
            nm -u "$image" > "$image.undefined"
            test ! -s "$image.undefined"
            readelf -hlsW "$image" > "$image.txt"
            grep -Eq 'GLOBAL.* console_probe$' "$image.txt"
            if grep -Eq 'GLOBAL.* (nirmal_export_(op|decode|remember|recent|forget|edit|pathlen)|shell_main)$' "$image.txt"; then return 1; fi
            if [[ $mode == reader || $mode == editor ]]; then
                grep -Eq 'GLOBAL.* volume_mount$' "$image.txt"
                if grep -Eq ' (calc_elf|greet_elf|launch)$' "$image.txt"; then return 1; fi
                if [[ $mode == editor ]]; then
                    grep -Eq 'GLOBAL.* volume_commit$' "$image.txt"
                elif grep -Eq ' (volume_commit|files_save)$' "$image.txt"; then
                    return 1
                fi
            fi
        done
        echo "console-$mode-$opt linked, all symbols resolved" | tee -a "$out/status.log"
    done
}
