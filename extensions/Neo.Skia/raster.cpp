#include "include/core/SkCanvas.h"
#include "include/core/SkPaint.h"
#include "include/core/SkFont.h"
#include "include/core/SkFontMgr.h"
#include "include/core/SkTypeface.h"
#include "include/ports/SkFontMgr_mac_ct.h"
#include "include/core/SkSurface.h"
#include "include/core/SkStream.h"
#include "include/core/SkShader.h"
#include "include/core/SkTileMode.h"
#include "include/effects/SkGradientShader.h"
#include "include/encode/SkPngEncoder.h"

// Neo.Skia owns this C ABI. Each successful create transfers one native owner.
extern "C" {
SkSurface *neo_surface_create(int width, int height) {
    return SkSurfaces::Raster(SkImageInfo::MakeN32Premul(width, height)).release();
}
void neo_surface_destroy(SkSurface *surface) { surface->unref(); }
SkCanvas *neo_surface_canvas(SkSurface *surface) { return surface->getCanvas(); }
SkPaint *neo_paint_create() { return new (std::nothrow) SkPaint(); }
void neo_paint_destroy(SkPaint *paint) { delete paint; }
void neo_canvas_clear(SkCanvas *canvas, uint32_t color) { canvas->clear(color); }
void neo_paint_color(SkPaint *paint, uint32_t color) { paint->setColor(color); }
void neo_canvas_circle(SkCanvas *canvas, int x, int y, int radius, SkPaint *paint) {
    canvas->drawCircle(x, y, radius, *paint);
}
void neo_paint_antialias(SkPaint *paint, int enabled) { paint->setAntiAlias(enabled != 0); }
void neo_canvas_rect(SkCanvas *canvas, int x, int y, int width, int height, SkPaint *paint) {
    canvas->drawRect(SkRect::MakeXYWH(x, y, width, height), *paint);
}
void neo_canvas_ellipse(SkCanvas *canvas, int x, int y, int width, int height, SkPaint *paint) {
    canvas->drawOval(SkRect::MakeXYWH(x, y, width, height), *paint);
}
void neo_canvas_round_rect(SkCanvas *canvas, int x, int y, int width, int height,
                           int radius, SkPaint *paint) {
    canvas->drawRoundRect(SkRect::MakeXYWH(x, y, width, height), radius, radius, *paint);
}
void neo_canvas_text(SkCanvas *canvas, const char *text, int x, int baseline, int size, SkPaint *paint) {
    static const auto face = SkFontMgr_New_CoreText(nullptr)->matchFamilyStyle("Helvetica Neue", SkFontStyle::Normal());
    SkFont font(face, size);
    font.setEdging(SkFont::Edging::kAntiAlias);
    canvas->drawString(text, x, baseline, font, *paint);
}
void neo_canvas_radial(SkCanvas *canvas, int x, int y, int radius, uint32_t inner, uint32_t outer) {
    SkColor colors[] = {inner, outer};
    SkPaint paint;
    paint.setShader(SkGradientShader::MakeRadial(SkPoint::Make(x, y), radius, colors,
                                                 nullptr, 2, SkTileMode::kClamp));
    canvas->drawPaint(paint);
}
int neo_surface_write_png(SkSurface *surface, const char *path) {
    SkPixmap pixels;
    SkFILEWStream file(path);
    if (!file.isValid() || !surface->peekPixels(&pixels)) return 1;
    return SkPngEncoder::Encode(&file, pixels, {}) ? 0 : 1;
}
uint32_t neo_surface_pixel(SkSurface *surface, int x, int y) {
    SkPixmap pixels;
    if (!surface->peekPixels(&pixels) || !pixels.bounds().contains(x, y)) return 0;
    return pixels.getColor(x, y);
}
}
