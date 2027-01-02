# Drawing a Raven UI with Skia

Drag the sun in either sample and it follows your pointer. Click **Reset sun** and it returns to its starting position. These two macOS ARM64 experiments explore how much of a window can be drawn and controlled from Raven while AppKit owns the window and delivers input.

## Afterglow

![Afterglow window showing a sunset reflected on water and a Reset sun button](../../samples/afterglow-window.png)

Afterglow draws the sky, water, reflections and button on a Skia canvas. Dragging the sun changes the scene. Resizing the window redraws it at the new backing resolution. The button highlights on press and cancels the reset if you release outside its bounds. [Run Afterglow](https://github.com/marinasundstrom/neoCLR/tree/main/samples/skia).

## A window defined in XAML

![Native Neo.UI animation showing sunrise, sunset, a moonlit night and the next sunrise](../../samples/day-night-cycle.gif)

The second sample places a text label, a drawing surface and two buttons sharing a XAML style inside a window. A grid and stack panel arrange them. The sun belongs to the drawing surface, so moving it updates coordinates relative to that surface’s top-left corner. In the initial layout, resetting the sun restores **X: 336, Y: 126**.

The build reads `MainWindow.xaml` through the XML API and generates part of the Raven `MainWindow` class. The authored partial assigns the new coordinates to `SunPosition.Text`. The native build translates that assignment into a per-window text update. AppKit supplies the canvas backing and pointer events, and Skia draws the controls. Both samples currently have a macOS host. [XAML layout](https://github.com/marinasundstrom/neoCLR/blob/main/samples/neo-ui/src/MainWindow.xaml) · [Authored Raven partial](https://github.com/marinasundstrom/neoCLR/blob/main/samples/neo-ui/src/MainWindow.xaml.rvn).

Hovering over the board shows pointer coordinates in surface-local units. The experimental XAML control tree binds press, move and release to Raven methods. A press captures the source until release, even when the pointer leaves the board.

The Reset sun button draws its rounded face, accent and label from XAML. Its visual states change the colors on hover, press and disable. Dragging a press outside and back inside updates its appearance before release. Cycle sky uses the same style and animates an amber sunrise, a rose sunset and a moonlit night. The sun can sink completely behind the water during animation or a manual drag. Grab the moving sun to take over. Its altitude controls the blue of the sky and the brightness of the stars, which disappear in daylight. The moon travels opposite the sun, growing brighter as the sky darkens. The DrawingSurface paints this scene through a Neo.UI DrawingContext. The renderer owns the underlying Skia canvas and paints. Both use the same logical coordinates and Skia renderer.

## Full day/night animation

On an Apple M1 with a 2× backing scale, native completed 58.8 window draws per second against a 60 Hz timer. JIT averaged 39.3 and the interpreter averaged 43.4. The 95th-percentile gaps between completed draws were 20.4 ms, 35.3 ms and 32.5 ms respectively. The return from night to sunrise was the slowest leg for both managed engines. The benchmark follows six full cycles per engine and measures through CPU draw completion. The looping GIF is a separate native recording. [Method and phase breakdown](https://github.com/marinasundstrom/neoCLR/tree/main/samples/neo-ui#full-daynight-animation-benchmark) · [Per-frame data](https://github.com/marinasundstrom/neoCLR/blob/main/benchmarks/execution/neo-ui/day-night-animation-macos-arm64.csv).

## Drag and resize latency

For the current day/night scene, three fresh launches per engine each dispatched 60 drags and 30 resizes. Each launch verified the moving label, sun position, nightfall and reset. The table shows the median of the launch medians, from event dispatch through CPU drawing on the same Apple M1 at 2× backing scale.

| Engine | Drag | Resize |
| --- | ---: | ---: |
| Native | 2.56 ms | 11.07 ms |
| JIT | 20.28 ms | 25.23 ms |
| Interpreter | 17.92 ms | 23.45 ms |

The JIT and interpreter ran the same Raven assembly through the same AppKit callback adapter. The native executable linked the Raven handlers directly. The figures include the cost of those calls and exclude display presentation. [Reproduce the benchmark](https://github.com/marinasundstrom/neoCLR/tree/main/samples/neo-ui#compare-execution-engines) · [Per-launch measurements](https://github.com/marinasundstrom/neoCLR/blob/main/benchmarks/execution/neo-ui/day-night-pointer-macos-arm64.csv).
