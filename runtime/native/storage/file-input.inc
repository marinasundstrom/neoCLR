/* Private synchronous native file provider, included by the invocation host.
 * Handles live in the current scope alongside the other owned I/O resources. */
static _Atomic int32_t next_input_file = 1;

#ifdef _WIN32
#include "windows-input.h"
#include <stdio.h>
static int input_file_error(DWORD error) {
    switch (error) {
        case ERROR_FILE_NOT_FOUND: case ERROR_PATH_NOT_FOUND: return 2;
        case ERROR_ACCESS_DENIED: case ERROR_SHARING_VIOLATION: return 3;
        case ERROR_INVALID_NAME: case ERROR_BAD_PATHNAME:
        case ERROR_FILENAME_EXCED_RANGE: case ERROR_INVALID_PARAMETER: return 1;
        case ERROR_DIRECTORY: return 4;
        case ERROR_TOO_MANY_OPEN_FILES: return 8;
        default: return 10;
    }
}
static int input_file_release(HANDLE file) {
    return CloseHandle(file) ? 0 : input_file_error(GetLastError());
}
#else
#include <errno.h>
#include <fcntl.h>
#include <sys/stat.h>
#include <unistd.h>


static int input_file_error(int error) {
    switch (error) {
        case ENOENT: return 2;
        case EACCES: case EPERM: return 3;
        case ENOTDIR: case EISDIR: return 4;
        case EMFILE: case ENFILE: return 8;
        default: return 10;
    }
}

static int input_file_release(int file) {
    return close(file) ? input_file_error(errno) : 0;
}
#endif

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
#ifdef _WIN32
    DWORD code = ERROR_SUCCESS;
    int32_t fault = 0;
    HANDLE fd = windows_open_input(path, &code, &fault);
    if (fd == INVALID_HANDLE_VALUE) return fault ? fault : publish(out, 2, input_file_error(code));
    BY_HANDLE_FILE_INFORMATION info = {0};
    int error = 0;
    if (GetFileType(fd) != FILE_TYPE_DISK) error = 4;
    else if (!GetFileInformationByHandle(fd, &info)) error = input_file_error(GetLastError());
    else if (info.dwFileAttributes & FILE_ATTRIBUTE_DIRECTORY) error = 4;
    else if (info.nFileSizeHigh > INT32_MAX) error = 10;
    if (error) { CloseHandle(fd); return publish(out, 2, error); }
    scope->input_files[slot].length = ((int64_t)info.nFileSizeHigh << 32) | info.nFileSizeLow;
    scope->input_files[slot].modified_filetime =
        ((uint64_t)info.ftLastWriteTime.dwHighDateTime << 32) | info.ftLastWriteTime.dwLowDateTime;
#else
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
    scope->input_files[slot].length = info.st_size;
#ifdef __APPLE__
    struct timespec modified = info.st_mtimespec;
#else
    struct timespec modified = info.st_mtim;
#endif
    scope->input_files[slot].modified_seconds = modified.tv_sec;
    scope->input_files[slot].modified_nanos = modified.tv_nsec;
#endif
    int32_t id = atomic_load(&next_input_file);
    while (id < INT32_MAX && !atomic_compare_exchange_weak(&next_input_file, &id, id + 1)) {}
    if (id == INT32_MAX) { input_file_release(fd); return publish(out, 2, 8); }
    scope->input_files[slot].id = id;
    scope->input_files[slot].descriptor = fd;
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
#ifdef _WIN32
    uint64_t stamp = scope->input_files[slot].modified_filetime;
    const uint64_t epoch = UINT64_C(116444736000000000);
    if (stamp > epoch + INT64_MAX) return publish(out, 2, 10);
    uint64_t ticks = stamp - epoch;
#else
    __int128 ticks = (__int128)scope->input_files[slot].modified_seconds * 10000000 +
                     scope->input_files[slot].modified_nanos / 100;
    if (ticks > INT64_MAX || ticks < INT64_MIN) return publish(out, 2, 10);
#endif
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
#ifdef _WIN32
    DWORD n = 0;
    if (!ReadFile(scope->input_files[slot].descriptor, access.bytes, (DWORD)access.count, &n, NULL))
        return publish(out, 2, input_file_error(GetLastError()));
#else
    ssize_t n;
    do { n = read(scope->input_files[slot].descriptor, access.bytes, access.count); }
    while (n < 0 && errno == EINTR);
    if (n < 0) return publish(out, 2, input_file_error(errno));
#endif
    if (access.initialized && n) memset(access.initialized, 1, (size_t)n);
    return publish(out, 1, (uint64_t)n);
}

static int32_t input_file_position(int32_t id, int64_t position, int mode, neoclr_aot_context *ctx, void *out) {
    neoclr_socket_scope *scope = find_scope(ctx);
    if (!scope || !out) return 3;
    int slot = input_file_slot(scope, id);
    if (id <= 0 || slot < 0) return publish(out, 2, 6);
    if (position < 0) return publish(out, 2, 7);
#ifdef _WIN32
    LARGE_INTEGER distance, actual;
    distance.QuadPart = position;
    if (!SetFilePointerEx(scope->input_files[slot].descriptor, distance, &actual,
                          mode == SEEK_SET ? FILE_BEGIN : FILE_CURRENT))
        return publish(out, 2, input_file_error(GetLastError()));
    int64_t result = actual.QuadPart;
#else
    off_t result = lseek(scope->input_files[slot].descriptor, position, mode);
    if (result < 0) return publish(out, 2, input_file_error(errno));
#endif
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
    int error = input_file_release(scope->input_files[slot].descriptor);
    if (error) return publish(out, 2, error);
    return publish(out, 1, 0);
}
