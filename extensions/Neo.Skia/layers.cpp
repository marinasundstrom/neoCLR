#include "include/core/SkCanvas.h"
#include "include/core/SkImage.h"
#include "include/core/SkSurface.h"
#include <cmath>

extern "C" SkSurface *neo_create_layer(SkCanvas *target, int width, int height) {
    auto transform = target->getTotalMatrix();
    double w = std::ceil(width * std::hypot(transform.getScaleX(), transform.getSkewY()));
    double h = std::ceil(height * std::hypot(transform.getScaleY(), transform.getSkewX()));
    if (!(w >= 1 && h >= 1 && w <= INT32_MAX && h <= INT32_MAX)) return nullptr;
    auto layer = SkSurfaces::Raster(SkImageInfo::MakeN32Premul((int)w, (int)h));
    if (layer) layer->getCanvas()->scale(w / width, h / height);
    return layer.release();
}

extern "C" void neo_draw_layer(SkCanvas *target, SkSurface *surface, int x, int y, int w, int h) {
    target->drawImageRect(surface->makeImageSnapshot(), SkRect::MakeXYWH(x, y, w, h),
                          SkSamplingOptions(SkFilterMode::kLinear), nullptr);
}
