#include "include/core/SkCanvas.h"
#include "include/core/SkPaint.h"
#include <atomic>
#include <cstdint>
#include <vector>

// The presenter borrows the canvas. A retained or cross-thread token cannot
// access a canvas once the callback's scope has ended.
namespace {
struct Scope { int64_t token; SkCanvas* canvas; };
thread_local std::vector<Scope> scopes;
std::atomic<int64_t> nextToken{1};

SkCanvas* active(int64_t token) {
    return !scopes.empty() && scopes.back().token == token ? scopes.back().canvas : nullptr;
}
SkPaint solid(uint32_t argb) {
    SkPaint paint;
    paint.setAntiAlias(true);
    paint.setColor(argb);
    return paint;
}
}
extern "C" void neo_canvas_clip(SkCanvas* canvas, int x, int y, int w, int h) {
    canvas->save();
    canvas->translate(x, y);
    canvas->clipRect(SkRect::MakeWH(w, h));
}
extern "C" void neo_canvas_restore(SkCanvas* canvas) { canvas->restore(); }
extern "C" int64_t neo_context_begin(SkCanvas* canvas, int x, int y, int w, int h) {
    auto token = nextToken.fetch_add(1, std::memory_order_relaxed);
    scopes.push_back({token, canvas});
    neo_canvas_clip(canvas, x, y, w, h);
    return token;
}
extern "C" void neo_context_end(int64_t token) {
    if (auto* canvas = active(token)) {
        neo_canvas_restore(canvas);
        scopes.pop_back();
    }
}
extern "C" void neo_solid_rect(SkCanvas* canvas, int x, int y, int w, int h, uint32_t argb) {
    canvas->drawRect(SkRect::MakeXYWH(x, y, w, h), solid(argb));
}
extern "C" void neo_solid_ellipse(SkCanvas* canvas, int x, int y, int w, int h, uint32_t argb) {
    canvas->drawOval(SkRect::MakeXYWH(x, y, w, h), solid(argb));
}
extern "C" void neo_context_rect(int64_t token, int x, int y, int w, int h, uint32_t argb) {
    if (auto* canvas = active(token)) neo_solid_rect(canvas, x, y, w, h, argb);
}
extern "C" void neo_context_ellipse(int64_t token, int x, int y, int w, int h, uint32_t argb) {
    if (auto* canvas = active(token)) neo_solid_ellipse(canvas, x, y, w, h, argb);
}
