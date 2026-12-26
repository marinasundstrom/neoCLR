// macOS interpreter probe. Counts requests through these libSystem entry points,
// including interpreter bookkeeping. Run allocation batches separately from timing.
#include <inttypes.h>
#include <stdatomic.h>
#include <stdio.h>
#include <stdlib.h>

static _Atomic uint64_t calls, bytes;

static void record(void *result, size_t size) {
    if (result) {
        atomic_fetch_add_explicit(&calls, 1, memory_order_relaxed);
        atomic_fetch_add_explicit(&bytes, size, memory_order_relaxed);
    }
}

static void *count_malloc(size_t size) {
    void *result = malloc(size);
    record(result, size);
    return result;
}

static void *count_calloc(size_t count, size_t size) {
    void *result = calloc(count, size);
    record(result, count * size);
    return result;
}

static void *count_realloc(void *old, size_t size) {
    void *result = realloc(old, size);
    record(result, size);
    return result;
}

__attribute__((used, section("__DATA,__interpose")))
static const struct { const void *replacement, *original; } hooks[] = {
    {count_malloc, malloc}, {count_calloc, calloc}, {count_realloc, realloc}
};

__attribute__((destructor))
static void report(void) {
    fprintf(stderr, "FormatProbe malloc: calls=%" PRIu64 " bytes=%" PRIu64 "\n",
            atomic_load(&calls), atomic_load(&bytes));
}
