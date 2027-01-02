"""Time first and repeated button paints for three engines on equal raster targets."""
import csv
from pathlib import Path
import subprocess


def measure_button(build, engine_dir, compile_raven, run, runtime_context, window_sources, model):
    bench = Path("button-benchmark")
    common = [source for source in window_sources if source != "Window.rvn"]
    common += [bench / name for name in ("OriginalInput.rvn", "OriginalRenderer.rvn", "Original.rvn", "Host.rvn")]
    native = compile_raven("ButtonCostNative", ["--library", *common, bench / "Native.rvn"])
    managed = compile_raven("ButtonCostManaged", [*common, *(p for p in model if p not in common),
        "MainWindow.xaml.rvn", build / "MainWindow.g.rvn", "SunDrawing.rvn", bench / "Managed.rvn"])
    codegen = engine_dir / "neoclr-codegen"
    obj = build / "button-cost.o"
    header = build / "button-cost.h"
    obj.unlink(missing_ok=True)
    header.unlink(missing_ok=True)
    run("Button AOT", [codegen, "--native-library", native, obj, "--header", header, "--native-imports", *runtime_context])
    library = build / "libButtonCost.dylib"
    run("Button timing host", ["clang++", "-std=c++17", "-O2", "-I", build, "-dynamiclib", bench / "host.cpp",
        build / "libNeoSkiaRaster.dylib", "-Wl,-install_name,@rpath/libButtonCost.dylib", "-Wl,-rpath,@loader_path", "-o", library])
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
