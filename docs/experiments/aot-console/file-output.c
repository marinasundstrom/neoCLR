#include "file-output.h"
#include <errno.h>
#include <fcntl.h>
#include <stdlib.h>
#include <string.h>
#include <sys/stat.h>
#include <limits.h>
#include <stdatomic.h>
#ifdef _WIN32
#include <process.h>
#else
#include <pthread.h>
#endif
#ifdef _WIN32
#include <windows.h>
#include <io.h>
#include <share.h>
#else
#include <unistd.h>
#endif

#ifdef NEOCLR_FILE_APPEND_TEST
static _Atomic unsigned file_test_hold, file_test_after_chunk, file_test_close_error;
static void file_test_pause(void) {
#ifdef _WIN32
    Sleep(1);
#else
    struct timespec wait = {0, 1000000}; nanosleep(&wait, NULL);
#endif
}
#endif

static int32_t io_status(int code) {
    switch (code) {
        case ENOENT: return 3;
        case EACCES: case EPERM: return 4;
        case EINVAL: return 2;
        case EISDIR: return 5;
        default: return 6;
    }
}

static int32_t output_utf8(const neoclr_aot_text *path,
    const neoclr_aot_text *text, int32_t limit, int32_t *output, int append, const _Atomic unsigned *cancel) {
    if (!path || !text || !output) return 3;
    if (limit < 0) { *output = 1; return 0; }
    if (path->length > SIZE_MAX - 1) return 5;
    if (!path->length || memchr(path->bytes, 0, (size_t)path->length)) {
        *output = 2; return 0;
    }
    if (text->length > (uint64_t)limit) { *output = 7; return 0; }
    char *name = malloc((size_t)path->length + 1);
    if (!name) return 5;
    memcpy(name, path->bytes, (size_t)path->length);
    name[path->length] = 0;
    if (cancel && atomic_load_explicit(cancel, memory_order_acquire)) { free(name); *output = 9; return 0; }
    int fd;
#ifdef _WIN32
    if (path->length > INT_MAX) { free(name); *output = 2; return 0; }
    int wide_count = MultiByteToWideChar(CP_UTF8, MB_ERR_INVALID_CHARS, name, -1, NULL, 0);
    if (!wide_count) { free(name); *output = 2; return 0; }
    wchar_t *wide = malloc((size_t)wide_count * sizeof(wchar_t));
    if (!wide) { free(name); return 5; }
    if (!MultiByteToWideChar(CP_UTF8, MB_ERR_INVALID_CHARS, name, -1, wide, wide_count)) {
        free(wide); free(name); *output = 2; return 0;
    }
    struct _stat64 before;
    if (!_wstat64(wide, &before) && (before.st_mode & _S_IFMT) != _S_IFREG) {
        free(wide); free(name); *output = 5; return 0;
    }
    int saved_error = _wsopen_s(&fd, wide,
        _O_WRONLY | _O_CREAT | _O_BINARY | (append ? _O_APPEND : 0),
        _SH_DENYNO, _S_IREAD | _S_IWRITE);
    free(wide);
#else
    do { fd = open(name, O_WRONLY | O_CREAT | (append ? O_APPEND | O_NONBLOCK : 0), 0666); } while (fd < 0 && errno == EINTR);
    int saved_error = errno;
#endif
    free(name);
    if (fd < 0) { *output = io_status(saved_error); return 0; }
    int32_t status = 0;
#ifdef _WIN32
    struct _stat64 info;
    if (_fstat64(fd, &info)) status = io_status(errno);
    else if ((info.st_mode & _S_IFMT) != _S_IFREG) status = 5;
    else if (!append) {
        int code = (int)_chsize_s(fd, 0);
        if (code) status = io_status(code);
    }
#else
    struct stat info;
    if (fstat(fd, &info)) status = io_status(errno);
    else if (!S_ISREG(info.st_mode)) status = 5;
    else if (!append && ftruncate(fd, 0)) status = io_status(errno);
#endif
    if (!status) {
        size_t offset = 0;
        while (offset < (size_t)text->length) {
            if (cancel && atomic_load_explicit(cancel, memory_order_acquire)) { status = 9; break; }
#ifdef _WIN32
            size_t remaining = (size_t)text->length - offset;
            if (remaining > 65536) remaining = 65536;
            int count = _write(fd, text->bytes + offset, (unsigned int)(remaining > INT_MAX ? INT_MAX : remaining));
#else
            size_t remaining = (size_t)text->length - offset;
            if (cancel && remaining > 65536) remaining = 65536;
            ssize_t count = write(fd, text->bytes + offset, remaining);
#endif
            if (count < 0 && errno == EINTR) continue;
            if (count <= 0) { status = count < 0 ? io_status(errno) : 6; break; }
            offset += (size_t)count;
#ifdef NEOCLR_FILE_APPEND_TEST
            if (cancel && atomic_load(&file_test_after_chunk)) {
                atomic_store(&file_test_after_chunk, 2);
                while (atomic_load(&file_test_after_chunk) == 2) file_test_pause();
            }
#endif
        }
    }
    if (cancel && !status && atomic_load_explicit(cancel, memory_order_acquire)) status = 9;
    /* Like std::fs::File's Write::flush, no fsync/durability guarantee is added.
     * A failed close is not retried: the descriptor may already have been released. */
#ifdef _WIN32
    int closed = _close(fd);
#else
    int closed = close(fd);
#endif
#ifdef NEOCLR_FILE_APPEND_TEST
    if (cancel && atomic_load(&file_test_close_error)) { closed = -1; errno = EIO; }
#endif
    if (cancel && closed && !status) status = 6;
    *output = status;
    return 0;
}

