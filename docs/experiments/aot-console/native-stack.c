#if defined(__linux__) && !defined(_GNU_SOURCE)
#define _GNU_SOURCE
#endif
#include "native-stack.h"
#include <pthread.h>
#include <stddef.h>
#if !(defined(__APPLE__) && defined(__aarch64__)) && !(defined(__linux__) && defined(__x86_64__))
#error "unsupported native stack probe target"
#endif

/* Keep the same per-activation bounds; grouping only shares TLS resolution. */
#ifdef NEOCLR_GROUP_STACK_BOUNDS
static _Thread_local struct { uintptr_t lower, upper; } retained_bounds;
#define retained_lower (retained_bounds.lower)
#define retained_upper (retained_bounds.upper)
#else
static _Thread_local uintptr_t retained_lower, retained_upper;
#endif
void neoclr_native_stack_bounds_v1(uintptr_t lower, uintptr_t upper) {
    retained_lower = lower;
    retained_upper = upper;
}
/* Do not cache OS-thread bounds: a future activation/stack owner must provide
 * its own bounds. Reject pointers outside this pthread's reported stack. */
__attribute__((noinline)) int32_t neoclr_native_stack_check_v1(void) {
    uintptr_t stack_pointer;
#if defined(__linux__)
    __asm__ volatile("mov %%rsp, %0" : "=r" (stack_pointer));
#else
    __asm__ volatile("mov %0, sp" : "=r" (stack_pointer));
#endif
    if (retained_lower || retained_upper) {
        if (stack_pointer < retained_lower || stack_pointer >= retained_upper) return 9;
        return stack_pointer - retained_lower >= NEOCLR_NATIVE_STACK_RESERVE ? 0 : 9;
    }
    pthread_t thread = pthread_self();
#if defined(__linux__)
    pthread_attr_t attributes;
    if (pthread_getattr_np(thread, &attributes)) return 9;
    void *base = NULL;
    size_t size = 0;
    int error = pthread_attr_getstack(&attributes, &base, &size);
    pthread_attr_destroy(&attributes);
    uintptr_t lower = (uintptr_t)base;
    if (error || !size || size > UINTPTR_MAX - lower) return 9;
    uintptr_t upper = lower + size;
#else
    uintptr_t upper = (uintptr_t)pthread_get_stackaddr_np(thread);
    size_t size = pthread_get_stacksize_np(thread);
    if (!upper || !size || size > upper) return 9;
    uintptr_t lower = upper - size;
#endif
    if (stack_pointer < lower || stack_pointer >= upper) return 9;
    return stack_pointer - lower >= NEOCLR_NATIVE_STACK_RESERVE ? 0 : 9;
}
