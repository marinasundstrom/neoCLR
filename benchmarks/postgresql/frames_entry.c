#include "native-gc.h"

extern int32_t neoclr_entry_args_v1(int32_t, int32_t *, neoclr_aot_context *, const char **);
extern int32_t neoclr_jit_run_v1(const void *, int32_t, int32_t, const char **);

int main(int argc, char **argv) {
    return neoclr_jit_run_v1((const void *)neoclr_entry_args_v1, 1, argc, (const char **)argv);
}
