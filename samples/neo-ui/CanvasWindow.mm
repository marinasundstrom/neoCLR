#import <AppKit/AppKit.h>
#import <QuartzCore/QuartzCore.h>
#include "window.h"
#include "ViewContent.g.h"
#include "PositionText.g.h"
#include <algorithm>
#include <cmath>
#include <cstdio>
#include <cstdlib>
#include <vector>
#include <unistd.h>
#include <time.h>

extern "C" {
void *ui_surface(int, int, void *, size_t, int, int);
void *neo_surface_canvas(void *);
void neo_surface_destroy(void *);
void *neo_paint_create(void);
void neo_paint_antialias(void *, int);
void neo_paint_destroy(void *);
uint32_t neo_surface_pixel(void *, int, int);
}

static double nowMs() { return clock_gettime_nsec_np(CLOCK_UPTIME_RAW) / 1e6; }
static double launched;
static bool benchmark;

static void require(bool condition, const char *description) {
    if (!condition) {
        fprintf(stderr, "CanvasControls: %s\n", description);
        exit(1);
    }
}

@interface SunsetView : NSView {
    CGContextRef bitmap;
    void *surface, *layer, *paint;
    int state;
    std::string positionText;
    BOOL dragging;
    int controlValues, controlState;
    NSPoint grab, original;
}
@property(readonly) int state;
- (const char *)positionText;
- (uint64_t)labelPixels;
@property(readonly) NSUInteger frameNumber;
@property(readonly) double drawMs;
@property(readonly) double finishedMs;
- (NSPoint)scenePoint:(NSPoint)point;
- (NSPoint)viewPoint:(NSPoint)point;
- (uint32_t)colorAtScenePoint:(NSPoint)point;
- (void)setControlEnabled:(BOOL)enabled;
- (void)clearControlEnabled;
@end

