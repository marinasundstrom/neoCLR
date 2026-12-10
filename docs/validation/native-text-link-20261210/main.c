#include <stddef.h>
#include <stdint.h>
extern int32_t neoclr_is_single_grapheme_v1(const unsigned char *, size_t);
int main(void) {
    const unsigned char combined[] = {'e', 0xcc, 0x81};
    const unsigned char two[] = {'a', 'b'};
    return neoclr_is_single_grapheme_v1(combined, sizeof(combined)) == 1 &&
        neoclr_is_single_grapheme_v1(two, sizeof(two)) == 0 ? 42 : 1;
}
