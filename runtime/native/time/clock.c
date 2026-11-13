/* Private status/out ABI for SystemClock's existing UnixTimeTicks service.
 * No allocation, retained pointers, managed roots, or thread attachment. */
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
