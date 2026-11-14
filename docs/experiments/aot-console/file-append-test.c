/* Isolated cwd; direct inclusion permits deterministic worker/close fault tests. */
#define NEOCLR_FILE_APPEND_TEST
#include "file-output.c"
#include <assert.h>
#include <stdio.h>
static neoclr_aot_text *text(const char *s) {
    size_t n = strlen(s); neoclr_aot_text *t = malloc(sizeof(*t) + n);
    assert(t); t->length = n; memcpy(t->bytes, s, n); return t;
}
static int32_t finish(neoclr_file_work *w) {
    int32_t result;
    unsigned tries = 0;
    while (!neoclr_file_work_poll(w, &result)) { assert(++tries < 10000); file_test_pause(); }
    neoclr_file_work_release(w); return result;
}
int main(void) {
    neoclr_aot_text *path = text("async-append.txt"), *data = text("seed\xE9\x9B\xAA");
    int32_t error;
    assert(!neoclr_file_work_create(path, data, 6, &error) && error == 7);
    assert(!fopen("async-append.txt", "rb"));
    neoclr_file_work *cancelled = neoclr_file_work_create(path, data, 7, &error);
    assert(cancelled); neoclr_file_work_cancel(cancelled);
    assert(!neoclr_file_work_start(cancelled)); assert(finish(cancelled) == 9);
    assert(!fopen("async-append.txt", "rb"));
    atomic_store(&file_test_hold, 1);
    neoclr_file_work *pending[4];
    for (unsigned i = 0; i < 4; i++) {
        pending[i] = neoclr_file_work_create(path, data, 7, &error);
        assert(pending[i] && !neoclr_file_work_start(pending[i]));
        assert(!neoclr_file_work_poll(pending[i], &error));
    }
    assert(!neoclr_file_work_create(path, data, 7, &error) && error == 8);
    /* Mutate/free source buffers while workers are held: native copies are owned. */
    memset(data->bytes, 'X', 7); free(data); free(path);
    for (unsigned i = 1; i < 4; i++) neoclr_file_work_cancel(pending[i]);
    /* Invocation teardown drops its ref while a cancelled worker still owns its permit. */
    neoclr_file_work_release(pending[3]);
    assert(atomic_load(&file_workers) == 4);
    atomic_store(&file_test_hold, 0);
    assert(finish(pending[0]) == 0);
    assert(finish(pending[1]) == 9); assert(finish(pending[2]) == 9);
    unsigned tries = 0;
    while (atomic_load(&file_workers)) { assert(++tries < 10000); file_test_pause(); }
    assert(!atomic_load(&file_bytes));
    FILE *file = fopen("async-append.txt", "rb"); char bytes[8] = {0};
    assert(file && fread(bytes, 1, sizeof(bytes), file) == 7);
    assert(!memcmp(bytes, "seed\xE9\x9B\xAA", 7)); fclose(file);
    path = text("async-append.txt"); data = text("");
    atomic_store(&file_test_close_error, 1);
    neoclr_file_work *work = neoclr_file_work_create(path, data, 0, &error);
    assert(work && !neoclr_file_work_start(work)); assert(finish(work) == 6);
    atomic_store(&file_test_close_error, 0); free(data);
    data = malloc(sizeof(*data) + 131072); assert(data); data->length = 131072; memset(data->bytes, 'A', 131072);
    atomic_store(&file_test_after_chunk, 1);
    work = neoclr_file_work_create(path, data, 131072, &error);
    assert(work && !neoclr_file_work_start(work));
    tries = 0;
    while (atomic_load(&file_test_after_chunk) != 2) { assert(++tries < 10000); file_test_pause(); }
    neoclr_file_work_cancel(work);
    assert(!neoclr_file_work_poll(work, &error));
    atomic_store(&file_test_after_chunk, 0);
    assert(finish(work) == 9);
    struct stat info; assert(!stat("async-append.txt", &info) && info.st_size == 7 + 65536);
    assert(!remove("async-append.txt")); free(path); free(data);
    puts("file append worker contracts: PASS");
}
