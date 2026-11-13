#include "platform.h"
#include <stdio.h>
#include <string.h>
#ifdef _WIN32
#include <windows.h>
#include <wchar.h>
#else
#include <sys/utsname.h>
#endif
#ifdef __APPLE__
#include <sys/sysctl.h>
#include <TargetConditionals.h>
#endif
#ifdef __ANDROID__
#include <sys/system_properties.h>
#endif

static int copy_text(char *out, size_t capacity, const char *text) {
    size_t length = strlen(text);
    if (length >= capacity) return -1;
    memcpy(out, text, length + 1);
    return (int)length;
}
static const char *process_architecture(void) {
#if defined(__aarch64__) || defined(_M_ARM64)
    return "arm64";
#elif defined(__x86_64__) || defined(_M_X64)
    return "x64";
#elif defined(__i386__) || defined(_M_IX86)
    return "x86";
#elif defined(__arm__) || defined(_M_ARM)
    return "arm";
#elif defined(__riscv) && __riscv_xlen == 64
    return "riscv64";
#else
    return "unknown";
#endif
}
#ifndef _WIN32
static const char *normalize_architecture(const char *name) {
    if (!strcmp(name, "x86_64") || !strcmp(name, "amd64")) return "x64";
    if (!strcmp(name, "aarch64") || !strcmp(name, "arm64")) return "arm64";
    if (!strcmp(name, "i386") || !strcmp(name, "i686")) return "x86";
    if (!strncmp(name, "armv", 4)) return "arm";
    return name;
}

#endif

int neoclr_platform_info(int selector, char *out, size_t capacity) {
    if (!out || capacity < 1) return -1;
    out[0] = 0;
    if (selector == 0) {
#if defined(__ANDROID__)
        return copy_text(out, capacity, "android");
#elif defined(_WIN32)
        return copy_text(out, capacity, "windows");
#elif defined(__APPLE__) && TARGET_OS_IOS
        return copy_text(out, capacity, "ios");
#elif defined(__APPLE__) && TARGET_OS_OSX
        return copy_text(out, capacity, "macos");
#elif defined(__linux__)
        return copy_text(out, capacity, "linux");
#else
        return copy_text(out, capacity, "other");
#endif
    }
    /* Distribution metadata is optional. No guessing from the kernel version. */
    if (selector == 2 || selector == 3) return 0;
    if (selector == 4) return copy_text(out, capacity, process_architecture());
    if (selector == 6) {
#ifdef _WIN32
        return copy_text(out, capacity, "\r\n");
#else
        return copy_text(out, capacity, "\n");
#endif
    }
    if (selector == 5) {
#ifdef _WIN32
        SYSTEM_INFO info;
        GetNativeSystemInfo(&info);
        const char *name = "unknown";
        switch (info.wProcessorArchitecture) {
            case PROCESSOR_ARCHITECTURE_AMD64: name = "x64"; break;
            case PROCESSOR_ARCHITECTURE_INTEL: name = "x86"; break;
            case PROCESSOR_ARCHITECTURE_ARM: name = "arm"; break;
            case PROCESSOR_ARCHITECTURE_ARM64: name = "arm64"; break;
        }
        return copy_text(out, capacity, name);
#else
#ifdef __APPLE__
        int arm64 = 0;
        size_t length = sizeof(arm64);
        if (sysctlbyname("hw.optional.arm64", &arm64, &length, NULL, 0) == 0 && arm64)
            return copy_text(out, capacity, "arm64");
#endif
        struct utsname info;
        if (uname(&info)) return -1;
        return copy_text(out, capacity, normalize_architecture(info.machine));
#endif
    }
    if (selector == 1) {
#ifndef _WIN32
        struct utsname info;
        if (uname(&info)) return -1;
        return copy_text(out, capacity, info.release);
#else
        return -1;
#endif
    }
#ifdef __ANDROID__
    if (selector == 14) {
        char value[PROP_VALUE_MAX];
        if (__system_property_get("ro.build.version.sdk", value) <= 0) return -1;
        return copy_text(out, capacity, value);
    }
#endif
    if (selector >= 10 && selector <= 13) {
        unsigned parts[4] = {0, 0, 0, 0};
#ifdef _WIN32
        typedef LONG (WINAPI *version_fn)(OSVERSIONINFOW *);
        HMODULE module = GetModuleHandleW(L"ntdll.dll");
        version_fn get_version = module ? (version_fn)(void *)GetProcAddress(module, "RtlGetVersion") : NULL;
        OSVERSIONINFOW version;
        memset(&version, 0, sizeof(version));
        version.dwOSVersionInfoSize = sizeof(version);
        if (!get_version || get_version(&version) != 0) return -1;
        parts[0] = version.dwMajorVersion;
        parts[1] = version.dwMinorVersion;
        parts[2] = version.dwBuildNumber;
#elif defined(__APPLE__)
        char version[256];
        size_t length = sizeof(version);
        if (sysctlbyname("kern.osproductversion", version, &length, NULL, 0) || !length || length > sizeof(version)) return -1;
        version[sizeof(version) - 1] = 0;
        if (sscanf(version, "%u.%u.%u", &parts[0], &parts[1], &parts[2]) < 2) return -1;
#else
        return -1;
#endif
        int written = snprintf(out, capacity, "%u", parts[selector - 10]);
        return written < 0 || (size_t)written >= capacity ? -1 : written;
    }
    return -1;
}

