# SPDX-License-Identifier: Apache-2.0
# Sourced by smoke.sh after K2 memory images provide the allocator objects.
scheduler_images() {
    local opt=$1 variant base unit
    local -a flags=(-std=c11 -Wall -Wextra -Werror)
    local -a bare=(-ffreestanding -fno-stack-protector -fno-pie -fno-builtin
                   -fno-asynchronous-unwind-tables -mno-red-zone -mgeneral-regs-only)
    local -a mode=()
    kernel_payload "$opt" kernel/scheduler.nirmal "$out/scheduler-$opt.o" --single-core \
        --export ਜੋੜ=add --export ਕਦਮ=step --export ਧੜਕਣ=sched_tick --export ਜਗਾਓ=wake \
        --export ਹਾਲਤ=state --export ਗਿਣਤੀ=ticks --export ਘੜੀ=clock \
        --export ਮੌਜੂਦਾ=current --export ਅੰਦਾਜ਼ਾ=predict --export ਸਿੱਖ=learn --export ਹੱਦ_ਲਾਓ=quota_set --export ਹੱਦ_ਪਾਰ=quota_over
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
    as --64 kernel/switch.s -o "$out/switch.o"
    for variant in rr weighted; do
        base="$out/$variant-$opt"
        if [[ "$variant" == weighted ]]; then mode=(-DWEIGHTED); fi
        cc "${flags[@]}" "${bare[@]}" "${mode[@]}" "-$opt" -c kernel/tasks.c -o "$base.o"
        ld -m elf_x86_64 -nostdlib -z noexecstack --build-id=none -T kernel/layout.ld \
            -o "$base.elf64" "$out/tasks-start.o" "$out/switch.o" "$base.o" \
            "$out/scheduler-$opt.o" "$out/frames-$opt.o" "$out/map-$opt.o" \
            "$out/memory-$opt.o" "$out/timer-$opt.o"
        boot_elf "$base"
        for unit in "$base.elf64" "$base.elf"; do
            if [[ "$unit" == "$base.elf" && -n "$native_kit" ]]; then continue; fi
            nm -u "$unit" > "$unit.undefined"
            test ! -s "$unit.undefined"
            readelf -hlsW "$unit" > "$unit.txt"
            grep -Eq 'GLOBAL.* nirmal_export_step$' "$unit.txt"
            grep -Eq 'GLOBAL.* k3_dispatch$' "$unit.txt"
        done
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
    local -a flags=(-std=c11 -Wall -Wextra -Werror -ffreestanding -fno-stack-protector
                   -fno-pie -fno-builtin -fno-asynchronous-unwind-tables -mno-red-zone -mgeneral-regs-only)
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
    for unit in ap smp; do
        cc "${flags[@]}" "-$opt" -c "kernel/$unit.c" -o "$out/$unit-$opt.o"
    done
    as --64 --defsym K2_MEMORY=1 --defsym K3_SMP=1 kernel/start.s -o "$base-start.o"
    as --64 kernel/ap.s -o "$base-trampoline.o"
    ld -m elf_x86_64 -nostdlib -z noexecstack --build-id=none -T kernel/layout.ld \
        -o "$base.elf64" "$base-start.o" "$base-trampoline.o" "$base.o" \
        "$out/ap-$opt.o" "$out/job-$opt.o" "$out/frames-$opt.o" \
        "$out/map-$opt.o" "$out/memory-$opt.o" "$out/timer-$opt.o"
    boot_elf "$base"
    for unit in "$base.elf64" "$base.elf"; do
        if [[ "$unit" == "$base.elf" && -n "$native_kit" ]]; then continue; fi
        nm -u "$unit" > "$unit.undefined"
        test ! -s "$unit.undefined"
        readelf -hlsW "$unit" > "$unit.txt"
        grep -Eq 'GLOBAL.* nirmal_export_job$' "$unit.txt"
        grep -Eq 'GLOBAL.* ap_worker$' "$unit.txt"
    done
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
