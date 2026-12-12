/* SPDX-License-Identifier: Apache-2.0 */
#include <stdint.h>
static int32_t add(int32_t a, int32_t b) { return a + b; }
int main(void) { int32_t t = 0; for (int32_t i = 1; i <= 20000000; i++) t = add(t, i % 89); return t % 251; }