@implementation SunsetView
@synthesize state;
- (instancetype)initWithFrame:(NSRect)frame {
    if ((self = [super initWithFrame:frame])) {
        paint = neo_paint_create();
        require(paint, "paint allocation failed");
        neo_paint_antialias(paint, 1);
        [self applySunState:ui_initial()];
        controlValues = ui_control_values();
    }
    return self;
}
- (const char *)positionText { return positionText.c_str(); }
- (void)applySunState:(int)next {
    state = next;
    updatePositionText(positionText, ui_x(state) - surfaceLeft, ui_y(state) - surfaceTop);
    self.needsDisplay = YES;
}
- (BOOL)isFlipped { return YES; }
- (BOOL)isOpaque { return YES; }
- (BOOL)acceptsFirstMouse:(NSEvent *)event { return YES; }
- (void)releaseBitmap {
    if (layer) neo_surface_destroy(layer);
    layer = nullptr;
    if (surface) neo_surface_destroy(surface);
    if (bitmap) CGContextRelease(bitmap);
    surface = nullptr;
    bitmap = nullptr;
}
- (void)dealloc {
    [self releaseBitmap];
    neo_paint_destroy(paint);
}
- (void)viewDidChangeBackingProperties {
    [super viewDidChangeBackingProperties];
    self.needsDisplay = YES;
}
- (CGFloat)sceneScale {
    return MIN(NSWidth(self.bounds) / viewWidth, NSHeight(self.bounds) / viewHeight);
}
- (NSPoint)viewPoint:(NSPoint)p {
    CGFloat scale = [self sceneScale];
    return NSMakePoint(NSMidX(self.bounds) + (p.x - viewWidth / 2.0) * scale,
                       NSMidY(self.bounds) + (p.y - viewHeight / 2.0) * scale);
}
- (NSPoint)scenePoint:(NSPoint)p {
    CGFloat scale = [self sceneScale];
    return NSMakePoint(viewWidth / 2.0 + (p.x - NSMidX(self.bounds)) / scale,
                       viewHeight / 2.0 + (p.y - NSMidY(self.bounds)) / scale);
}
- (NSPoint)sceneEvent:(NSEvent *)event {
    return [self scenePoint:[self convertPoint:event.locationInWindow fromView:nil]];
}
- (void)applyControlValues:(int)values {
    BOOL wasEnabled = ui_enabled(controlValues);
    controlValues = values;
    if (wasEnabled != ui_enabled(values)) {
        controlState = 0;
        self.needsDisplay = YES;
    }
}
- (void)setControlEnabled:(BOOL)enabled {
    [self applyControlValues:ui_set_enabled(controlValues, enabled)];
}
- (void)clearControlEnabled {
    [self applyControlValues:ui_clear_enabled(controlValues)];
}
- (void)mouseDown:(NSEvent *)event {
    NSPoint p = [self sceneEvent:event];
    controlState = ui_press(controlValues, floor(p.x), floor(p.y));
    if (controlState) {
        dragging = NO;
        self.needsDisplay = YES;
        return;
    }
    dragging = p.x >= 0 && p.x < viewWidth && p.y >= 0 && p.y < viewHeight &&
               ui_hit(controlValues, state, lround(p.x), lround(p.y));
    if (dragging) {
        grab = p;
        original = NSMakePoint(ui_x(state), ui_y(state));
    }
}
- (void)mouseDragged:(NSEvent *)event {
    NSPoint p = [self sceneEvent:event];
    if (controlState) {
        int next = ui_track(controlValues, controlState, floor(p.x), floor(p.y));
        if (next != controlState) {
            controlState = next;
            self.needsDisplay = YES;
        }
        return;
    }
    if (!dragging) return;
    int next = ui_move(lround(original.x + p.x - grab.x),
                              lround(original.y + p.y - grab.y));
    if (next != state) {
        [self applySunState:next];
    }
}
- (void)mouseUp:(NSEvent *)event {
    if (controlState) {
        NSPoint p = [self sceneEvent:event];
        int next = ui_release(controlValues, state, controlState, floor(p.x), floor(p.y));
        if (next != state) [self applySunState:next];
        controlState = 0;
        self.needsDisplay = YES;
        return;
    }
    [self mouseDragged:event];
    dragging = NO;
}
- (uint32_t)colorAtScenePoint:(NSPoint)p {
    NSPoint v = [self viewPoint:p];
    return neo_surface_pixel(surface, v.x * CGBitmapContextGetWidth(bitmap) / NSWidth(self.bounds),
                             v.y * CGBitmapContextGetHeight(bitmap) / NSHeight(self.bounds));
}
// Sample the rendered TextBlock region for the native window interaction check.
- (uint64_t)labelPixels {
    uint64_t hash = 14695981039346656037ULL;
    for (int y = labelTop; y < labelTop + labelHeight; ++y)
        for (int x = labelLeft; x < labelLeft + labelWidth; ++x)
            hash = (hash ^ [self colorAtScenePoint:NSMakePoint(x, y)]) * 1099511628211ULL;
    return hash;
}
- (void)drawRect:(NSRect)dirty {
    double start = nowMs();
    NSSize size = [self convertRectToBacking:self.bounds].size;
    int w = lround(size.width), h = lround(size.height);
    if (w < 1 || h < 1) return;
    if (!bitmap || w != (int)CGBitmapContextGetWidth(bitmap) || h != (int)CGBitmapContextGetHeight(bitmap)) {
        [self releaseBitmap];
        CGColorSpaceRef space = CGColorSpaceCreateWithName(kCGColorSpaceSRGB);
        bitmap = CGBitmapContextCreate(nullptr, w, h, 8, 0, space,
                                       kCGBitmapByteOrder32Little | kCGImageAlphaPremultipliedFirst);
        CGColorSpaceRelease(space);
        require(bitmap, "bitmap allocation failed");
        surface = ui_surface(w, h, CGBitmapContextGetData(bitmap), CGBitmapContextGetBytesPerRow(bitmap), viewWidth, viewHeight);
        require(surface, "Skia could not wrap the bitmap");
        layer = ui_create_layer(neo_surface_canvas(surface));
        require(layer, "drawing surface allocation failed");
    }
    ui_draw(neo_surface_canvas(surface), layer, paint, state, viewContent, positionText.data(), controlValues, controlState);
    CGImageRef image = CGBitmapContextCreateImage(bitmap);
    require(image, "frame snapshot failed");
    CGContextRef target = NSGraphicsContext.currentContext.CGContext;
    CGContextSaveGState(target);
    CGContextTranslateCTM(target, 0, NSHeight(self.bounds));
    CGContextScaleCTM(target, 1, -1);
    CGContextDrawImage(target, NSRectToCGRect(self.bounds), image);
    CGContextRestoreGState(target);
    CGImageRelease(image);
    _frameNumber++;
    _finishedMs = nowMs();
    _drawMs = _finishedMs - start;
    if (_frameNumber == 1 && benchmark)
        printf("first draw completed %.3f ms; backing scale %.1f\n", _finishedMs - launched, self.window.backingScaleFactor);
}
@end

