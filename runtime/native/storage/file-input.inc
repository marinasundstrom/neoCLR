/* Private synchronous macOS JIT and AOT file provider, included by the invocation host.
 * Handles live in the current scope alongside the other owned I/O resources. */
#include <errno.h>
#include <fcntl.h>
#include <sys/stat.h>
#include <unistd.h>

static _Atomic int32_t next_input_file = 1;

static int input_file_error(int error) {
    switch (error) {
        case ENOENT: return 2;
        case EACCES: case EPERM: return 3;
        case ENOTDIR: case EISDIR: return 4;
        case EMFILE: case ENFILE: return 8;
        default: return 10;
    }
}

static int input_file_slot(neoclr_socket_scope *scope, int32_t id) {
    for (int i = 0; i < 64; ++i)
        if (scope->input_files[i].id == id) return i;
    return -1;
}

int32_t neoclr_input_file_open_v1(const neoclr_aot_text *path, neoclr_aot_context *ctx, void *out) {
    neoclr_socket_scope *scope = find_scope(ctx);
    if (!scope || !out || !path || path->length >= SIZE_MAX) return 3;
    if (!path->length || memchr(path->bytes, 0, path->length)) return publish(out, 2, 1);
    int slot = input_file_slot(scope, 0);
    if (slot < 0) return publish(out, 2, 8);
    char *name = malloc(path->length + 1);
    if (!name) return 5;
    memcpy(name, path->bytes, path->length);
    name[path->length] = 0;
    int fd = open(name, O_RDONLY | O_NONBLOCK | O_CLOEXEC);
    int error = errno;
    free(name);
    if (fd < 0) return publish(out, 2, input_file_error(error));
    struct stat info;
    error = fstat(fd, &info) ? input_file_error(errno) : S_ISREG(info.st_mode) ? 0 : 4;
    if (error) { close(fd); return publish(out, 2, error); }
    int32_t id = atomic_load(&next_input_file);
    while (id < INT32_MAX && !atomic_compare_exchange_weak(&next_input_file, &id, id + 1)) {}
    if (id == INT32_MAX) { close(fd); return publish(out, 2, 8); }
    scope->input_files[slot].id = id;
    scope->input_files[slot].descriptor = fd;
    scope->input_files[slot].length = info.st_size;
#ifdef __APPLE__
    struct timespec modified = info.st_mtimespec;
#else
    struct timespec modified = info.st_mtim;
#endif
    scope->input_files[slot].modified_seconds = modified.tv_sec;
    scope->input_files[slot].modified_nanos = modified.tv_nsec;
    return publish(out, 1, id);
}

int32_t neoclr_input_file_open_length_v1(int32_t id, neoclr_aot_context *ctx, void *out) {
    neoclr_socket_scope *scope = find_scope(ctx);
    if (!scope || !out) return 3;
    int slot = input_file_slot(scope, id);
    if (id <= 0 || slot < 0) return publish(out, 2, 6);
    return publish(out, 5, scope->input_files[slot].length);
}

int32_t neoclr_input_file_open_modified_v1(int32_t id, neoclr_aot_context *ctx, void *out) {
    neoclr_socket_scope *scope = find_scope(ctx);
    if (!scope || !out) return 3;
    int slot = input_file_slot(scope, id);
    if (id <= 0 || slot < 0) return publish(out, 2, 6);
    __int128 ticks = (__int128)scope->input_files[slot].modified_seconds * 10000000 +
                     scope->input_files[slot].modified_nanos / 100;
    if (ticks > INT64_MAX || ticks < INT64_MIN) return publish(out, 2, 10);
    return publish(out, 5, (uint64_t)ticks);
}

int32_t neoclr_input_file_read_v1(int32_t id, void *owner, int32_t offset, int32_t count,
                                  neoclr_aot_context *ctx, void *out) {
    neoclr_socket_scope *scope = find_scope(ctx);
    if (!scope || !out) return 3;
    int slot = input_file_slot(scope, id);
    if (id <= 0 || slot < 0) return publish(out, 2, 6);
    neoclr_byte_view view;
    int32_t fault = neoclr_byte_view_create_v1(ctx, owner, offset, count, NEOCLR_VIEW_MEMORY, &view);
    if (fault) return fault;
    if (count > 65536) return publish(out, 2, 8);
    neoclr_byte_access access;
    fault = neoclr_byte_view_access_v1(ctx, &view, 1, &access);
    if (fault) return fault;
    ssize_t n;
    do { n = read(scope->input_files[slot].descriptor, access.bytes, access.count); }
    while (n < 0 && errno == EINTR);
    if (n < 0) return publish(out, 2, input_file_error(errno));
    if (access.initialized && n) memset(access.initialized, 1, (size_t)n);
    return publish(out, 1, (uint64_t)n);
}

static int32_t input_file_position(int32_t id, int64_t position, int mode, neoclr_aot_context *ctx, void *out) {
    neoclr_socket_scope *scope = find_scope(ctx);
    if (!scope || !out) return 3;
    int slot = input_file_slot(scope, id);
    if (id <= 0 || slot < 0) return publish(out, 2, 6);
    if (position < 0) return publish(out, 2, 7);
    off_t result = lseek(scope->input_files[slot].descriptor, position, mode);
    if (result < 0) return publish(out, 2, input_file_error(errno));
    return publish(out, 5, (uint64_t)result);
}

int32_t neoclr_input_file_seek_v1(int32_t id, int64_t position, neoclr_aot_context *ctx, void *out) {
    return input_file_position(id, position, SEEK_SET, ctx, out);
}

int32_t neoclr_input_file_position_v1(int32_t id, neoclr_aot_context *ctx, void *out) {
    return input_file_position(id, 0, SEEK_CUR, ctx, out);
}

int32_t neoclr_input_file_close_v1(int32_t id, neoclr_aot_context *ctx, void *out) {
    neoclr_socket_scope *scope = find_scope(ctx);
    if (!scope || !out) return 3;
    int slot = input_file_slot(scope, id);
    if (id <= 0 || slot < 0) return publish(out, 2, 6);
    scope->input_files[slot].id = 0;
    if (close(scope->input_files[slot].descriptor)) return publish(out, 2, input_file_error(errno));
    return publish(out, 1, 0);
}
