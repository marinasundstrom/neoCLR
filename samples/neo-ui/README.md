# Neo.UI Canvas

A macOS ARM64 prototype of a Raven window authored in XAML. Click **Cycle sky** to animate the sun through sunrise, sunset and night, or grab it mid-flight and drag it above or below the horizon. The label shows its center in logical units from the surface’s top-left corner, with X increasing rightward and Y downward. Click **Reset sun** to return it to the center. The [Afterglow sample](../skia/README.md) is a separate application.

![The native Neo.UI window animating sunrise, sunset, full night and the return to sunrise](day-night-cycle.gif)

## Project layout

The canvas keeps its Raven, XAML and native host sources in `src/`, window checks in `test/`, and offscreen measurement hosts in `benchmark/`. Run the root `run.py` script to generate XAML bindings, link Skia and AppKit, and build the application under `build/`.

The [Neo.UI library](../../extensions/Neo.UI/) has its own `src/`, `test/` and `benchmark/` folders. With the standalone Neo CLI and a framework-enabled SDK, run the following from the repository root:

```sh
neo build --project extensions/Neo.UI.Skia
neo test --project extensions/Neo.UI
neo benchmark --project extensions/Neo.UI -- --category input
```

Building the Skia backend also builds its Neo.UI project reference. The input benchmark measures a pointer sweep through rectangular bounds. The sample’s native benchmarks below measure rendering and window interaction. For native measurements, pass the matching SDK runtime directory, for example `python3 run.py --compare-engines "$NeoClrBundleRoot/bin" --render-cost` from the sample folder. The library projects include XML Raven project files for VS Code.

## Run

Use the neoCLR SDK bundle with Raven and the scalar native-import backend, Python 3, Xcode command line tools and the pinned arm64 Skia m124 archive. From this folder, with `NeoClrBundleRoot` set to the SDK:

```sh
mkdir -p build
curl -fL https://github.com/aseprite/skia/releases/download/m124-08a5439a6b/Skia-macOS-Release-arm64.zip -o build/skia.zip
echo '22663000967fc2c3f1a78190082228474955de02ffd13a352b39a48b204dac9a  build/skia.zip' | shasum -a 256 -c -
unzip -qo build/skia.zip -d build/skia
python3 run.py
```

Set `SKIA_ROOT` to an existing extracted archive to skip the download. The command builds and launches `build/CanvasControls.app`. Open this sample folder in VS Code to nest the authored code-behind under its XAML file.

## Authoring

[MainWindow.xaml](src/MainWindow.xaml) sets the window title, logical dimensions and child order. Its `x:Class` selects the hand-written [MainWindow.xaml.rvn](src/MainWindow.xaml.rvn). The constructor calls `InitializeComponent()`. The [build-time generator](../../tools/neo-ui-xaml/compile_view.py) writes `build/MainWindow.g.rvn` containing the other partial declaration, the ordered child tree, the named controls and the event wiring. Raven compiles the authored and generated declarations together. Generated outputs live under `build/`.

The root Window contains a Grid. Its first row spans three columns and holds a vertical StackPanel with a TextBlock and a DrawingSurface. The footer holds the shape illustration and two buttons. The drawing callback gets a separate backing-resolution Skia surface with its own local origin and clipping. The compositor places its snapshot at the arranged bounds. AppKit translates pointer coordinates, recreates backing surfaces when the window changes size, and presents frames.

The sun position label is named `SunPosition` in XAML. In the authored partial, `MainWindow.UpdatePosition(x, y)` assigns an interpolated string to `SunPosition.Text`. The native build translates that compiled setter into `build/PositionText.g.h`. Each window stores its own label and applies the generated update at initialization and when its sun position changes. A redraw reads the stored text. This native projection supports literal text and the two Int32 arguments in interpolation order; unsupported instructions fail the build.

## Shapes, fill, and custom drawing

The small illustration beside **Reset sun** is a Canvas containing a Rectangle and an Ellipse. Canvas positions its children; DrawingSurface provides a clipped Neo.UI drawing context and invokes the Raven method named by `Draw`. The draggable board uses that second path.

```xml
<Canvas Grid.Row="1" Width="108" Margin="0,2" Padding="4,3,8,3" Background="#24384C">
  <Rectangle Top="18" Height="12" Fill="#496273" />
  <Ellipse Left="62" Top="5" Width="26" Height="16" Fill="#FFFFD09B" />
</Canvas>
```

