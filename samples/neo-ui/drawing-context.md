# A drawing context for Neo.UI

**Design proposal.** Use `DrawingContext` for the object that a custom control or a DrawingSurface receives during drawing. Keep `Canvas` for the layout panel that positions children and `DrawingSurface` for the element an author places in XAML.

| Framework | Authoring model | Implication for Neo.UI |
| --- | --- | --- |
| Avalonia | A control overrides `Render(DrawingContext)` and draws its content using framework drawing primitives. [Custom rendering](https://docs.avaloniaui.net/docs/graphics-animation/custom-rendering) | A completely custom control can share the primitives used by built-in shapes. |
| WPF | `OnRender(DrawingContext)` describes drawing instructions which the framework retains for later rendering. [UIElement.OnRender](https://learn.microsoft.com/en-us/dotnet/api/system.windows.uielement.onrender) | Keep the API independent of when the backend rasterizes a command. |
| .NET MAUI | A `GraphicsView` delegates drawing to `IDrawable.Draw(ICanvas, RectF)`. Calling `Invalidate()` requests another draw. [GraphicsView](https://learn.microsoft.com/en-us/dotnet/maui/user-interface/controls/graphicsview?view=net-maui-10.0) | Keep the placeable DrawingSurface and give its handler an explicit drawing area. |
| Flutter | A `CustomPainter` receives a canvas and size in local coordinates. Its documentation calls out clipping and balancing saved canvas state. [CustomPainter.paint](https://api.flutter.dev/flutter/rendering/CustomPainter/paint.html) | Have the framework establish the local origin and clip and restore state around each callback. |

## Proposed first contract

A composite control assembles child controls and delegates layout, hit testing, and bubbling to the tree. A painted control supplies its own appearance through a proposed `Render(DrawingContext)` override while retaining the same layout and input contract. A composite can also contain a DrawingSurface for one custom-painted region. Painted details are pixels; an author who needs separately interactive parts must supply hit testing for those parts or model them as child controls.

Pass one framework-owned context and the arranged logical size to each draw callback. Both declarative shapes and authored controls should be able to request a solid rectangle or ellipse fill from that context. A circle fits a square ellipse bound. Pass the color per operation so one control's fill cannot leak into its sibling. Neo.UI.Skia would translate these requests to Skia, including the scale to backing pixels.

Limit context lifetime to the callback. A pointer handler should update the model and invalidate the affected visual. The next draw reads that state. A headless recording context could verify which primitives a custom control requested; a Skia pixel check would verify clipping, blending, and draw order.

Today Neo.UI has shapes, solid colors, and a placeable DrawingSurface. Its experimental draw callback still receives borrowed Skia handles. Before publishing a context API, exercise the same authored drawing routine on the managed engines and scalar AOT, including clipping at non-unit scale and isolation between consecutive callbacks. Control templates and visual states are separate future work.
