// Fixed 1x reference: stack the idle and pressed button crops as binary PPM.
#include "window.h"
#include "ViewContent.g.h"
#include <stdio.h>
extern void *neo_surface_create(int, int);
extern void *neo_surface_canvas(void *);
extern void neo_surface_destroy(void *);
extern void *neo_paint_create(void);
extern void neo_paint_antialias(void *, int);
extern void neo_paint_destroy(void *);
extern uint32_t neo_surface_pixel(void *, int, int);

extern int64_t neo_context_begin(void *, int, int, int, int);
extern void neo_context_end(int64_t);
extern void neo_context_rect(int64_t, int, int, int, int, uint32_t);

static int check_context(void *surface) {
    void *canvas = neo_surface_canvas(surface);
    int64_t outer = neo_context_begin(canvas, 0, 0, 12, 12);
    neo_context_rect(outer, 0, 0, 12, 12, 0xff102030);
    int64_t inner = neo_context_begin(canvas, 3, 5, 2, 4);
    neo_context_rect(inner, -50, -50, 100, 100, 0xff789abc);
    neo_context_end(inner);
    neo_context_rect(inner, 0, 0, 12, 12, 0xffffffff);
    neo_context_rect(outer, 9, 1, 1, 1, 0xffabcdef);
    neo_context_end(outer);
    return neo_surface_pixel(surface, 3, 5) == 0xff789abc &&
           neo_surface_pixel(surface, 4, 8) == 0xff789abc &&
           neo_surface_pixel(surface, 2, 5) == 0xff102030 &&
           neo_surface_pixel(surface, 5, 8) == 0xff102030 &&
           neo_surface_pixel(surface, 9, 1) == 0xffabcdef;
}

int main(void) {
    void *surface = neo_surface_create(viewWidth, viewHeight);
    if (!surface) return 1;
    if (!check_context(surface)) { neo_surface_destroy(surface); return 2; }
    void *paint = neo_paint_create();
    if (!paint) {
        neo_surface_destroy(surface);
        return 1;
    }
    void *layer = ui_create_layer(neo_surface_canvas(surface));
    if (!layer) { neo_surface_destroy(surface); neo_paint_destroy(paint); return 1; }
    neo_paint_antialias(paint, 1);
    fputs("P6\n120 84\n255\n", stdout);
    for (int pressed = 0; pressed <= 1; ++pressed) {
        ui_draw(neo_surface_canvas(surface), layer, paint, ui_initial(), viewContent, viewText, ui_control_values(), pressed);
        for (int y = buttonTop; y < buttonTop + 42; ++y) {
            for (int x = buttonLeft; x < buttonLeft + 120; ++x) {
                uint32_t color = neo_surface_pixel(surface, x, y);
                unsigned char rgb[] = {color >> 16, color >> 8, color};
                fwrite(rgb, sizeof(rgb), 1, stdout);
            }
        }
    }
    neo_surface_destroy(layer);
    neo_paint_destroy(paint);
    neo_surface_destroy(surface);
    return fflush(stdout) == EOF || ferror(stdout);
}
