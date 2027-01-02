#include "ViewContent.g.h"
#include <chrono>
#include <cstdint>
#include <cstdio>
#include <cstdlib>

extern "C" {
void *neo_surface_create(int, int), *neo_surface_canvas(void *), *neo_paint_create();
void neo_surface_destroy(void *), neo_paint_destroy(void *), neo_paint_antialias(void *, int);
void neo_canvas_clear(void *, uint32_t);
uint32_t neo_surface_pixel(void *, int, int);
}

struct Target { void *surface, *canvas, *paint; };
static Target targets[2];
extern "C" void *button_arg(int path, int slot) {
    if (slot == 0) return targets[path].canvas;
    if (slot == 1) return targets[path].paint;
    return viewContent;
}

using Clock = std::chrono::steady_clock;
static double micros(Clock::time_point a, Clock::time_point b) {
    return std::chrono::duration<double, std::micro>(b-a).count();
}

// host clears both canvases outside each timed paint, including the repeat.
static void clear(int path) { neo_canvas_clear(targets[path].canvas, 0xfff5f2eb); }
static uint64_t crop(int path) {
    uint64_t hash = 14695981039346656037ull;
    for (int y = buttonTop; y < buttonTop+42; ++y)
        for (int x = buttonLeft; x < buttonLeft+120; ++x)
            hash = (hash ^ neo_surface_pixel(targets[path].surface, x, y)) * 1099511628211ull;
    return hash;
}
static bool check(int event) {
    bool pressed = event == 1 || event == 3;
    bool hover = event == 0 || event == 4;
    for (int p = 0; p < 2; ++p) {
        auto surface = targets[p].surface;
        auto bg = pressed ? 0xffd5a182u : (p && hover ? 0xff354c5au : 0xff24354au);
        auto fg = pressed ? 0xff24354au : (event == 5 ? 0xff86969fu : 0xfff9d6adu);
        if (neo_surface_pixel(surface,buttonLeft+60,buttonTop+8) != bg ||
            neo_surface_pixel(surface,buttonLeft+19,buttonTop+21) != fg) return false;
    }
    if (!hover)
        for (int y=buttonTop; y<buttonTop+42; ++y)
            for (int x=buttonLeft; x<buttonLeft+120; ++x)
                if (neo_surface_pixel(targets[0].surface,x,y) != neo_surface_pixel(targets[1].surface,x,y))
                    return false;
    return true;
}

extern "C" int button_measure(int (*advance)(int,int,int), void (*paint)(int,int)) {
    for (auto &t : targets) {
        t.surface = neo_surface_create(viewWidth, viewHeight);
        t.paint = neo_paint_create();
        if (!t.surface || !t.paint) return 1;
        t.canvas = neo_surface_canvas(t.surface);
        neo_paint_antialias(t.paint, 1);
    }
    int states[] = {16, 16}; // IsEnabled explicitly true, idle.
    const bool paired = std::getenv("NEO_UI_PAIR_BLOCKS") != nullptr;
    for (int block = -1; block < 16; ++block) {
        if (paired && block >= 0) {
            std::puts("READY");
            std::fflush(stdout);
            if (std::getchar() != '\n') return 5;
        }
        constexpr int cycles = 4, events = 7;
        double totals[events][2][3] = {};
        for (int cycle = 0; cycle < cycles; ++cycle)
            for (int event = 0; event < events; ++event) {
                for (int pass = 0; pass < 2; ++pass) {
                    int path = (block + 1 + cycle + event + pass) % 2;
                    auto inputStart = Clock::now();
                    states[path] = advance(path, event, states[path]);
                    auto inputEnd = Clock::now();
                    if (states[path] < 0) return 4;
                    clear(path);
                    auto firstStart = Clock::now();
                    paint(path, states[path]);
                    auto firstEnd = Clock::now();
                    uint64_t first = block < 0 ? crop(path) : 0;
                    clear(path);
                    auto repeatStart = Clock::now();
                    paint(path, states[path]);
                    auto repeatEnd = Clock::now();
                    if (block < 0 && first != crop(path)) return 3;
                    totals[event][path][0] += micros(inputStart, inputEnd);
                    totals[event][path][1] += micros(firstStart, firstEnd);
                    totals[event][path][2] += micros(repeatStart, repeatEnd);
                }
                if (block < 0 && !check(event)) {
                    std::fprintf(stderr,"button pixel check failed at event %d\n", event);
                    return 2;
                }
            }
        if (block >= 0) {
            for (int event = 0; event < events; ++event) {
                std::printf("%d,%d", block + 1, event);
                for (auto &path : totals[event])
                    for (double t : path) std::printf(",%.6f", t / cycles);
                std::puts("");
            }
            if (paired) std::fflush(stdout);
        }
    }
    for (auto &t : targets) { neo_surface_destroy(t.surface); neo_paint_destroy(t.paint); }
    return 0;
}

