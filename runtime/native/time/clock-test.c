#include "clock.c"
#include <assert.h>

int main(void) {
    int64_t value = 123;
    assert(clock_ticks(0, 0, &value) == 0 && value == 0);
    assert(clock_ticks(0, 199, &value) == 0 && value == 1);
    assert(clock_ticks(-1, 999999999, &value) == 0 && value == -1);
    assert(clock_ticks(-922337203686LL, 522419200, &value) == 0 && value == INT64_MIN);
    assert(clock_ticks(922337203685LL, 477580799, &value) == 0 && value == INT64_MAX);
    value = 123;
    assert(clock_ticks(-922337203686LL, 522419199, &value) == 3 && value == 123);
    assert(clock_ticks(922337203685LL, 477580800, &value) == 3 && value == 123);
    assert(clock_ticks(INT64_MIN, 0, &value) == 3 && value == 123);
    assert(clock_ticks(INT64_MAX, 0, &value) == 3 && value == 123);
    assert(clock_ticks(0, -1, &value) == 3 && value == 123);
    assert(clock_ticks(0, 1000000000, &value) == 3 && value == 123);
    assert(clock_ticks(0, 0, 0) == 3);
    assert(neoclr_clock_unix_ticks_v1(0) == 3);
    assert(neoclr_clock_unix_ticks_v1(&value) == 0 && value > 0);
    int64_t later;
    assert(neoclr_clock_monotonic_ticks_v1(NULL) == 3);
    assert(neoclr_clock_monotonic_ticks_v1(&value) == 0);
    assert(neoclr_clock_monotonic_ticks_v1(&later) == 0 && later >= value);
    return 0;
}
