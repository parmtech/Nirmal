# SPDX-License-Identifier: Apache-2.0
# Sourced by smoke.sh after K2 memory images provide the allocator objects.
scheduler_images() {
    local opt=$1 variant base unit
    local -a flags=(-std=c11 -Wall -Wextra -Werror)
    local -a mode=()
    kernel_payload "$opt" kernel/scheduler.nirmal "$out/scheduler-$opt.o" --single-core \
        --export ਕਰਨਲਸਮਾਂਸਾਰਣੀ::ਜੋੜ=add --export ਕਰਨਲਸਮਾਂਸਾਰਣੀ::ਕਦਮ=step --export ਕਰਨਲਸਮਾਂਸਾਰਣੀ::ਧੜਕਣ=sched_tick --export ਕਰਨਲਸਮਾਂਸਾਰਣੀ::ਜਗਾਓ=wake \
        --export ਕਰਨਲਸਮਾਂਸਾਰਣੀ::ਹਾਲਤ=state --export ਕਰਨਲਸਮਾਂਸਾਰਣੀ::ਗਿਣਤੀ=ticks --export ਕਰਨਲਸਮਾਂਸਾਰਣੀ::ਘੜੀ=clock \
        --export ਕਰਨਲਸਮਾਂਸਾਰਣੀ::ਮੌਜੂਦਾ=current --export ਕਰਨਲਸਮਾਂਸਾਰਣੀ::ਅੰਦਾਜ਼ਾ=predict --export ਕਰਨਲਸਮਾਂਸਾਰਣੀ::ਸਿੱਖ=learn --export ਕਰਨਲਸਮਾਂਸਾਰਣੀ::ਹੱਦ_ਲਾਓ=quota_set --export ਕਰਨਲਸਮਾਂਸਾਰਣੀ::ਹੱਦ_ਪਾਰ=quota_over
    nm -u "$out/scheduler-$opt.o" > "$out/scheduler-$opt.undefined"
    test ! -s "$out/scheduler-$opt.undefined"
    objdump -dr "$out/scheduler-$opt.o" > "$out/scheduler-$opt.disasm"
    cc "${flags[@]}" -O2 -no-pie kernel/scheduler_test.c "$out/scheduler-$opt.o" -o "$out/scheduler-$opt-test"
    "$out/scheduler-$opt-test" | tee -a "$out/status.log"
    if [[ "$opt" == O2 ]]; then
        # Use the same Clang major version as the LLVM driver in CI.
        local bench_cc="${BENCH_CC:-cc}"
        "$bench_cc" --version > "$out/bench-compiler.txt"
        "$bench_cc" "${flags[@]}" -O2 -no-pie kernel/bench.c "$out/scheduler-O2.o" -o "$out/bench"
        "$out/bench" > "$out/scheduler.csv" 2> "$out/scheduler-timing.txt" || {
            cat "$out/scheduler-timing.txt" >&2
            return 1
        }
        cat "$out/scheduler-timing.txt"
        test "$(wc -l < "$out/scheduler.csv")" -eq 19
    fi
    as --64 --defsym K2_MEMORY=1 --defsym K3_SCHED=1 kernel/start.s -o "$out/tasks-start.o"
    if [[ -n "$native_kit" ]]; then
        "$native_kit/nirmal-native" --write-kernel-switch > "$out/switch.o"
    else
        as --64 kernel/switch.s -o "$out/switch.o"
    fi
    local -a driver_objects=()
    if [[ -n "$native_kit" ]]; then
        "$native_kit/nirmal-native" --write-task-surface \
            > "$out/task-surface-$opt.o"
        driver_objects=("$out/cpu-surface-$opt.o" "$out/task-surface-$opt.o")
    fi
    for variant in rr weighted; do
        base="$out/$variant-$opt"
        if [[ -n "$native_kit" ]]; then
            # tasks.c behind the driver_system twin;
            # probe wrapper selects rr vs weighted.
            local probe_pub=pub6939915m14424298
            if [[ "$variant" == weighted ]]; then probe_pub=pub892519m14424298; fi
            build_driver "$variant" "$opt" \
                "kernel/tasks_boot.nirmal kernel/driver_system.nirmal kernel/physmem.nirmal kernel/cpu_surface.nirmal kernel/driver_boot.nirmal" \
                "$cpu_bindings ਕਰਨਲਕੰਮਸ਼ੁਰੂ::sched_add=nirmal_export_add ਕਰਨਲਕੰਮਸ਼ੁਰੂ::sched_step=nirmal_export_step ਕਰਨਲਕੰਮਸ਼ੁਰੂ::sched_clock=nirmal_export_clock ਕਰਨਲਕੰਮਸ਼ੁਰੂ::sched_state=nirmal_export_state ਕਰਨਲਕੰਮਸ਼ੁਰੂ::sched_current=nirmal_export_current ਕਰਨਲਕੰਮਸ਼ੁਰੂ::sched_ticks=nirmal_export_ticks ਕਰਨਲਕੰਮਸ਼ੁਰੂ::sched_wake=nirmal_export_wake ਕਰਨਲਕੰਮਸ਼ੁਰੂ::frames_take=frames_take ਕਰਨਲਕੰਮਸ਼ੁਰੂ::frames_count=nirmal_export_count ਕਰਨਲਕੰਮਸ਼ੁਰੂ::frames_release=nirmal_export_release ਕਰਨਲਕੰਮਸ਼ੁਰੂ::k3_busy=k3_busy ਕਰਨਲਕੰਮਸ਼ੁਰੂ::cpu_worker_address=cpu_worker_address ਕਰਨਲਕੰਮਸ਼ੁਰੂ::cpu_k3_irq_address=cpu_k3_irq_address ਕਰਨਲਕੰਮਸ਼ੁਰੂ::cpu_k3_request_address=cpu_k3_request_address ਕਰਨਲਕੰਮਸ਼ੁਰੂ::cpu_k3_loop_start_address=cpu_k3_loop_start_address ਕਰਨਲਕੰਮਸ਼ੁਰੂ::cpu_k3_loop_end_address=cpu_k3_loop_end_address" \
                "pub32872889m14424298=k3_dispatch pub24838257m14424298=cpu_worker $probe_pub=tasks_probe" \
                "frames_take=nirmal_entry"
        else
            if [[ "$variant" == weighted ]]; then mode=(-DWEIGHTED); fi
            cc "${flags[@]}" "${kernel_c_flags[@]}" "${mode[@]}" "-$opt" -c kernel/tasks.c -o "$base.o"
        fi
        link_kernel "$base" "$out/tasks-start.o" "$out/switch.o" "$base.o" \
            "$out/scheduler-$opt.o" "$out/frames-$opt.o" "$out/map-$opt.o" \
            "${memory_objects[@]}" "$out/timer-$opt.o" "${driver_objects[@]}"
        if [[ -z "$native_kit" ]]; then
            for unit in "$base.elf64" "$base.elf"; do
                nm -u "$unit" > "$unit.undefined"
                test ! -s "$unit.undefined"
                readelf -hlsW "$unit" > "$unit.txt"
                grep -Eq 'GLOBAL.* nirmal_export_step$' "$unit.txt"
                grep -Eq 'GLOBAL.* k3_dispatch$' "$unit.txt"
            done
        fi
        echo "$variant-$opt linked, all symbols resolved" | tee -a "$out/status.log"
    done
}

