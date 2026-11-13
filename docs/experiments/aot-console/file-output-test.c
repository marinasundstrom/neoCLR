/* Run in an isolated working directory. */
#include "file-output.h"
#include <assert.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
static neoclr_aot_text *text(const char *bytes) {
    size_t length = strlen(bytes);
    neoclr_aot_text *value = malloc(sizeof(uint64_t) + length);
    assert(value);
    value->length = length;
    memcpy(value->bytes, bytes, length);
    return value;
}
int main(void) {
    const char *name = "append-probe.txt";
    neoclr_aot_text *path = text(name), *first = text("seed"), *next = text("\xE9\x9B\xAA\n");
    int32_t result = -1;
    assert(!neoclr_file_write_utf8_v1(path, first, 4, &result) && !result);
    assert(!neoclr_file_append_utf8_v1(path, next, 4, &result) && !result);
    assert(!neoclr_file_append_utf8_v1(path, next, 3, &result) && result == 7);
    assert(!neoclr_file_append_utf8_v1(path, next, -1, &result) && result == 1);
    FILE *file = fopen(name, "rb");
    assert(file);
    char bytes[32] = {0};
    assert(fread(bytes, 1, sizeof(bytes), file) == 8);
    assert(!memcmp(bytes, "seed\xE9\x9B\xAA\n", 8));
    fclose(file);
    assert(!neoclr_file_write_utf8_v1(path, first, 4, &result) && !result);
    file = fopen(name, "rb");
    assert(file && fread(bytes, 1, sizeof(bytes), file) == 4);
    fclose(file);
    assert(!remove(name));
    assert(!neoclr_file_append_utf8_v1(path, first, 3, &result) && result == 7);
    assert(!fopen(name, "rb"));
    assert(!neoclr_file_append_utf8_v1(path, first, 4, &result) && !result);
    assert(!remove(name));
    free(path); free(first); free(next);
    return 0;
}
