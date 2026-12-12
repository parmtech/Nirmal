#include <stdint.h>
int main(void) {
    double x = 1.0;
    for (int32_t i = 0; i < 50000000; i++) {
        x = x * 1.0000001 + 0.5;
        if (x > 1000000.0) x -= 999999.0;
    }
    return (int32_t)x % 251;
}
