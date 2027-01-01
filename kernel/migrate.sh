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
    local -a driver_objects=()
    if [[ -n "$native_kit" ]]; then
        driver_objects=("$out/cpu-surface-$opt.o" "$out/task-surface-$opt.o"
                        "$out/ap-symbols-$opt.o")
    fi
    for cpu in 0 1; do
        base="$out/migrate$cpu-$opt"
        if [[ -n "$native_kit" ]]; then
            # migrate.c behind the driver_system twin;
            # probe wrapper selects FIRST_CPU.
            local probe_pub=pub22245381m8107933
            if [[ $cpu == 1 ]]; then probe_pub=pub22245382m8107933; fi
            build_driver "migrate$cpu" "$opt" \
                "kernel/migrate_boot.nirmal kernel/driver_system.nirmal kernel/physmem.nirmal kernel/cpu_surface.nirmal kernel/driver_boot.nirmal" \
                "$cpu_bindings ਕਰਨਲਬਦਲੀਸ਼ੁਰੂ::launch_ap=launch_ap ਕਰਨਲਬਦਲੀਸ਼ੁਰੂ::lapic_cpu=lapic_cpu ਕਰਨਲਬਦਲੀਸ਼ੁਰੂ::lapic_init=lapic_init ਕਰਨਲਬਦਲੀਸ਼ੁਰੂ::lapic_arm=lapic_arm ਕਰਨਲਬਦਲੀਸ਼ੁਰੂ::lapic_ack=lapic_ack ਕਰਨਲਬਦਲੀਸ਼ੁਰੂ::lapic_stop=lapic_stop ਕਰਨਲਬਦਲੀਸ਼ੁਰੂ::frames_take=frames_take ਕਰਨਲਬਦਲੀਸ਼ੁਰੂ::frames_count=nirmal_export_count ਕਰਨਲਬਦਲੀਸ਼ੁਰੂ::frames_release=nirmal_export_release ਕਰਨਲਬਦਲੀਸ਼ੁਰੂ::k3_busy=k3_busy ਕਰਨਲਬਦਲੀਸ਼ੁਰੂ::cpu_worker_address=cpu_worker_address ਕਰਨਲਬਦਲੀਸ਼ੁਰੂ::cpu_k3_irq_address=cpu_k3_irq_address ਕਰਨਲਬਦਲੀਸ਼ੁਰੂ::cpu_k3_request_address=cpu_k3_request_address ਕਰਨਲਬਦਲੀਸ਼ੁਰੂ::cpu_k3_spurious_address=cpu_k3_spurious_address ਕਰਨਲਬਦਲੀਸ਼ੁਰੂ::cpu_k3_loop_start_address=cpu_k3_loop_start_address ਕਰਨਲਬਦਲੀਸ਼ੁਰੂ::cpu_k3_loop_end_address=cpu_k3_loop_end_address ਕਰਨਲਬਦਲੀਸ਼ੁਰੂ::queue_push0=nirmal_export_push0 ਕਰਨਲਬਦਲੀਸ਼ੁਰੂ::queue_pop0=nirmal_export_pop0 ਕਰਨਲਬਦਲੀਸ਼ੁਰੂ::queue_count0=nirmal_export_count0 ਕਰਨਲਬਦਲੀਸ਼ੁਰੂ::queue_share0=nirmal_export_share0 ਕਰਨਲਬਦਲੀਸ਼ੁਰੂ::queue_push1=nirmal_export_push1 ਕਰਨਲਬਦਲੀਸ਼ੁਰੂ::queue_pop1=nirmal_export_pop1 ਕਰਨਲਬਦਲੀਸ਼ੁਰੂ::queue_count1=nirmal_export_count1 ਕਰਨਲਬਦਲੀਸ਼ੁਰੂ::queue_share1=nirmal_export_share1" \
                "pub24838257m8107933=cpu_worker pub32872889m8107933=k3_dispatch pub26603889m8107933=ap_worker $probe_pub=smp_probe" \
                "frames_take=nirmal_entry"
        else
            cc "${flags[@]}" "${kernel_c_flags[@]}" "-DFIRST_CPU=$cpu" "-$opt" -c kernel/migrate.c -o "$base.o"
        fi
        link_kernel "$base" "$out/smp-$opt-start.o" "$out/smp-$opt-trampoline.o" \
            "$out/switch.o" "$base.o" "${objects[@]}" "$out/ap-$opt.o" \
            "$out/frames-$opt.o" "$out/map-$opt.o" "${memory_objects[@]}" "$out/timer-$opt.o" \
            "${driver_objects[@]}"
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