`Shape.Fill` and `Panel.Background` hold a solid `Neo.UI.Color`. XAML accepts `#RRGGBB` (opaque) or `#AARRGGBB`. Both properties default to transparent. The panel paints its background first, then its children in declaration order. An ellipse fits its width and height independently. In the managed presenter a redraw reads the live shape bounds and fill, including shapes added programmatically to a panel. The scalar AOT presenter uses the shapes and fills declared at build time.

During XAML layout, `Margin` reserves space outside a child and panel `Padding` insets its content. Specify one number for all sides, two for horizontal and vertical, or four for left, top, right, and bottom. Values are nonnegative logical units. An explicit width or height describes the element inside its margin. Layout runs at build time.

Custom controls can override `Render(context: DrawingContext)`. The generated DrawingSurface override invokes `MainWindow.DrawBoard`. Its [drawing routine](src/SunDrawing.rvn) paints the board and sun in local logical coordinates using Neo.UI rectangle and ellipse fills. Neo.UI.Skia owns the canvas, clip and paints. [Rendering contract and framework comparison](docs/drawing-context.md).

### Afterglow on the DrawingSurface

The scene paints the sky, stars, moon, translucent halo, sun, water, waves and reflection in order. Raising the sun brightens the blue sky. Lowering it darkens the sky toward navy, with amber at the eastern horizon and rose at the western horizon. Stars fade through twilight and disappear completely in daylight. A cratered moon travels across the opposite side of the sky on every frame, faint by day and bright near nightfall. The reflection follows the sun horizontally. Both pointer drags and animation frames update the same position and coordinate label.

**Cycle sky** moves from sunrise across the sky to sunset. The next click sinks the sun behind the water until the disc, halo and reflection disappear. Another click brings it back at the eastern horizon. Each transition takes 900 ms. You can also drag below the waterline and pull the hidden sun up again from its last position. AppKit supplies the clock. Raven computes each position in [Scene.rvn](src/Scene.rvn), so a delayed frame still progresses by elapsed time. Grabbing the sun stops the animation, and **Reset sun** restores the center immediately. The earlier button and drawing-context profiles below use the dotted scene and single button.

### Full day/night animation benchmark

Run these commands from the sample directory with the SDK and release runtime described above.

```sh
python3 run.py --compare-engines ../../target/release --animation --repeat 3
python3 animation_benchmark.py build/animation.csv
```

The benchmark clicks **Cycle sky** and lets the production 60 Hz timer and AppKit redraw the 720 × 400 point window. Each launch positions the sun at sunrise, warms up for a complete cycle, then records two cycles. Each cycle includes the daylight arc from sunrise to sunset, the descent into night, and the return to sunrise. The benchmark checks the final position and coordinate label after every leg. It records a frame only when an animation update reaches the end of the window draw. Coalesced timer updates therefore count as a single draw.

Apple M1, macOS 27.0.1, 2× backing scale. Three fresh launches per engine used rotating launch order, for six measured cycles per engine. The target interval was 16.67 ms.

| Engine | Completed draws/s | Median draw | Median frame gap | 95th-percentile gap | Gaps over 25 ms |
| --- | ---: | ---: | ---: | ---: | ---: |
| Native | 58.8 | 2.17 ms | 16.70 ms | 20.43 ms | 2.0% |
| JIT | 39.3 | 18.74 ms | 23.20 ms | 35.34 ms | 32.1% |
| Interpreter | 43.4 | 16.82 ms | 21.24 ms | 32.45 ms | 22.4% |

| Animation leg | Native draws/s | JIT draws/s | Interpreter draws/s |
| --- | ---: | ---: | ---: |
| Sunrise to sunset through daylight | 58.9 | 42.5 | 45.2 |
| Sunset to night | 59.0 | 39.5 | 42.9 |
| Night to sunrise | 58.4 | 35.8 | 42.0 |

Native stayed closest to the timer cadence. JIT’s least even leg was night to sunrise, when 52% of gaps exceeded 25 ms. The interpreter also slowed on that leg. The timing measures the complete paint and event-loop path. Attributing the difference to a particular scene element would require a separate profile.

Draws/s divides the total completed draws by active time from each animation start through its final completed draw. The frame-gap statistics pool successive draw completions within each leg and exclude the pauses between clicks. A timer tick can draw the same integer sun coordinates twice near an endpoint. These are CPU draw completions, and physical display presentation is outside the measurement. The GIF was captured in a separate native run and encoded at 25 FPS for playback. [Per-frame times and coordinates](../../benchmarks/execution/neo-ui/day-night-animation-macos-arm64.csv).

