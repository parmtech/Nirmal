// SPDX-License-Identifier: Apache-2.0
#include "handle.h"
#include <assert.h>
#include <stdio.h>
#include <string.h>

int main(void) {
    struct handle_table t;
    memset(&t, 0, sizeof t);
    int32_t h = handle_create(&t, 42, RIGHT_READ | RIGHT_WRITE);
    assert(h >= 0);
    assert(handle_use(&t, h, RIGHT_READ) == 42);
    assert(handle_use(&t, h, RIGHT_EXECUTE) == 0);
    assert(handle_create(&t, 0, RIGHT_READ) == -1);
    assert(handle_create(&t, 7, 0) == -1);
    assert(handle_create(&t, 7, 32) == -1);
    assert(handle_close(&t, h) == 1);
    assert(handle_use(&t, h, RIGHT_READ) == 0);
    assert(handle_close(&t, h) == 0);
    int32_t h2 = handle_create(&t, 43, RIGHT_READ);
    assert(h2 >= 0 && h2 != h);
    assert(handle_use(&t, h, RIGHT_READ) == 0);
    assert(handle_use(&t, h2, RIGHT_READ) == 43);
    for (int i = 0; i < HANDLE_MAX; ++i) handle_create(&t, 100 + i, RIGHT_READ);
    assert(handle_create(&t, 999, RIGHT_READ) == -1);
    puts("handle PASS (rights, generation, revoke, full)");
    return 0;
}
