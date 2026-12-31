/* Private status/out ABI for UTC timestamps and monotonic elapsed time. */
#if !defined(_WIN32) && !defined(_POSIX_C_SOURCE)
#define _POSIX_C_SOURCE 200809L
#endif
#include <stdint.h>
#include <limits.h>
#include <time.h>

static int32_t clock_ticks(int64_t seconds, long nanos, int64_t *output) {
    if (!output || nanos < 0 || nanos >= 1000000000L) return 3;
    int64_t fraction = nanos / 100;
    if (seconds < -922337203686LL || seconds > 922337203685LL) return 3;
    if (seconds == -922337203686LL) {
        if (fraction < 5224192) return 3;
        *output = INT64_MIN + (fraction - 5224192);
        return 0;
    }
    if (seconds == 922337203685LL && fraction > 4775807) return 3;
    *output = seconds * 10000000LL + fraction;
    return 0;
}

int32_t neoclr_clock_unix_ticks_v1(int64_t *output) {
    if (!output) return 3;
    struct timespec now;
    if (timespec_get(&now, TIME_UTC) != TIME_UTC) return 3;
    return clock_ticks((int64_t)now.tv_sec, now.tv_nsec, output);
}

#ifdef _WIN32
#include <windows.h>

/* The desktop host already imports Kernel32. The mincore umbrella import
 * library would redirect unrelated host imports to additional API sets. */
typedef VOID (WINAPI *precise_clock_fn)(PULONGLONG);
static INIT_ONCE precise_clock_once = INIT_ONCE_STATIC_INIT;
static precise_clock_fn precise_clock;

static BOOL CALLBACK resolve_precise_clock(PINIT_ONCE once, PVOID parameter, PVOID *context) {
    (void)once;
    (void)parameter;
    (void)context;
    HMODULE kernel = GetModuleHandleW(L"kernel32.dll");
    if (kernel) precise_clock = (precise_clock_fn)(void *)GetProcAddress(kernel, "QueryUnbiasedInterruptTimePrecise");
    return TRUE;
}
#endif

int32_t neoclr_clock_monotonic_ticks_v1(int64_t *output) {
    if (!output) return 3;
#ifdef _WIN32
    ULONGLONG ticks;
    if (!InitOnceExecuteOnce(&precise_clock_once, resolve_precise_clock, NULL, NULL) || !precise_clock) return 3;
    precise_clock(&ticks);
    if (ticks > INT64_MAX) return 3;
    *output = (int64_t)ticks;
    return 0;
#else
    struct timespec now;
    if (clock_gettime(CLOCK_MONOTONIC, &now) != 0) return 3;
    return clock_ticks((int64_t)now.tv_sec, now.tv_nsec, output);
#endif
}
