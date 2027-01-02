"""Time first and repeated button paints for three engines on equal raster targets."""
import csv
from pathlib import Path
import subprocess


def measure_button(build, engine_dir, compile_raven, run, runtime_context, window_sources, model, repaint=False):
    bench = Path("benchmark/button")
    common = [source for source in window_sources if source != "src/Window.rvn"]
    common += [bench / name for name in ("OriginalInput.rvn", "OriginalRenderer.rvn", "Original.rvn", "Host.rvn")]
    library = build / "libButtonCost.dylib"
    run("Button timing host", ["clang++", "-std=c++17", "-O2", "-I", build, "-dynamiclib", bench / "host.cpp",
        build / "libNeoSkiaRaster.dylib", "-Wl,-install_name,@rpath/libButtonCost.dylib", "-Wl,-rpath,@loader_path", "-o", library])
    entry = bench / ("Repaint.rvn" if repaint else "ManagedMain.rvn")
    managed = compile_raven("ButtonRepaint" if repaint else "ButtonCostManaged", [*common, *(p for p in model if p not in common),
        "src/MainWindow.xaml.rvn", build / "MainWindow.g.rvn", "src/SunDrawing.rvn", "src/ButtonPaint.rvn", bench / "Managed.rvn", entry])
    codegen = engine_dir / "neoclr-codegen"
    if repaint:
        measure_repaints(build, engine_dir, runtime_context, managed)
        return
    native = compile_raven("ButtonCostNative", ["--library", *common, bench / "Native.rvn"])
    obj = build / "button-cost.o"
    header = build / "button-cost.h"
    obj.unlink(missing_ok=True)
    header.unlink(missing_ok=True)
    run("Button AOT", [codegen, "--native-library", native, obj, "--header", header, "--native-imports", *runtime_context])
    resolver = build / "button-imports.o"
    run("Native resolver", ["clang", "-O2", "-c", "../../runtime/native/interop/imports.c", "-o", resolver])
    exe = build / "button-cost"
    run("Button executable", ["clang++", "-std=c++17", "-O2", "-I", build, bench / "main.cpp", obj,
        resolver, library, "-Wl,-rpath,@executable_path", "-o", exe])
    cli = [engine_dir / "neoclr", "run", managed, *runtime_context]
    commands = {"native": [exe], "jit": [*cli, "--execution", "jit", "--jit-compiler", codegen],
                "interpreter": [*cli, "--execution", "interpreter", "--instructions", "100000000"]}
    rows = []
    order = list(commands)
    for launch in range(3):
        for engine in order[launch:] + order[:launch]:
            output = subprocess.run(commands[engine], check=True, stdout=subprocess.PIPE, text=True, timeout=180)
            blocks = list(csv.reader(output.stdout.splitlines()))
            expected = [[str(i+1), str(event)] for i in range(16) for event in range(7)]
            if [r[:2] for r in blocks] != expected or any(len(r) != 8 for r in blocks):
                raise ValueError(f"{engine}: incomplete measurements")
            rows.extend((engine, launch+1, *r) for r in blocks)
            print(f"{engine} launch {launch+1}: verified pixels and measured 16 paired blocks", flush=True)
    with (build / "button-cost.csv").open("w", newline="") as stream:
        writer = csv.writer(stream, lineterminator="\n")
        writer.writerow(["engine", "launch", "block", "event", *(f"{p}_{s}_us" for p in ("original", "xaml")
                                                       for s in ("input", "first", "repeat"))])
        writer.writerows(rows)


def measure_repaints(build, engine_dir, runtime_context, assembly):
    rows = []
    order = ("jit", "interpreter")
    for launch in range(3):
        engines = order if launch % 2 == 0 else reversed(order)
        for engine in engines:
            options = (["--jit-compiler", engine_dir / "neoclr-codegen"] if engine == "jit" else
                       ["--instructions", "100000000"])
            command = [engine_dir / "neoclr", "run", assembly, *runtime_context, "--execution", engine, *options]
            result = subprocess.run(command, check=True, stdout=subprocess.PIPE, text=True, timeout=180)
            blocks = list(csv.reader(result.stdout.splitlines()))
            expected = [[str(i+1), str(event)] for i in range(18) for event in range(7)]
            if [r[:2] for r in blocks] != expected or any(len(r) != 8 for r in blocks):
                raise ValueError(f"{engine}: incomplete repaint measurements")
            rows.extend((engine, launch+1, *r) for r in blocks)
            print(f"{engine} launch {launch+1}: verified repaint variants and measured 18 blocks", flush=True)
    with (build / "button-repaint.csv").open("w", newline="") as stream:
        writer = csv.writer(stream, lineterminator="\n")
        writer.writerow(["engine", "launch", "block", "event", "original_us", "live_us", "colors_snapshot_us",
                         "xaml_face_us", "original_face_us", "empty_us"])
        writer.writerows(rows)
