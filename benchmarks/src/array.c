#include <stdint.h>
static int32_t cells[1024];
int main(void) {
    for (int32_t i = 0; i < 1024; i++) cells[i] = i % 97;
    int32_t total = 0;
    for (int32_t pass = 0; pass < 10000; pass++)
        for (int32_t j = 0; j < 1024; j++) {
            total += cells[j];
            if (total > 1000000000) total %= 1000003;
        }
    return total % 251;
}
