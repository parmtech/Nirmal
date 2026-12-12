// SPDX-License-Identifier: Apache-2.0
#ifndef NIRMAL_SPINLOCK_H
#define NIRMAL_SPINLOCK_H
#include <stdatomic.h>
#include <stdint.h>

// Ticket spinlock with explicit lock-order levels. Rules:
// 1. Acquire in strictly increasing level order; never the reverse.
// 2. Never hold a lock across a shootdown wait or allocation.
// 3. Interrupt handlers take no locks (IPI handler is lock-free).
// 4. Bounded spin: a lock that cannot be taken in SPIN_LIMIT tries
//    is a bug or a dead holder, reported instead of spinning forever.
// Ticket order gives FIFO fairness between the two CPUs. Measured
// hosted uncontended cost 27-36 ns/pair vs 10.7 ns/pair for a plain
// atomic_flag test-and-set: fairness costs ~3x, so use this only
// where starvation matters, never in the tick or IPI path.
enum { SPIN_LIMIT = 1000000 };
enum {
    LOCK_LEVEL_FRAME = 10,
    LOCK_LEVEL_FILE = 20,
    LOCK_LEVEL_CONSOLE = 30,
};
struct spinlock {
    atomic_uint next;    // next ticket to hand out
    atomic_uint serving; // ticket now holding the lock
    unsigned level;
};
#define SPINLOCK_INIT(level_) {0, 0, (level_)}

// Returns 1 when acquired, 0 if the bounded spin expired (caller
// must treat this as fatal: the holder is dead or order is broken).
static inline int spin_lock(struct spinlock *lock) {
    unsigned ticket = atomic_fetch_add_explicit(&lock->next, 1,
                                                memory_order_relaxed);
    for (unsigned tries = 0; tries < SPIN_LIMIT; ++tries) {
        if (atomic_load_explicit(&lock->serving, memory_order_acquire) == ticket)
            return 1;
        __asm__ volatile("pause");
    }
    return 0;
}
static inline int spin_trylock(struct spinlock *lock) {
    unsigned serving = atomic_load_explicit(&lock->serving, memory_order_acquire);
    unsigned expected = serving;
    return atomic_compare_exchange_strong_explicit(
        &lock->next, &expected, serving + 1,
        memory_order_acquire, memory_order_relaxed);
}
static inline void spin_unlock(struct spinlock *lock) {
    atomic_fetch_add_explicit(&lock->serving, 1, memory_order_release);
}
// Order check for debug builds: acquiring `next` while holding
// `held` is legal only when levels strictly increase.
static inline int lock_order_ok(unsigned held, unsigned next) {
    return next > held;
}

#endif