int32_t neoclr_file_write_utf8_v1(const neoclr_aot_text *path,
    const neoclr_aot_text *text, int32_t limit, int32_t *output) {
    return output_utf8(path, text, limit, output, 0, NULL);
}
int32_t neoclr_file_append_utf8_v1(const neoclr_aot_text *path,
    const neoclr_aot_text *text, int32_t limit, int32_t *output) {
    return output_utf8(path, text, limit, output, 1, NULL);
}

struct neoclr_file_work {
    _Atomic unsigned refs, done, cancel;
    neoclr_aot_text *path, *text;
    size_t bytes;
    int32_t result;
};
static _Atomic unsigned file_workers;
static _Atomic size_t file_bytes;
static void file_capacity_release(neoclr_file_work *w) {
    free(w->path); free(w->text); w->path = NULL; w->text = NULL;
    atomic_fetch_sub_explicit(&file_bytes, w->bytes, memory_order_acq_rel);
    atomic_fetch_sub_explicit(&file_workers, 1, memory_order_acq_rel);
}
void neoclr_file_work_release(neoclr_file_work *w) {
    if (w && atomic_fetch_sub_explicit(&w->refs, 1, memory_order_acq_rel) == 1) {
        if (w->path) file_capacity_release(w); /* Not started. */
        free(w);
    }
}
neoclr_file_work *neoclr_file_work_create(const neoclr_aot_text *path, const neoclr_aot_text *text, int32_t limit, int32_t *error) {
    *error = 8;
    if (limit < 0) { *error = 1; return NULL; }
    if (!path->length || path->length > SIZE_MAX - sizeof(*path) - 1 || memchr(path->bytes, 0, (size_t)path->length)) { *error = 2; return NULL; }
    if (text->length > (uint64_t)limit) { *error = 7; return NULL; }
    if (path->length > 4 * 1024 * 1024 || text->length > 4 * 1024 * 1024 - path->length) return NULL;
    size_t bytes = (size_t)(path->length + text->length);
    unsigned workers = atomic_load(&file_workers);
    do { if (workers >= 4) return NULL; }
    while (!atomic_compare_exchange_weak(&file_workers, &workers, workers + 1));
    size_t used = atomic_load(&file_bytes);
    do { if (used > 4 * 1024 * 1024 - bytes) { atomic_fetch_sub(&file_workers, 1); return NULL; } }
    while (!atomic_compare_exchange_weak(&file_bytes, &used, used + bytes));
    neoclr_file_work *w = calloc(1, sizeof(*w));
    neoclr_aot_text *p = malloc(sizeof(*p) + (size_t)path->length);
    neoclr_aot_text *t = malloc(sizeof(*t) + (size_t)text->length);
    if (!w || !p || !t) {
        free(w); free(p); free(t); atomic_fetch_sub(&file_bytes, bytes); atomic_fetch_sub(&file_workers, 1); return NULL;
    }
    memcpy(p, path, sizeof(*p) + (size_t)path->length);
    memcpy(t, text, sizeof(*t) + (size_t)text->length);
    w->path = p; w->text = t; w->bytes = bytes;
    atomic_init(&w->refs, 1); atomic_init(&w->done, 0); atomic_init(&w->cancel, 0);
    return w;
}
#ifdef _WIN32
static unsigned __stdcall file_worker(void *arg) {
#else
static void *file_worker(void *arg) {
#endif
    neoclr_file_work *w = arg;
#ifdef NEOCLR_FILE_APPEND_TEST
    while (atomic_load(&file_test_hold)) file_test_pause();
#endif
    int32_t fault = output_utf8(w->path, w->text, INT_MAX, &w->result, 1, &w->cancel);
    if (fault) w->result = 6;
    file_capacity_release(w);
    atomic_store_explicit(&w->done, 1, memory_order_release);
    neoclr_file_work_release(w);
#ifdef _WIN32
    return 0;
#else
    return NULL;
#endif
}
int neoclr_file_work_start(neoclr_file_work *w) {
    atomic_fetch_add(&w->refs, 1);
    int failed;
#ifdef _WIN32
    uintptr_t thread = _beginthreadex(NULL, 0, file_worker, w, 0, NULL);
    failed = !thread;
    if (thread) CloseHandle((HANDLE)thread);
#else
    pthread_t thread;
    pthread_attr_t attr;
    failed = pthread_attr_init(&attr);
    if (!failed) {
        failed = pthread_attr_setdetachstate(&attr, PTHREAD_CREATE_DETACHED);
        if (!failed) failed = pthread_create(&thread, &attr, file_worker, w);
        pthread_attr_destroy(&attr);
    }
#endif
    if (failed) neoclr_file_work_release(w);
    return failed;
}
void neoclr_file_work_cancel(neoclr_file_work *w) { atomic_store_explicit(&w->cancel, 1, memory_order_release); }
int neoclr_file_work_poll(neoclr_file_work *w, int32_t *result) {
    if (!atomic_load_explicit(&w->done, memory_order_acquire)) return 0;
    *result = w->result; return 1;
}
