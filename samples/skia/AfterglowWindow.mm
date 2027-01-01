#import <AppKit/AppKit.h>
#import <QuartzCore/QuartzCore.h>
#include "window.h"
#include <algorithm>
#include <cmath>
#include <cstdio>
#include <cstdlib>
#include <vector>
#include <unistd.h>
#include <time.h>

extern "C" {
void *afterglow_surface(int, int, void *, size_t);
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
        fprintf(stderr, "Afterglow: %s\n", description);
        exit(1);
    }
}

@interface SunsetView : NSView {
    CGContextRef bitmap;
    void *surface, *paint;
    int state;
    BOOL dragging, buttonCaptured, buttonPressed;
    NSPoint grab, original;
}
@property(readonly) int state;
@property(readonly) NSUInteger frameNumber;
@property(readonly) double drawMs;
@property(readonly) double finishedMs;
- (NSPoint)scenePoint:(NSPoint)point;
- (NSPoint)viewPoint:(NSPoint)point;
- (uint32_t)colorAtScenePoint:(NSPoint)point;
@end

@implementation SunsetView
@synthesize state;
- (instancetype)initWithFrame:(NSRect)frame {
    if ((self = [super initWithFrame:frame])) {
        paint = neo_paint_create();
        require(paint, "paint allocation failed");
        neo_paint_antialias(paint, 1);
        state = afterglow_initial();
    }
    return self;
}
- (BOOL)isFlipped { return YES; }
- (BOOL)isOpaque { return YES; }
- (BOOL)acceptsFirstMouse:(NSEvent *)event { return YES; }
- (void)releaseBitmap {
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
    return MIN(NSWidth(self.bounds) / 720, NSHeight(self.bounds) / 400);
}
- (NSPoint)viewPoint:(NSPoint)p {
    CGFloat scale = [self sceneScale];
    return NSMakePoint(NSMidX(self.bounds) + (p.x - 360) * scale,
                       NSMidY(self.bounds) + (p.y - 200) * scale);
}
- (NSPoint)scenePoint:(NSPoint)p {
    CGFloat scale = [self sceneScale];
    return NSMakePoint(360 + (p.x - NSMidX(self.bounds)) / scale,
                       200 + (p.y - NSMidY(self.bounds)) / scale);
}
- (NSPoint)sceneEvent:(NSEvent *)event {
    return [self scenePoint:[self convertPoint:event.locationInWindow fromView:nil]];
}
- (void)mouseDown:(NSEvent *)event {
    NSPoint p = [self sceneEvent:event];
    buttonCaptured = afterglow_button_hit(floor(p.x), floor(p.y));
    if (buttonCaptured) {
        dragging = NO;
        buttonPressed = YES;
        self.needsDisplay = YES;
        return;
    }
    dragging = p.x >= 0 && p.x < 720 && p.y >= 0 && p.y < 400 &&
               afterglow_hit(state, lround(p.x), lround(p.y));
    if (dragging) {
        grab = p;
        original = NSMakePoint(state % 720, state / 720);
    }
}
- (void)mouseDragged:(NSEvent *)event {
    NSPoint p = [self sceneEvent:event];
    if (buttonCaptured) {
        BOOL inside = afterglow_button_hit(floor(p.x), floor(p.y));
        if (buttonPressed != inside) {
            buttonPressed = inside;
            self.needsDisplay = YES;
        }
        return;
    }
    if (!dragging) return;
    int next = afterglow_move(lround(original.x + p.x - grab.x),
                              lround(original.y + p.y - grab.y));
    if (next != state) {
        state = next;
        self.needsDisplay = YES;
    }
}
- (void)mouseUp:(NSEvent *)event {
    if (buttonCaptured) {
        NSPoint p = [self sceneEvent:event];
        state = afterglow_button_release(state, floor(p.x), floor(p.y));
        buttonCaptured = buttonPressed = NO;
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
        surface = afterglow_surface(w, h, CGBitmapContextGetData(bitmap), CGBitmapContextGetBytesPerRow(bitmap));
        require(surface, "Skia could not wrap the bitmap");
    }
    static char resetLabel[] = "Reset sun";
    afterglow_draw(neo_surface_canvas(surface), paint, state, resetLabel, buttonPressed);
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
}
@end

