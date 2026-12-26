/* Private matched floating text adapters; conversion uses bounded stack storage. */
#include "memory-views.h"
#include <string.h>
extern int32_t neoclr_text_allocate_v1(neoclr_aot_text_arena *, uint64_t, neoclr_aot_text **);

typedef int32_t float_renderer(double, int32_t, int32_t, int32_t, int32_t, unsigned char *, size_t, size_t *);
extern float_renderer neoclr_format_float_bytes_v1;
extern float_renderer neoclr_format_grouped_float_bytes_v1;

static int32_t floating_format(float_renderer *render, double value, int32_t single, int32_t arg1, int32_t arg2, int32_t arg3,
    neoclr_aot_text_arena *arena, const neoclr_aot_text **output, int rooted) {
    if (!arena || !output) return 3;
    unsigned char buffer[1200]; size_t length = 0;
    int32_t status = render(value, single, arg1, arg2, arg3, buffer, sizeof(buffer), &length);
    if (status) return status;
    neoclr_aot_text *result;
    status = rooted ? neoclr_text_allocate_rooted_values_v1(arena, length, NULL, 0, &result)
                    : neoclr_text_allocate_v1(arena, length, &result);
    if (status) return status;
    memcpy(result->bytes, buffer, length);
    *output = result;
    return 0;
}
#define FLOAT_FORMAT(name, type, single, render) \
int32_t neoclr_##name##_format_v1(type value, int32_t a, int32_t b, int32_t c, neoclr_aot_text_arena *arena, const neoclr_aot_text **output) { return floating_format(render, value, single, a, b, c, arena, output, 0); } \
int32_t neoclr_##name##_format_rooted_v1(type value, int32_t a, int32_t b, int32_t c, neoclr_aot_text_arena *arena, const neoclr_aot_text **output) { return floating_format(render, value, single, a, b, c, arena, output, 1); }
FLOAT_FORMAT(single, float, 1, neoclr_format_float_bytes_v1)
FLOAT_FORMAT(double, double, 0, neoclr_format_float_bytes_v1)
FLOAT_FORMAT(single_grouped, float, 1, neoclr_format_grouped_float_bytes_v1)
FLOAT_FORMAT(double_grouped, double, 0, neoclr_format_grouped_float_bytes_v1)
#undef FLOAT_FORMAT

extern int32_t neoclr_format_localized_float_bytes_v1(double, int32_t, int32_t, int32_t,
    int32_t, int32_t, unsigned char *, size_t, size_t *);

/* Return the new cursor or minus the required byte count. Validate the entire array
 * window before copying or marking initialization bits. No allocation or safepoint. */
int32_t neoclr_try_write_floating_v1(neoclr_aot_context *context, double value,
    int32_t single, int32_t code, int32_t precision, int32_t secondary, int32_t punctuation,
    void *array, int32_t offset, int32_t *end) {
    if (!array || !end || offset < 0) return NEOCLR_AOT_FAULT_RUNTIME_ERROR;
    unsigned char buffer[1200];
    size_t length = 0;
    int32_t status = neoclr_format_localized_float_bytes_v1(value, single, code, precision,
        secondary, punctuation, buffer, sizeof(buffer), &length);
    if (status) return status;
    neoclr_byte_view view = {array, (uint32_t)offset, (uint32_t)length, NEOCLR_VIEW_SLICE};
    neoclr_byte_access access;
    status = neoclr_byte_view_access_v1(context, &view, 1, &access);
    if (status == NEOCLR_AOT_FAULT_INDEX_OUT_OF_RANGE) {
        *end = -(int32_t)length;
        return 0;
    }
    if (status) return status;
    memcpy(access.bytes, buffer, length);
    if (access.initialized) memset(access.initialized, 1, length);
    *end = offset + (int32_t)length;
    return 0;
}