/* Owned UTF-8 name=value\0 records; callers must release with snapshot_free.
 * No fixed environment-size cap. Concurrent external environment mutation is unsupported. */
#include <stdlib.h>
#include <stdint.h>
#include <limits.h>
#ifndef _WIN32
#ifdef __APPLE__
#include <crt_externs.h>
#else
extern char **environ;
#endif
#endif
static int valid_utf8(const unsigned char *s, size_t n) {
    size_t i = 0;
    while (i < n) {
        uint32_t c = s[i++], min = 0;
        int extra;
        if (c < 0x80) continue;
        if (c >= 0xc2 && c <= 0xdf) { c &= 31; extra = 1; min = 0x80; }
        else if (c >= 0xe0 && c <= 0xef) { c &= 15; extra = 2; min = 0x800; }
        else if (c >= 0xf0 && c <= 0xf4) { c &= 7; extra = 3; min = 0x10000; }
        else return 0;
        while (extra--) {
            if (i == n || (s[i] & 0xc0) != 0x80) return 0;
            c = (c << 6) | (s[i++] & 63);
        }
        if (c < min || c > 0x10ffff || (c >= 0xd800 && c <= 0xdfff)) return 0;
    }
    return 1;
}
static int append_environment(char **data, size_t *size, const char *entry, size_t length) {
    /* Windows drive-current-directory pseudo variables are not application variables. */
    if (!length || entry[0] == '=' || !memchr(entry, '=', length)) return 0;
    if (!valid_utf8((const unsigned char *)entry, length) || length >= SIZE_MAX - *size) return -1;
    char *next = realloc(*data, *size + length + 1);
    if (!next) return -1;
    memcpy(next + *size, entry, length);
    next[*size + length] = 0;
    *data = next;
    *size += length + 1;
    return 0;
}
int neoclr_environment_snapshot(char **output, size_t *length) {
    if (!output || !length) return -1;
    char *data = NULL;
    size_t size = 0;
    int status = 0;
#ifdef _WIN32
    wchar_t *block = GetEnvironmentStringsW();
    if (!block) return -1;
    for (const wchar_t *p = block; *p; p += wcslen(p) + 1) {
        int count = WideCharToMultiByte(CP_UTF8, WC_ERR_INVALID_CHARS, p, -1, NULL, 0, NULL, NULL);
        if (!count) { status = -1; break; }
        char *entry = malloc((size_t)count);
        if (!entry) { status = -1; break; }
        if (!WideCharToMultiByte(CP_UTF8, WC_ERR_INVALID_CHARS, p, -1, entry, count, NULL, NULL)) status = -1;
        else status = append_environment(&data, &size, entry, (size_t)count - 1);
        free(entry);
        if (status) break;
    }
    FreeEnvironmentStringsW(block);
#else
#ifdef __APPLE__
    char **entries = *_NSGetEnviron();
#else
    char **entries = environ;
#endif
    for (char **p = entries; p && *p; ++p) {
        status = append_environment(&data, &size, *p, strlen(*p));
        if (status) break;
    }
#endif
    if (status) { free(data); return -1; }
    *output = data;
    *length = size;
    return 0;
}
void neoclr_environment_snapshot_free(char *data) { free(data); }
