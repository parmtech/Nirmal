# SPDX-License-Identifier: Apache-2.0
# Sourced by smoke.sh. Build the allocator once per optimization level,
# then link the same object into both the host test and the boot images.
host_map() {
    cc -std=c11 -Wall -Wextra -Werror -O2 kernel/map.c kernel/map_test.c -o "$out/map-test"
    "$out/map-test" | tee -a "$out/status.log"
}

native_map() {
    local opt=$1 status=0
    "$native_kit/nirmal-emitter" kernel/map.nirmal --driver-strict --single-core --driver-library \
        --extern-symbol map_offer=nirmal_export_offer > "$out/map-$opt.ll" || status=$?
    [[ "$status" == 42 ]]
    "$native_kit/nirmal-native" "$out/map-$opt.ll" --emit-object --driver-library \
        > "$out/map-nirmal-$opt.o"
    # Keep the established C ABI for the remaining memory supervisor.
    objcopy --redefine-sym pub10921702=seed_memory "$out/map-nirmal-$opt.o" "$out/map-$opt.o"
    cc -std=c11 -Wall -Wextra -Werror -O2 -no-pie kernel/map_test.c "$out/map-$opt.o" \
        -o "$out/map-$opt-test"
    "$out/map-$opt-test" | tee -a "$out/status.log"
}

memory_images() {
    local opt=$1 mode image base unit
    local -a cflags=(-std=c11 -Wall -Wextra -Werror)
    local -a bare=(-ffreestanding -fno-stack-protector -fno-pie -fno-builtin
                   -fno-asynchronous-unwind-tables -mno-red-zone -mgeneral-regs-only)
    local -a defs
    kernel_payload "$opt" kernel/frames.nirmal "$out/frames-$opt.o" --single-core --entry ਮੁੱਖ \
        --export ਪੇਸ਼=offer --export ਛੱਡ=release --export ਗਿਣਤੀ=count
    kernel_payload "$opt" kernel/timer.nirmal "$out/timer-$opt.o" --single-core --export ਧੜਕਣ=tick
    nm -u "$out/timer-$opt.o" > "$out/timer-$opt.undefined"
    test ! -s "$out/timer-$opt.undefined"
    objdump -dr "$out/timer-$opt.o" > "$out/timer-$opt.disasm"
    nm -u "$out/frames-$opt.o" > "$out/frames-$opt.undefined"
    test ! -s "$out/frames-$opt.undefined"
    nm -g --defined-only "$out/frames-$opt.o" > "$out/frames-$opt.symbols"
    for unit in entry export_offer export_release export_count; do
        grep -Eq " T nirmal_$unit$" "$out/frames-$opt.symbols"
    done
    objdump -dr "$out/frames-$opt.o" > "$out/frames-$opt.disasm"
    cc "${cflags[@]}" -O2 -no-pie kernel/frames_test.c "$out/frames-$opt.o" -o "$out/frames-$opt-test"
    for mode in empty sparse full; do
        "$out/frames-$opt-test" "$mode" | tee -a "$out/status.log"
    done
    cc "${cflags[@]}" "${bare[@]}" "-$opt" -c kernel/memory.c -o "$out/memory-$opt.o"
    if [[ -n "$native_kit" ]]; then
        native_map "$opt"
    else
        cc "${cflags[@]}" "${bare[@]}" "-$opt" -c kernel/map.c -o "$out/map-$opt.o"
    fi
    for image in memory badmap; do
        base="$out/$image-$opt"
        defs=(--defsym K2_MEMORY=1)
        if [[ "$image" == badmap ]]; then defs+=(--defsym K2_BADMAP=1); fi
        as --64 "${defs[@]}" kernel/start.s -o "$base-start.o"
        ld -m elf_x86_64 -nostdlib -z noexecstack --build-id=none -T kernel/layout.ld \
            -o "$base.elf64" "$base-start.o" "$out/frames-$opt.o" "$out/map-$opt.o" "$out/memory-$opt.o" "$out/timer-$opt.o"
        boot_elf "$base"
        for unit in "$base.elf64" "$base.elf"; do
            if [[ "$unit" == "$base.elf" && -n "$native_kit" ]]; then continue; fi
            nm -u "$unit" > "$unit.undefined"
            test ! -s "$unit.undefined"
            readelf -hlsW "$unit" > "$unit.txt"
            grep -Eq 'GLOBAL.* nirmal_export_release$' "$unit.txt"
            grep -Eq 'GLOBAL.* _start$' "$unit.txt"
        done
        grep -Eq 'Machine:.*X86-64' "$base.elf64.txt"
        grep -Eq 'Class:.*ELF32' "$base.elf.txt"
        echo "$image-$opt linked, all symbols resolved" | tee -a "$out/status.log"
    done
}

memory_boots() {
    local opt=$1 mib run serial frames limit
    local pattern='^NIRMAL_MEMORY_OK frames=([1-9][0-9]{0,4}) readonly=1 unmapped=1 recycled=1 stale_rejected=1 ticks=5$'
    for mib in 32 96 192; do
        run="memory-$opt-$mib"
        serial="$out/$run.serial"
        boot_image "memory-$opt" "$run" 37 "$mib"
        cat "$serial" | tee -a "$out/status.log"
        [[ $(<"$serial") =~ $pattern ]]
        frames=${BASH_REMATCH[1]}
        printf 'NIRMAL_MEMORY_OK frames=%d readonly=1 unmapped=1 recycled=1 stale_rejected=1 ticks=5\n' "$frames" | cmp - "$serial"
        # Within 1 MiB of the ceiling on this fixed PC layout. Above 128 MiB
        # the entirety of the managed range must be usable on this fixture.
        limit=$(( (mib - 2) * 256 ))
        if (( mib > 128 )); then
            (( frames == 32256 ))
        else
            (( frames <= limit && frames > limit - 256 ))
        fi
        if [[ "$opt" == O2 ]]; then cmp "$out/memory-O0-$mib.serial" "$serial"; fi
        if [[ "$opt" == O2 && "$mib" == 96 && -n "${GITHUB_ACTIONS:-}" ]]; then
            echo "::notice title=$run::$(<"$serial")"
        fi
    done
    boot_image "badmap-$opt" "badmap-$opt" 37 64
    printf 'NIRMAL_BAD_MAP_REJECTED\n' | cmp - "$out/badmap-$opt.serial"
    echo "badmap-$opt PASS invalid header rejected with zero frames" | tee -a "$out/status.log"
}
