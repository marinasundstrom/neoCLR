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

int main(void) {
    void *surface = neo_surface_create(viewWidth, viewHeight);
    if (!surface) return 1;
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
