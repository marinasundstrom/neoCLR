"""Build and run the native Neo.UI canvas sample from the sample directory."""
import argparse
import csv
import hashlib
import json
import os
import plistlib
import re
import shutil
from pathlib import Path
import subprocess
import sys
import time

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--benchmark", action="store_true", help="verify the native window and measure input")
parser.add_argument("--repeat", type=int, default=1, help="fresh native windows per benchmark")
parser.add_argument("--compare-engines", type=Path, metavar="BIN_DIR",
                    help="benchmark AOT, JIT and interpreter using the release neoclr and neoclr-codegen in BIN_DIR")
parser.add_argument("--jit", type=Path, metavar="BIN_DIR",
                    help="open an interactive window running the Raven application and handlers on the JIT")
parser.add_argument("--render-cost", action="store_true", help="also measure paired offscreen direct/context draws")
parser.add_argument("--render-breakdown", action="store_true", help="measure managed frame setup and fill dispatch")
parser.add_argument("--button-cost", type=Path, metavar="BIN_DIR", help="compare original and XAML button paints offscreen")
parser.add_argument("--button-repaint", type=Path, metavar="BIN_DIR", help="profile unchanged button repaints on JIT and interpreter")
parser.add_argument("--animation", action="store_true", help="measure real-time full-window Cycle sky animation")
args = parser.parse_args()
if args.animation and not args.compare_engines:
    parser.error("--animation requires --compare-engines BIN_DIR")
if args.button_repaint and (args.button_cost or args.benchmark or args.jit or args.compare_engines):
    parser.error("--button-repaint runs its own two-engine benchmark")
if args.button_cost and (args.benchmark or args.jit or args.compare_engines):
    parser.error("--button-cost runs its own three-engine benchmark")
if args.render_breakdown and not args.compare_engines:
    parser.error("--render-breakdown requires --compare-engines BIN_DIR")
if args.render_cost and not args.compare_engines:
    parser.error("--render-cost requires --compare-engines BIN_DIR")
if args.jit:
    if args.compare_engines or args.benchmark:
        parser.error("--jit opens an interactive window")
    args.jit = args.jit.resolve()
if args.compare_engines:
    args.benchmark = True
    args.compare_engines = args.compare_engines.resolve()
if args.repeat < 1:
    parser.error("--repeat must be positive")
os.chdir(Path(__file__).resolve().parent)
sdk = Path(os.environ["NeoClrBundleRoot"]).resolve()
build = Path("build")
build.mkdir(exist_ok=True)
skia = Path(os.environ.get("SKIA_ROOT", "build/skia")).resolve()
if not (skia / "out/Release-arm64/libskia.a").is_file():
    parser.error("Set SKIA_ROOT to the extracted m124 arm64 archive (see README).")
root = Path("../..")
binding = root / "extensions/Neo.Skia"
core = sdk / "lib/System.Runtime.dll"
context = ["--system", sdk / "lib/System.runtime.neox", "--module", core,
           "--object-root", core]


def run(phase, command, env=None):
    start = time.perf_counter()
    subprocess.run(command, check=True, env=env)
    print(f"{phase}: {time.perf_counter() - start:.3f} s", flush=True)


def compile_raven(name, sources):
    output = build / (name + ".dll")
    output.unlink(missing_ok=True)
    run(name, [sdk / "bin/rvnc", "neoclr", "-o", output,
               "--native-core-reference", core, *sources])
    return output


run("Skia adapter", ["clang++", "-std=c++17", "-dynamiclib", "-O2",
    "-I", skia, binding / "raster.cpp", binding / "layers.cpp", root / "extensions/Neo.UI.Skia/context.cpp", "WindowSurface.cpp", *sorted((skia / "out/Release-arm64").glob("*.a")),
    "-framework", "CoreGraphics", "-framework", "CoreFoundation", "-framework", "CoreText",
    "-framework", "Metal", "-framework", "Foundation", "-framework", "ImageIO",
    "-framework", "CoreServices", "-lz", "-Wl,-install_name,@rpath/libNeoSkiaRaster.dylib",
    "-o", build / "libNeoSkiaRaster.dylib"])
compiler = root / "tools/neo-ui-xaml"
properties = root / "extensions/Neo.UI/PropertyValues.rvn"
ui = root / "extensions/Neo.UI"
model = [ui / "Pointer.rvn", ui / "Application.rvn", properties, ui / "ButtonInput.rvn", ui / "Controls.rvn",
         ui / "Panels.rvn", ui / "Shapes.rvn", ui / "DrawingContext.rvn"]
reader = compile_raven("XamlReader", ["--reference", sdk / "lib/System.Data.dll", *model, compiler / "ReadView.rvn"])
run("XAML", [sys.executable, compiler / "compile_view.py", "MainWindow.xaml",
             "--sdk", sdk, "--reader", reader, "--output", build])
