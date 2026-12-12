/* SPDX-License-Identifier: Apache-2.0 */
#include <stdint.h>
int main(void) { int32_t t = 0; for (int32_t i = 1; i <= 10000000; i++) { t += (i * 7) / 13 + i % 97; if (t > 1000000000) t %= 1000003; } return t % 251; }
