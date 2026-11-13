#include "file-output.h"
#include <errno.h>
#include <fcntl.h>
#include <stdlib.h>
#include <string.h>
#include <sys/stat.h>
#include <limits.h>
#ifdef _WIN32
#include <windows.h>
#include <io.h>
#else
#include <unistd.h>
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
    const neoclr_aot_text *text, int32_t limit, int32_t *output, int append) {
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
    fd = _wopen(wide, _O_WRONLY | _O_CREAT | _O_BINARY | (append ? _O_APPEND : 0), _S_IREAD | _S_IWRITE);
    free(wide);
#else
    do { fd = open(name, O_WRONLY | O_CREAT | (append ? O_APPEND | O_NONBLOCK : 0), 0666); } while (fd < 0 && errno == EINTR);
#endif
    int saved_error = errno;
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
#ifdef _WIN32
            size_t remaining = (size_t)text->length - offset;
            int count = _write(fd, text->bytes + offset, (unsigned int)(remaining > INT_MAX ? INT_MAX : remaining));
#else
            ssize_t count = write(fd, text->bytes + offset, (size_t)text->length - offset);
#endif
            if (count < 0 && errno == EINTR) continue;
            if (count <= 0) { status = count < 0 ? io_status(errno) : 6; break; }
            offset += (size_t)count;
        }
    }
    /* Like std::fs::File's Write::flush, no fsync/durability guarantee is added.
     * A failed close is not retried: the descriptor may already have been released. */
#ifdef _WIN32
    (void)_close(fd);
#else
    (void)close(fd);
#endif
    *output = status;
    return 0;
}

int32_t neoclr_file_write_utf8_v1(const neoclr_aot_text *path,
    const neoclr_aot_text *text, int32_t limit, int32_t *output) {
    return output_utf8(path, text, limit, output, 0);
}
int32_t neoclr_file_append_utf8_v1(const neoclr_aot_text *path,
    const neoclr_aot_text *text, int32_t limit, int32_t *output) {
    return output_utf8(path, text, limit, output, 1);
}
