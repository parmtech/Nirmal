#include <stdint.h>
#include <inttypes.h>
#include <stdio.h>
#include <string.h>

int main(int argc, char **argv) {
    if (argc != 2) return 2;
    FILE *file = fopen(argv[1], "r");
    if (!file) return 2;
    const unsigned char magic[]={ 'D','R','M','F',1,2,0,0 };
    unsigned char header[sizeof(magic)];
    if (fread(header,1,sizeof(header),file)!=sizeof(header) || memcmp(header,magic,sizeof(header))) {
        fclose(file);
        return 2;
    }
    size_t status;
    header[3]='R';
    if (fwrite(header,1,sizeof(header),stdout)!=sizeof(header)) return 2;
    int32_t row[2];
    while ((status=fread(row,1,sizeof(row),file))==sizeof(row)) {
        const int32_t start=row[0], delta=row[1];
        const int64_t end = (int64_t)start + 60 * (int64_t)delta;
        const int32_t status=end<INT32_MIN || end>INT32_MAX ? 3 : 0;
        int32_t record[2]={status?0:(int32_t)end,status};
        if (fwrite(record,1,sizeof(record),stdout)!=sizeof(record)) return 2;
    }
    const int ok = status == 0 && feof(file) && !ferror(file);
    fclose(file);
    return ok && !ferror(stdout) ? 0 : 2;
}
