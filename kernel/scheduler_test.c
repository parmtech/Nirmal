// SPDX-License-Identifier: Apache-2.0
// Host-side oracle for the very same object linked into the kernel probe.
// Fork each case before the scheduler is touched so module storage starts fresh.
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <sys/wait.h>
#include <unistd.h>

extern int32_t nirmal_export_add(int32_t);
extern int32_t nirmal_export_step(int32_t);
extern int32_t nirmal_export_wake(int32_t);
extern int32_t nirmal_export_state(int32_t);
extern int32_t nirmal_export_ticks(int32_t);
extern int32_t nirmal_export_current(int32_t);
extern int32_t nirmal_export_clock(int32_t);
extern int32_t nirmal_export_predict(int32_t);
extern int32_t nirmal_export_learn(int32_t);
extern int32_t nirmal_export_quota_set(int32_t);
extern int32_t nirmal_export_quota_over(int32_t);

enum { LIMIT = 8, TRIALS = 16, STEPS = 8192 };
enum { UNUSED, RUNNABLE, SLEEPING, EXITED };
enum { START, TICK, YIELD, EXIT_TASK };

static int trial, operation;
#define CHECK(cond) do {                                                     \
    if (!(cond)) {                                                           \
        fprintf(stderr, "scheduler trial %d operation %d line %d: %s\n",     \
                trial, operation, __LINE__, #cond);                           \
        _exit(1);                                                            \
    }                                                                        \
} while (0)

// Absolute deadlines represent sleeping tasks and the end of a time slice.
// Slot 0 records time spent idle. Exited tasks retain their CPU history.
static struct {
    int weight, wake_at, charged, exited;
} task[LIMIT + 1];
static int count, launched, running, last, now, slice_end;

static int state(int id) {
    if (id < 1 || id > LIMIT) return -1;
    if (id > count) return UNUSED;
    if (task[id].exited) return EXITED;
    return task[id].wake_at > now ? SLEEPING : RUNNABLE;
}

static void verify(void) {
    CHECK(nirmal_export_current(0) == running);
    CHECK(nirmal_export_clock(0) == now);
    int total = 0;
    for (int id = 0; id <= LIMIT; ++id) {
        CHECK(nirmal_export_state(id) == state(id));
        int charged = nirmal_export_ticks(id);
        CHECK(charged == task[id].charged);
        total += charged;
    }
    CHECK(total == now);
}

static int add(int weight) {
    int expected = -1;
    if (!launched && count < LIMIT && weight >= 1 && weight <= 4) {
        expected = ++count;
        task[count].weight = weight;
    }
    CHECK(nirmal_export_add(weight) == expected);
    verify();
    return expected;
}

static int wake(int id) {
    int expected = -1;
    if (launched && state(id) == SLEEPING) {
        task[id].wake_at = now;
        expected = 1;
    }
    CHECK(nirmal_export_wake(id) == expected);
    verify();
    return expected;
}

static int model_step(int event) {
    if (!launched) {
        if (event != START) return -1;
        launched = 1;
    } else if (event == TICK) {
        if (now == 1000000000) return -1;
        ++task[running].charged;
        ++now;
        if (running && now < slice_end) return running;
    } else {
        if (!running || event < YIELD || event > 1000003) return -1;
        if (event == EXIT_TASK) task[running].exited = 1;
        if (event > EXIT_TASK) task[running].wake_at = now + (event - EXIT_TASK);
    }

    // Rank every candidate in circular order. Keep the last real dispatch
    // position even when no task is eligible and the idle thread must run.
    int best = 2 * LIMIT + 1;
    running = 0;
    for (int id = 1; id <= count; ++id) {
        int rank = id > last ? id : id + LIMIT;
        if (state(id) == RUNNABLE && rank < best) {
            best = rank;
            running = id;
        }
    }
    if (running) {
        last = running;
        slice_end = now + task[running].weight;
    }
    return running;
}

static int step(int event) {
    int expected = model_step(event);
    int actual = nirmal_export_step(event);
    if (expected != actual)
        fprintf(stderr, "step(%d) expected %d, got %d\n", event, expected, actual);
    CHECK(actual == expected);
    verify();
    return expected;
}

static void empty_and_invalid(void) {
    verify();
    CHECK(step(TICK) == -1 && step(EXIT_TASK) == -1 && wake(1) == -1);
    CHECK(add(INT32_MIN) == -1 && add(0) == -1 && add(5) == -1 && add(INT32_MAX) == -1);
    CHECK(step(START) == 0 && step(START) == -1 && add(1) == -1);
    CHECK(step(YIELD) == -1 && step(EXIT_TASK) == -1 && step(4) == -1);
    CHECK(step(TICK) == 0 && nirmal_export_ticks(0) == 1);
    const int bad[] = {INT32_MIN, -1, LIMIT + 1, INT32_MAX};
    for (unsigned i = 0; i < sizeof bad / sizeof *bad; ++i) {
        CHECK(nirmal_export_clock(bad[i]) == -1);
        CHECK(nirmal_export_current(bad[i]) == -1);
        CHECK(nirmal_export_state(bad[i]) == -1);
        CHECK(nirmal_export_ticks(bad[i]) == -1);
        CHECK(wake(bad[i]) == -1);
    }
    CHECK(nirmal_export_current(1) == -1 && nirmal_export_clock(1) == -1);
    verify();
}