@implementation WindowDelegate
- (BOOL)applicationShouldTerminateAfterLastWindowClosed:(NSApplication *)app { return YES; }
- (void)applicationDidFinishLaunching:(NSNotification *)note {
    NSRect rect = NSMakeRect(0, 0, 720, 400);
    window = [[NSWindow alloc] initWithContentRect:rect
        styleMask:NSWindowStyleMaskTitled | NSWindowStyleMaskClosable | NSWindowStyleMaskMiniaturizable | NSWindowStyleMaskResizable
        backing:NSBackingStoreBuffered defer:NO];
    window.releasedWhenClosed = NO;
    window.title = @"Afterglow";
    window.contentMinSize = NSMakeSize(360, 200);
    view = [[SunsetView alloc] initWithFrame:rect];
    view.autoresizingMask = NSViewWidthSizable | NSViewHeightSizable;
    window.contentView = view;
    [window center];
    [window makeKeyAndOrderFront:nil];
    [NSApp activateIgnoringOtherApps:YES];
    if (benchmark) [self performSelector:@selector(benchmarkStep) withObject:nil afterDelay:0.1];
}
- (void)benchmarkStep {
    NSPoint startPoint = NSMakePoint(414, 214);
    if (step == 0) {
        [window displayIfNeeded];
        [CATransaction flush];
        require(view.frameNumber && [view colorAtScenePoint:startPoint] == 0xffffd09b, "initial sun missing");
        sendMouse(window, view, NSEventTypeLeftMouseDown, NSMakePoint(10, 10));
        sendMouse(window, view, NSEventTypeLeftMouseDragged, NSMakePoint(40, 40));
        sendMouse(window, view, NSEventTypeLeftMouseUp, NSMakePoint(40, 40));
        require(view.state == afterglow_initial(), "background drag moved sun");
        sendMouse(window, view, NSEventTypeLeftMouseDown, startPoint);
    }
    NSUInteger before = view.frameNumber;
    double start = nowMs();
    if (step < 60) {
        NSPoint p = NSMakePoint(410 - 4 * step, 212 - 2 * step);
        sendMouse(window, view, NSEventTypeLeftMouseDragged, p);
        [window displayIfNeeded];
        [CATransaction flush];
        require(view.frameNumber > before && view.state == afterglow_move(p.x, p.y + 18), "drag failed");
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
    require([view colorAtScenePoint:NSMakePoint(view.state % 720, view.state / 720)] == 0xffffd09b,
            "rendered sun did not follow input");
    if (++step < 90) {
        [self performSelector:@selector(benchmarkStep) withObject:nil afterDelay:0.016];
        return;
    }
    // A second drag uses the resized view's input transform.
    NSPoint center = NSMakePoint(view.state % 720, view.state / 720);
    sendMouse(window, view, NSEventTypeLeftMouseDown, center);
    sendMouse(window, view, NSEventTypeLeftMouseDragged, NSMakePoint(360, 100));
    sendMouse(window, view, NSEventTypeLeftMouseUp, NSMakePoint(360, 100));
    [window displayIfNeeded];
    [CATransaction flush];
    require(view.state == afterglow_move(360, 100), "drag after resize failed");
    NSPoint button = NSMakePoint(640, 346);
    NSPoint outside = NSMakePoint(550, 345);
    int moved = view.state;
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
    sendMouse(window, view, NSEventTypeLeftMouseDown, button);
    sendMouse(window, view, NSEventTypeLeftMouseUp, button);
    [window displayIfNeeded];
    [CATransaction flush];
    require(view.state == afterglow_initial() && [view colorAtScenePoint:startPoint] == 0xffffd09b,
            "button should restore the original sun");
    puts("Reset sun: verified pressed feedback, cancelled release and reset after resize.");
    dragSamples.report("drag");
    resizeSamples.report("resize");
    [window performClose:nil];
}
@end

int main(int argc, char **argv) {
    launched = nowMs();
    benchmark = argc == 2 && strcmp(argv[1], "--benchmark") == 0;
    @autoreleasepool {
        require(chdir(NSBundle.mainBundle.resourcePath.fileSystemRepresentation) == 0,
                "cannot locate bundled drawing adapter");
        [NSApplication sharedApplication];
        [NSApp setActivationPolicy:NSApplicationActivationPolicyRegular];
        __attribute__((objc_precise_lifetime)) WindowDelegate *delegate = [WindowDelegate new];
        NSApp.delegate = delegate;
        [NSApp run];
        (void)delegate;
    }
    return 0;
}