scheduler_boots() {
    local opt=$1 variant run expected serial
    for variant in rr weighted; do
        run="$variant-$opt"
        serial="$out/$run.serial"
        boot_image "$run" "$run" 39 96
        if [[ "$variant" == rr ]]; then
            expected="NIRMAL_SCHED_OK ticks=20 shares=6,6,6 idle=2 switches=28 resumed=3 reclaimed=12"
        else
            expected="NIRMAL_SCHED_OK ticks=38 shares=6,12,18 idle=2 switches=28 resumed=3 reclaimed=12"
        fi
        cat "$serial" | tee -a "$out/status.log"
        # K3 must first pass the same memory and IRQ probes as standalone K2.
        { cat "$out/memory-$opt-96.serial"; printf '%s\n' "$expected"; } | cmp - "$serial"
        if [[ "$opt" == O2 ]]; then cmp "$out/$variant-O0.serial" "$serial"; fi
        if [[ "$opt" == O2 && -n "${GITHUB_ACTIONS:-}" ]]; then
            echo "::notice title=$run::$expected"
        fi
    done
}

smp_image() {
    local opt=$1 unit base="$out/smp-$1"
    local -a flags=(-std=c11 -Wall -Wextra -Werror "${kernel_c_flags[@]}")
    cc -std=c11 -Wall -Wextra -Werror -O2 -no-pie kernel/mmio_test.c -o "$out/mmio-$opt-test"
    cc -std=c11 -Wall -Wextra -Werror -O2 -no-pie kernel/acpi_test.c -o "$out/acpi-$opt-test"
    "$out/acpi-$opt-test" | tee -a "$out/status.log"
    "$out/mmio-$opt-test" | tee -a "$out/status.log"
    cc -std=c11 -Wall -Wextra -Werror -O2 -no-pie kernel/spinlock_test.c -lpthread -o "$out/spinlock-$opt-test"
    "$out/spinlock-$opt-test" | tee -a "$out/status.log"
    cc -std=c11 -Wall -Wextra -Werror -O2 -no-pie kernel/ring_test.c -o "$out/ring-$opt-test"
    "$out/ring-$opt-test" | tee -a "$out/status.log"
    cc -std=c11 -Wall -Wextra -Werror -O2 -no-pie kernel/handle_test.c -o "$out/handle-$opt-test"
    "$out/handle-$opt-test" | tee -a "$out/status.log"
    kernel_payload "$opt" kernel/job.nirmal "$out/job-$opt.o" --export ਨਤੀਜਾ=job
    nm -u "$out/job-$opt.o" > "$out/job-$opt.undefined"
    test ! -s "$out/job-$opt.undefined"
    local -a driver_objects=()
    if [[ -n "$native_kit" ]]; then
        # ap.c/smp.c behind driver_system/mmio twins;
        # ap-symbols shim owns ap_online + stub getters.
        build_driver ap "$opt" \
            "kernel/ap_boot.nirmal kernel/driver_system.nirmal kernel/mmio.nirmal kernel/physmem.nirmal kernel/cpu_surface.nirmal kernel/driver_boot.nirmal" \
            "$cpu_bindings ਕਰਨਲਏਪੀਸ਼ੁਰੂ::ap_stub_start=ap_stub_start ਕਰਨਲਏਪੀਸ਼ੁਰੂ::ap_stub_end_address=ap_stub_end_address ਕਰਨਲਏਪੀਸ਼ੁਰੂ::ap_online_address=ap_online_address ਕਰਨਲਏਪੀਸ਼ੁਰੂ::ipi_entry_address=ipi_entry_address" \
            "pub18339933m6865450=lapic_cpu pub11795269m6865450=lapic_stop pub11429171m6865450=lapic_init pub18337813m6865450=lapic_arm pub18337316m6865450=lapic_ack pub5655322m6865450=launch_ap pub991659m6865450=ipi_install pub14103447m6865450=ap_enable_ipi pub9281120m6865450=ipi_handle pub19698508m6865450=ipi_acks pub14456618m6865450=tlb_shootdown pub881249m6865450=percpu_init pub17026818m6865450=percpu_ipi" \
            ""
        build_driver smp "$opt" \
            "kernel/smp_boot.nirmal kernel/driver_system.nirmal kernel/cpu_surface.nirmal kernel/physmem.nirmal kernel/driver_boot.nirmal" \
            "$cpu_bindings ਕਰਨਲਐਸਐਮਪੀਸ਼ੁਰੂ::launch_ap=launch_ap ਕਰਨਲਐਸਐਮਪੀਸ਼ੁਰੂ::ipi_install=ipi_install ਕਰਨਲਐਸਐਮਪੀਸ਼ੁਰੂ::tlb_shootdown=tlb_shootdown ਕਰਨਲਐਸਐਮਪੀਸ਼ੁਰੂ::ipi_acks=ipi_acks ਕਰਨਲਐਸਐਮਪੀਸ਼ੁਰੂ::ap_enable_ipi=ap_enable_ipi ਕਰਨਲਐਸਐਮਪੀਸ਼ੁਰੂ::percpu_init=percpu_init ਕਰਨਲਐਸਐਮਪੀਸ਼ੁਰੂ::percpu_ipi=percpu_ipi ਕਰਨਲਐਸਐਮਪੀਸ਼ੁਰੂ::job_run=nirmal_export_job" \
            "pub26603889m3521527=ap_worker pub31674194m3521527=smp_probe" \
            ""
        "$native_kit/nirmal-native" --write-ap-symbols \
            > "$out/ap-symbols-$opt.o"
        driver_objects=("$out/cpu-surface-$opt.o" "$out/ap-symbols-$opt.o")
    else
        for unit in ap smp; do
            cc "${flags[@]}" "-$opt" -c "kernel/$unit.c" -o "$out/$unit-$opt.o"
        done
    fi
    as --64 --defsym K2_MEMORY=1 --defsym K3_SMP=1 kernel/start.s -o "$base-start.o"
    if [[ -n "$native_kit" ]]; then
        "$native_kit/nirmal-native" --write-ap-trampoline > "$base-trampoline.o"
    else
        as --64 kernel/ap.s -o "$base-trampoline.o"
    fi
    link_kernel "$base" "$base-start.o" "$base-trampoline.o" "$base.o" \
        "$out/ap-$opt.o" "$out/job-$opt.o" "$out/frames-$opt.o" \
        "$out/map-$opt.o" "${memory_objects[@]}" "$out/timer-$opt.o" \
        "${driver_objects[@]}"
    if [[ -z "$native_kit" ]]; then
        for unit in "$base.elf64" "$base.elf"; do
            nm -u "$unit" > "$unit.undefined"
            test ! -s "$unit.undefined"
            readelf -hlsW "$unit" > "$unit.txt"
            grep -Eq 'GLOBAL.* nirmal_export_job$' "$unit.txt"
            grep -Eq 'GLOBAL.* ap_worker$' "$unit.txt"
        done
    fi
    echo "smp-$opt linked, all symbols resolved" | tee -a "$out/status.log"
}

smp_boot() {
    local opt=$1 run="smp-$1"
    local expected="NIRMAL_SMP_OK cpus=2 jobs=4096 rounds=32 duplicates=0 ipi=32"
    boot_image "$run" "$run" 41 96 2
    cat "$out/$run.serial" | tee -a "$out/status.log"
    python3 - "$out/memory-$opt-96.serial" "$out/$run.serial" "$expected" <<'PYEOF'
import re, sys
base = open(sys.argv[1], 'rb').read()
actual = open(sys.argv[2], 'rb').read()
m = re.search(rb'K3_IPI_CYCLES_PER_SHOOTDOWN=(\d+)\n', actual)
assert m and int(m.group(1)) > 0, "missing IPI cycle measurement"
stripped = actual.replace(m.group(0), b'', 1)
want = base + b'K3_AP_START\n' + sys.argv[3].encode() + b'\n'
assert stripped == want, "SMP serial mismatch"
print(f"ipi cycles/shootdown (QEMU TCG rdtsc): {m.group(1).decode()}")
PYEOF
    if [[ "$opt" == O2 && -n "${GITHUB_ACTIONS:-}" ]]; then
        echo "::notice title=$run::$expected"
    fi
}
