// Both paths rasterize synchronously into equal CPU surfaces on this thread.
#include <chrono>
#include <cstdint>
#include <cstdio>
#include <cstdlib>

struct SkSurface;
struct SkCanvas;
extern "C" SkSurface* neo_surface_create(int, int);
extern "C" void neo_surface_destroy(SkSurface*);
extern "C" SkCanvas* neo_surface_canvas(SkSurface*);
extern "C" uint32_t neo_surface_pixel(SkSurface*, int, int);
extern "C" void neo_canvas_clip(SkCanvas*, int, int, int, int);
extern "C" void neo_canvas_restore(SkCanvas*);
static SkSurface* surfaces[2];
extern "C" SkCanvas* bench_canvas(int path) { return neo_surface_canvas(surfaces[path]); }
extern "C" intptr_t bench_begin(SkCanvas* canvas, int width, int height) {
    neo_canvas_clip(canvas, 0, 0, width, height);
    return reinterpret_cast<intptr_t>(canvas);
}
extern "C" void bench_end(intptr_t canvas) { neo_canvas_restore(reinterpret_cast<SkCanvas*>(canvas)); }

extern "C" int measure(int width, int height, void (*batch)(int, int)) {
    constexpr int frames = 4;
    for (auto& surface : surfaces) {
        surface = neo_surface_create(width, height);
        if (!surface) std::abort();
    }
    batch(0, frames);
    batch(1, frames);
    // Compare every pixel; a blank image on both paths must also fail.
    bool equal = neo_surface_pixel(surfaces[1], width/2 + frames-1, height/2) == 0xffffd09b &&
                 neo_surface_pixel(surfaces[1], 0, 0) == 0xff24384c;
    for (int y = 0; y < height && equal; ++y)
        for (int x = 0; x < width && equal; ++x)
            equal = neo_surface_pixel(surfaces[0], x, y) == neo_surface_pixel(surfaces[1], x, y);
    if (equal) {
        for (int pair = 0; pair < 16; ++pair) {
            double ms[2];
            for (int pass = 0; pass < 2; ++pass) {
                int path = (pair + pass) % 2;
                auto start = std::chrono::steady_clock::now();
                batch(path, frames);
                auto elapsed = std::chrono::steady_clock::now() - start;
                ms[path] = std::chrono::duration<double, std::milli>(elapsed).count() / frames;
            }
            std::printf("%d,%.6f,%.6f\n", pair + 1, ms[0], ms[1]);
        }
    } else std::fprintf(stderr, "direct and context raster validation failed\n");
    for (auto& surface : surfaces) neo_surface_destroy(surface);
    return equal ? 0 : 1;
}
