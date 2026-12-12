/* SPDX-License-Identifier: Apache-2.0 */
#include <stdint.h>
int main(void) { int32_t t = 0; for (int32_t i = 1; i <= 50000; i++) { int32_t n = i; while (n > 1) { n = (n % 2 == 0) ? n / 2 : n * 3 + 1; t++; if (t > 1000000000) t %= 1000003; } } return t % 251; }
