# SPDX-License-Identifier: Apache-2.0
# Link a distinct user executable. Only its ELF file is embedded in the
# supervisor image. The kernel loader maps its RX segment at runtime.
user_images() {
    local opt=$1 first base unit user="$out/user-$1"
    local -a flags=(-std=c11 -Wall -Wextra -Werror)
    local -a loader_objects=("$out/loader-$opt.o")
    local -a user_image=()
    kernel_payload "$opt" kernel/user.nirmal "$user.o" --export ਅੱਖਰ=user_byte
    # Byte-identical Nirmal encoder object (917 B, probes
    # at 0x300..0x390).
    "$native_kit/nirmal-native" --write-user-start > "$user-entry.o"
    "$native_kit/nirmal-link" --guest64 "$user-entry.o" "$user.o" > "$user.elf64"
    objdump -dr "$user-entry.o" "$user.o" > "$user.disasm"
    readelf -hlsW "$user.elf64" > "$user.txt"
    local status=0
    "$native_kit/nirmal-emitter" kernel/loader.nirmal \
        --driver-strict --single-core --driver-library \
        > "$out/loader-$opt.ll" || status=$?
    [[ "$status" == 42 ]]
    "$native_kit/nirmal-native" "$out/loader-$opt.ll" --emit-object --driver-library \
        > "$out/loader-nirmal-$opt.o"
    # Keep the established C ABI for the kernel supervisors.
    # pub hashes: name-hash load_user/user_range + module ਕਰਨਲਲੋਡਰ.
    nm -g --defined-only "$out/loader-nirmal-$opt.o" > "$out/loader-$opt.symbols"
    grep -Eq ' T pub32177886m19393385$' "$out/loader-$opt.symbols"
    grep -Eq ' T pub21537221m19393385$' "$out/loader-$opt.symbols"
    objcopy --keep-global-symbol=load_user --keep-global-symbol=user_range \
        --redefine-sym pub32177886m19393385=load_user \
        --redefine-sym pub21537221m19393385=user_range \
        "$out/loader-nirmal-$opt.o" "$out/loader-$opt.o"
    # loader C oracle retired: loader_test.nirmal golden
    # in the gate extra set; QEMU process/console boots
    # load the real guest ELFs.
    user_image=(--embed-user "$user.elf64")
    "$native_kit/nirmal-native" --write-kernel-start-user > "$user-start.o"
    "$native_kit/nirmal-native" --write-kernel-rings > "$out/rings-asm.o"
    local -a rings_objects=("$out/rings-$opt.o")
    # rings.c behind its twin: Nirmal driver writes the
    # GDT/IDT/TSS/frame words through physmem; the shim
    # object owns table storage + lgdt/lidt/ltr/str.
    local rings_status=0
    "$native_kit/nirmal-emitter" kernel/rings_boot.nirmal \
        kernel/rings_driver.nirmal kernel/driver_guest.nirmal \
        kernel/physmem.nirmal \
        --driver-strict --single-core --driver-library \
        --extern-symbol ਕਰਨਲਘੇਰਾਸ਼ੁਰੂ::rings_table_address=rings_table_address \
        --extern-symbol ਕਰਨਲਘੇਰਾਸ਼ੁਰੂ::rings_entry_address=rings_entry_address \
        --extern-symbol ਕਰਨਲਘੇਰਾਸ਼ੁਰੂ::rings_flags=rings_flags \
        --extern-symbol ਕਰਨਲਘੇਰਾਸ਼ੁਰੂ::rings_load_tables=rings_load_tables \
        > "$out/rings-$opt.ll" || rings_status=$?
    echo "rings emitter status $rings_status" | tee -a "$out/status.log"
    [[ "$rings_status" == 42 ]]
    "$native_kit/nirmal-native" "$out/rings-$opt.ll" \
        --emit-object --driver-library > "$out/rings-nirmal-$opt.o"
    objcopy --keep-global-symbol=rings_init \
        --keep-global-symbol=user_init \
        --redefine-sym pub1234844m5320093=rings_init \
        --redefine-sym pub26343290m5320093=user_init \
        "$out/rings-nirmal-$opt.o" "$out/rings-$opt.o"
    "$native_kit/nirmal-native" --write-rings-tables \
        > "$out/rings-tables-$opt.o"
    echo "rings driver object built" | tee -a "$out/status.log"
    rings_objects+=("$out/rings-tables-$opt.o")
    local -a driver_objects=()
    # guest.c/process.c behind the driver_guest twin:
    # physmem page tables, CPU surface CR3/MSR/ports,
    # embed-user shim for the user ELF bounds.
    build_driver guest "$opt" \
        "kernel/guest_boot.nirmal kernel/driver_guest.nirmal kernel/physmem.nirmal kernel/cpu_surface.nirmal kernel/driver_boot.nirmal" \
        "$cpu_bindings ਕਰਨਲਮਹਿਮਾਨਸ਼ੁਰੂ::rings_init=rings_init ਕਰਨਲਮਹਿਮਾਨਸ਼ੁਰੂ::user_init=user_init ਕਰਨਲਮਹਿਮਾਨਸ਼ੁਰੂ::user_enter=user_enter ਕਰਨਲਮਹਿਮਾਨਸ਼ੁਰੂ::load_user=load_user ਕਰਨਲਮਹਿਮਾਨਸ਼ੁਰੂ::user_range=user_range ਕਰਨਲਮਹਿਮਾਨਸ਼ੁਰੂ::frames_take=frames_take ਕਰਨਲਮਹਿਮਾਨਸ਼ੁਰੂ::frames_release=nirmal_export_release" \
        "pub17075357m28539190=guest_failure pub29394323m28539190=guest_prepare pub11831578m28539190=guest_destroy pub13531172m28539190=guest_start pub31786064m28539190=guest_activate pub4690787m28539190=guest_leave pub2443795m28539190=guest_trap pub13579845m28539190=guest_buffer pub9910115m28539190=guest_print" \
        "frames_take=nirmal_entry"
    "$native_kit/nirmal-native" --write-embed-user \
        > "$out/embed-user-$opt.o"
    driver_objects=("$out/cpu-surface-$opt.o" "$out/embed-user-$opt.o")
    for first in 1 2; do
        base="$out/process$first-$opt"
        local probe_pub=pub28518319m16119310
        if [[ $first == 2 ]]; then probe_pub=pub28518320m16119310; fi
        build_driver "process$first" "$opt" \
            "kernel/process_boot.nirmal kernel/driver_guest.nirmal kernel/physmem.nirmal kernel/cpu_surface.nirmal kernel/driver_boot.nirmal" \
            "$cpu_bindings ਕਰਨਲਪ੍ਰਕਿਰਿਆਸ਼ੁਰੂ::guest_start=guest_start ਕਰਨਲਪ੍ਰਕਿਰਿਆਸ਼ੁਰੂ::guest_prepare=guest_prepare ਕਰਨਲਪ੍ਰਕਿਰਿਆਸ਼ੁਰੂ::guest_destroy=guest_destroy ਕਰਨਲਪ੍ਰਕਿਰਿਆਸ਼ੁਰੂ::guest_activate=guest_activate ਕਰਨਲਪ੍ਰਕਿਰਿਆਸ਼ੁਰੂ::guest_leave=guest_leave ਕਰਨਲਪ੍ਰਕਿਰਿਆਸ਼ੁਰੂ::guest_trap=guest_trap ਕਰਨਲਪ੍ਰਕਿਰਿਆਸ਼ੁਰੂ::guest_print=guest_print ਕਰਨਲਪ੍ਰਕਿਰਿਆਸ਼ੁਰੂ::guest_failure=guest_failure ਕਰਨਲਪ੍ਰਕਿਰਿਆਸ਼ੁਰੂ::embed_user_start=embed_user_start ਕਰਨਲਪ੍ਰਕਿਰਿਆਸ਼ੁਰੂ::embed_user_end=embed_user_end ਕਰਨਲਪ੍ਰਕਿਰਿਆਸ਼ੁਰੂ::frames_count=nirmal_export_count" \
            "$probe_pub=process_probe" \
            ""
        link_kernel "$base" "$user-start.o" "${user_image[@]}" "$out/rings-asm.o" \
            "${rings_objects[@]}" "$out/guest-$opt.o" "$base.o" "${loader_objects[@]}" "$out/frames-$opt.o" \
            "$out/map-$opt.o" "${memory_objects[@]}" "$out/timer-$opt.o" "${driver_objects[@]}"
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