// Compare warm paints of the same state. The live endpoints also serve as
// pixel references for the variants that read values captured before timing.
using Painter = void (*)(int, int);
extern "C" int button_repaints(int (*advance)(int,int,int), void (*snapshot)(), Painter live,
                               Painter colors, Painter face, Painter originalFace, Painter empty) {
    for (auto &t : targets) {
        t.surface = neo_surface_create(viewWidth, viewHeight);
        t.paint = neo_paint_create();
        if (!t.surface || !t.paint) return 1;
        t.canvas = neo_surface_canvas(t.surface);
        neo_paint_antialias(t.paint, 1);
    }
    constexpr int arms = 6, blocks = 18, repeats = 4;
    Painter painters[arms] = {live, live, colors, face, originalFace, empty};
    int states[] = {16, 16};
    for (int block = -1; block < blocks; ++block) {
        for (int event = 0; event < 7; ++event) {
            uint64_t reference[2];
            for (int path = 0; path < 2; ++path) {
                states[path] = advance(path, event, states[path]);
                if (states[path] < 0) return 2;
                clear(path);
                live(path, states[path]);
                reference[path] = crop(path);
            }
            if (!check(event)) return 3;
            snapshot();
            double us[arms] = {};
            for (int rep = 0; rep < repeats; ++rep) {
                for (int pass = 0; pass < arms; ++pass) {
                    int direction = (block + 1) / arms % 2 ? arms - pass : pass;
                    int arm = (block + 1 + event + rep + direction) % arms;
                    int path = arm == 0 || arm == 4 ? 0 : 1;
                    clear(path);
                    auto start = Clock::now();
                    painters[arm](path, states[path]);
                    us[arm] += micros(start, Clock::now());
                    if (block < 0 && arm != 5 && crop(path) != reference[path]) {
                        std::fprintf(stderr, "repaint pixel mismatch for event %d arm %d\n", event, arm);
                        return 4;
                    }
                }
            }
            if (block >= 0) {
                std::printf("%d,%d", block+1, event);
                for (double value : us) std::printf(",%.6f", value/repeats);
                std::puts("");
            }
        }
    }
    for (auto &t : targets) { neo_surface_destroy(t.surface); neo_paint_destroy(t.paint); }
    return 0;
}

// Exercise the actual managed painter after local edits, including edits masked by Pressed.
extern "C" int button_check_colors(void (*updateAndPaint)(int)) {
    const uint32_t expected[][2] = {
        {0xff24354a, 0xfff9d6ad}, {0xff113355, 0xfff9d6ad}, {0xff113355, 0xff557799},
        {0xffd5a182, 0xff24354a}, {0xffd5a182, 0xff24354a}, {0xff665544, 0xff112244},
        {0xff354c5a, 0xff112244}, {0xff665544, 0xff86969f}, {0xff665544, 0xff112244},
        {0xff24354a, 0xfff9d6ad}
    };
    auto &target = targets[1];
    target.surface = neo_surface_create(viewWidth, viewHeight);
    target.paint = neo_paint_create();
    if (!target.surface || !target.paint) return 1;
    target.canvas = neo_surface_canvas(target.surface);
    neo_paint_antialias(target.paint, 1);
    int status = 0;
    for (int step = 0; step < static_cast<int>(sizeof(expected)/sizeof(*expected)); ++step) {
        clear(1);
        updateAndPaint(step);
        if (neo_surface_pixel(target.surface, buttonLeft+60, buttonTop+8) != expected[step][0] ||
            neo_surface_pixel(target.surface, buttonLeft+19, buttonTop+21) != expected[step][1]) {
            std::fprintf(stderr, "button color regression at step %d\n", step);
            status = 2;
            break;
        }
    }
    neo_surface_destroy(target.surface);
    neo_paint_destroy(target.paint);
    return status;
}
