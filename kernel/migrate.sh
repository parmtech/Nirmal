# SPDX-License-Identifier: Apache-2.0
# Use the same K2 boot objects and K3 register switch as the earlier probes.
migration_images() {
    local opt=$1 cpu base unit
    local -a flags=(-std=c11 -Wall -Wextra -Werror)
    local -a objects=()
    for cpu in 0 1; do
        base="$out/queue$cpu-$opt"
        kernel_payload "$opt" kernel/queues.nirmal "$base.o" --single-core \
            --export "ਕਰਨਲਕਤਾਰ::ਪਾਓ=push$cpu" --export "ਕਰਨਲਕਤਾਰ::ਕੱਢੋ=pop$cpu" \
            --export "ਕਰਨਲਕਤਾਰ::ਗਿਣੋ=count$cpu" --export "ਕਰਨਲਕਤਾਰ::ਵੰਡੋ=share$cpu"
        if [[ -n "$native_kit" ]]; then
            # Two queue instances link together: keep only
            # the per-CPU export aliases global, localize
            # the shared public module symbols.
            objcopy --localize-symbol pub20396424m31853228 \
                --localize-symbol pub32634763m31853228 \
                --localize-symbol pub7188661m31853228 \
                --localize-symbol pub20508055m31853228 "$base.o"
        fi
        nm -u "$base.o" > "$base.undefined"
        test ! -s "$base.undefined"
        objdump -dr "$base.o" > "$base.disasm"
        objects+=("$base.o")
    done
    cc "${flags[@]}" -O2 -no-pie kernel/queues_test.c "${objects[@]}" -o "$out/queues-$opt-test"
    "$out/queues-$opt-test" | tee -a "$out/status.log"
    for cpu in 0 1; do
        base="$out/migrate$cpu-$opt"
        cc "${flags[@]}" "${kernel_c_flags[@]}" "-DFIRST_CPU=$cpu" "-$opt" -c kernel/migrate.c -o "$base.o"
        link_kernel "$base" "$out/smp-$opt-start.o" "$out/smp-$opt-trampoline.o" \
            "$out/switch.o" "$base.o" "${objects[@]}" "$out/ap-$opt.o" \
            "$out/frames-$opt.o" "$out/map-$opt.o" "${memory_objects[@]}" "$out/timer-$opt.o"
        if [[ -z "$native_kit" ]]; then
            for unit in "$base.elf64" "$base.elf"; do
                nm -u "$unit" > "$unit.undefined"
                test ! -s "$unit.undefined"
                readelf -hlsW "$unit" > "$unit.txt"
                grep -Eq 'GLOBAL.* nirmal_export_share0$' "$unit.txt"
                grep -Eq 'GLOBAL.* nirmal_export_share1$' "$unit.txt"
                grep -Eq 'GLOBAL.* k3_dispatch$' "$unit.txt"
            done
        fi
        echo "migrate$cpu-$opt linked, all symbols resolved" | tee -a "$out/status.log"
    done
}

migration_boots() {
    local opt=$1 cpu name run attempt expected ticks trace
    for cpu in 0 1; do
        name="migrate$cpu-$opt"
        if [[ $cpu == 0 ]]; then
            ticks=11,10
            trace=01100
        else
            ticks=10,11
            trace=10011
        fi
        expected="NIRMAL_MIGRATE_OK first=$cpu ticks=$ticks task1=$trace moves=4 exits=6 reclaimed=24"
        for attempt in 1 2; do
            run="$name-$attempt"
            boot_image "$name" "$run" 41 96 2
            cat "$out/$run.serial" | tee -a "$out/status.log"
            { cat "$out/memory-$opt-96.serial"; printf '%s\n' "$expected"; } | cmp - "$out/$run.serial"
            if [[ "$opt" != O0 || "$attempt" != 1 ]]; then
                cmp "$out/migrate$cpu-O0-1.serial" "$out/$run.serial"
            fi
        done
        if [[ "$opt" == O2 && -n "${GITHUB_ACTIONS:-}" ]]; then
            echo "::notice title=$name::$expected"
        fi
    done
}