static void sendMouse(NSWindow *window, SunsetView *view, NSEventType type, NSPoint scene) {
    NSPoint location = [view convertPoint:[view viewPoint:scene] toView:nil];
    NSEvent *event = [NSEvent mouseEventWithType:type location:location modifierFlags:0
                                       timestamp:NSProcessInfo.processInfo.systemUptime
                                    windowNumber:window.windowNumber context:nil
                                     eventNumber:0 clickCount:1 pressure:1];
    [window sendEvent:event];
}

// A distinct stack frame identifies only the redraw following a benchmark drag.
__attribute__((noinline, disable_tail_calls)) static void displayDraggedWindow(NSWindow *window) {
    [window displayIfNeeded];
    [CATransaction flush];
}

static void checkPositionLabel(SunsetView *view, int expectedX, int expectedY) {
    char expected[96];
    snprintf(expected, sizeof(expected), "Sun position   X: %d   Y: %d", expectedX, expectedY);
    require(strcmp([view positionText], expected) == 0,
            "coordinate label does not match the sun");
}

struct Samples {
    std::vector<double> draw, endToEnd;
    void append(SunsetView *view, double start) {
        draw.push_back(view.drawMs);
        endToEnd.push_back(view.finishedMs - start);
    }
    void report(const char *workload) {
        for (auto *series : {&draw, &endToEnd}) {
            std::sort(series->begin(), series->end());
            size_t n = series->size();
            printf("%s %s n=%zu median=%.3f ms p95=%.3f ms\n", workload,
                   series == &draw ? "draw" : "dispatch-to-draw-end", n,
                   ((*series)[(n-1)/2] + (*series)[n/2])/2, (*series)[(size_t)ceil(.95*n)-1]);
        }
    }
};

@interface WindowDelegate : NSObject <NSApplicationDelegate> {
    NSWindow *window;
    SunsetView *view;
    Samples dragSamples, resizeSamples;
    int step;
    uint64_t initialLabelPixels;
}
@end