static void round_robin(void) {
    for (int i = 1; i <= LIMIT; ++i) CHECK(add(1) == i);
    CHECK(add(1) == -1 && step(START) == 1 && add(4) == -1);
    for (int i = 1; i <= 20 * LIMIT; ++i) CHECK(step(TICK) == 1 + i % LIMIT);
    for (int id = 1; id <= LIMIT; ++id) {
        CHECK(nirmal_export_ticks(id) == 20);
        CHECK(step(EXIT_TASK) == (id == LIMIT ? 0 : id + 1));
        CHECK(wake(id) == -1 && nirmal_export_state(id) == EXITED);
    }
    CHECK(step(TICK) == 0 && add(1) == -1);
}

static void weighted(void) {
    for (int i = 1; i <= 4; ++i) CHECK(add(i) == i);
    CHECK(step(START) == 1);
    for (int round = 1; round <= 64; ++round) {
        for (int id = 1; id <= 4; ++id) {
            for (int k = 0; k < id; ++k) {
                CHECK(running == id);
                step(TICK);
            }
            CHECK(nirmal_export_ticks(id) == round * id);
        }
    }
    CHECK(step(YIELD) == 2 && step(TICK) == 2);
    CHECK(step(INT32_MIN) == -1 && step(INT32_MAX) == -1);
    CHECK(step(1000004) == -1 && step(START) == -1);
    CHECK(step(TICK) == 3);  // Rejections preserved the partially used budget.
    CHECK(step(YIELD) == 4);
    CHECK(step(1000003) == 1 && wake(4) == 1 && wake(4) == -1);
    CHECK(running == 1 && step(TICK) == 2);
}

static void sleep_and_idle(void) {
    add(1);
    add(1);
    add(1);
    CHECK(step(START) == 1 && step(YIELD) == 2);
    CHECK(step(6) == 3 && step(6) == 1 && step(6) == 0);
    CHECK(step(TICK) == 0 && step(TICK) == 0);
    CHECK(step(TICK) == 2);  // All wake together, the previous real id was 1.
    CHECK(nirmal_export_ticks(0) == 3);
    CHECK(step(4) == 3 && step(TICK) == 1 && nirmal_export_state(2) == RUNNABLE);
    CHECK(step(30) == 2 && step(30) == 3 && step(30) == 0);
    CHECK(wake(1) == 1 && nirmal_export_current(0) == 0);
    CHECK(step(TICK) == 1 && nirmal_export_ticks(0) == 4);
    CHECK(step(YIELD) == 1 && step(EXIT_TASK) == 0 && wake(1) == -1);
}

static uint32_t seed;
static uint32_t random_word(void) {
    seed ^= seed << 13;
    seed ^= seed >> 17;
    seed ^= seed << 5;
    return seed;
}

static void random_trace(void) {
    seed = UINT32_C(0x5a913b71) ^ (uint32_t)trial;
    for (int i = 0; i < LIMIT; ++i) add(1 + (int)(random_word() % 4));
    step(START);
    for (operation = 1; operation <= STEPS; ++operation) {
        int action = (int)(random_word() % 100);
        if (operation % 2048 == 0 && running) step(EXIT_TASK);
        else if (action < 60) step(TICK);
        else if (action < 74) step(YIELD);
        else if (action < 88) step(4 + (int)(random_word() % 24));
        else if (action < 97) wake(1 + (int)(random_word() % LIMIT));
        else if (action == 97) step(INT32_MAX);
        else if (action == 98) add(2);
        else step(START);
    }
}

static void run(void (*test)(void)) {
    pid_t child = fork();
    CHECK(child >= 0);
    if (!child) {
        alarm(10);
        test();
        _exit(0);
    }
    int status;
    CHECK(waitpid(child, &status, 0) == child);
    CHECK(WIFEXITED(status) && WEXITSTATUS(status) == 0);
    ++trial;
}

static void predictor(void) {
    // Brain predictor: learn 1->2, 2->3, 3->1 cycle.
    for (int i = 0; i < 20; ++i) {
        nirmal_export_learn(1 * 16 + 2);
        nirmal_export_learn(2 * 16 + 3);
        nirmal_export_learn(3 * 16 + 1);
    }
    CHECK(nirmal_export_predict(1) == 2);
    CHECK(nirmal_export_predict(2) == 3);
    CHECK(nirmal_export_predict(3) == 1);
    CHECK(nirmal_export_predict(9) == -1);
    CHECK(nirmal_export_learn(9 * 16 + 1) == -1);
}

static void quota(void) {
    CHECK(nirmal_export_add(1) == 1);
    CHECK(nirmal_export_quota_set(1 * 100000 + 5) == 1);
    CHECK(nirmal_export_quota_over(1) == 0);
    CHECK(nirmal_export_step(0) == 1);
    for (int i = 0; i < 10; ++i) nirmal_export_step(1);
    CHECK(nirmal_export_quota_over(1) == 1);
    CHECK(nirmal_export_quota_set(1 * 100000 + 0) == 1);
    CHECK(nirmal_export_quota_over(1) == 0);
    CHECK(nirmal_export_quota_over(9) == -1);
}

int main(void) {
    run(predictor);
    run(quota);
    run(empty_and_invalid);
    run(round_robin);
    run(weighted);
    run(sleep_and_idle);
    for (int i = 0; i < TRIALS; ++i) run(random_trace);
    printf("scheduler PASS (RR, weights, sleep, idle, exit, invalid operations, %d randomized steps)\n",
           TRIALS * STEPS);
    return 0;
}
