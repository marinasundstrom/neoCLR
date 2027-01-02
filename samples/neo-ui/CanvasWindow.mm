#import <AppKit/AppKit.h>
#import <QuartzCore/QuartzCore.h>
#include "window.h"
#include "ViewContent.g.h"
#include "App.g.h"
#include "PointerRoute.h"
#ifdef CANVAS_MANAGED_HOST
void dispatchManagedPointer(int, int, int, bool, std::string&);
void updateManagedPosition(int, int, std::string&);
#else
#include "PositionText.g.h"
#endif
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
static bool measureAnimation;
struct AnimationFrame { double elapsed, draw; int state; };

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
#ifndef CANVAS_MANAGED_HOST
    PointerRoute pointerRoute;
#endif
    NSTrackingArea *tracking;
    BOOL dragging;
    NSTimer *sunTimer;
    int startSun, targetSun;
    double animationStart;
    bool pendingAnimationFrame;
    std::vector<AnimationFrame> animationFrames;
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
- (void)cancelPointer;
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
#ifdef CANVAS_MANAGED_HOST
    updateManagedPosition(ui_x(state) - surfaceLeft, ui_y(state) - surfaceTop, positionText);
#else
    updatePositionText(positionText, ui_x(state) - surfaceLeft, ui_y(state) - surfaceTop);
