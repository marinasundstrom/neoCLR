#include <stdint.h>

// Borrowed storage owned by this library for its entire lifetime.
int32_t *get_number(void) {
    static int32_t number = 42;
    return &number;
}

int32_t read_number(const int32_t *address) {
    return *address;
}
