#include "text-arena.h"
#ifdef NEOCLR_NATIVE_GC
#include "native-gc.h"
#endif
#include <string.h>
#define CHECK(test) do { if (!(test)) return __LINE__; } while (0)
int main(void) {
    uint64_t buffer[129];
    buffer[128] = UINT64_C(0x1122334455667788);
    neoclr_aot_context c = {.text = {(unsigned char *)buffer, 1024, 0}};
    void *result = (void *)(uintptr_t)1;
    CHECK(neoclr_reserve_records_v1(&c.text, -1, 1, &result) == 3);
    CHECK(neoclr_reserve_records_v1(&c.text, 65537, 1, &result) == 7);
    CHECK(neoclr_reserve_records_v1(&c.text, 1, 0, &result) == 3);
    CHECK(neoclr_reserve_records_v1(&c.text, 1, NEOCLR_NATIVE_LAYOUT_LANES + 1, &result) == 3);
    CHECK(neoclr_reserve_records_v1(NULL, 1, 1, &result) == 3);
    CHECK(neoclr_reserve_records_v1(&c.text, 1, 1, NULL) == 3);
    CHECK(result == (void *)(uintptr_t)1 && !c.text.used);
    c.text.capacity = 40;
    CHECK(neoclr_reserve_records_v1(&c.text, 2, 3, &result) == 5);
    CHECK(result == (void *)(uintptr_t)1 && !c.text.used);
    c.text.capacity = 1024;
    CHECK(!neoclr_reserve_records_v1(&c.text, 2, 3, &result));
    uint64_t *records = result;
    CHECK(records[0] == UINT64_C(0x80000005) && records[1] == 2 && records[2] == 3);
    for (unsigned i = 24; i < 74; i++) CHECK(!((unsigned char *)records)[i]);
#ifdef NEOCLR_NATIVE_GC
    void *live, *dead;
    CHECK(!neoclr_gc_allocate_v1(&c.text, 16, NEOCLR_GC_OBJECT, &live));
    CHECK(!neoclr_gc_allocate_v1(&c.text, 16, NEOCLR_GC_OBJECT, &dead));
    records[3] = 42; records[4] = (uintptr_t)live; records[7] = (uintptr_t)dead;
    ((unsigned char *)records)[72] = 1; /* Element one remains uninitialized. */
    uint64_t root = (uintptr_t)records;
    neoclr_probe_storage slot = {&root, 8, 0};
    neoclr_probe_frame frame = {.context = &c, .storage = &slot, .storage_count = 1};
    CHECK(!neoclr_gc_collect_v1(&c, &frame));
    CHECK(neoclr_gc_statistics_v1().reclaimed_allocations == 1);
    CHECK(records[3] == 42 && records[4] == (uintptr_t)live);
    for (unsigned test = 0; test < 5; test++) {
        uint64_t original[] = {records[0], records[1], records[2]};
        if (test == 0) records[0] = 0;
        if (test == 1) records[1] = 65537;
        if (test == 2) records[1] = 3; /* Extent exceeds this allocation. */
        if (test == 3) records[2] = 0;
        if (test == 4) records[2] = 129;
        uint64_t collections = neoclr_gc_statistics_v1().collections;
        CHECK(neoclr_gc_collect_v1(&c, &frame) == 3);
        CHECK(neoclr_gc_statistics_v1().collections == collections);
        memcpy(records, original, sizeof(original));
        CHECK(!neoclr_gc_collect_v1(&c, &frame));
    }
    records[4] = 0;
    CHECK(!neoclr_gc_collect_v1(&c, &frame));
    CHECK(neoclr_gc_statistics_v1().reclaimed_allocations == 2);
    root = 0;
    CHECK(!neoclr_gc_collect_v1(&c, &frame) && !c.text.used);
#endif
    uint64_t wide_buffer[513] = {0};
    wide_buffer[512] = UINT64_C(0x8877665544332211);
    neoclr_aot_context wide_context = {.text = {(unsigned char *)wide_buffer, 4096, 0}};
    void *wide_result = NULL;
    CHECK(!neoclr_reserve_records_v1(&wide_context.text, 2, 128, &wide_result));
    uint64_t *wide = wide_result;
    CHECK(wide[1] == 2 && wide[2] == 128);
    for (unsigned i = 24; i < 2074; i++) CHECK(!((unsigned char *)wide)[i]);
#ifdef NEOCLR_NATIVE_GC
    uint64_t reclaimed_before = neoclr_gc_statistics_v1().reclaimed_allocations;
    void *wide_live, *wide_dead;
    CHECK(!neoclr_gc_allocate_v1(&wide_context.text, 16, NEOCLR_GC_OBJECT, &wide_live));
    CHECK(!neoclr_gc_allocate_v1(&wide_context.text, 16, NEOCLR_GC_OBJECT, &wide_dead));
    wide[130] = (uintptr_t)wide_dead; /* Uninitialized first element. */
    wide[258] = (uintptr_t)wide_live; /* Last lane of second element. */
    ((unsigned char *)wide)[2073] = 1;
    uint64_t wide_root = (uintptr_t)wide;
    neoclr_probe_storage wide_slot = {&wide_root, 8, 0};
    neoclr_probe_frame wide_frame = {.context = &wide_context, .storage = &wide_slot, .storage_count = 1};
    CHECK(!neoclr_gc_collect_v1(&wide_context, &wide_frame));
    CHECK(neoclr_gc_statistics_v1().reclaimed_allocations == reclaimed_before + 1);
    wide[258] = 0;
    CHECK(!neoclr_gc_collect_v1(&wide_context, &wide_frame));
    CHECK(neoclr_gc_statistics_v1().reclaimed_allocations == reclaimed_before + 2);
#endif
    CHECK(wide_buffer[512] == UINT64_C(0x8877665544332211));
    uint64_t default_buffer[129] = {0};
    default_buffer[128] = UINT64_C(0x1234567887654321);
    neoclr_aot_context defaults = {.text = {(unsigned char *)default_buffer, 1024, 0}};
    void *references = (void *)(uintptr_t)123;
    CHECK(neoclr_allocate_references_v1(&defaults.text, -1, &references) == 3);
    CHECK(neoclr_allocate_references_v1(&defaults.text, 65537, &references) == 7);
    CHECK(neoclr_allocate_references_v1(&defaults.text, 65536, &references) == 5);
    CHECK(neoclr_allocate_references_v1(&defaults.text, 1, NULL) == 3);
    CHECK(neoclr_allocate_references_v1(NULL, 1, &references) == 3);
    CHECK(references == (void *)(uintptr_t)123 && !defaults.text.used);
    CHECK(!neoclr_allocate_references_v1(&defaults.text, 0, &references));
    CHECK(((uint64_t *)references)[1] == 0);
    CHECK(!neoclr_allocate_references_v1(&defaults.text, 2, &references));
    uint64_t *slots = references;
    CHECK(slots[1] == 2 && slots[2] == 1 && !slots[3] && !slots[4]);
    CHECK(((unsigned char *)slots)[40] == 1 && ((unsigned char *)slots)[41] == 1);
#ifdef NEOCLR_NATIVE_GC
    void *child;
    CHECK(!neoclr_gc_allocate_v1(&defaults.text, 16, NEOCLR_GC_OBJECT, &child));
    slots[3] = (uintptr_t)child;
    uint64_t array_root = (uintptr_t)slots;
    neoclr_probe_storage array_slot = {&array_root, 8, 0};
    neoclr_probe_frame array_frame = {.context = &defaults, .storage = &array_slot, .storage_count = 1};
    CHECK(!neoclr_gc_collect_v1(&defaults, &array_frame));
    uint64_t before_clear = neoclr_gc_statistics_v1().reclaimed_allocations;
    slots[3] = 0;
    CHECK(!neoclr_gc_collect_v1(&defaults, &array_frame));
    CHECK(neoclr_gc_statistics_v1().reclaimed_allocations == before_clear + 1);
    array_root = 0;
    CHECK(!neoclr_gc_collect_v1(&defaults, &array_frame) && !defaults.text.used);
#endif
    CHECK(default_buffer[128] == UINT64_C(0x1234567887654321));
    uint64_t value_buffer[129];
    memset(value_buffer, 0xa5, sizeof(value_buffer));
    value_buffer[128] = UINT64_C(0x5566778811223344);
    neoclr_aot_context value_defaults = {.text = {(unsigned char *)value_buffer, 1024, 0}};
    void *values = (void *)(uintptr_t)123;
    CHECK(neoclr_allocate_records_v1(&value_defaults.text, -1, 3, &values) == 3);
    CHECK(neoclr_allocate_records_v1(&value_defaults.text, 65537, 3, &values) == 7);
    CHECK(neoclr_allocate_records_v1(&value_defaults.text, 65536, 3, &values) == 5);
    CHECK(neoclr_allocate_records_v1(&value_defaults.text, 1, 0, &values) == 3);
    CHECK(neoclr_allocate_records_v1(&value_defaults.text, 1, NEOCLR_NATIVE_LAYOUT_LANES + 1, &values) == 3);
    CHECK(neoclr_allocate_records_v1(&value_defaults.text, 1, 3, NULL) == 3);
    CHECK(neoclr_allocate_records_v1(NULL, 1, 3, &values) == 3);
    CHECK(values == (void *)(uintptr_t)123 && !value_defaults.text.used);
    CHECK(!neoclr_allocate_records_v1(&value_defaults.text, 0, 3, &values));
    CHECK(((uint64_t *)values)[1] == 0);
    CHECK(!neoclr_allocate_records_v1(&value_defaults.text, 2, 3, &values));
    uint64_t *value_slots = values;
    CHECK(value_slots[1] == 2 && value_slots[2] == 3);
    for (unsigned i = 3; i < 9; i++) CHECK(value_slots[i] == 0);
    CHECK(((unsigned char *)values)[72] == 1 && ((unsigned char *)values)[73] == 1);
    CHECK(value_buffer[128] == UINT64_C(0x5566778811223344));
#ifdef NEOCLR_NATIVE_GC
    CHECK(!neoclr_gc_collect_v1(&value_defaults, NULL) && !value_defaults.text.used);
#endif
    return buffer[128] == UINT64_C(0x1122334455667788) ? 0 : 1;
}
