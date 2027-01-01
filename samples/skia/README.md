# Neo.Skia raster experiment

A Raven program draws 96 circles on a 288 × 192 CPU surface. The drawing loop stays in Raven and crosses the C ABI for every circle. A small C++ adapter links Skia from Aseprite's macOS ARM64 m124 distribution. SkiaSharp inspired the surface, canvas and paint model. The experiment has no SkiaSharp dependency.

## Role in a future UI framework

Neo.Skia is a candidate drawing layer for a Raven UI library. The Afterglow window exercises a platform host supplying a surface, delivering input, and presenting the output of a Raven drawing routine. A UI library above it could own layout, focus, controls and application state.

## Windowed Afterglow on macOS ARM64

![Afterglow window with a draggable sun over the landscape and a Reset sun button](afterglow-window.png)

With the SDK and Skia archive configured as below, run from this directory:

```sh
python3 run.py native --sample window
```

This builds and opens `build/Afterglow.app`. Drag the visible disc to move the sun and its reflection. Click **Reset sun** in the lower-right corner to return the sun and reflection to their opening position. Dragging off the button before releasing cancels the click. The sun's center stays above the horizon. Drag a window edge to resize. The scene keeps its aspect ratio, with margins when the window shape differs. Double-click the built app to reopen it.

[Window.rvn](Window.rvn) supplies native exports for initial state, hit testing, clamping movement and drawing. The AppKit view retains the state value returned by Raven and handles mouse capture, Retina coordinates, invalidation and presentation. The [shared scene](AfterglowScene.rvn) also draws the console PNG. The window rasterizes at backing resolution, reuses its paint and bitmap between drag frames and recreates the bitmap when its pixel dimensions change.

### First Raven control

[ResetButton.rvn](ResetButton.rvn) defines the button bounds, hit test, release action and painting. The window draws it over the sea after drawing the reflection. The control uses Neo.Skia rounded rectangles, a circle and a UTF-8 text draw. The inset changes color and the label shifts one pixel while pressed. AppKit forwards pointer events and retains capture until release. A click that starts elsewhere cannot activate the button. The host lends the UTF-8 label to Raven for the draw call.

### Native interop exercised by the window

The native compiler generates a C header for the Raven exports. On a drag, AppKit calls the hit-test and movement exports with integer scene coordinates. On redraw it passes borrowed canvas and paint pointers to the Raven draw export. The Raven scene then calls the dynamically loaded Skia adapter through `NativeImport`. The app bundle carries the adapter so Finder launches use the same import path as the benchmark.

The interaction checks inspect both the integer state returned across the ABI and a pixel produced through the imported drawing functions. Resizing replaces the backing storage and canvas, exercising their lifetime across successive draws on the UI thread.

### Measure native window interaction

```sh
python3 run.py native --sample window --benchmark --repeat 3
```

Each launch opens a real window, dispatches 60 synthetic drag events to it and changes its content size 30 times, from 720 × 400 to 840 × 460 points. The runner requests a display after each step and lets AppKit service the run loop between steps. It checks the sun's state and sampled color, rejection of background drags, and a second drag in the resized window. The benchmark closes its own window.

Draw time covers CPU rendering and the Quartz image draw call. Resize draws include allocation of a new backing surface. Dispatch-to-draw-end also includes host event or size-change handling. Startup is measured from entry into the host's main function through its first completed draw. Display compositor latency and monitor scanout are outside these measurements.

On an Apple M1 with a 2× backing scale, three native launches produced these ranges of per-launch statistics. Each launch measured 60 drags and 30 resizes.

| Dispatch to completed draw | Median | 95th percentile |
| --- | ---: | ---: |
| Sun drag | 3.34–3.44 ms | 3.73–5.20 ms |
| Window resize | 5.07–5.20 ms | 5.74–6.17 ms |

First draw completed in 205–247 ms. The measured build took 3.13 s for Raven emission, 1.43 s for AOT, and 1.22 s for the window host link. The adapter and import resolver took a further 1.47 s using the prebuilt Skia archive.

## Reproduce

Use macOS ARM64, Xcode command line tools, Python 3 and a neoCLR SDK with Raven, System.Runtime, the JIT host and the scalar native-import backend. Set `NeoClrBundleRoot` to that SDK. From this directory:

```sh
mkdir -p build
curl -fL https://github.com/aseprite/skia/releases/download/m124-08a5439a6b/Skia-macOS-Release-arm64.zip -o build/skia.zip
echo '22663000967fc2c3f1a78190082228474955de02ffd13a352b39a48b204dac9a  build/skia.zip' | shasum -a 256 -c -
unzip -qo build/skia.zip -d build/skia
python3 run.py interpreter
python3 run.py jit
python3 run.py native
```