## A button drawn from XAML

[MainWindow.xaml](src/MainWindow.xaml) applies `Style="Sun.xaml"` to both buttons. Each instance has its own caption, click handler, pointer state, and effective colors. [ResetButton.visual.xaml](src/ResetButton.visual.xaml) draws its face: two rounded rectangles, an accent ellipse and a TextBlock. The compiler resolves the visual's references to the owning button's content and colors. Its elements share the button's hit target. The sun alongside it demonstrates the other authoring path in [SunDrawing.rvn](src/SunDrawing.rvn), using a programmatic DrawingContext.

The reusable [Button style](src/Sun.xaml) selects the face and declares the `CommonStates` group. Hover changes the background. Press changes both colors and moves the named accent and caption down one logical unit. A captured drag outside restores the normal appearance, re-entry restores the pressed appearance, and release inside clicks and returns to hover. Disabling during a press cancels activation and applies the disabled foreground.

```xml
<VisualState x:Name="Pressed">
  <Setter Property="Background" Value="#D5A182" />
  <Setter Property="Foreground" Value="#24354A" />
  <Setter TargetName="Accent" Property="Top" Value="16" />
  <Setter TargetName="Caption" Property="Top" Value="11" />
</VisualState>
```

The XML reader accepts 1,024 UTF-8 bytes per document, so the window references a style file, which references the face. Small buttons can also declare the state group inline. The compiler validates the four state names, typed setter values and named targets. On the managed tree, `button.Background` and `button.Foreground` return the active colors. The compiled button painter resolves one appearance per paint and reuses it while the visual state and property revision match. State setters preserve local values. `GetBaseValue(Button.BackgroundProperty)` reads the value beneath a setter. The scalar native presenter compiles the same declarations for the fixed window.

Both authoring paths draw into Skia today. Styles currently target Button and are resolved from a sibling XAML file at build time. Resource dictionaries, style inheritance and control templates remain future work. A renderer that maps selected controls to native widgets is a separate direction to explore.

## Application and pointer input

[App.rvn](src/App.rvn) passes a new `MainWindow` to the Neo.UI `Application` constructor. The application owns the window and primary pointer capture. A future `ApplicationBuilder` could configure dependency injection and resolve the main window, views, and their dependencies at startup. The experiment currently uses constructor wiring.

Move the pointer across the board to see surface-local coordinates. Press the background and drag across the edge to see coordinates continue relative to the original surface. Release to end capture. Grabbing the sun still drags it, and **Reset sun** restores its position.

```xml
<DrawingSurface x:Name="Board" Height="252" Draw="DrawBoard"
                PointerPressed="PressBoard" PointerMoved="MovePointer"
                PointerReleased="ReleaseBoard" />
```

