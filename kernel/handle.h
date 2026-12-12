// SPDX-License-Identifier: Apache-2.0
// Zircon-style handle table: rights per handle, generation
// kills stale handles, close revokes. One process table.
#pragma once
#include <stdint.h>

enum {
    HANDLE_MAX = 64,
    RIGHT_READ = 1,
    RIGHT_WRITE = 2,
    RIGHT_EXECUTE = 4,
    RIGHT_TRANSFER = 8,
};
struct handle_entry {
    uint32_t object;
    uint32_t rights;
    uint32_t generation;
    uint32_t live;
};
struct handle_table {
    struct handle_entry entries[HANDLE_MAX];
    uint32_t next_generation;
};
// Returns handle id (slot | generation<<8) or -1.
static inline int32_t handle_create(struct handle_table *t, uint32_t object,
                                    uint32_t rights) {
    if (!t || object == 0 || rights == 0 || (rights & ~15u)) return -1;
    for (int i = 0; i < HANDLE_MAX; ++i) {
        if (t->entries[i].live) continue;
        uint32_t gen = ++t->next_generation;
        t->entries[i].object = object;
        t->entries[i].rights = rights;
        t->entries[i].generation = gen;
        t->entries[i].live = 1;
        return (int32_t)((gen << 8) | (uint32_t)i);
    }
    return -1;
}
// Returns object if handle live, generation matches, rights
// include needed; else 0. Never guesses.
static inline uint32_t handle_use(struct handle_table *t, int32_t handle,
                                  uint32_t needed) {
    if (!t || handle < 0) return 0;
    int slot = handle & 0xff;
    uint32_t gen = (uint32_t)handle >> 8;
    if (slot >= HANDLE_MAX) return 0;
    struct handle_entry *e = &t->entries[slot];
    if (!e->live || e->generation != gen) return 0;
    if ((e->rights & needed) != needed) return 0;
    return e->object;
}
static inline int handle_close(struct handle_table *t, int32_t handle) {
    if (!t || handle < 0) return 0;
    int slot = handle & 0xff;
    uint32_t gen = (uint32_t)handle >> 8;
    if (slot >= HANDLE_MAX) return 0;
    struct handle_entry *e = &t->entries[slot];
    if (!e->live || e->generation != gen) return 0;
    e->live = 0;
    e->object = 0;
    e->rights = 0;
    return 1;
}