#endif
    self.needsDisplay = YES;
}
- (void)stopSunAnimation {
    [sunTimer invalidate];
    sunTimer = nil;
}
- (void)advanceSunAt:(double)now {
    if (!sunTimer) return;
    int progress = lround(std::clamp((now - animationStart) / 900.0, 0.0, 1.0) * 1000);
    pendingAnimationFrame = measureAnimation;
    [self applySunState:ui_sun_frame(startSun, targetSun, progress)];
    if (progress == 1000) [self stopSunAnimation];
}
- (void)animateSunTo:(int)next {
    [self stopSunAnimation];
    startSun = state;
    targetSun = next;
    if (measureAnimation) animationFrames.clear();
    animationStart = nowMs();
    __weak SunsetView *weakView = self;
    sunTimer = [NSTimer timerWithTimeInterval:1.0 / 60 repeats:YES block:^(NSTimer *timer) {
        [weakView advanceSunAt:nowMs()];
    }];
    [[NSRunLoop mainRunLoop] addTimer:sunTimer forMode:NSRunLoopCommonModes];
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
    [self stopSunAnimation];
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
        [self cancelPointer];
    }
}
- (void)setControlEnabled:(BOOL)enabled {
    [self applyControlValues:ui_set_enabled(controlValues, enabled)];
}
- (void)clearControlEnabled {
    [self applyControlValues:ui_clear_enabled(controlValues)];
}
- (void)routePointer:(PointerKind)kind event:(NSEvent *)event {
    NSPoint p = [self sceneEvent:event];
#ifdef CANVAS_MANAGED_HOST
    auto previous = positionText;
    dispatchManagedPointer(static_cast<int>(kind), floor(p.x), floor(p.y), ui_enabled(controlValues), positionText);
    if (previous != positionText) self.needsDisplay = YES;
#else
    if (pointerRoute.dispatch(pointerNodes, kind, floor(p.x), floor(p.y), ui_enabled(controlValues), positionText)) {
        self.needsDisplay = YES;
    }
#endif
}
- (void)cancelPointer {
#ifdef CANVAS_MANAGED_HOST
    dispatchManagedPointer(3, 0, 0, ui_enabled(controlValues), positionText);
#else
    pointerRoute.cancel();
#endif
    dragging = NO;
    controlState = 0;
    self.needsDisplay = YES;
}
- (void)updateTrackingAreas {
    [super updateTrackingAreas];
    if (benchmark) return;
    if (tracking) [self removeTrackingArea:tracking];
    tracking = [[NSTrackingArea alloc] initWithRect:NSZeroRect
        options:NSTrackingInVisibleRect | NSTrackingMouseEnteredAndExited | NSTrackingActiveInKeyWindow
        owner:self userInfo:nil];
    [self addTrackingArea:tracking];
}
- (void)trackButtonAt:(NSPoint)p {
    int next = ui_track(controlValues, controlState, floor(p.x), floor(p.y));
    if (next != controlState) {
        controlState = next;
        self.needsDisplay = YES;
    }
}
- (void)mouseExited:(NSEvent *)event { [self mouseMoved:event]; }
- (void)mouseEntered:(NSEvent *)event { [self mouseMoved:event]; }
- (void)mouseMoved:(NSEvent *)event {
    [self trackButtonAt:[self sceneEvent:event]];
    [self routePointer:PointerKind::Moved event:event];
}
- (void)mouseDown:(NSEvent *)event {
    [self routePointer:PointerKind::Pressed event:event];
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
        [self stopSunAnimation];
        grab = p;
        original = NSMakePoint(ui_x(state), ui_y(state));
    }
}
- (void)mouseDragged:(NSEvent *)event {
    [self routePointer:PointerKind::Moved event:event];
    [self updateDrag:event];
}
- (void)updateDrag:(NSEvent *)event {
    NSPoint p = [self sceneEvent:event];
    if (controlState % 4 == 1 || controlState % 4 == 2) {
        [self trackButtonAt:p];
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
    [self routePointer:PointerKind::Released event:event];
    if (controlState % 4 == 1 || controlState % 4 == 2) {
        NSPoint p = [self sceneEvent:event];
        int actionModel = sunTimer ? targetSun : state;
        int next = ui_release(controlValues, actionModel, controlState, floor(p.x), floor(p.y));
        int releasedOver = ui_press(controlValues, floor(p.x), floor(p.y));
        if (releasedOver && releasedOver / 4 == controlState / 4) {
            if (next == ui_initial()) {
                [self stopSunAnimation];
                [self applySunState:next];
            } else if (next != state) {
                [self animateSunTo:next];
            }
        }
        controlState = ui_track(controlValues, 0, floor(p.x), floor(p.y));
        self.needsDisplay = YES;
        return;
    }
    [self updateDrag:event];
    if (dragging) [self applySunState:state];
    dragging = NO;
    [self trackButtonAt:[self sceneEvent:event]];
}
- (uint32_t)colorAtScenePoint:(NSPoint)p {
    NSPoint v = [self viewPoint:p];
    return neo_surface_pixel(surface, v.x * CGBitmapContextGetWidth(bitmap) / NSWidth(self.bounds),
                             v.y * CGBitmapContextGetHeight(bitmap) / NSHeight(self.bounds));
}
- (void)verifySkyCoverage {
    // After the drag this column is clear daylight sky. Scan across band
    // boundaries at sub-point intervals to catch a single bright backing pixel.
    int lastRed = 0;
    for (int q = 8; q < 4 * (boardHeight / 2); ++q) {
        NSPoint point = NSMakePoint(surfaceLeft + 5, surfaceTop + q / 4.0);
        int red = ([self colorAtScenePoint:point] >> 16) & 255;
        require(q == 8 || std::abs(red - lastRed) <= 5, "horizontal seam in resized sky");
        lastRed = red;
    }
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
    if (pendingAnimationFrame) {
        animationFrames.push_back({_finishedMs - animationStart, _drawMs, state});
        pendingAnimationFrame = false;
    }
    if (_frameNumber == 1 && benchmark)
        printf("first draw completed %.3f ms; backing scale %.1f\n", _finishedMs - launched, self.window.backingScaleFactor);
}
- (BOOL)animationComplete {
    return !sunTimer && !pendingAnimationFrame && !animationFrames.empty();
}
- (void)reportAnimationCycle:(int)cycle phase:(const char *)phase {
    require(animationFrames.size() >= 3 && animationFrames.back().state == targetSun,
            "animation did not draw intermediate frames and finish on target");
    for (const auto& frame : animationFrames)
        printf("FRAME,%d,%s,%.3f,%.3f,%d,%d\n", cycle, phase, frame.elapsed, frame.draw,
               frame.state % 8192, frame.state / 8192);
}

@end

static void sendMouse(NSWindow *window, SunsetView *view, NSEventType type, NSPoint scene) {
    NSPoint location = [view convertPoint:[view viewPoint:scene] toView:nil];
    NSEvent *event = [NSEvent mouseEventWithType:type location:location modifierFlags:0
                                       timestamp:NSProcessInfo.processInfo.systemUptime
                                    windowNumber:window.windowNumber context:nil
                                     eventNumber:0 clickCount:1 pressure:1];
    // Deliver the synthetic sequence to the same NSResponder entry points used
    // by AppKit. A background window may drop synthetic drags in sendEvent:.
    switch (type) {
        case NSEventTypeMouseMoved:       [view mouseMoved:event]; break;
        case NSEventTypeLeftMouseDown:    [view mouseDown:event]; break;
        case NSEventTypeLeftMouseDragged: [view mouseDragged:event]; break;
        case NSEventTypeLeftMouseUp:      [view mouseUp:event]; break;
        default: require(false, "unsupported synthetic pointer event");
    }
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
    static void reportSeries(const char *workload, const char *phase, std::vector<double>& values) {
        std::sort(values.begin(), values.end());
        size_t n = values.size();
        printf("%s %s n=%zu median=%.3f ms p95=%.3f ms\n", workload, phase, n,
               (values[(n - 1) / 2] + values[n / 2]) / 2, values[size_t(ceil(.95 * n)) - 1]);
    }
    void report(const char *workload) {
        reportSeries(workload, "draw", draw);
        reportSeries(workload, "dispatch-to-draw-end", endToEnd);
    }
};

// The content view is the sole input surface. Route unpressed motion even when
// the first responder is the window itself.
@interface CanvasWindow : NSWindow
@end
@implementation CanvasWindow
- (void)sendEvent:(NSEvent *)event {
    // Measured events are delivered directly to the responders by sendMouse.
    if (benchmark && (event.type == NSEventTypeMouseMoved || event.type == NSEventTypeLeftMouseDown ||
        event.type == NSEventTypeLeftMouseUp || event.type == NSEventTypeLeftMouseDragged)) return;
    if (event.type == NSEventTypeMouseMoved) {
        NSView *content = self.contentView;
        if (NSPointInRect([content convertPoint:event.locationInWindow fromView:nil], content.bounds)) {
            [content mouseMoved:event];
            return;
        }
    }
    [super sendEvent:event];
}
@end

@interface WindowDelegate : NSObject <NSApplicationDelegate, NSWindowDelegate> {
    NSWindow *window;
    SunsetView *view;
    std::vector<double> hoverDispatch;
    Samples hoverSamples, dragSamples, resizeSamples;
    int step;
    uint64_t initialLabelPixels;
}
@end

@implementation WindowDelegate
- (BOOL)applicationShouldTerminateAfterLastWindowClosed:(NSApplication *)app { return YES; }
- (void)applicationDidFinishLaunching:(NSNotification *)note {
    NSRect rect = NSMakeRect(0, 0, viewWidth, viewHeight);
    window = [[CanvasWindow alloc] initWithContentRect:rect
        styleMask:NSWindowStyleMaskTitled | NSWindowStyleMaskClosable | NSWindowStyleMaskMiniaturizable | NSWindowStyleMaskResizable
        backing:NSBackingStoreBuffered defer:NO];
    window.delegate = self;
    window.releasedWhenClosed = NO;
    window.acceptsMouseMovedEvents = YES;
    window.title = [NSString stringWithUTF8String:(const char *)viewTitle];
    window.contentMinSize = NSMakeSize(viewWidth / 2.0, viewHeight / 2.0);
    view = [[SunsetView alloc] initWithFrame:rect];
    view.autoresizingMask = NSViewWidthSizable | NSViewHeightSizable;
    window.contentView = view;
    [window center];
    [window makeKeyAndOrderFront:nil];
    [NSApp activateIgnoringOtherApps:YES];
    if (benchmark) {
        SEL action = measureAnimation ? @selector(animationStep) : @selector(benchmarkStep);
        [self performSelector:action withObject:nil afterDelay:0.1];
    }
}
- (void)windowDidResignKey:(NSNotification *)note {
    // The benchmark owns its synthetic pointer sequence even if the user switches apps.
    if (!benchmark) [view cancelPointer];
}
- (void)animationStep {
    // One positioning click, a warmup cycle, then two measured cycles.
    // Endpoints are collected after drawing, outside the 900 ms animation.
    if (step > 0) {
        if (![view animationComplete]) {
            [self performSelector:@selector(animationStep) withObject:nil afterDelay:0.1];
            return;
        }
        int phase = (step - 1) % 3;  // 0 sunrise, 1 sunset, 2 night
        int east = boardWidth / 5;
        int x = phase == 0 ? east : boardWidth - east;
        int y = phase == 2 ? boardHeight - 1 : boardHeight * 3 / 4 - 3;
        require(view.state == ui_move(surfaceLeft + x, surfaceTop + y), "wrong animation endpoint");
        checkPositionLabel(view, x, y);
        if (step > 4) {
            const char *names[] = {"night-to-sunrise", "sunrise-to-sunset", "sunset-to-night"};
            [view reportAnimationCycle:1 + (step - 5) / 3 phase:names[phase]];
        }
    }
    if (step == 10) {
        puts("Verified two complete real-time animation cycles.");
        [self finishBenchmark];
        return;
    }
    NSPoint button = NSMakePoint(button1Left + 60, button1Top + 8);
    sendMouse(window, view, NSEventTypeLeftMouseDown, button);
    sendMouse(window, view, NSEventTypeLeftMouseUp, button);
    ++step;
    [self performSelector:@selector(animationStep) withObject:nil afterDelay:1.05];
}
- (void)benchmarkStep {
    NSPoint startPoint = NSMakePoint(ui_x(ui_initial()), ui_y(ui_initial()) - 18);
    if (step == 0) {
        [window displayIfNeeded];
        [CATransaction flush];
        require([view colorAtScenePoint:NSMakePoint(25, 335)] == 0xfff5f2eb &&
                [view colorAtScenePoint:NSMakePoint(25, 337)] == 0xff24384c,
                "panel margin or background missing");
        require([view colorAtScenePoint:NSMakePoint(122, 363)] == 0xff496273 &&
                [view colorAtScenePoint:NSMakePoint(125, 363)] == 0xff24384c,
                "rectangle fill or right padding missing");
        require([view colorAtScenePoint:NSMakePoint(91, 345)] == 0xff24384c &&
                [view colorAtScenePoint:NSMakePoint(103, 358)] == 0xffffd09b,
                "ellipse outline or overlapping fill is incorrect");
        puts("Verified XAML shape fills, paint order, margin and padding.");
        initialLabelPixels = [view labelPixels];
        require(view.frameNumber && [view colorAtScenePoint:startPoint] == 0xffffd09b, "initial sun missing");
        require([view colorAtScenePoint:NSMakePoint(surfaceLeft - 1, surfaceTop)] == 0xfff5f2eb &&
                [view colorAtScenePoint:NSMakePoint(surfaceLeft, surfaceTop)] == 0xff0f2b50,
                "drawing surface bounds do not match XAML placement");
        sendMouse(window, view, NSEventTypeMouseMoved, NSMakePoint(surfaceLeft + 41, surfaceTop + 73));
        require(strcmp([view positionText], "Pointer   X: 41   Y: 73") == 0, "XAML hover handler missed local coordinates");
        sendMouse(window, view, NSEventTypeMouseMoved, NSMakePoint(surfaceLeft - 1, surfaceTop));
        require(strcmp([view positionText], "Pointer   X: 41   Y: 73") == 0, "outside hover reached the surface");
        // Warm the hover path before timing one changing label and forced draw per event.
        for (int i = 0; i < 68; ++i) {
            NSPoint p = NSMakePoint(surfaceLeft + 8 + i, surfaceTop + 12);
            NSUInteger before = view.frameNumber;
            double start = nowMs();
            sendMouse(window, view, NSEventTypeMouseMoved, p);
            double dispatched = nowMs();
            [window displayIfNeeded];
            [CATransaction flush];
            if (i >= 8) hoverDispatch.push_back(dispatched - start);
            if (i >= 8) hoverSamples.append(view, start);
            std::string expected = "Pointer   X: " + std::to_string(8 + i) + "   Y: 12";
            require(view.frameNumber > before && expected == [view positionText], "hover did not update and draw");
        }
        NSPoint boardPoint = NSMakePoint(surfaceLeft + 8, surfaceTop + 12);
        sendMouse(window, view, NSEventTypeLeftMouseDown, boardPoint);
        require(strcmp([view positionText], "Pressed   X: 8   Y: 12") == 0, "XAML press missing");
        sendMouse(window, view, NSEventTypeLeftMouseDragged, NSMakePoint(surfaceLeft - 3, surfaceTop + 12));
        require(strcmp([view positionText], "Pointer   X: -3   Y: 12") == 0, "captured move lost source");
        sendMouse(window, view, NSEventTypeLeftMouseUp, NSMakePoint(surfaceLeft - 3, surfaceTop + 12));
        require(strcmp([view positionText], "Released   X: -3   Y: 12") == 0, "captured release missing");
        puts("Verified XAML pointer press, hover, captured movement and release.");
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
        [view verifySkyCoverage];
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
    NSPoint outside = NSMakePoint(440, 345);
    auto buttonColors = [&](uint32_t background, uint32_t foreground, const char *description) {
        [window displayIfNeeded];
        [CATransaction flush];
        auto bg = [view colorAtScenePoint:button];
        auto fg = [view colorAtScenePoint:NSMakePoint(buttonLeft + 19, buttonTop + 21)];
        if (bg != background || fg != foreground) {
            fprintf(stderr, "%s: observed %08x/%08x, expected %08x/%08x\n", description, bg, fg, background, foreground);
            require(false, description);
        }
    };
    sendMouse(window, view, NSEventTypeMouseMoved, outside);
    buttonColors(0xff24354a, 0xfff9d6ad, "normal colors");
    sendMouse(window, view, NSEventTypeMouseMoved, button);
    buttonColors(0xff354c5a, 0xfff9d6ad, "pointer-over colors");
    int moved = view.state;
    uint64_t movedLabelPixels = [view labelPixels];
    sendMouse(window, view, NSEventTypeLeftMouseDown, button);
    buttonColors(0xffd5a182, 0xff24354a, "press colors");
    [view setControlEnabled:NO];
    buttonColors(0xff24354a, 0xff86969f, "disable during press");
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
    buttonColors(0xff24354a, 0xfff9d6ad, "captured drag outside");
    sendMouse(window, view, NSEventTypeLeftMouseDragged, button);
    buttonColors(0xffd5a182, 0xff24354a, "captured drag back inside");
    sendMouse(window, view, NSEventTypeLeftMouseUp, button);
    [window displayIfNeeded];
    [CATransaction flush];
    buttonColors(0xff354c5a, 0xfff9d6ad, "release restores pointer-over colors");
    require(view.state == ui_initial() && [view colorAtScenePoint:startPoint] == 0xffffd09b,
            "button should restore the original sun");
    checkPositionLabel(view, ui_x(ui_initial()) - surfaceLeft, ui_y(ui_initial()) - surfaceTop);
    require([view labelPixels] != movedLabelPixels, "reset did not repaint coordinate text");
    NSPoint cycle = NSMakePoint(button1Left + 60, button1Top + 8);
    auto clickCycle = [&] {
        sendMouse(window, view, NSEventTypeLeftMouseDown, cycle);
        sendMouse(window, view, NSEventTypeLeftMouseUp, cycle);
    };
    auto moonContrast = [&] {
        int cx = ui_x(view.state) - surfaceLeft;
        int cy = ui_y(view.state) - surfaceTop;
        int horizon = boardHeight * 3 / 4;
        int light = std::max(0, (horizon - cy) * 100 / horizon);
        int x = surfaceLeft + boardWidth - 18 - cx * (boardWidth - 36) / boardWidth;
        int y = surfaceTop + 22 + light * (horizon - 48) / 100;
        // The red-channel difference samples the disc and the same sky band.
        int disc = ([view colorAtScenePoint:NSMakePoint(x, y)] >> 16) & 255;
        int sky = ([view colorAtScenePoint:NSMakePoint(x + 17, y)] >> 16) & 255;
        return disc - sky;
    };
    [view setControlEnabled:NO];
    sendMouse(window, view, NSEventTypeMouseMoved, cycle);
    [window displayIfNeeded];
    [CATransaction flush];
    if ([view colorAtScenePoint:cycle] != 0xff354c5a)
        fprintf(stderr, "Cycle sky hover pixel %08x, encoded hover %d\n", [view colorAtScenePoint:cycle],
                ui_track(ui_set_enabled(ui_control_values(), 0), 0, cycle.x, cycle.y));
    require([view colorAtScenePoint:cycle] == 0xff354c5a, "second button did not hover");
    buttonColors(0xff24354a, 0xff86969f, "first button independently disabled");
    sendMouse(window, view, NSEventTypeLeftMouseDown, cycle);
    [window displayIfNeeded];
    [CATransaction flush];
    require([view colorAtScenePoint:cycle] == 0xffd5a182, "second button did not press");
    sendMouse(window, view, NSEventTypeLeftMouseUp, cycle);
    // Give the production timer a turn before probing the remaining timeline.
    NSDate *deadline = [NSDate dateWithTimeIntervalSinceNow:0.6];
    while (view.state == ui_initial() && deadline.timeIntervalSinceNow > 0) {
        [[NSRunLoop mainRunLoop] runUntilDate:[NSDate dateWithTimeIntervalSinceNow:0.02]];
    }
    require(view.state != ui_initial(), "AppKit timer did not advance the animation");
    [view advanceSunAt:nowMs() + 300];
    require(view.state != ui_initial() && ui_x(view.state) > surfaceLeft + boardWidth / 5,
            "animation did not pass through an intermediate position");
    [window displayIfNeeded];
    [CATransaction flush];
    require(moonContrast() > 0, "moon did not follow animated sun");
    NSPoint movingSun = NSMakePoint(ui_x(view.state), ui_y(view.state));
    sendMouse(window, view, NSEventTypeLeftMouseDown, movingSun);
    NSPoint manual = NSMakePoint(surfaceLeft + 90, surfaceTop + 50);
    sendMouse(window, view, NSEventTypeLeftMouseDragged, manual);
    sendMouse(window, view, NSEventTypeLeftMouseUp, manual);
    [view advanceSunAt:nowMs() + 1000];
    require(view.state == ui_move(manual.x, manual.y), "manual drag did not take over animation");
    checkPositionLabel(view, 90, 50);
    [window displayIfNeeded];
    [CATransaction flush];
    NSPoint sky = NSMakePoint(surfaceLeft + 4, surfaceTop + 4);
    NSPoint star = NSMakePoint(surfaceLeft + 245, surfaceTop + 79);
    NSPoint besideStar = NSMakePoint(surfaceLeft + 240, surfaceTop + 79);
    require([view colorAtScenePoint:star] == [view colorAtScenePoint:besideStar], "daylight still contains stars");
    int dayMoon = moonContrast();
    require(dayMoon > 0 && dayMoon < 45, "expected a faint daylight moon");
    uint32_t highSky = [view colorAtScenePoint:sky];
    clickCycle();
    [view advanceSunAt:nowMs() + 1000];
    [window displayIfNeeded];
    [CATransaction flush];
    require(ui_x(view.state) == surfaceLeft + boardWidth - boardWidth / 5 &&
            highSky != [view colorAtScenePoint:sky], "sunset or altitude-driven sky missing");
    NSPoint horizonSky = NSMakePoint(surfaceLeft + 8, surfaceTop + boardHeight * 3 / 4 - 5);
    require([view colorAtScenePoint:star] != [view colorAtScenePoint:besideStar], "twilight star missing");
    require(moonContrast() > dayMoon + 65, "moon did not brighten at night");
    uint32_t sunsetColor = [view colorAtScenePoint:horizonSky];
    clickCycle();
    [view advanceSunAt:nowMs() + 300];
    int waterline = surfaceTop + boardHeight * 3 / 4;
    require(ui_y(view.state) > waterline && ui_y(view.state) < waterline + 30,
            "sunset animation must pass through a partly visible disc");
    [window displayIfNeeded];
    [CATransaction flush];
    NSPoint rim = NSMakePoint(ui_x(view.state), waterline - 2);
    require([view colorAtScenePoint:rim] == 0xffffd09b, "partial sunset disc missing above water");
    [view advanceSunAt:nowMs() + 1000];
    [window displayIfNeeded];
    [CATransaction flush];
    int nightState = view.state;
    NSPoint hidden = NSMakePoint(ui_x(nightState), ui_y(nightState));
    require(hidden.y == surfaceTop + boardHeight - 1, "cycle did not finish below the horizon");
    require([view colorAtScenePoint:rim] != 0xffffd09b, "sun remained visible at night");
    uint32_t nightSky = [view colorAtScenePoint:horizonSky];
    require(((nightSky >> 16) & 255) < 16 && nightSky != sunsetColor, "sky did not reach night");
    NSPoint water = NSMakePoint(hidden.x, surfaceTop + boardHeight * 3 / 4 + 2);
    require((([view colorAtScenePoint:water] >> 16) & 255) < 65, "sun reflection remained at night");
    require(moonContrast() > dayMoon + 65, "moon missing at night");
    clickCycle();
    [view advanceSunAt:nowMs() + 1000];
    [window displayIfNeeded];
    [CATransaction flush];
    require([view colorAtScenePoint:horizonSky] != sunsetColor, "sunrise and sunset used the same horizon color");
    require(ui_x(view.state) == surfaceLeft + boardWidth / 5, "sunrise preset missing");
    NSPoint rising = NSMakePoint(ui_x(view.state), ui_y(view.state));
    sendMouse(window, view, NSEventTypeLeftMouseDown, rising);
    sendMouse(window, view, NSEventTypeLeftMouseDragged, hidden);
    sendMouse(window, view, NSEventTypeLeftMouseUp, hidden);
    [window displayIfNeeded];
    [CATransaction flush];
    require(view.state == nightState && [view colorAtScenePoint:horizonSky] == nightSky,
            "manual drag below the horizon did not reproduce night");
    checkPositionLabel(view, hidden.x - surfaceLeft, boardHeight - 1);
    sendMouse(window, view, NSEventTypeLeftMouseDown, hidden);
    sendMouse(window, view, NSEventTypeLeftMouseDragged, manual);
    sendMouse(window, view, NSEventTypeLeftMouseUp, manual);
    [window displayIfNeeded];
    [CATransaction flush];
    require([view colorAtScenePoint:manual] == 0xffffd09b, "could not drag the hidden sun back into daylight");
    for (NSSize size : {NSMakeSize(361, 203), NSMakeSize(507, 367), NSMakeSize(723, 399)}) {
        [window setContentSize:size];
        [window displayIfNeeded];
        [CATransaction flush];
        require(NSEqualSizes(view.bounds.size, size), "resize coverage check missed target size");
        [view verifySkyCoverage];
    }
    puts("Verified sky coverage at 30 growing sizes and three smaller window sizes.");
    puts("Verified full sunset, night sky and water, next sunrise, and dragging below and above the horizon.");
    [view clearControlEnabled];
    puts("Verified shared style, independent button states, animated sunrise and sunset, sky color, moon motion and manual takeover.");
    puts("Verified live sun coordinates during drag and after reset.");
    puts("Verified XAML button colors on hover, press, drag outside and back inside, release, and disable.");
    puts("Reset sun: verified pressed feedback, cancelled release and reset after resize.");
    Samples::reportSeries("hover", "dispatch", hoverDispatch);
    hoverSamples.report("hover");
    dragSamples.report("drag");
    resizeSamples.report("resize");
    [self finishBenchmark];
}
- (void)finishBenchmark {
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
    measureAnimation = measure && getenv("NEO_UI_ANIMATION_BENCHMARK");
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
