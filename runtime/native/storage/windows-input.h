#pragma once
#include <windows.h>
#include <stdlib.h>
#include <limits.h>

static HANDLE windows_open_input(const neoclr_aot_text *path, DWORD *error, int32_t *fault) {
    if (path->length > (uint64_t)INT_MAX) { *error = ERROR_INVALID_NAME; return INVALID_HANDLE_VALUE; }
    int count = MultiByteToWideChar(CP_UTF8, MB_ERR_INVALID_CHARS,
        (const char *)path->bytes, (int)path->length, NULL, 0);
    if (!count) { *error = ERROR_INVALID_NAME; return INVALID_HANDLE_VALUE; }
    wchar_t *name = malloc(((size_t)count + 1) * sizeof(wchar_t));
    if (!name) { *fault = 5; return INVALID_HANDLE_VALUE; }
    if (MultiByteToWideChar(CP_UTF8, MB_ERR_INVALID_CHARS,
        (const char *)path->bytes, (int)path->length, name, count) != count) {
        free(name); *error = ERROR_INVALID_NAME; return INVALID_HANDLE_VALUE;
    }
    name[count] = 0;
    HANDLE file = CreateFileW(name, GENERIC_READ,
        FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE, NULL,
        OPEN_EXISTING, FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_SEQUENTIAL_SCAN, NULL);
    DWORD code = GetLastError();
    free(name);
    if (file == INVALID_HANDLE_VALUE) *error = code;
    return file;
}
