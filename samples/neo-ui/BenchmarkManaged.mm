// The same AppKit view calls these adapters instead of linking the AOT object.
// All callback pointers and drawing handles are borrowed on the main thread.
#include "window.h"
#include <array>
#include <cstdlib>
#include <string>

struct Guest {
    decltype(&ui_move) move;
    decltype(&ui_x) x;
    decltype(&ui_y) y;
    decltype(&ui_initial) initial;
    decltype(&ui_hit) hit;
    decltype(&ui_control_values) values;
    decltype(&ui_enabled) enabled;
    decltype(&ui_set_enabled) setEnabled;
    decltype(&ui_clear_enabled) clearEnabled;
    decltype(&ui_press) press;
    decltype(&ui_track) track;
    decltype(&ui_release) release;
    void (*createLayer)();
    void (*draw)(int32_t, int32_t, int32_t);
    void (*dispatch)(int32_t, int32_t, int32_t, int32_t);
    void (*updatePosition)(int32_t, int32_t);
    decltype(&ui_sun_frame) sunFrame;
};
static const Guest *guest;
static std::array<void *, 5> handles;
static void *createdLayer;
static std::string *activeText;

extern "C" void canvas_set_text(const char *text) { *activeText = text; }

void dispatchManagedPointer(int kind, int x, int y, bool enabled, std::string& text) {
    activeText = &text;
    guest->dispatch(kind, x, y, enabled);
    activeText = nullptr;
}

void updateManagedPosition(int x, int y, std::string& text) {
    activeText = &text;
    guest->updatePosition(x, y);
    activeText = nullptr;
}

extern "C" void *canvas_draw_arg(int index) { return handles.at(index); }
extern "C" void canvas_set_layer(void *layer) { createdLayer = layer; }

int32_t ui_move(int32_t x, int32_t y) { return guest->move(x, y); }
int32_t ui_sun_frame(int32_t start, int32_t target, int32_t t) { return guest->sunFrame(start, target, t); }
int32_t ui_x(int32_t s) { return guest->x(s); }
int32_t ui_y(int32_t s) { return guest->y(s); }
int32_t ui_initial() { return guest->initial(); }
int32_t ui_hit(int32_t v, int32_t s, int32_t x, int32_t y) { return guest->hit(v,s,x,y); }
int32_t ui_control_values() { return guest->values(); }
int32_t ui_enabled(int32_t v) { return guest->enabled(v); }
int32_t ui_set_enabled(int32_t v, int32_t e) { return guest->setEnabled(v,e); }
int32_t ui_clear_enabled(int32_t v) { return guest->clearEnabled(v); }
int32_t ui_press(int32_t v,int32_t x,int32_t y) { return guest->press(v,x,y); }
int32_t ui_track(int32_t v,int32_t s,int32_t x,int32_t y) { return guest->track(v,s,x,y); }
int32_t ui_release(int32_t v,int32_t m,int32_t s,int32_t x,int32_t y) { return guest->release(v,m,s,x,y); }
void *ui_create_layer(void *canvas) {
    handles[0] = canvas;
    guest->createLayer();
    handles = {};
    auto layer = createdLayer;
    createdLayer = nullptr;
    return layer;
}
void ui_draw(void *canvas, void *layer, void *paint, int32_t state, void *label, void *caption,
             int32_t values, int32_t pressed) {
    handles = {canvas,layer,paint,label,caption};
    guest->draw(state,values,pressed);
    handles = {};
}
extern int runCanvasWindow(bool benchmark);
extern "C" int run_afterglow_benchmark(
    decltype(Guest::move) move, decltype(Guest::x) x, decltype(Guest::y) y,
    decltype(Guest::initial) initial, decltype(Guest::hit) hit, decltype(Guest::values) values,
    decltype(Guest::enabled) enabled, decltype(Guest::setEnabled) setEnabled,
    decltype(Guest::clearEnabled) clearEnabled, decltype(Guest::press) press,
    decltype(Guest::track) track, decltype(Guest::release) release,
    decltype(Guest::createLayer) createLayer, decltype(Guest::draw) draw,
    decltype(Guest::dispatch) dispatch, decltype(Guest::updatePosition) updatePosition,
    decltype(Guest::sunFrame) sunFrame) {
    const Guest callbacks = {move,x,y,initial,hit,values,enabled,setEnabled,clearEnabled,
                             press,track,release,createLayer,draw,dispatch,updatePosition,sunFrame};
    guest = &callbacks;
    int result = runCanvasWindow(!getenv("NEO_UI_INTERACTIVE"));
    guest = nullptr;
    return result;
}
