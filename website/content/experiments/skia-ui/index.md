# Drawing a Raven UI with Skia

Drag the sun in either sample and it follows your pointer. Click **Reset sun** and it returns to its starting position. These two macOS ARM64 experiments explore how much of a window can be drawn and controlled from Raven while AppKit owns the window and delivers input.

## Afterglow

![Afterglow window showing a sunset reflected on water and a Reset sun button](../../samples/afterglow-window.png)

Afterglow draws the sky, water, reflections and button on a Skia canvas. Dragging the sun changes the scene. Resizing the window redraws it at the new backing resolution. The button highlights on press and cancels the reset if you release outside its bounds. [Run Afterglow](https://github.com/marinasundstrom/neoCLR/tree/main/samples/skia).

## A window defined in XAML

![Neo.UI Canvas with a coordinate label above an Afterglow seascape and two styled buttons below](../../samples/canvas-controls.png)

The second sample places a text label, a drawing surface and two buttons sharing a XAML style inside a window. A grid and stack panel arrange them. The sun belongs to the drawing surface, so moving it updates coordinates relative to that surface’s top-left corner. In the initial layout, resetting the sun restores **X: 336, Y: 126**.

The build reads `MainWindow.xaml` through the XML API and generates part of the Raven `MainWindow` class. The authored partial assigns the new coordinates to `SunPosition.Text`. The native build translates that assignment into a per-window text update. AppKit supplies the canvas backing and pointer events, and Skia draws the controls. Both samples currently have a macOS host. [XAML layout](https://github.com/marinasundstrom/neoCLR/blob/main/samples/neo-ui/MainWindow.xaml) · [Authored Raven partial](https://github.com/marinasundstrom/neoCLR/blob/main/samples/neo-ui/MainWindow.xaml.rvn).

Hovering over the board shows pointer coordinates in surface-local units. The experimental XAML control tree binds press, move and release to Raven methods. A press captures the source until release, even when the pointer leaves the board.

The Reset sun button draws its rounded face, accent and label from XAML. Its visual states change the colors on hover, press and disable. Dragging a press outside and back inside updates its appearance before release. Cycle sky uses the same style and animates an amber sunrise, a rose sunset and a moonlit night. The sun can sink completely behind the water during animation or a manual drag. Grab the moving sun to take over. Its altitude controls the blue of the sky and the brightness of the stars, which disappear in daylight. The moon travels opposite the sun, growing brighter as the sky darkens. The DrawingSurface paints this scene through a Neo.UI DrawingContext. The renderer owns the underlying Skia canvas and paints. Both use the same logical coordinates and Skia renderer.

## Drag and resize latency

These measurements use the earlier dotted scene and single button. On an Apple M1 with a 2× backing scale, six fresh launches per engine each dispatched 60 drags and 30 resizes. Each launch checked that the label and rendered sun followed the pointer and that reset restored both. The table shows the median of the launch medians, from event dispatch to completion of the CPU draw.

| Engine | Drag | Resize |
| --- | ---: | ---: |
| Native compilation | 2.13 ms | 8.77 ms |
| Demand JIT | 8.12 ms | 14.68 ms |
| Interpreter | 7.21 ms | 13.38 ms |

The JIT and interpreter ran the same Raven assembly through the same AppKit callback adapter. The native executable linked the Raven handlers directly. The figures include the cost of those calls and exclude display presentation. [Reproduce the benchmark](https://github.com/marinasundstrom/neoCLR/tree/main/samples/neo-ui#compare-execution-engines) · [Per-launch measurements](https://github.com/marinasundstrom/neoCLR/blob/main/benchmarks/execution/neo-ui/macos-arm64.csv).
