# SPDX-License-Identifier: Apache-2.0
# Build three ring-3 programs, then embed their ELF files in the K5 images.
console_images() {
    local opt=$1 unit base mode volume image
    local -a ccflags=(-std=c11 -Wall -Wextra -Werror)
    local -a disk=() app_io=("$out/app-io.o")
    local -a loader_objects=("$out/loader-$opt.o")
    local -a apps=()
    kernel_payload "$opt" kernel/calc.nirmal "$out/sum-$opt.o" --entry ਮੁੱਖ
    kernel_payload "$opt" kernel/greet.nirmal "$out/greeting-$opt.o" --entry ਮੁੱਖ
    local status=0
    "$native_kit/nirmal-emitter" compiler/native/utf8-memory.nirmal kernel/app_io.nirmal \
        --driver-strict --single-core --driver-library \
        --extern-symbol ਕਰਨਲਸ਼ੈੱਲਚਾਲਕ::console_request=console_request --extern-symbol console_address=console_address \
        --extern-symbol ਕਰਨਲਸ਼ੈੱਲਚਾਲਕ::console_lines=console_lines --extern-symbol console_input_error=console_input_error \
        > "$out/app-io.ll" || status=$?
    [[ "$status" == 42 ]]
    "$native_kit/nirmal-native" "$out/app-io.ll" --emit-object --emitter-runtime > "$out/app-io.o"
    "$native_kit/nirmal-native" --write-guest-console > "$out/app-io-shim.o"
    "$native_kit/nirmal-native" --write-guest-start > "$out/calc-entry.o"
    app_io+=("$out/app-io-shim.o")
    local probe_results=""
    printf 'ਮੋਡੀਊਲ ਪਰਖਚਾਲਕ;\nਜਨਤਕ ਕੰਮ shell_main() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 0; }\n' > "$out/probe1.nirmal"
    printf 'ਮੋਡੀਊਲ ਪਰਖਚਾਲਕ;\nਬਾਹਰੀ ਕੰਮ console_lines() -> *ਬਦਲ ਕੁਦਰਤੀ੮;\nਜਨਤਕ ਕੰਮ shell_main() -> ਪੂਰਨ੩੨ { ਰੱਖ p = console_lines(); ਵਾਪਸ 0; }\n' > "$out/probe2.nirmal"
    printf 'ਮੋਡੀਊਲ ਪਰਖਚਾਲਕ;\nਕੰਮ ਰੱਖਬਾਈਟ(base: *ਬਦਲ ਕੁਦਰਤੀ੮, off: ਪੂਰਨ੩੨, b: ਕੁਦਰਤੀ੮) { ਅਸੁਰੱਖਿਅਤ { ਰੱਖ q = base + off; *q = b; } }\nਜਨਤਕ ਕੰਮ shell_main() -> ਪੂਰਨ੩੨ { ਵਾਪਸ 0; }\n' > "$out/probe3.nirmal"
    for probe in 1 2 3; do
        probe_status=0
        "$native_kit/nirmal-emitter" "$out/probe$probe.nirmal" --driver-strict --single-core --driver-library --extern-symbol ਪਰਖਚਾਲਕ::console_lines=console_lines > "$out/probe.ll" 2>/dev/null || probe_status=$?
        probe_native=0
        "$native_kit/nirmal-native" "$out/probe.ll" --emit-object --emitter-runtime > "$out/probe.o" 2>/dev/null || probe_native=$?
        probe_results="$probe_results $probe:$probe_status/$probe_native"
    done
    local shell_status=0
    "$native_kit/nirmal-emitter" kernel/shell_core.nirmal \
        kernel/shell.nirmal \
        --driver-strict --single-core --driver-library \
        > "$out/shell-core.ll" 2>>"$out/status.log" || shell_status=$?
    echo "shell core emitter status $shell_status" | tee -a "$out/status.log"
    [[ "$shell_status" == 42 ]]
    "$native_kit/nirmal-native" "$out/shell-core.ll" \
        --emit-object > "$out/shell-core.o"
    echo "shell core native ok" | tee -a "$out/status.log"
    shell_status=0
    "$native_kit/nirmal-emitter" kernel/shell_adapter.nirmal \
        kernel/shell_core_extern.nirmal \
        --driver-strict --single-core --driver-library \
        --extern-symbol ਕਰਨਲਸ਼ੈੱਲਚਾਲਕ::console_request=console_request \
        --extern-symbol ਕਰਨਲਸ਼ੈੱਲਚਾਲਕ::console_lines=console_lines \
        --extern-symbol ਕਰਨਲਸ਼ੈੱਲਬਾਹਰ::ਸਾਫ਼=pub8553359m563257 \
        --extern-symbol ਕਰਨਲਸ਼ੈੱਲਬਾਹਰ::ਲਾਈਨਰੱਖੋ=pub6730522m563257 \
        --extern-symbol ਕਰਨਲਸ਼ੈੱਲਬਾਹਰ::ਲਾਈਨਲੰਬਾਈਰੱਖੋ=pub28578436m563257 \
        --extern-symbol ਕਰਨਲਸ਼ੈੱਲਬਾਹਰ::ਆਉਟਲੰਬਾਈ=pub29597770m563257 \
        --extern-symbol ਕਰਨਲਸ਼ੈੱਲਬਾਹਰ::ਆਉਟਬਾਈਟ=pub29763387m563257 \
        --extern-symbol ਕਰਨਲਸ਼ੈੱਲਬਾਹਰ::ਆਉਟਸਾਫ਼=pub24036200m563257 \
        --extern-symbol ਕਰਨਲਸ਼ੈੱਲਬਾਹਰ::ਨਤੀਜਾ=pub1016128m563257 \
        --extern-symbol ਕਰਨਲਸ਼ੈੱਲਬਾਹਰ::ਮੰਗਓਪ=pub26314469m563257 \
        --extern-symbol ਕਰਨਲਸ਼ੈੱਲਬਾਹਰ::ਮੰਗਰਾਹਲੰਬਾਈ=pub25157488m563257 \
        --extern-symbol ਕਰਨਲਸ਼ੈੱਲਬਾਹਰ::ਮੰਗਲਿਖਤਲੰਬਾਈ=pub24090103m563257 \
        --extern-symbol ਕਰਨਲਸ਼ੈੱਲਬਾਹਰ::ਮੰਗਕ੍ਰਮ=pub21470502m563257 \
        --extern-symbol ਕਰਨਲਸ਼ੈੱਲਬਾਹਰ::ਮੰਗਰਾਹਬਾਈਟ=pub9243459m563257 \
        --extern-symbol ਕਰਨਲਸ਼ੈੱਲਬਾਹਰ::ਮੰਗਲਿਖਤਬਾਈਟ=pub5146080m563257 \
        --extern-symbol ਕਰਨਲਸ਼ੈੱਲਬਾਹਰ::ਜਵਾਬਰੱਖੋ=pub19648273m563257 \
        --extern-symbol ਕਰਨਲਸ਼ੈੱਲਬਾਹਰ::ਬੈਨਰ=pub20684576m563257 \
        --extern-symbol ਕਰਨਲਸ਼ੈੱਲਬਾਹਰ::ਪ੍ਰਾਂਪਟ=pub18173490m563257 \
        --extern-symbol ਕਰਨਲਸ਼ੈੱਲਬਾਹਰ::ਅਲਵਿਦਾ=pub2444269m563257 \
        --extern-symbol ਕਰਨਲਸ਼ੈੱਲਬਾਹਰ::ਗਲਤੀਸੁਨੇਹਾ=pub9241642m563257 \
        --extern-symbol ਕਰਨਲਸ਼ੈੱਲਬਾਹਰ::ਲਾਈਨਗਲਤੀ=pub30184733m563257 \
        --extern-symbol ਕਰਨਲਸ਼ੈੱਲਬਾਹਰ::ਚਲਾਓ=pub22629501m563257 \
        --extern-symbol ਕਰਨਲਸ਼ੈੱਲਬਾਹਰ::ਨਤੀਜਾਦਿਓ=pub7681524m563257 \
        > "$out/adapter.ll" 2>>"$out/status.log" || shell_status=$?
    echo "shell adapter emitter status $shell_status" | tee -a "$out/status.log"
    [[ "$shell_status" == 42 ]]
    local native_status=0
    "$native_kit/nirmal-native" "$out/adapter.ll" \
        --emit-object --emitter-runtime > "$out/adapter-nirmal.o" 2>>"$out/status.log" || native_status=$?
    echo "shell adapter native status $native_status probes$probe_results" | tee -a "$out/status.log"
    [[ "$native_status" == 0 ]]
    nm -g --defined-only "$out/adapter-nirmal.o" > "$out/adapter.symbols"
    cat "$out/adapter.symbols" | tee -a "$out/status.log"
    grep -Eq ' T pub10670792m32792579$' "$out/adapter.symbols"
    objcopy --keep-global-symbol=shell_main \
        --redefine-sym pub10670792m32792579=shell_main \
        "$out/adapter-nirmal.o" "$out/adapter.o"
    "$native_kit/nirmal-native" --write-shell-start > "$out/shell-entry.o"
    echo "shell adapter linked symbols ok" | tee -a "$out/status.log"
    "$native_kit/nirmal-link" --guest64 "$out/shell-entry.o" "$out/adapter.o" "$out/shell-core.o" "${app_io[@]}" > "$out/shell-$opt.elf64"
    echo "shell guest linked" | tee -a "$out/status.log"
    "$native_kit/nirmal-link" --guest64 "$out/calc-entry.o" "$out/sum-$opt.o" > "$out/calc-$opt.elf64"
    "$native_kit/nirmal-link" --guest64 "$out/calc-entry.o" "$out/greeting-$opt.o" "${app_io[@]}" > "$out/greet-$opt.elf64"
    objdump -dr "$out/shell-entry.o" "$out/adapter.o" > "$out/shell-$opt.disasm"
    objdump -dr "$out/calc-entry.o" "$out/sum-$opt.o" > "$out/calc-$opt.disasm"
    objdump -dr "$out/calc-entry.o" "$out/greeting-$opt.o" "${app_io[@]}" > "$out/greet-$opt.disasm"
    for unit in shell calc greet; do
        base="$out/$unit-$opt"
        readelf -hlsW "$base.elf64" > "$base.txt"
    done
    # loader C oracle retired: loader_test.nirmal golden;
    # QEMU console boots load these real guest ELFs.
    apps=(--embed-shell "$out/shell-$opt.elf64" --embed-calc "$out/calc-$opt.elf64"
          --embed-greet "$out/greet-$opt.elf64")
    # files.c behind the files_store twin (hosted
    # files/shell oracles link this same object);
    # volume.c behind the driver_volume twin, IDE PIO
    # through the CPU surface. Host volume_test.c
    # keeps the C oracle with scripted I/O.
    build_driver files "$opt" \
        "kernel/files_boot.nirmal kernel/files_store.nirmal kernel/physmem.nirmal" \
        "" \
        "pub12418153m10592965=files_apply pub2007029m10592965=files_save pub1770022m10592965=files_load pub31354688m10592965=files_apply_stage" \
        ""
    build_driver volume "$opt" \
        "kernel/volume_boot.nirmal kernel/driver_volume.nirmal kernel/physmem.nirmal kernel/cpu_surface.nirmal kernel/driver_boot.nirmal" \
        "$cpu_bindings ਕਰਨਲਡਿਸਕਸ਼ੁਰੂ::files_save=files_save ਕਰਨਲਡਿਸਕਸ਼ੁਰੂ::files_load=files_load" \
        "pub23004599m11367937=volume_error_value pub9873503m11367937=volume_command_value pub20920352m11367937=volume_sector_value pub9058469m11367937=volume_status_value pub22263599m11367937=volume_mount pub13055015m11367937=volume_commit" \
        ""
    "$native_kit/nirmal-native" --write-embed-apps \
        > "$out/embed-apps-$opt.o"
    # files C oracle retired: files_store_test.nirmal and
    # files_cases_test.nirmal goldens in the gate extra set.
    # shell C adapter/oracles retired: shell_test.nirmal
    # golden (transcript + confirmation) in gate extra set;
    # QEMU console boots run the guest shell.
    # volume_poll C oracle retired: exact Nirmal golden in gate extra set.
    cc "${ccflags[@]}" "-$opt" -DVOLUME_TEST kernel/volume.c kernel/volume_test.c -o "$out/volume-$opt-test"
    volume=$(mktemp -d)
    python3 kernel/volume_init.py "$volume/test.img"
    "$out/volume-$opt-test" "$volume/test.img" | tee -a "$out/status.log"
    rm "$volume/test.img"
    rmdir "$volume"
    "$native_kit/nirmal-native" --write-kernel-start-console > "$out/console-start.o"
    for mode in ram disk; do
        base="$out/console-$mode-$opt"
        local -a driver_objects=()
        # console.c behind driver_system/acpi/mmio
        # twins; volume object links in both modes,
        # the probe wrapper selects RAM vs disk.
        local probe_pub=pub23225245m9056881
        if [[ $mode == disk ]]; then probe_pub=pub6936707m9056881; fi
        build_driver "console-$mode" "$opt" \
            "kernel/console_boot.nirmal kernel/driver_system.nirmal kernel/acpi.nirmal kernel/mmio.nirmal kernel/physmem.nirmal kernel/cpu_surface.nirmal kernel/driver_boot.nirmal" \
            "$cpu_bindings ਕਰਨਲਕੰਸੋਲਸ਼ੁਰੂ::guest_start=guest_start ਕਰਨਲਕੰਸੋਲਸ਼ੁਰੂ::guest_prepare=guest_prepare ਕਰਨਲਕੰਸੋਲਸ਼ੁਰੂ::guest_destroy=guest_destroy ਕਰਨਲਕੰਸੋਲਸ਼ੁਰੂ::guest_activate=guest_activate ਕਰਨਲਕੰਸੋਲਸ਼ੁਰੂ::guest_leave=guest_leave ਕਰਨਲਕੰਸੋਲਸ਼ੁਰੂ::guest_trap=guest_trap ਕਰਨਲਕੰਸੋਲਸ਼ੁਰੂ::guest_print=guest_print ਕਰਨਲਕੰਸੋਲਸ਼ੁਰੂ::guest_buffer=guest_buffer ਕਰਨਲਕੰਸੋਲਸ਼ੁਰੂ::guest_failure=guest_failure ਕਰਨਲਕੰਸੋਲਸ਼ੁਰੂ::files_apply_stage=files_apply_stage ਕਰਨਲਕੰਸੋਲਸ਼ੁਰੂ::volume_mount=volume_mount ਕਰਨਲਕੰਸੋਲਸ਼ੁਰੂ::volume_commit=volume_commit ਕਰਨਲਕੰਸੋਲਸ਼ੁਰੂ::volume_error_value=volume_error_value ਕਰਨਲਕੰਸੋਲਸ਼ੁਰੂ::volume_command_value=volume_command_value ਕਰਨਲਕੰਸੋਲਸ਼ੁਰੂ::volume_sector_value=volume_sector_value ਕਰਨਲਕੰਸੋਲਸ਼ੁਰੂ::volume_status_value=volume_status_value ਕਰਨਲਕੰਸੋਲਸ਼ੁਰੂ::embed_shell_start=embed_shell_start ਕਰਨਲਕੰਸੋਲਸ਼ੁਰੂ::embed_shell_end=embed_shell_end ਕਰਨਲਕੰਸੋਲਸ਼ੁਰੂ::embed_calc_start=embed_calc_start ਕਰਨਲਕੰਸੋਲਸ਼ੁਰੂ::embed_calc_end=embed_calc_end ਕਰਨਲਕੰਸੋਲਸ਼ੁਰੂ::embed_greet_start=embed_greet_start ਕਰਨਲਕੰਸੋਲਸ਼ੁਰੂ::embed_greet_end=embed_greet_end ਕਰਨਲਕੰਸੋਲਸ਼ੁਰੂ::frames_count=nirmal_export_count" \
            "$probe_pub=console_probe" \
            ""
        disk=("$out/volume-$opt.o")
        driver_objects=("$out/cpu-surface-$opt.o" "$out/embed-apps-$opt.o")
        local -a rings_objects=("$out/rings-$opt.o")
        rings_objects+=("$out/rings-tables-$opt.o")
        link_kernel "$base" "$out/console-start.o" \
            "${apps[@]}" "$out/rings-asm.o" "${rings_objects[@]}" "$out/guest-$opt.o" \
            "$base.o" "$out/files-$opt.o" "${disk[@]}" "${loader_objects[@]}" \
            "$out/frames-$opt.o" "$out/map-$opt.o" "${memory_objects[@]}" "$out/timer-$opt.o" \
            "${driver_objects[@]}"
        echo "console-$mode-$opt linked, all symbols resolved" | tee -a "$out/status.log"
    done
}