Alternatively, set `SKIA_ROOT` to the extracted archive. Each invocation rebuilds its inputs, reports build and process wall times and attempts the requested engine. Successful runs write and verify `build/circles.ppm`. The two native libraries resolve relative to the sample working directory. The downloaded archive carries the upstream licenses.

## Afterglow console sample

[Afterglow.rvn](Afterglow.rvn) paints a 720 × 400 sunset and writes a PNG. A radial sky gradient and translucent discs frame the sun. The horizon cuts across the disc, and narrow rectangles form the water and its reflections. The entire composition lives in Raven. Skia handles rasterization and PNG encoding. This example takes inspiration from the [SkiaSharp Basic console sample](https://github.com/dotnet/SkiaSharp/blob/main/samples/Basic/Console/SkiaSharpSample/Program.cs).

Use the same SDK and extracted Skia archive as above. From this directory:

```sh
python3 run.py native --sample afterglow
python3 run.py interpreter --sample afterglow
open build/afterglow.png
```

The circle benchmark remains the default workload. JIT qualification is deferred until the ongoing JIT optimization work is ready.

## Binding surface

The [Raven declarations](../../extensions/Neo.Skia/Raster.rvn) expose a low-level, unsafe experiment. Its pointers are untyped. Pass a live handle of the indicated kind on the creating thread.

| Operation | Contract |
| --- | --- |
| CreateSurface(width, height) | Allocates a premultiplied N32 raster surface. Check for null before use. |
| GetCanvas(surface) | Borrows the canvas until the surface is destroyed. |
| CreatePaint() | Allocates a paint. Check for null before use. |
| Clear(canvas, color) | Fills the surface with an unsigned ARGB color. |
| SetColor(paint, color) | Changes the paint's unsigned ARGB color. |
| SetAntialias(paint, enabled) | Enables edge smoothing for a nonzero integer, or disables it for zero. |
| DrawRect(canvas, x, y, width, height, paint) | Fills an axis-aligned rectangle in pixel coordinates. |
| FillRadialGradient(canvas, x, y, radius, inner, outer) | Fills the canvas with a two-color radial gradient. Supply a positive radius in pixels. The edge color extends past the radius. |
| DrawCircle(canvas, x, y, radius, paint) | Draws a filled circle using integer pixel coordinates. |
| DestroyPaint(paint), DestroySurface(surface) | Release each successfully created owner exactly once. |

The sample's timing and image writer live outside the Raven binding. Raw handle ownership and integer coordinates keep the first experiment within the scalar import profile.

## Engine behavior

The interpreter loads the sample and Neo.Skia as separate assemblies. The JIT in the tested SDK rejects a reachable native import during compilation. A separate probe containing only surface creation and destruction also fails. The runner reports that failure directly. The subsequent [Neo.UI window benchmark](../neo-ui/README.md#compare-execution-engines) verifies surface creation with the development demand-JIT CLI and compares drag and resize across three engines.

Scalar AOT accepts native imports when the Raven compiler emits the binding declarations and sample into one assembly. Compiling the same consumer with a separate binding module and passing it to scalar codegen produced an external-call identity/signature error. The native executable still loads the adapter and instrumentation dylibs at runtime.

The sample warms up with one grid, then measures seven batches of 20 grids (1,920 individual draw calls per batch). Each batch includes the Raven loops, import dispatch and Skia CPU rasterization. Surface setup, paint setup, image export and startup are outside the batch. Process time includes startup and export.

## Benchmark results

On 2027-01-01, Apple M1, macOS 27.0.1, repository base `a1bd00dff`, SDK bundle `shipping-html-8juElf`. Each working engine ran in five fresh processes, seven timed batches per process. Engine groups ran sequentially. Every process produced the same verified image. To repeat:

```sh
for engine in c native interpreter; do
    python3 run.py "$engine" --repeat 5 || exit 1
done
```

| Caller | Median batch | Batch min–max | Median whole process |
| --- | ---: | ---: | ---: |
| Clang C, -O2 | 1.529 ms | 1.499–3.343 ms | 21.455 ms |
| Raven scalar AOT | 1.580 ms | 1.509–2.492 ms | 26.926 ms |
| Raven interpreter | 29.112 ms | 24.714–56.859 ms | 2,074.131 ms |
| Raven JIT | Compilation rejected | — | — |

AOT and C batch ranges overlap. The interpreter median was 18.4 times the AOT median. These numbers characterize small, opaque, CPU-rasterized circles with one import per draw. They combine language loop, dispatch and raster costs. The C baseline calls the same adapter through the same shared library. Whole-process timings also include loader work, warm-up, all seven batches, image readback and file output.

One native build took 3.126 s for Raven emission, 1.519 s for AOT codegen and 0.120 s to link the executable. The prebuilt Skia archive was already extracted. Building its adapter took another 0.480 s and the sample instrumentation 0.067 s. The separate interpreter build took 2.940 s for the binding and 3.179 s for the consumer.
