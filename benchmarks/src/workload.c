/* SPDX-License-Identifier: Apache-2.0 */
#include <stdint.h>
static int32_t fib(int32_t n) { return n < 2 ? n : fib(n - 1) + fib(n - 2); }
int main(void) {
    int32_t total = 0;
    for (int32_t i = 1; i <= 10000000; i++) total += i % 97;
    return (total % 251 + fib(28) % 251) % 251;
}
