// SPDX-License-Identifier: Apache-2.0
// Four-language scheduler tick benchmark: Nirmal vs C vs Rust vs Zig.
// Same policy, same guards, same workload as bench.c. Optional tool:
// needs rustc and zig; kernel/bench_all.sh skips cleanly without them.
#define main bench_c_main
#include "bench.c"
#undef main

extern int32_t rust_step(int32_t), zig_step(int32_t);
extern void rust_init(void), zig_init(void);

int main(void) {
    reference.count = TASKS;
    for (int32_t id = 1; id <= TASKS; ++id) {
        CHECK(nirmal_export_add(weights[id]) == id);
        reference.state[id] = 1;
        reference.weight[id] = weights[id];
    }
    CHECK(nirmal_export_step(0) == 1);
    reference.last = reference.current = reference.budget = 1;
    rust_init();
    zig_init();
    step_fn steps[4] = {nirmal_export_step, c_step, rust_step, zig_step};
    const char *names[4] = {"nirmal", "c", "rust", "zig"};
    uint64_t samples[4][SAMPLES];
    puts("batch,position,policy,ticks,elapsed_ns,ns_per_tick,checksum");
    for (int pair = 0; pair < WARMUPS + SAMPLES; ++pair) {
        uint64_t checksums[4];
        for (int position = 0; position < 4; ++position) {
            int policy = (pair + position) % 4;
            uint64_t elapsed = measure(steps[policy], &checksums[policy]);
            int sample = pair - WARMUPS;
            if (sample < 0) continue;
            samples[policy][sample] = elapsed;
            printf("%d,%d,%s,%d,%" PRIu64 ",%.6f,%" PRIu64 "\n",
                   sample + 1, position + 1, names[policy], BATCH, elapsed,
                   (double)elapsed / BATCH, checksums[policy]);
        }
        CHECK(checksums[0] == checksums[1] && checksums[1] == checksums[2] &&
              checksums[2] == checksums[3]);
    }
    for (int policy = 0; policy < 4; ++policy) {
        qsort(samples[policy], SAMPLES, sizeof(uint64_t), compare);
        printf("%s median %.3f ns/tick\n", names[policy],
               (double)samples[policy][SAMPLES / 2] / BATCH);
    }
    return 0;
}