@implementation WindowDelegate
- (BOOL)applicationShouldTerminateAfterLastWindowClosed:(NSApplication *)app { return YES; }
- (void)applicationDidFinishLaunching:(NSNotification *)note {
    NSRect rect = NSMakeRect(0, 0, viewWidth, viewHeight);
    window = [[NSWindow alloc] initWithContentRect:rect
        styleMask:NSWindowStyleMaskTitled | NSWindowStyleMaskClosable | NSWindowStyleMaskMiniaturizable | NSWindowStyleMaskResizable
        backing:NSBackingStoreBuffered defer:NO];
    window.releasedWhenClosed = NO;
    window.title = [NSString stringWithUTF8String:(const char *)viewTitle];
    window.contentMinSize = NSMakeSize(viewWidth / 2.0, viewHeight / 2.0);
    view = [[SunsetView alloc] initWithFrame:rect];
    view.autoresizingMask = NSViewWidthSizable | NSViewHeightSizable;
    window.contentView = view;
    [window center];
    [window makeKeyAndOrderFront:nil];
    [NSApp activateIgnoringOtherApps:YES];
    if (benchmark) [self performSelector:@selector(benchmarkStep) withObject:nil afterDelay:0.1];
}
- (void)benchmarkStep {
    NSPoint startPoint = NSMakePoint(ui_x(ui_initial()), ui_y(ui_initial()) - 18);
    if (step == 0) {
        [window displayIfNeeded];
        [CATransaction flush];
        initialLabelPixels = [view labelPixels];
        require(view.frameNumber && [view colorAtScenePoint:startPoint] == 0xffffd09b, "initial sun missing");
        require([view colorAtScenePoint:NSMakePoint(surfaceLeft - 1, surfaceTop)] == 0xfff5f2eb &&
                [view colorAtScenePoint:NSMakePoint(surfaceLeft, surfaceTop)] == 0xff24384c,
                "drawing surface bounds do not match XAML placement");
        sendMouse(window, view, NSEventTypeLeftMouseDown, NSMakePoint(10, 10));
        sendMouse(window, view, NSEventTypeLeftMouseDragged, NSMakePoint(40, 40));
        sendMouse(window, view, NSEventTypeLeftMouseUp, NSMakePoint(40, 40));
        require(view.state == ui_initial(), "background drag moved sun");
        sendMouse(window, view, NSEventTypeLeftMouseDown, startPoint);
    }
    NSUInteger before = view.frameNumber;
    double start = nowMs();
    if (step < 60) {
        NSPoint p = NSMakePoint(startPoint.x - 4 - 4 * step, startPoint.y - 2 - step);
        sendMouse(window, view, NSEventTypeLeftMouseDragged, p);
        displayDraggedWindow(window);
        int expected = ui_move(p.x, p.y + 18);
        if (view.frameNumber <= before || view.state != expected) {
            fprintf(stderr, "drag %d: frame %lu -> %lu, state %d, expected %d\n",
                    step, (unsigned long)before, (unsigned long)view.frameNumber, view.state, expected);
            require(false, "drag failed");
        }
        checkPositionLabel(view, lround(p.x) - surfaceLeft, lround(p.y) + 18 - surfaceTop);
        if (step == 0) require([view labelPixels] != initialLabelPixels, "drag did not repaint coordinate text");
        dragSamples.append(view, start);
        if (step == 59) sendMouse(window, view, NSEventTypeLeftMouseUp, p);
    } else {
        int i = step - 60;
        NSSize target = NSMakeSize(724 + 4*i, 402 + 2*i);
        [window setContentSize:target];
        [window displayIfNeeded];
        [CATransaction flush];
        require(NSEqualSizes(view.bounds.size, target) && view.frameNumber > before, "resize failed");
        resizeSamples.append(view, start);
    }
    require([view colorAtScenePoint:NSMakePoint(ui_x(view.state), ui_y(view.state))] == 0xffffd09b,
            "rendered sun did not follow input");
    if (++step < 90) {
        [self performSelector:@selector(benchmarkStep) withObject:nil afterDelay:0.016];
        return;
    }
    // A second drag uses the resized view's input transform.
    NSPoint center = NSMakePoint(ui_x(view.state), ui_y(view.state));
    sendMouse(window, view, NSEventTypeLeftMouseDown, center);
    sendMouse(window, view, NSEventTypeLeftMouseDragged, NSMakePoint(360, 100));
    sendMouse(window, view, NSEventTypeLeftMouseUp, NSMakePoint(360, 100));
    [window displayIfNeeded];
    [CATransaction flush];
    require(view.state == ui_move(360, 100), "drag after resize failed");
    NSPoint button = NSMakePoint(buttonLeft + 60, buttonTop + 8);
    NSPoint outside = NSMakePoint(550, 345);
    int moved = view.state;
    uint64_t movedLabelPixels = [view labelPixels];
    sendMouse(window, view, NSEventTypeLeftMouseDown, button);
    [view setControlEnabled:NO];
    [window displayIfNeeded];
    [CATransaction flush];
    require([view colorAtScenePoint:NSMakePoint(buttonLeft + 19, buttonTop + 21)] == 0xff86969f, "disabled appearance missing");
    sendMouse(window, view, NSEventTypeLeftMouseUp, button);
    sendMouse(window, view, NSEventTypeLeftMouseDown, button);
    sendMouse(window, view, NSEventTypeLeftMouseUp, button);
    require(view.state == moved, "disabled button accepted input");
    [view clearControlEnabled];
    [window displayIfNeeded];
    [CATransaction flush];
    require([view colorAtScenePoint:NSMakePoint(buttonLeft + 19, buttonTop + 21)] == 0xfff9d6ad, "clear did not restore enabled default");
    sendMouse(window, view, NSEventTypeLeftMouseDown, button);
    [window displayIfNeeded];
    [CATransaction flush];
    require(view.state == moved && [view colorAtScenePoint:button] == 0xffd5a182,
            "button should show pressed feedback before release");
    sendMouse(window, view, NSEventTypeLeftMouseDragged, outside);
    sendMouse(window, view, NSEventTypeLeftMouseUp, outside);
    [window displayIfNeeded];
    [CATransaction flush];
    require(view.state == moved && [view colorAtScenePoint:button] == 0xff24354a,
            "release outside should cancel reset");
    sendMouse(window, view, NSEventTypeLeftMouseDown, outside);
    sendMouse(window, view, NSEventTypeLeftMouseDragged, button);
    sendMouse(window, view, NSEventTypeLeftMouseUp, button);
    require(view.state == moved, "dragging into a button must not activate it");
    sendMouse(window, view, NSEventTypeLeftMouseDown, button);
    sendMouse(window, view, NSEventTypeLeftMouseDragged, outside);
    sendMouse(window, view, NSEventTypeLeftMouseDragged, button);
    sendMouse(window, view, NSEventTypeLeftMouseUp, button);
    [window displayIfNeeded];
    [CATransaction flush];
    require(view.state == ui_initial() && [view colorAtScenePoint:startPoint] == 0xffffd09b,
            "button should restore the original sun");
    checkPositionLabel(view, ui_x(ui_initial()) - surfaceLeft, ui_y(ui_initial()) - surfaceTop);
    require([view labelPixels] != movedLabelPixels, "reset did not repaint coordinate text");
    puts("Verified live sun coordinates during drag and after reset.");
    puts("Reset sun: verified pressed feedback, cancelled release and reset after resize.");
    dragSamples.report("drag");
    resizeSamples.report("resize");
    [window orderOut:nil];
    [NSApp stop:nil];
    // The timer fires inside nextEventMatchingMask. Wake it so run returns
    // and the managed caller can release its call-scoped callbacks.
    [NSApp postEvent:[NSEvent otherEventWithType:NSEventTypeApplicationDefined
        location:NSZeroPoint modifierFlags:0 timestamp:0 windowNumber:0 context:nil
        subtype:0 data1:0 data2:0] atStart:NO];
}
@end

int runCanvasWindow(bool measure) {
    launched = nowMs();
    if (measure && getenv("NEO_UI_SAMPLE_DRAG")) {
        fprintf(stderr, "PROFILE_DRAG %d\n", getpid());
        fflush(stderr);
    }
    benchmark = measure;
    @autoreleasepool {
        [NSApplication sharedApplication];
        [NSApp setActivationPolicy:NSApplicationActivationPolicyRegular];
        __attribute__((objc_precise_lifetime)) WindowDelegate *delegate = [WindowDelegate new];
        NSApp.delegate = delegate;
        [NSApp run];
        (void)delegate;
    }
    return 0;
}

#ifndef CANVAS_MANAGED_HOST
int main(int argc, char **argv) {
    @autoreleasepool {
        require(chdir(NSBundle.mainBundle.resourcePath.fileSystemRepresentation) == 0,
                "cannot locate bundled drawing adapter");
        return runCanvasWindow(argc == 2 && strcmp(argv[1], "--benchmark") == 0);
    }
}
#endif