shared = [binding / "Raster.rvn", "Scene.rvn", build / "Geometry.g.rvn"]
window_model = compile_raven("WindowModel", ["App.rvn", "CheckWindow.rvn", *model, *shared, "SunDrawing.rvn", "MainWindow.xaml.rvn",
                                            build / "MainWindow.g.rvn"])
# Resolve the application-selected root before projecting its single native window.
bootstrap = subprocess.check_output([sdk / "bin/neoclr", "run", window_model, "--execution", "interpreter",
                                     *context, "--", "--window-title"])
if not bootstrap.endswith(b"\n") or b"\0" in bootstrap:
    raise SystemExit("App must supply a MainWindow with a NUL-free title")
title = ", ".join(str(byte) for byte in bootstrap[:-1] + bytes(1))
(build / "App.g.h").write_text(f"static const unsigned char viewTitle[] = {{{title}}};\n")
if args.benchmark:
    def check_model(assembly, message, arguments=()):
        result = subprocess.check_output([sdk / "bin/neoclr", "run", assembly, "--execution", "interpreter",
                                          "--instructions", "20000000", *context, *arguments], text=True)
        if message not in result.splitlines():
            raise SystemExit(f"{assembly} failed: {result}")
        print(message, flush=True)

    check_model(window_model, "Verified merged MainWindow, named controls, nested panels and click binding", ("--", "--check"))
    project = ui / "test/Neo.UI.Tests/Neo.UI.Tests.rvnproj"
    run("UI property checks", ["dotnet", sdk / "sdk/tools/rvnc/rvnc.dll", "neoclr", "--project", project],
        env=dict(os.environ, NeoTestingGeneratorPath=str(sdk / "sdk/frameworks/Neo.Testing.SourceGenerator.dll")))
    checks = project.parent / "bin/neoclr/Neo.UI.Tests.dll"
    check_model(checks, "Tests: 3, passed: 3, failed: 0, skipped: 0", ("--", "--category", "properties"))
# The native target accepts free scalar functions. Only lift a compiled instance
# handler when its complete body forwards its arguments without reading the receiver.
listing = subprocess.check_output([sdk / "bin/neoclr", "disassemble", window_model], text=True)
sys.path.insert(0, str(compiler.resolve()))
from native_callbacks import emit_callbacks
emit_callbacks(listing, json.loads((build / "bindings.json").read_text()), build / "Callbacks.native.g.rvn",
               build / "PositionText.g.h", project_text=not args.jit)
window_sources = [root / "extensions/Neo.UI.Skia/ContextBackend.rvn", *shared, binding / "Layers.rvn", properties,
    root / "extensions/Neo.UI/ButtonInput.rvn", root / "extensions/Neo.UI.Skia/ButtonRenderer.rvn",
    root / "extensions/Neo.UI.Skia/ShapeRenderer.rvn", root / "extensions/Neo.UI.Skia/TextRenderer.rvn", build / "Callbacks.native.g.rvn",
    build / "View.g.rvn", "Window.rvn"]
if args.button_cost or args.button_repaint:
    sys.path.insert(0, str(Path("button-benchmark").resolve()))
    from measure_button import measure_button
    measure_button(build, (args.button_cost or args.button_repaint).resolve(), compile_raven, run, context,
                   window_sources, model, repaint=bool(args.button_repaint))
    sys.exit(0)

# Compile the same authored drawing routine with the scalar context representation.
scalar_scene = build / "SunDrawing.native.g.rvn"
scalar_scene.write_text(Path("SunDrawing.rvn").read_text().replace("func PaintBoard(", "alias DrawingContext = long\n\nfunc PaintBoard(", 1))
assembly = compile_raven("Window", ["--library", *window_sources, compiler / "ScalarDrawing.rvn",
    scalar_scene, build / "NativeDraw.g.rvn", build / "Paint.native.g.rvn"])
obj = build / "window.o"
header = build / "window.h"
obj.unlink(missing_ok=True)
header.unlink(missing_ok=True)
codegen = (args.compare_engines or args.jit or sdk / "bin") / "neoclr-codegen"
run("Window AOT", [codegen, "--native-library", assembly, obj,
                   "--header", header, "--native-imports", *context])
adapter = "libNeoSkiaRaster.dylib"
if args.jit or args.compare_engines:
    extra = [source for source in model if source not in window_sources]
    managed_window = compile_raven("BenchmarkManaged", [*window_sources, *extra, root / "extensions/Neo.UI.Skia/SkiaDrawingContext.rvn", "SunDrawing.rvn", "ButtonPaint.rvn", build / "ManagedButtons.g.rvn", "ManagedView.rvn", "App.rvn",
        "MainWindow.xaml.rvn", build / "MainWindow.g.rvn", "BenchmarkManaged.rvn"])
    run("AppKit benchmark host", ["clang++", "-std=c++17", "-O2", "-fobjc-arc", "-dynamiclib",
        "-DCANVAS_MANAGED_HOST", "-iquote", ".", "-I", build, "CanvasWindow.mm", "BenchmarkManaged.mm", build / adapter,
        "-framework", "Cocoa", "-framework", "QuartzCore", "-Wl,-rpath,@loader_path",
        "-o", build / "libCanvasBenchmark.dylib"])
