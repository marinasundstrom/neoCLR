#include <stdint.h>
#include <stdio.h>
#include <time.h>

extern uint32_t neo_surface_pixel(void *, int32_t, int32_t);

static uint64_t start;
void sample_begin(void) { start = clock_gettime_nsec_np(CLOCK_UPTIME_RAW); }
void sample_end(void) {
    uint64_t elapsed = clock_gettime_nsec_np(CLOCK_UPTIME_RAW) - start;
    printf("draw batch: %.3f ms\n", (double)elapsed / 1e6);
}

int32_t sample_save(void *surface, int32_t width, int32_t height) {
    FILE *file = fopen("build/circles.ppm", "wb");
    if (!file) return 1;
    fprintf(file, "P6\n%d %d\n255\n", width, height);
    for (int y = 0; y < height; ++y) {
        for (int x = 0; x < width; ++x) {
            uint32_t c = neo_surface_pixel(surface, x, y);
            unsigned char rgb[] = {c >> 16, c >> 8, c};
            if (fwrite(rgb, sizeof(rgb), 1, file) != 1) {
                fclose(file);
                return 1;
            }
        }
    }
    return fclose(file) != 0;
}

extern int neo_surface_write_png(void *, const char *);
int sample_save_afterglow(void *surface) {
    return neo_surface_write_png(surface, "build/afterglow.png");
}
