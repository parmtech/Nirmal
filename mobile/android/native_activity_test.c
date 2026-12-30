/* SPDX-License-Identifier: Apache-2.0
 * Host acceptance for the mobile shim logic (same source that is
 * cross-compiled to AArch64). Exit 42 only if exact, repo style.
 * This proves queue/lifecycle/sensor logic on the host CPU; it is
 * not Android device evidence. */
#include <stdio.h>

int nirmal_mobile_push(int, int, int, int);
int nirmal_mobile_count(void);
int nirmal_mobile_dropped(void);
int nirmal_mobile_lifecycle(void);
int nirmal_mobile_peek(int);
int nirmal_mobile_drop_head(void);
void nirmal_mobile_reset(void);
int nirmal_mobile_lifecycle_to(int);
int nirmal_mobile_touch(int, int, int);
int nirmal_mobile_sensor(int, int, int, int, long long);
void ANativeActivity_onCreate(void *, void *, unsigned long);

#define CHECK(cond, code) do { if (!(cond)) { \
    printf("FAIL %d\n", code); return code; } } while (0)

int main(void) {
    int i;
    nirmal_mobile_reset();
    CHECK(nirmal_mobile_count() == 0 && nirmal_mobile_peek(0) == -1, 1);
    /* Lifecycle: legal path queues events, illegal edge rejected. */
    CHECK(nirmal_mobile_lifecycle_to(2) == 0, 2); /* created->resumed */
    CHECK(nirmal_mobile_lifecycle() == 0, 3);
    CHECK(nirmal_mobile_lifecycle_to(1) == 1, 4);
    CHECK(nirmal_mobile_lifecycle_to(2) == 1, 5);
    CHECK(nirmal_mobile_lifecycle_to(3) == 1, 6);
    CHECK(nirmal_mobile_lifecycle_to(2) == 1, 7);
    CHECK(nirmal_mobile_lifecycle_to(3) == 1, 8);
    CHECK(nirmal_mobile_lifecycle_to(4) == 1, 9);
    CHECK(nirmal_mobile_lifecycle_to(5) == 1, 10);
    CHECK(nirmal_mobile_lifecycle_to(1) == 0, 11); /* destroyed is final */
    CHECK(nirmal_mobile_count() == 7, 12);
    CHECK(nirmal_mobile_peek(0) == 1 && nirmal_mobile_peek(1) == 1, 13);
    /* Touch + sensor validation. */
    nirmal_mobile_reset();
    CHECK(nirmal_mobile_touch(2, 10, 20) == 1, 14);
    CHECK(nirmal_mobile_touch(3, -1, 20) == 0, 15);
    CHECK(nirmal_mobile_touch(9, 10, 20) == 0, 16);
    CHECK(nirmal_mobile_sensor(0, 9810, 0, 0, 100) == 1, 17);
    CHECK(nirmal_mobile_sensor(0, 0, 0, 0, 99) == 0, 18); /* time back */
    CHECK(nirmal_mobile_sensor(6, 0, 0, 0, 101) == 0, 19); /* bad kind */
    CHECK(nirmal_mobile_sensor(1, 2000001, 0, 0, 101) == 0, 20);
    CHECK(nirmal_mobile_count() == 2, 21);
    CHECK(nirmal_mobile_peek(0) == 2 && nirmal_mobile_peek(1) == 10 &&
          nirmal_mobile_peek(2) == 20, 22);
    CHECK(nirmal_mobile_drop_head() == 1, 23);
    CHECK(nirmal_mobile_peek(0) == 6 && nirmal_mobile_peek(1) == 0, 24);
    /* Full queue drops new, counts, never overwrites head. */
    nirmal_mobile_reset();
    for (i = 0; i < 32; i++) CHECK(nirmal_mobile_push(5, i, 0, 0) == 1, 25);
    CHECK(nirmal_mobile_push(5, 99, 0, 0) == 0, 26);
    CHECK(nirmal_mobile_dropped() == 1 && nirmal_mobile_peek(1) == 0, 27);
    CHECK(!nirmal_mobile_lifecycle_to(1) && nirmal_mobile_lifecycle() == 0, 35);
    for (i = 0; i < 32; i++) {
        CHECK(nirmal_mobile_peek(1) == i, 28);
        CHECK(nirmal_mobile_drop_head() == 1, 29);
    }
    CHECK(nirmal_mobile_drop_head() == 0, 30);
    /* Wrap-around keeps FIFO order. */
    for (i = 0; i < 40; i++) {
        CHECK(nirmal_mobile_push(5, i, 0, 0) == 1, 31);
        CHECK(nirmal_mobile_peek(1) == i, 32);
        CHECK(nirmal_mobile_drop_head() == 1, 33);
    }
    /* Entry point tolerates NULL activity (host smoke only). */
    ANativeActivity_onCreate(0, 0, 0);
    CHECK(nirmal_mobile_count() == 0 && nirmal_mobile_lifecycle() == 0, 34);
    printf("mobile shim host test: exit 42\n");
    return 42;
}
