/* Standalone single-threaded boundary probe; no process-wide test-runner mutation. */
#include "platform.c"
#include <assert.h>
static int contains(const char *data, size_t size, const char *entry) {
    for (size_t i = 0; i < size; i += strlen(data + i) + 1) {
        if (!strcmp(data + i, entry)) return 1;
    }
    return 0;
}
int main(void) {
#ifdef _WIN32
    assert(!_putenv_s("NEOCLR_SNAPSHOT_TEST", "a=b\n\xE9\x9B\xAA"));
#else
    assert(!setenv("NEOCLR_SNAPSHOT_TEST", "a=b\n\xE9\x9B\xAA", 1));
    assert(!setenv("NEOCLR_SNAPSHOT_EMPTY", "", 1));
#endif
    char *data = NULL;
    size_t length = 0;
    assert(!neoclr_environment_snapshot(&data, &length));
    assert(contains(data, length, "NEOCLR_SNAPSHOT_TEST=a=b\n\xE9\x9B\xAA"));
#ifndef _WIN32
    assert(contains(data, length, "NEOCLR_SNAPSHOT_EMPTY="));
#endif
    neoclr_environment_snapshot_free(data);
    assert(neoclr_environment_snapshot(NULL, &length) == -1);
    assert(neoclr_environment_snapshot(&data, NULL) == -1);
    assert(!valid_utf8((const unsigned char *)"\xC0\x80", 2));
    assert(!valid_utf8((const unsigned char *)"\xED\xA0\x80", 3));
    assert(!valid_utf8((const unsigned char *)"\xF4\x90\x80\x80", 4));
    assert(!valid_utf8((const unsigned char *)"\xE9\x9B", 2));
#ifndef _WIN32
    assert(!setenv("NEOCLR_SNAPSHOT_INVALID", "\xFF", 1));
    data = NULL;
    length = 99;
    assert(neoclr_environment_snapshot(&data, &length) == -1);
    assert(data == NULL && length == 99);
#endif
    return 0;
}