if args.jit:
    os.environ["NEO_UI_INTERACTIVE"] = "1"
    run("Interactive JIT window", [args.jit / "neoclr", "run", managed_window, "--execution", "jit",
                                   "--jit-compiler", codegen, *context])
    sys.exit(0)

app = build / "CanvasControls.app/Contents"
macos = app / "MacOS"
assets = app / "Resources/build"
macos.mkdir(parents=True, exist_ok=True)
assets.mkdir(parents=True, exist_ok=True)
staged_adapter = assets / (adapter + ".pending")
shutil.copy2(build / adapter, staged_adapter)
staged_adapter.replace(assets / adapter)
(app / "Info.plist").write_bytes(plistlib.dumps({
    "CFBundleExecutable": "CanvasControls", "CFBundleName": "CanvasControls",
    "CFBundleIdentifier": "org.neoclr.samples.canvascontrols", "CFBundlePackageType": "APPL",
    "NSHighResolutionCapable": True,
}))
resolver = build / "imports.o"
run("Native resolver", ["clang", "-O2", "-c", root / "runtime/native/interop/imports.c", "-o", resolver])
executable = macos / "CanvasControls"
run("Window link", ["clang++", "-std=c++17", "-O2", "-fobjc-arc", "-iquote", ".", "-I", build,
                    "CanvasWindow.mm", obj, resolver, assets / adapter, "-framework", "Cocoa", "-framework", "QuartzCore",
                    "-Wl,-rpath,@executable_path/../Resources/build", "-o", executable])
if args.benchmark:
    probe = build / "button-raster"
    run("Link button pixel check", ["clang", "-O2", "-I", build, "button-raster.c", obj,
        resolver, assets / adapter, "-Wl,-rpath,@executable_path", "-o", probe])
    image = subprocess.check_output([probe])
    (build / "button-states.ppm").write_bytes(image)
    # Captured from the pre-XAML Raven button at 1x on the qualified macOS host.
    expected = "10c4322c41bba9b617e4e1621c6b5aaff144373cb402f5acf9f09df956c46cf7"
    if hashlib.sha256(image).hexdigest() != expected:
        raise SystemExit("Button pixels differ from the macOS 1x reference")
    print("Verified drawing context clipping, scope lifetime and button pixels", flush=True)
    engines = [("aot", [executable, "--benchmark"])]
    if args.compare_engines:
        engines.append(("jit", [args.compare_engines / "neoclr", "run", managed_window,
                                "--execution", "jit", "--jit-compiler", codegen, *context]))
        engines.append(("interpreter", [args.compare_engines / "neoclr", "run", managed_window,
                                        "--execution", "interpreter", "--instructions", "100000000",
                                        *context]))
    if args.render_cost:
        sys.path.insert(0, str(Path("render-benchmark").resolve()))
        from measure import measure
        measure(build, compiler, compile_raven, run, args.compare_engines, context, model)
    if args.render_breakdown:
        sys.path.insert(0, str(Path("render-benchmark").resolve()))
        from breakdown import measure_layers
        measure_layers(build, compile_raven, run, args.compare_engines, context, model)
    if args.animation:
        from animation_benchmark import measure_animation
        measure_animation(engines, args.repeat, build / "animation.csv")
        sys.exit(0)
    timings = []
    for launch in range(args.repeat):
        offset = launch % len(engines)
        for engine, command in engines[offset:] + engines[:offset]:
            print(f"{engine} launch {launch + 1}", flush=True)
            result = subprocess.run(command, capture_output=True, text=True, timeout=180)
            print(result.stdout, end="", flush=True)
            print(result.stderr, end="", file=sys.stderr, flush=True)
            (build / f"benchmark-{engine}-{launch + 1}.log").write_text(result.stdout + result.stderr)
            result.check_returncode()
            for check in ("hover dispatch-to-draw-end n=60", "Verified live sun coordinates", "drag dispatch-to-draw-end n=60",
                          "resize dispatch-to-draw-end n=30"):
                if check not in result.stdout:
                    raise SystemExit(f"{engine} benchmark did not complete: {check}")
            for workload, phase, count, median, p95 in re.findall(
                    r"^(hover|drag|resize) ([a-z-]+) n=(\d+) median=([\d.]+) ms p95=([\d.]+) ms$",
                    result.stdout, re.MULTILINE):
                timings.append((engine, launch + 1, workload, phase, count, median, p95))
    with (build / "pointer-benchmark.csv").open("w", newline="") as stream:
        writer = csv.writer(stream, lineterminator="\n")
        writer.writerow(("engine", "launch", "workload", "phase", "samples", "median_ms", "p95_ms"))
        writer.writerows(timings)

else:
    run("Open Canvas Controls", ["open", app.parent])
