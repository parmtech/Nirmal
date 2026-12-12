// SPDX-License-Identifier: Apache-2.0
// Research experiment: EEVDF (Linux) vs current weighted round-robin.
// Metrics: max service lag (fairness), worst wait for a short-latency
// task joining late, and per-tick decision cost. Hosted simulation.
#define _POSIX_C_SOURCE 200809L
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>

enum { TASKS = 8, TICKS = 200000 };
static const int weight[TASKS] = {1, 2, 3, 4, 1, 2, 3, 4};
static double now_ns(void) {
    struct timespec t;
    clock_gettime(CLOCK_MONOTONIC, &t);
    return (double)t.tv_sec * 1e9 + (double)t.tv_nsec;
}
// Weighted round-robin identical in spirit to scheduler.nirmal.
static void run_wrr(long *service, int *join_wait) {
    int current = 0, budget = weight[0], last = 0;
    memset(service, 0, TASKS * sizeof(long));
    *join_wait = -1;
    for (int tick = 0; tick < TICKS; ++tick) {
        if (budget > 1) { --budget; }
        else {
            for (int k = 0; k < TASKS; ++k) {
                last = last >= TASKS - 1 ? 0 : last + 1;
                current = last;
                budget = weight[current];
                break;
            }
        }
        service[current]++;
        if (tick == 100000) *join_wait = 0; // task 7 "joins" marker
        if (*join_wait >= 0 && current != 7 && tick > 100000 && *join_wait < 1000)
            (*join_wait)++;
        if (*join_wait >= 0 && current == 7 && tick > 100000 && *join_wait < 1000)
            *join_wait += 1000; // freeze: wait recorded in low part
    }
    *join_wait %= 1000;
}
// EEVDF: virtual runtime, eligible = vruntime <= avg, earliest deadline.
static void run_eevdf(long *service, int *join_wait) {
    double vruntime[TASKS] = {0};
    int slice[TASKS];
    for (int i = 0; i < TASKS; ++i) slice[i] = weight[i];
    memset(service, 0, TASKS * sizeof(long));
    *join_wait = -1;
    int current = 0, remaining = slice[0];
    for (int tick = 0; tick < TICKS; ++tick) {
        if (remaining == 0) {
            double avg = 0;
            for (int i = 0; i < TASKS; ++i) avg += vruntime[i];
            avg /= TASKS;
            int best = -1;
            double best_deadline = 1e30;
            for (int i = 0; i < TASKS; ++i) {
                if (vruntime[i] > avg) continue; // not eligible
                double deadline = vruntime[i] + (double)slice[i] / weight[i];
                if (deadline < best_deadline) { best_deadline = deadline; best = i; }
            }
            if (best < 0) best = 0;
            current = best;
            remaining = slice[current];
        }
        --remaining;
        vruntime[current] += 1.0 / weight[current];
        service[current]++;
        if (tick == 100000) *join_wait = 0;
        if (*join_wait >= 0 && tick > 100000 && *join_wait < 1000) {
            if (current == 7) *join_wait += 1000;
            else (*join_wait)++;
        }
    }
    *join_wait %= 1000;
}
static double max_lag(const long *service) {
    double total_w = 0, lag = 0;
    for (int i = 0; i < TASKS; ++i) total_w += weight[i];
    for (int i = 0; i < TASKS; ++i) {
        double ideal = (double)TICKS * weight[i] / total_w;
        double d = service[i] > ideal ? service[i] - ideal : ideal - service[i];
        if (d > lag) lag = d;
    }
    return lag;
}
int main(void) {
    long service[TASKS];
    int wait;
    double a = now_ns();
    run_wrr(service, &wait);
    double wrr_ns = (now_ns() - a) / TICKS;
    printf("wrr   max-lag=%.1f ticks join-wait=%d decision=%.2fns/tick\n",
           max_lag(service), wait, wrr_ns);
    a = now_ns();
    run_eevdf(service, &wait);
    double eevdf_ns = (now_ns() - a) / TICKS;
    printf("eevdf max-lag=%.1f ticks join-wait=%d decision=%.2fns/tick\n",
           max_lag(service), wait, eevdf_ns);
    return 0;
}
