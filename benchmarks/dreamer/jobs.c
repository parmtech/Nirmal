#include <inttypes.h>
#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>

int main(int argc, char **argv) {
    if (argc != 2) return 2;
    FILE *f = fopen(argv[1], "r");
    if (!f) return 2;
    int32_t total, a, b, lock, part;
    int parsed;
    while ((parsed = fscanf(f, "%" SCNd32 " %" SCNd32 " %" SCNd32 " %" SCNd32 " %" SCNd32,
                            &total, &a, &b, &lock, &part)) == 5) {
        int64_t first = (int64_t)total - a;
        int64_t second = (int64_t)total - b;
        bool one = (!lock || a == part) && first >= INT32_MIN && first <= INT32_MAX;
        bool two = (!lock || b == part) && second >= INT32_MIN && second <= INT32_MAX;
        if (!one && !two) puts("!3");
        else if (one && two && first != second) puts("!4");
        else printf("%" PRId64 "\n", one ? first : second);
    }
    bool complete = parsed == EOF && !ferror(f);
    fclose(f);
    return complete && !ferror(stdout) ? 0 : 2;
}
