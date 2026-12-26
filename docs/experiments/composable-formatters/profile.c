// Link into the qualification JIT host built with -DNEOCLR_GC_PROFILE.
#include "../../../runtime/native/gc/native-gc.h"
#include <inttypes.h>
#include <stdio.h>

__attribute__((destructor))
static void report_guest_allocations(void) {
    fprintf(stderr, "FormatProbe GC: objects=%" PRIu64 " bytes=%" PRIu64 "\n",
            neoclr_gc_statistics_v1().allocations, neoclr_gc_profile_v1().allocated_bytes);
}
