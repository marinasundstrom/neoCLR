// Same surface, paint, geometry, draw calls, warm-up and export as Main.rvn.
#include <stdint.h>
extern void *neo_surface_create(int, int);
extern void neo_surface_destroy(void *);
extern void *neo_surface_canvas(void *);
extern void *neo_paint_create(void);
extern void neo_paint_destroy(void *);
extern void neo_canvas_clear(void *, uint32_t);
extern void neo_paint_color(void *, uint32_t);
extern void neo_canvas_circle(void *, int, int, int, void *);
extern void sample_begin(void);
extern void sample_end(void);
extern int sample_save(void *, int, int);

static void draw_grid(void *canvas, void *paint) {
    for (int row = 0; row < 8; ++row)
        for (int col = 0; col < 12; ++col)
            neo_canvas_circle(canvas, 12 + 24 * col, 12 + 24 * row,
                             3 + (row + col) % 8, paint);
}

int main(void) {
    void *surface = neo_surface_create(288, 192);
    if (!surface) return 1;
    void *canvas = neo_surface_canvas(surface);
    void *paint = neo_paint_create();
    if (!paint) {
        neo_surface_destroy(surface);
        return 2;
    }
    neo_canvas_clear(canvas, 0xff172c42);
    neo_paint_color(paint, 0xff5ce3b9);
    draw_grid(canvas, paint);
    for (int batch = 0; batch < 7; ++batch) {
        sample_begin();
        for (int frame = 0; frame < 20; ++frame) draw_grid(canvas, paint);
        sample_end();
    }
    int result = sample_save(surface, 288, 192);
    neo_paint_destroy(paint);
    neo_surface_destroy(surface);
    return result;
}
