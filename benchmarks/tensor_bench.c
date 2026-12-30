/* SPDX-License-Identifier: Apache-2.0
 * C reference for lib/freestanding/tensor_bench.nirmal:
 * identical fixed-point (scale 256) algorithm and inputs,
 * 20000 x (16x16 * 16x16) matmul + 0.25 rescale feedback.
 * Prints the final checksum; exit 42 iff it matches Nirmal. */
#include <stdint.h>
#include <stdio.h>

static int32_t A[256], B[256], C[256];

static int32_t rescale(int64_t acc) {
    return (int32_t)(acc >= 0 ? (acc + 128) / 256 : (acc - 128) / 256);
}

int main(void) {
    for (int r = 0; r < 16; r++)
        for (int c = 0; c < 16; c++) {
            A[r * 16 + c] = ((r * 16 + c) % 7 - 3) * 64;
            B[r * 16 + c] = ((r + c) % 5 - 2) * 64;
        }
    for (int i = 0; i < 20000; i++) {
        for (int r = 0; r < 16; r++)
            for (int c = 0; c < 16; c++) {
                int64_t acc = 0;
                for (int k = 0; k < 16; k++)
                    acc += (int64_t)A[r * 16 + k] * B[k * 16 + c];
                C[r * 16 + c] = rescale(acc);
            }
        for (int j = 0; j < 256; j++)
            A[j] = rescale((int64_t)C[j] * 64);
    }
    int32_t sum = 0;
    for (int j = 0; j < 256; j++) sum += C[j];
    printf("%d\n", sum);
    return sum == -32 ? 42 : 8;
}
