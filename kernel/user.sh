# SPDX-License-Identifier: Apache-2.0
# Link a distinct user executable. Only its ELF file is embedded in the
# supervisor image. The kernel loader maps its RX segment at runtime.
user_images() {
    local opt=$1 first base unit user="$out/user-$1"
    local -a flags=(-std=c11 -Wall -Wextra -Werror)
    local -a bare=(-ffreestanding -fno-stack-protector -fno-pie -fno-builtin
                   -fno-asynchronous-unwind-tables -mno-red-zone -mgeneral-regs-only)
    kernel_payload "$opt" kernel/user.nirmal "$user.o" --export ਅੱਖਰ=user_byte
    as --64 kernel/user.s -o "$user-entry.o"
    if [[ -n "$native_kit" ]]; then
        "$native_kit/nirmal-link" --guest64 "$user-entry.o" "$user.o" > "$user.elf64"
        objdump -dr "$user-entry.o" "$user.o" > "$user.disasm"
    else
        ld -m elf_x86_64 -nostdlib -z noexecstack -z max-page-size=4096 --build-id=none \
            -T kernel/user.ld -o "$user.elf64" "$user-entry.o" "$user.o"
        nm -u "$user.elf64" > "$user.undefined"
        test ! -s "$user.undefined"
        objdump -dr "$user.elf64" > "$user.disasm"
    fi
    readelf -hlsW "$user.elf64" > "$user.txt"
    if [[ -z "$native_kit" ]]; then grep -Eq 'GLOBAL.* nirmal_export_user_byte$' "$user.txt"; fi
    if [[ -n "$native_kit" ]]; then
        local status=0
        "$native_kit/nirmal-emitter" kernel/loader.nirmal --driver-strict --single-core --driver-library \
            --extern-symbol loader_copy=native_copy_bytes --extern-symbol loader_fill=native_fill_bytes \
            > "$out/loader-$opt.ll" || status=$?
        [[ "$status" == 42 ]]
        "$native_kit/nirmal-native" "$out/loader-$opt.ll" --emit-object --driver-library \
            > "$out/loader-nirmal-$opt.o"
        "$native_kit/nirmal-native" --write-native-memory > "$out/loader-memory-$opt.o"
        ld -r -m elf_x86_64 -o "$out/loader-$opt.o" "$out/loader-nirmal-$opt.o" "$out/loader-memory-$opt.o"
        # Keep the established C ABI for the remaining kernel supervisors.
        objcopy --redefine-sym pub32177886=load_user --redefine-sym pub21537221=user_range \
            "$out/loader-$opt.o"
    else
        cc "${flags[@]}" "${bare[@]}" "-$opt" -c kernel/loader.c -o "$out/loader-$opt.o"
    fi
    cc "${flags[@]}" -O2 -no-pie kernel/loader_test.c "$out/loader-$opt.o" -o "$out/loader-$opt-test"
    "$out/loader-$opt-test" "$user.elf64" | tee -a "$out/status.log"
    as --64 -o "$user-image.o" - <<ASM
.section .rodata, "a"
.global user_elf, user_elf_end
user_elf:
.incbin "$user.elf64"
user_elf_end:
.section .note.GNU-stack,"",@progbits
ASM
    as --64 --defsym K2_MEMORY=1 --defsym K4_USER=1 kernel/start.s -o "$user-start.o"
    as --64 kernel/rings.s -o "$out/rings-asm.o"
    cc "${flags[@]}" "${bare[@]}" "-$opt" -c kernel/rings.c -o "$out/rings-$opt.o"
    cc "${flags[@]}" "${bare[@]}" "-$opt" -c kernel/guest.c -o "$out/guest-$opt.o"
    for first in 1 2; do
        base="$out/process$first-$opt"
        cc "${flags[@]}" "${bare[@]}" "-DFIRST_PID=$first" "-$opt" -c kernel/process.c -o "$base.o"
        ld -m elf_x86_64 -nostdlib -z noexecstack --build-id=none -T kernel/layout.ld \
            -o "$base.elf64" "$user-start.o" "$user-image.o" "$out/rings-asm.o" \
            "$out/rings-$opt.o" "$out/guest-$opt.o" "$base.o" "$out/loader-$opt.o" "$out/frames-$opt.o" \
            "$out/map-$opt.o" "$out/memory-$opt.o" "$out/timer-$opt.o"
        boot_elf "$base"
        for unit in "$base.elf64" "$base.elf"; do
            if [[ "$unit" == "$base.elf" && -n "$native_kit" ]]; then continue; fi
            nm -u "$unit" > "$unit.undefined"
            test ! -s "$unit.undefined"
            readelf -hlsW "$unit" > "$unit.txt"
            grep -Eq 'GLOBAL.* user_enter$' "$unit.txt"
            grep -Eq 'GLOBAL.* load_user$' "$unit.txt"
            if grep -q 'nirmal_export_user_byte' "$unit.txt"; then return 1; fi
        done
        echo "process$first-$opt linked, all symbols resolved" | tee -a "$out/status.log"
    done
}

user_boots() {
    local opt=$1 first name expected
    for first in 1 2; do
        name="process$first-$opt"
        expected="NIRMAL_USER_OK first=$first ring=3 processes=2 faults=10 rejected=10 unknown=2 yields=2 writes=2 reclaimed=10"
        boot_image "$name" "$name" 43 96
        cat "$out/$name.serial" | tee -a "$out/status.log"
        {
            cat "$out/memory-$opt-96.serial"
            if [[ $first == 1 ]]; then
                printf 'ਨਿਰਮਲ ੧\nਨਿਰਮਲ ੨\n'
            else
                printf 'ਨਿਰਮਲ ੨\nਨਿਰਮਲ ੧\n'
            fi
            printf '%s\n' "$expected"
        } | cmp - "$out/$name.serial"
        if [[ "$opt" == O2 ]]; then cmp "$out/process$first-O0.serial" "$out/$name.serial"; fi
        if [[ "$opt" == O2 && -n "${GITHUB_ACTIONS:-}" ]]; then
            echo "::notice title=$name::$(tail -n 3 "$out/$name.serial" | paste -sd '|' -)"
        fi
    done
}
