#include "include/core/SkCanvas.h"
#include "include/core/SkSurface.h"
#include <algorithm>

// Borrow the bitmap context's storage. The host releases this surface first.
extern "C" SkSurface *ui_surface(int width, int height, void *pixels, size_t stride, int logicalWidth, int logicalHeight) {
    auto info = SkImageInfo::Make(width, height, kBGRA_8888_SkColorType, kPremul_SkAlphaType);
    auto surface = SkSurfaces::WrapPixels(info, pixels, stride);
    if (!surface) return nullptr;
    auto canvas = surface->getCanvas();
    canvas->clear(0xff182540);
    float scale = std::min(float(width) / logicalWidth, float(height) / logicalHeight);
    canvas->translate((width - logicalWidth * scale) / 2, (height - logicalHeight * scale) / 2);
    canvas->scale(scale, scale);
    canvas->clipRect(SkRect::MakeWH(logicalWidth, logicalHeight));
    return surface.release();
}

// The generated offset identifies a caption in the compiled UTF-8 label table.
extern "C" const char *ui_label_at(const char *content, int offset) { return content + offset; }
