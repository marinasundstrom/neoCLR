#include "include/core/SkCanvas.h"
#include "include/core/SkSurface.h"
#include <algorithm>

// Borrow the bitmap context's storage. The host releases this surface first.
extern "C" SkSurface *afterglow_surface(int width, int height, void *pixels, size_t stride) {
    auto info = SkImageInfo::Make(width, height, kBGRA_8888_SkColorType, kPremul_SkAlphaType);
    auto surface = SkSurfaces::WrapPixels(info, pixels, stride);
    if (!surface) return nullptr;
    auto canvas = surface->getCanvas();
    canvas->clear(0xff182540);
    float scale = std::min(width / 720.f, height / 400.f);
    canvas->translate((width - 720 * scale) / 2, (height - 400 * scale) / 2);
    canvas->scale(scale, scale);
    canvas->clipRect(SkRect::MakeWH(720, 400));
    return surface.release();
}
