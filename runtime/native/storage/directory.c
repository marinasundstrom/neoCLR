/* Private macOS JIT and AOT transport. A listing is a managed UTF-8 string of sorted,
 * NUL-terminated names. POSIX names cannot contain NUL. The existing text tag
 * keeps the snapshot traced across the two managed calls. */
#include "../gc/native-gc.h"
#include <dirent.h>
#include <errno.h>
#include <stdlib.h>
#include <string.h>
#include <sys/stat.h>

enum { max_items = 1024, max_bytes = 64 * 1024 };
enum { invalid_path = 1, missing = 2, denied = 3, wrong_kind = 4,
       invalid_range = 7, limit_exceeded = 8, io_failure = 10 };

static int32_t result(uint64_t *out, uint64_t tag, uint64_t value) {
    out[0] = tag;
    out[1] = value;
    return 0;
}

static int storage_errno(int code) {
    switch (code) {
        case ENOENT: return missing;
        case EACCES: case EPERM: return denied;
        case ENOTDIR: case EISDIR: return wrong_kind;
        case EINVAL: return invalid_path;
        default: return io_failure;
    }
}

static int32_t copy_path(const neoclr_aot_text *text, char **copy, int *error) {
    if (!text || text->length >= SIZE_MAX) return 3;
    if (!text->length || memchr(text->bytes, 0, text->length)) {
        *error = invalid_path;
        return 0;
    }
    *copy = malloc(text->length + 1);
    if (!*copy) return 5;
    memcpy(*copy, text->bytes, text->length);
    (*copy)[text->length] = 0;
    return 0;
}

int32_t neoclr_storage_kind_v1(const neoclr_aot_text *path, neoclr_aot_context *ctx, uint64_t *out) {
    if (!ctx || !out) return 3;
    char *name = NULL;
    int error = 0;
    int32_t fault = copy_path(path, &name, &error);
    if (fault) return fault;
    if (error) return result(out, 2, error);
    struct stat info;
    if (stat(name, &info)) error = storage_errno(errno);
    free(name);
    if (error) return result(out, 2, error);
    if (S_ISREG(info.st_mode)) return result(out, 1, 1);
    if (S_ISDIR(info.st_mode)) return result(out, 1, 2);
    return result(out, 2, wrong_kind);
}

static int compare_names(const void *left, const void *right) {
    return strcmp(*(const char *const *)left, *(const char *const *)right);
}

int32_t neoclr_storage_list_v1(const neoclr_aot_text *path, int32_t bound,
                               neoclr_aot_context *ctx, uint64_t *out) {
    if (!ctx || !out) return 3;
    if (bound < 0) return result(out, 2, invalid_range);
    if (bound > max_items) return result(out, 2, limit_exceeded);
    char *name = NULL;
    int error = 0;
    int32_t fault = copy_path(path, &name, &error);
    if (fault) return fault;
    if (error) return result(out, 2, error);
    DIR *dir = opendir(name);
    if (!dir) error = storage_errno(errno);
    free(name);
    if (error) return result(out, 2, error);

    char **names = bound ? calloc((size_t)bound, sizeof(*names)) : NULL;
    if (bound && !names) fault = 5;
    int count = 0;
    size_t bytes = 0;
    while (!fault && !error) {
        errno = 0;
        struct dirent *entry = readdir(dir);
        if (!entry) {
            if (errno) error = storage_errno(errno);
            break;
        }
        if (!strcmp(entry->d_name, ".") || !strcmp(entry->d_name, "..")) continue;
        if (count == bound) { error = limit_exceeded; break; }
        size_t length = strlen(entry->d_name);
        if (!neoclr_text_is_valid_utf8((const unsigned char *)entry->d_name, length)) {
            error = invalid_path;
            break;
        }
        if (length > max_bytes - bytes) { error = limit_exceeded; break; }
        names[count] = strdup(entry->d_name);
        if (!names[count]) { fault = 5; break; }
        count++;
        bytes += length;
    }
    closedir(dir);
    if (!fault && !error) {
        if (count > 1) qsort(names, (size_t)count, sizeof(*names), compare_names);
        neoclr_aot_text *snapshot = NULL;
        fault = neoclr_text_allocate_rooted_values_v1(&ctx->text, bytes + count, NULL, 0, &snapshot);
        if (!fault) {
            size_t offset = 0;
            for (int i = 0; i < count; i++) {
                size_t size = strlen(names[i]) + 1;
                memcpy(snapshot->bytes + offset, names[i], size);
                offset += size;
            }
            result(out, 4, (uintptr_t)snapshot);
        }
    }
    for (int i = 0; i < count; i++) free(names[i]);
    free(names);
    return error ? result(out, 2, error) : fault;
}

int32_t neoclr_storage_names_v1(uint32_t tag, uint64_t value, neoclr_aot_context *ctx, void **out) {
    if (!ctx || !out || tag != 4 || !value) return 3;
    const neoclr_aot_text *snapshot = (const void *)(uintptr_t)value;
    if (snapshot->length > max_bytes + max_items) return 3;
    int count = 0;
    for (size_t offset = 0; offset < snapshot->length;) {
        const unsigned char *start = snapshot->bytes + offset;
        const unsigned char *end = memchr(start, 0, snapshot->length - offset);
        if (!end || end == start || ++count > max_items) return 3;
        offset += (size_t)(end - start) + 1;
    }
    void *array = NULL;
    neoclr_probe_frame frame;
    neoclr_probe_storage roots[] = {{&snapshot, sizeof(snapshot), 0}, {&array, sizeof(array), 0}};
    neoclr_probe_enter_v3(&frame, ctx, 0, roots, 2, "{}", 2);
    int32_t fault = neoclr_allocate_strings_rooted_v1(&ctx->text, count, 0, &array);
    size_t offset = 0;
    for (int i = 0; !fault && i < count; i++) {
        size_t length = strlen((const char *)snapshot->bytes + offset);
        neoclr_aot_text *part = NULL;
        fault = neoclr_text_allocate_rooted_values_v1(&ctx->text, length, NULL, 0, &part);
        if (!fault) {
            memcpy(part->bytes, snapshot->bytes + offset, length);
            ((const neoclr_aot_text **)array)[2 + i] = part;
        }
        offset += length + 1;
    }
    if (!fault) *out = array;
    neoclr_probe_leave_v1(&frame);
    return fault;
}
