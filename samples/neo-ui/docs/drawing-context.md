# A drawing context for Neo.UI

A custom control receives a `DrawingContext` during rendering. A `Canvas` positions children. A `DrawingSurface` gives a XAML view a region for programmatic drawing.

| Framework | Authoring model | Implication for Neo.UI |
| --- | --- | --- |
| Avalonia | A control overrides `Render(DrawingContext)` and draws its content using framework drawing primitives. [Custom rendering](https://docs.avaloniaui.net/docs/graphics-animation/custom-rendering) | A completely custom control can share the primitives used by built-in shapes. |
| WPF | `OnRender(DrawingContext)` describes drawing instructions which the framework retains for later rendering. [UIElement.OnRender](https://learn.microsoft.com/en-us/dotnet/api/system.windows.uielement.onrender) | Keep the API independent of when the backend rasterizes a command. |
| .NET MAUI | A `GraphicsView` delegates drawing to `IDrawable.Draw(ICanvas, RectF)`. Calling `Invalidate()` requests another draw. [GraphicsView](https://learn.microsoft.com/en-us/dotnet/maui/user-interface/controls/graphicsview?view=net-maui-10.0) | Keep the placeable DrawingSurface and give its handler an explicit drawing area. |
| Flutter | A `CustomPainter` receives a canvas and size in local coordinates. Its documentation calls out clipping and balancing saved canvas state. [CustomPainter.paint](https://api.flutter.dev/flutter/rendering/CustomPainter/paint.html) | Have the framework establish the local origin and clip and restore state around each callback. |

## Rendering contract

Override `Control.Render(context: DrawingContext)` to paint a custom control. To paint a region inside a composite, place a DrawingSurface in XAML and bind its `Draw` method. The generator creates a DrawingSurface override that calls the named window method with the context, model and arranged dimensions. The sample's [sun drawing routine](../src/SunDrawing.rvn) uses one rectangle and a series of ellipse fills.

Both operations take integer bounds in local logical units and a straight-alpha ARGB color. The backend establishes a local origin and clip before rendering and restores the previous canvas state afterwards. Use the context during the callback. A recording context can implement the same operations for headless control tests.

The managed presenter dispatches through the live control tree. The scalar native presenter resolves the forwarded XAML draw handler at build time and specializes the same drawing routine to an opaque scope token. The Skia adapter checks that scope on every fill. Arbitrary managed overrides in a native control tree would require a richer AOT profile.

Painted details share their control's input region. Use child controls or implement hit testing for individually interactive details. The [Reset button](../README.md#a-button-drawn-from-xaml) demonstrates state setters on a XAML-drawn visual. Control templates remain future work.
