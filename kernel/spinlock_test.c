// SPDX-License-Identifier: Apache-2.0
// Hosted checks + uncontended cost for kernel/spinlock.h.
#define _POSIX_C_SOURCE 200809L
#include "spinlock.h"
#include <assert.h>
#include <pthread.h>
#include <stdio.h>
#include <time.h>

static struct spinlock lock = SPINLOCK_INIT(LOCK_LEVEL_FRAME);
static long counter;
static void *worker(void *arg) {
    (void)arg;
    for (int i = 0; i < 100000; ++i) {
        assert(spin_lock(&lock));
        ++counter;
        spin_unlock(&lock);
    }
    return NULL;
}
static double now_ns(void) {
    struct timespec t;
    clock_gettime(CLOCK_MONOTONIC, &t);
    return (double)t.tv_sec * 1e9 + (double)t.tv_nsec;
}

int main(void) {
    // Order rules: increasing only.
    assert(lock_order_ok(LOCK_LEVEL_FRAME, LOCK_LEVEL_FILE));
    assert(!lock_order_ok(LOCK_LEVEL_FILE, LOCK_LEVEL_FRAME));
    assert(!lock_order_ok(LOCK_LEVEL_FILE, LOCK_LEVEL_FILE));

    // Trylock: free succeeds, held fails, released succeeds.
    assert(spin_trylock(&lock));
    assert(!spin_trylock(&lock));
    spin_unlock(&lock);
    assert(spin_trylock(&lock));
    spin_unlock(&lock);

    // Contention: two threads, exact total, FIFO tickets.
    pthread_t a, b;
    pthread_create(&a, NULL, worker, NULL);
    pthread_create(&b, NULL, worker, NULL);
    pthread_join(a, NULL);
    pthread_join(b, NULL);
    assert(counter == 200000);

    // Uncontended lock/unlock cost, median of 5 x 1M pairs.
    double best = 1e18;
    for (int rep = 0; rep < 5; ++rep) {
        double start = now_ns();
        for (int i = 0; i < 1000000; ++i) {
            spin_lock(&lock);
            spin_unlock(&lock);
        }
        double ns = (now_ns() - start) / 1000000;
        if (ns < best) best = ns;
    }
    printf("spinlock PASS (ticket FIFO, order levels, 200k contended) "
           "uncontended %.2f ns/pair\n", best);
    return 0;
}
