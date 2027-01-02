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
static SkSurface* surfaces[10];
extern "C" SkCanvas* bench_canvas(int path) { return neo_surface_canvas(surfaces[path]); }
extern "C" intptr_t bench_begin(SkCanvas* canvas, int width, int height) {
    neo_canvas_clip(canvas, 0, 0, width, height);
    return reinterpret_cast<intptr_t>(canvas);
}
extern "C" void bench_end(intptr_t canvas) { neo_canvas_restore(reinterpret_cast<SkCanvas*>(canvas)); }

extern "C" int measure(int width, int height, void (*batch)(int, int)) {
    constexpr int frames = 4;
    for (int path = 0; path < 2; ++path) {
        auto& surface = surfaces[path];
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
    for (int path = 0; path < 2; ++path) neo_surface_destroy(surfaces[path]);
    return equal ? 0 : 1;
}

// Paths 0–5 paint the board. Paths 6–9 exercise frame setup with zero fills.
extern "C" int measure_layers(int width, int height, void (*batch)(int, int)) {
    constexpr int paths = 10, filled = 6, frames = 4, emptyFrames = 48;
    for (int p = 0; p < paths; ++p) {
        surfaces[p] = neo_surface_create(width, height);
        if (!surfaces[p]) std::abort();
        batch(p, p < filled ? frames : emptyFrames);
    }
    bool equal = neo_surface_pixel(surfaces[0], width/2 + frames-1, height/2) == 0xffffd09b &&
                 neo_surface_pixel(surfaces[0], 0, 0) == 0xff24384c;
    for (int p = 1; p < paths && equal; ++p)
        for (int y = 0; y < height && equal; ++y)
            for (int x = 0; x < width && equal; ++x) {
                uint32_t expected = p < filled ? neo_surface_pixel(surfaces[0], x, y) : 0;
                equal = neo_surface_pixel(surfaces[p], x, y) == expected;
            }
    if (equal) {
        for (int block = 0; block < 2 * paths; ++block) {
            double ms[paths];
            for (int pass = 0; pass < paths; ++pass) {
                int p = (block + (block < paths ? pass : paths - pass)) % paths;
                int count = p < filled ? frames : emptyFrames;
                auto start = std::chrono::steady_clock::now();
                batch(p, count);
                auto elapsed = std::chrono::steady_clock::now() - start;
                ms[p] = std::chrono::duration<double, std::milli>(elapsed).count() / count;
            }
            std::printf("%d", block + 1);
            for (double value : ms) std::printf(",%.6f", value);
            std::puts("");
        }
    } else std::fprintf(stderr, "render breakdown pixel check failed\n");
    for (auto& surface : surfaces) neo_surface_destroy(surface);
    return equal ? 0 : 1;
}