The generated partial binds these names to instance methods on the authored window. Each handler receives the current `Control` as its sender and a `PointerEventArgs`. Its `Source` is the hit control and its `X` and `Y` are logical coordinates relative to that source. Events bubble through the parents up to the window. Setting `Handled = true` stops further bubbling. The event names follow the Windows XAML pointer vocabulary, and the source-to-parent route follows the WPF bubbling pattern. [Windows pointer input](https://learn.microsoft.com/en-us/windows/apps/develop/input/handle-pointer-input) · [WPF routed events](https://learn.microsoft.com/en-us/dotnet/desktop/wpf/events/routed-events-overview).

```raven
func MovePointer(sender: Control, args: PointerEventArgs) {
    SunPosition.Text = "Pointer   X: ${args.X}   Y: ${args.Y}"
    args.Handled = true
}
```

A host supplies logical coordinates and a pressed, moved, or released phase. The framework hit-tests children in reverse paint order, skips disabled and hidden subtrees, and retains the pressed source until release or cancellation. The current contract tracks one primary pointer. AppKit is the first adapter. Another host can feed the same events from touch, pen, or mouse input.

The managed window runs the authored Raven handlers on the live application. The scalar AOT presenter projects the fixed XAML tree and currently supports handlers that assign an interpolated string of literals and pointer coordinates to the named TextBlock, optionally ending with `args.Handled = true`. The native build rejects other pointer handler bodies. To experiment with arbitrary Raven handler logic, open the live JIT window using the release binaries described below:

```sh
python3 run.py --jit ../../target/release
```

## Prototype contracts

- The XML front end runs on the interpreter and reads the document through `System.Data.Xml.XmlSerializer.DeserializeNode`. Its current limit is 1,024 UTF-8 bytes. The namespace is `urn:neo:ui`; the XAML language namespace supplies `x:Class` and `x:Name`.
- The Raven hierarchy starts at `DependencyObject`, then `Control`. Button, DrawingSurface, TextBlock, Rectangle and Ellipse are leaves. Window, Grid, StackPanel and Canvas are child containers. [Controls](../../extensions/Neo.UI/src/Controls.rvn) and [panels](../../extensions/Neo.UI/src/Panels.rvn).
- Controls expose Boolean `IsEnabled` and `IsVisible` properties, both defaulting to true. A local value overrides metadata. Clearing it restores the default. Each instance has its own values. `Revision` changes on an effective-value change. `RegisterBoolean` reserves owner/name keys during single-threaded initialization. The scalar projection fits 19 Boolean properties including the two built-ins. Text and bounds are ordinary properties.
- The [layout generator](../../tools/neo-ui-xaml/layout.py) arranges the fixed logical window in integer units. Grid supports fixed and weighted star tracks, row/column spans, padding and spacing. StackPanel supports both orientations with explicit child sizes along its stacking axis. Canvas accepts offsets. The window scales this logical layout at resize. The sample native presenter supports multiple buttons and shapes alongside one TextBlock and one DrawingSurface.
- The scalar AOT target uses free functions and per-instance integer state. The build first compiles the merged Raven class, checks its event signatures, and [projects direct forwarding handlers](../../tools/neo-ui-xaml/native_callbacks.py) onto the native ABI. A handler that captures instance fields needs a richer AOT profile. XML parsing and managed object construction happen at build time.
- The [Skia renderer](../../extensions/Neo.UI.Skia/) draws into the supplied canvas. The backend owns the Skia handles. Keyboard focus, accessibility, general-purpose data binding and other OS hosts remain future work.

The design draws on these property-system references: [WPF](https://learn.microsoft.com/en-us/dotnet/desktop/wpf/properties/dependency-properties-overview), [Avalonia](https://docs.avaloniaui.net/docs/custom-controls/defining-properties) and [.NET MAUI](https://learn.microsoft.com/en-us/dotnet/maui/fundamentals/bindable-properties).

## Reset button visual state cost

From the sample folder, run `python3 run.py --button-cost ../../target/release`. This measures just the 120 × 42 Reset sun button on a 1× CPU raster. Each pair uses the same scene coordinates, font, text, antialiasing and starting canvas color. The baseline uses the Raven [renderer](benchmark/button/OriginalRenderer.rvn) and scalar input functions from `e06ec4cb4`. Its hover appearance is identical to normal. The XAML version runs the generated painter, with live button properties on JIT/interpreter and compiled scalar setters on native.

The host times the input update, the first paint after that update, and a repeat paint with no intervening input. It exercises hover, press, drag out, drag back in, release inside, disable and re-enable with equal frequency. The old renderer and the native XAML renderer take scalar state. The managed XAML arm invokes the button's pointer/property methods and reads its effective colors. Release checks eligibility in both arms. The reset action, hit testing, routed events, the sun, AppKit and presentation are outside the timed interval. Both arms include the timing host's call into Raven and retrieval of drawing arguments. Canvas clears and pixel validation happen outside the timer.

**Apple M1, macOS 27.0.1, Skia m124. All values in µs per button.** Total is input plus first paint. The last three columns decompose the paired total difference. The first-paint premium compares first minus repeat on each path, then subtracts the original's premium.

| Engine | Original total | XAML total | Paired total Δ | Input Δ | Repeat paint Δ | First-paint premium Δ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Native compilation | 13.12 | 14.63 | 1.40 | -0.00 | -0.09 | 1.11 |
| Demand JIT | 428.78 | 1,589.59 | 1,163.31 | 98.19 | 742.35 | 323.47 |
| Interpreter | 612.80 | 2,204.11 | 1,617.27 | 139.57 | 940.30 | 470.88 |

The native launch deltas ranged from −0.54 to +1.80 µs. At this scale the sign varied. The managed deltas were positive in every launch, ranging from 1.05 to 1.62 ms on JIT and 1.04 to 1.80 ms on the interpreter.

The managed repeat paint includes reading appearance from the live control, including its effective-color cache. The first-paint premium also includes refreshing that appearance when the state changes. These measurements cover the complete paths and do not isolate individual method calls or allocations.

Three fresh processes per engine rotated launch order. After four warmup cycles, each process ran 16 blocks of four cycles, alternating the order of the two buttons. Warmup checks the expected background and foreground for both versions, verifies that first and repeat paints match, and compares every pixel of the button crop in each shared appearance. The two hover appearances are checked against their respective colors. For each block, phases are averaged before computing the launch median. Reported values are medians of the three launch medians. Paired differences are computed before aggregation, so rounded median columns need not sum exactly.

The CSV includes every event in every measured block, in the cycle order above (0–6). To see the individual transitions and launch variation, run `python3 benchmark/button/summary.py build/button-cost.csv`. [Raw paired measurements](../../benchmarks/execution/neo-ui/reset-button-macos-arm64.csv).

### Unchanged button repaint

Before the painter began resolving both colors together (commit `67129c9e0`), reading the two effective colors on an Apple M1 with macOS 27.0.1 and Skia m124 accounted for about 72% of the JIT repaint overhead and 71% of the interpreter overhead. With all inputs supplied as scalars, the generated face itself added about 3–4% over the original painter.

| Paired cost per unchanged repaint (µs) | JIT | Interpreter |
| --- | ---: | ---: |
| Live XAML button over original Raven button | 653 | 541 |
| Reading effective background and foreground over reading two saved ARGB values | 469 | 383 |
| Generated XAML face over original face, both with prepared inputs | 22 | 20 |
| Remaining difference in the two calling paths | 171 | 140 |
| Generated face over an empty face with the same arguments | 153 | 141 |

The final row estimates the cost of executing the generated face. Only the difference between the two painters contributes to the XAML overhead because the original also draws the button. The remainder includes obtaining visibility, visual state and bounds, plus differences between the live and scalar callers. The medians for the original and live repaint were 302 and 963 µs on JIT, and 256 and 802 µs on the interpreter. Across launches the paired overhead ranged from 652–663 µs on JIT and 541–581 µs on the interpreter.

In that version the color comparison held the face, state and geometry reads constant. The compiled live method called the background and foreground getters and extracts each color's ARGB value. The comparison method read two scalar fields captured outside the timer. Both run after the live button has painted the current state once. Even on a cache hit, each color getter enters the dependency-property path, obtains the visual state, checks the revision and state, and selects the requested cached color. This measurement covers those operations together. [Button color lookup](../../extensions/Neo.UI/src/Controls.rvn).

Run `python3 run.py --button-repaint ../../target/release` from the sample folder. Each engine runs three fresh processes. Each of the 18 measured blocks visits the same seven interaction steps as the button benchmark. For each step the host warms the live painters, takes a snapshot, then times four repaints of each variant in rotating order. All timed repaints observe unchanged state. Warmup checks the button crop of every drawing variant against its corresponding live painter, including the two different hover appearances. A matched empty face provides the drawing control. Timings exclude state transitions, canvas clears, validation and AppKit presentation. The table uses medians of launch medians of within-block differences, averaging the seven events in each block. Independently summarized components can differ slightly from their sum.

Use `python3 benchmark/button/summary.py build/button-repaint.csv` for the per-event breakdown. [Raw paired measurements](../../benchmarks/execution/neo-ui/reset-button-repaint-macos-arm64.csv).

### Resolving the button colors together

The managed Reset painter requests one cached appearance containing the visual state and both effective colors. A state or property-revision change refreshes the appearance on the next read. An unchanged repaint reuses it. The regular color getters read the same cache, and the presenter still dispatches through the individual property getters for custom button classes that can override them. The window and the benchmark call the same [managed button painter](src/ButtonPaint.rvn).

The repaint benchmark checks ten edit-and-draw steps before taking timings. It samples both the fill and accent pixels after editing either local color, pressing, editing both colors under pressed setters, dragging out, releasing inside, disabling, re-enabling, and clearing the local values. These checks use a separate window instance from the timed button.

For the comparison, both builds draw the same button on the same Apple M1 with the same runtime, drawing adapter and timing host. Each engine runs four pairs of fresh processes. Both workers warm up before the host releases one timed block at a time, alternating which build goes first. Each process executes the seven-step cycle four times per measured block for 16 blocks after warmup. The first draw follows an input update. The repeat draw immediately repaints that same state. Clears, input handling, window presentation and the sun are outside the paint timings.

| Paint time (ms/button) | Before | After | Paired saving | Reduction |
| --- | ---: | ---: | ---: | ---: |
| JIT, unchanged | 1.947 | 1.368 | 0.569 | 30.1% |
| Interpreter, unchanged | 1.717 | 1.283 | 0.588 | 31.3% |
| JIT, first paint after input | 2.502 | 1.967 | 0.518 | 20.8% |
| Interpreter, first paint after input | 2.287 | 1.824 | 0.506 | 22.9% |

Each column is summarized independently using the median of the four launch medians. Savings and percentages are calculated within neighboring blocks before taking medians. All four launch pairs favored the updated button on both engines. The unchanged original Raven control also timed faster overall in the updated processes (33 µs on JIT and 60 µs on the interpreter). Subtracting its change within each block leaves an estimated **0.554 ms on JIT and 0.514 ms on the interpreter** saved per unchanged XAML repaint. The comparison measures this button on one shared development machine. [Before/after block timings](../../benchmarks/execution/neo-ui/reset-button-combined-colors-before-after-macos-arm64.csv) · [Updated six-path repaint profile](../../benchmarks/execution/neo-ui/reset-button-combined-colors-profile-macos-arm64.csv).

Reproduce from the sample directory by building `--button-cost` at commit `67129c9e0` and saving its `build/ButtonCostManaged.dll`. Run the following in the updated worktree with the same SDK and release runtime:

```sh
python3 run.py --button-cost ../../target/release
python3 benchmark/button/compare_versions.py /path/to/previous/ButtonCostManaged.dll build/ButtonCostManaged.dll ../../target/release build/colors-comparison.csv
python3 run.py --button-repaint ../../target/release
```

### Full-window drag and resize after the button change

The AppKit benchmark compares the managed window from `67129c9e0` with the optimized button in `1108bb31a`, using the same release runtime, Skia adapter and window host on an Apple M1 running macOS 27.0.1 at 2× backing scale. Each engine runs six pairs of fresh processes, with each revision going first three times. Each window warms up with pointer moves, then draws 60 sun drags at 720 × 400 points and 30 resizes up to 840 × 460. The Reset button stays in its normal state during both timed sequences.

Draw time covers the whole window, including Skia painting, the bitmap snapshot and AppKit drawing. Resizing also recreates the bitmap, surface and drawing layer. Dispatch-to-draw-end starts just before the synthetic drag or size change and ends when the CPU finishes drawing. Physical display latency is outside that interval.

| Engine and input | Dispatch-to-draw-end before (ms) | After (ms) | Paired saving (ms) | Draw-only paired saving (ms) | Faster pairs |
| --- | ---: | ---: | ---: | ---: | ---: |
| JIT drag | 26.009 | 25.450 | 0.564 | 0.534 | 4/6 |
| JIT resize | 30.553 | 29.843 | 1.565 | 1.326 | 4/6 |
| Interpreter drag | 22.995 | 22.960 | 0.194 | 0.021 | 4/6 |
| Interpreter resize | 27.913 | 27.629 | 0.144 | 0.052 | 3/6 |

The JIT drag draw saving of 0.53 ms is close to the 0.57 ms isolated repaint saving. The full-window signal is less consistent. JIT drag latency ranged from 2.09 ms faster to 3.99 ms slower across pairs. JIT resize varied even more, from 4.89 ms faster to 7.41 ms slower, so the 1.57 ms median saving cannot be attributed to the button alone. Interpreter draws changed by only 0.02–0.05 ms at the paired median, leaving its isolated 0.59 ms repaint saving unresolved at window scale. Neither engine showed a consistent reduction in dispatch-to-draw-end p95.

Each before and after time is the median of six launch medians. Paired saving is the median of the six differences (before minus after). The last column counts pairs with a shorter dispatch-to-draw-end time after the change. Every window verified the rendered sun position, coordinate label, button state colors and reset after resizing. [Per-launch medians and p95s](../../benchmarks/execution/neo-ui/reset-button-full-window-macos-arm64.csv).

To reproduce, build the window with `python3 run.py --compare-engines ../../target/release` from the sample directory at each revision, using the same SDK and release runtime. Save each `build/BenchmarkManaged.dll`. Use the comparison driver from `171e94fd4` in the sample directory with the host libraries built at `1108bb31a`. Run the two assemblies with a fresh output filename.

```sh
python3 benchmark/button/compare_windows.py /path/to/before/BenchmarkManaged.dll /path/to/after/BenchmarkManaged.dll ../../target/release build/window-comparison.csv
```

## Drawing context overhead

Run `python3 run.py --compare-engines ../../target/release --render-cost` from this folder. Both paths draw the same 672 × 252 board at 1× into CPU surfaces using the same Raven loop, colors, clip and Skia primitives. One path binds fills directly to native imports. The other goes through the framework's DrawingSurface and scoped context. Each run warms both paths, compares every pixel, and checks known sun and background colors before timing.

One run on an Apple M1 with macOS 27.0.1 and Skia m124 produced these per-frame medians. Each engine alternated the order of 16 pairs, four frames per path per pair. Paired overhead is the median of the 16 within-pair differences. The last column counts pairs in which the context took longer.

| Engine | Direct | DrawingContext | Paired overhead | Slower pairs |
| --- | ---: | ---: | ---: | ---: |
| Native compilation | 0.364 ms | 0.406 ms | +0.041 ms | 10/16 |
| Demand JIT | 6.014 ms | 17.680 ms | +10.608 ms | 16/16 |
| Interpreter | 7.297 ms | 18.558 ms | +10.852 ms | 16/16 |

The managed path includes surface lookup, virtual render and fill calls, the window handler and scope checks. Scalar native compilation resolves the XAML handler statically. ARM64 disassembly of the native benchmark still shows calls from `PaintBoard` to `FillEllipse` and from there to the native-import wrapper. The shared bounded inliner handles small scalar leaf methods. This benchmark measures the combined drawing path and does not isolate a cost for inlining, virtual dispatch or scope validation individually. AppKit events, composition and presentation are outside the timed interval. [Paired measurements](../../benchmarks/execution/neo-ui/drawing-context-macos-arm64.csv).

### Managed fill dispatch and frame setup

Run `python3 run.py --compare-engines ../../target/release --render-breakdown`. On the same Apple M1, the 672 × 252 board makes **283 fills** per frame (280 dots, two sun ellipses and one background rectangle). Each of the six filled variants drew identical pixels. Four more variants executed the frame path with an empty board and verified an untouched surface.

| Paired difference, ms/frame | JIT | Interpreter |
| --- | ---: | ---: |
| Scoped token fills over direct native fills | 0.028 | 0.029 |
| Concrete instance method over token fills, including context creation | 2.590 | 2.102 |
| Virtual over concrete instance fills, same receiver and bodies | 1.982 | 2.207 |
| Free fill helper over direct virtual calls | 1.662 | 1.181 |
| Full XAML render path over calling the same board directly | 1.033 | 1.064 |
| **Full board over direct baseline** | **7.232** | **6.507** |

The concrete and virtual variants allocate the same context once per frame, read its token and invoke the same native fill. The compiled Raven board loops use `call` and `callvirt`, respectively. The observed dispatch difference averaged **7.0 µs per fill on JIT** and **7.8 µs on the interpreter**. The three launch medians ranged from 1.94–2.04 ms/frame on JIT and 2.16–2.25 ms/frame on the interpreter.

| Zero-fill comparison, ms/frame | JIT | Interpreter |
| --- | ---: | ---: |
| Begin/end a scoped token over direct clip/restore | 0.004 | 0.003 |
| Construct and pass the context over passing the token | 0.023 | 0.020 |
| Enter the board through the window, control and XAML handler over calling it directly | 0.093 | 0.079 |
| **Full empty frame over direct empty frame** | **0.120** | **0.101** |

The empty-frame total estimates the fixed cost already included in the full-board result. The larger, roughly 1 ms difference when drawing through the XAML handler includes the effect of executing the fill loop through that call path. The measurements do not identify the cause of that interaction.

Each engine ran three fresh processes. Each process warmed every path, then timed 20 blocks, rotating order and reversing direction halfway through. Each observation covers four filled frames or 48 empty frames. Entries are medians of the three launch medians of within-block differences. Independently computed medians can differ from their sum. Repeating the original two-path benchmark immediately afterwards measured 7.064 ms on JIT and 6.320 ms on the interpreter, close to the full-board differences above. The earlier roughly 10 ms observation came from a separate run. [Raw observations in ms/frame](../../benchmarks/execution/neo-ui/render-layers-macos-arm64.csv) · [Two-path cross-check](../../benchmarks/execution/neo-ui/render-layers-control-macos-arm64.csv).

## Verify

```sh
python3 run.py --benchmark
```

The check constructs the merged window, exercises its generated click binding and checks dependency-property behavior on separate objects. The native run checks surface placement, sun dragging, resizing, disabled appearance and input, cancellation, and reset. The offscreen check compares every pixel of the 1× idle and pressed button against the original Raven button drawn at the same bounds on the sample background. The visual reference is pinned to the tested macOS Helvetica Neue font and Skia build.

### Headless control tests

From the repository root, run the discovered Neo.Testing suite with a matching development bundle. Use a fresh output directory for each run. These tests run without AppKit, Skia or a display.

```sh
python3 scripts/test-runtime-library.py --bundle "$NeoClrBundleRoot" \
  --output target/neo-ui-tests --suite neo-ui --mode interpreter --mode jit
```

## Compare execution engines

Build release binaries from the sample worktree, then run all three engines with
the same SDK and Skia archive used above. From this sample directory:

```sh
cargo build --manifest-path ../../Cargo.toml --locked --release -p neoclr -p neoclr-codegen --bins
python3 run.py --compare-engines ../../target/release --repeat 6
```

The current harness delivers synthetic AppKit events to the content view’s responder methods so desktop focus cannot interrupt a scripted drag. Earlier recorded series used window-level dispatch. Each round rotates the engine order and starts a fresh process for each window.
One launch dispatches eight warm-up hovers, 60 measured hovers, 60 drags and 30 resizes at the same logical coordinates,
then checks the reset button and its coordinate label. Read
`build/benchmark-{aot,jit,interpreter}-N.log` for the draw and dispatch-to-draw-end
median and p95. The timing ends when the view finishes its CPU draw. Compositor and
scanout time are outside that interval. First draw starts at entry into the AppKit
host, after managed runtime startup.

The JIT and interpreter execute the same `BenchmarkManaged.dll`. Before opening
the window, both create and destroy an 8×8 Skia surface. AppKit then calls Raven
through synchronous callbacks. The two drawing callbacks retrieve borrowed handles
through native imports. AOT links the same Raven handlers directly to the same
AppKit view. The JIT-to-AOT difference includes these interop costs.

### Pointer event results on macOS ARM64

The current day/night scene ran on an Apple M1, macOS 27.0.1, at 2× backing scale using the release engines, SDK `shipping-html-8juElf` and Skia m124. All nine windows passed the input and rendering checks. Values are medians of three launch medians per engine.

| Engine | Hover dispatch | Hover to draw end | Drag to draw end | Resize to draw end |
| --- | ---: | ---: | ---: | ---: |
| Native | 0.07 ms | 2.44 ms | 2.56 ms | 11.07 ms |
| JIT | 5.15 ms | 25.85 ms | 20.28 ms | 25.23 ms |
| Interpreter | 4.34 ms | 22.33 ms | 17.92 ms | 23.45 ms |

Hover dispatch starts before synthetic AppKit event creation and ends when the handler returns to the host, before the forced redraw. Each measured hover changes the label. The other columns include dispatch and CPU drawing. The interpreter and JIT run the same Raven object tree, instance handlers and UTF-8 transfer back to the presenter. AOT runs a fixed-tree projection with native label updates, so the gap includes differences in routing and text handling. The CSV records each launch’s median and p95 for dispatch, drawing and the combined path. [Current per-launch measurements](../../benchmarks/execution/neo-ui/day-night-pointer-macos-arm64.csv) · [Earlier dotted scene](../../benchmarks/execution/neo-ui/pointer-events-macos-arm64.csv).

### Earlier macOS ARM64 results (before pointer events)

Apple M1, macOS 27.0.1, 2× backing scale, CPU rasterization, Skia m124,
SDK `shipping-html-8juElf` and release engines built from `bf0cff3ae` plus the
demand-JIT native-import fix. Measurements were taken on a shared development
machine on 2027-01-01. All 18 launches in the recorded series passed the
interaction and pixel checks, for 360 measured drags and 180 resizes per engine.

| Engine | Drag median | Drag p95 range | Resize median | Resize p95 range |
| --- | ---: | ---: | ---: | ---: |
| Native AOT | 2.13 ms | 2.50–3.84 ms | 8.77 ms | 9.61–12.82 ms |
| Demand JIT | 8.12 ms | 8.33–13.34 ms | 14.68 ms | 15.36–23.09 ms |
| Interpreter | 7.21 ms | 8.74–12.75 ms | 13.38 ms | 14.01–18.02 ms |

The table measures event dispatch through CPU draw completion. Medians are the
median of the six launch medians. The ranges show the lowest and highest per-launch
p95. Native AOT had the lowest median in every round. The interpreter also had a
lower median than the default demand JIT in every paired round for both interactions.
These differences include engine execution, native callbacks and Skia drawing.
A preliminary interpreter launch failed the drag check. The failure did not
recur in the six recorded rounds. [Per-launch measurements](../../benchmarks/execution/neo-ui/macos-arm64.csv).

The [drag profile](../../benchmarks/execution/neo-ui/drag-profile/README.md) compares neighboring frames and samples the drawing loop to investigate the JIT and interpreter timing difference.
