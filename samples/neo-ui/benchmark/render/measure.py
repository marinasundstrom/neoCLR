"""Build and compare two versions of the same offscreen Raven drawing routine."""
import csv
from pathlib import Path
import subprocess


def measure(build, compiler, compile_raven, run, engine_dir, runtime_context, model):
    bench = Path("benchmark/render")
    backend = Path("../../extensions/Neo.UI.Skia/src")
    # Keep both loops identical. Only bind the drawing context to the direct ABI.
    source = Path("src/SunDrawing.rvn").read_text()
    direct = build / "DirectBoard.g.rvn"
    direct.write_text(source.replace("import Neo.UI.*", "import Bench.Direct.*", 1)
                      .replace("func PaintBoard(", "alias DrawingContext = long\n\nfunc DirectBoard(", 1))
    common = [build / "Geometry.g.rvn", direct, bench / "Direct.rvn", bench / "Batch.rvn",
              backend / "ContextBackend.rvn"]
    obj = build / "render-bench.o"
    assembly = compile_raven("RenderCostNative", ["--library", *common, build / "SunDrawing.native.g.rvn",
        build / "NativeDraw.g.rvn", compiler / "ScalarDrawing.rvn", bench / "Native.rvn"])
    codegen = engine_dir / "neoclr-codegen"
    obj.unlink(missing_ok=True)
    (build / "bench.h").unlink(missing_ok=True)
    run("Render cost AOT", [codegen, "--native-library", assembly, obj, "--header", build / "bench.h",
                            "--native-imports", *runtime_context])
    library = build / "libRenderBench.dylib"
    run("Offscreen timing host", ["clang++", "-std=c++17", "-O2", "-dynamiclib", bench / "host.cpp",
        build / "libNeoSkiaRaster.dylib", "-Wl,-install_name,@rpath/libRenderBench.dylib",
        "-Wl,-rpath,@loader_path", "-o", library])
    native = build / "render-cost"
    run("Offscreen AOT executable", ["clang++", "-std=c++17", "-O2", "-I", build, bench / "main.cpp",
        obj, build / "imports.o", library, "-Wl,-rpath,@executable_path", "-o", native])
    managed = compile_raven("RenderCostManaged", [*common, *model, "src/Scene.rvn", "src/MainWindow.xaml.rvn",
        build / "MainWindow.g.rvn", "src/SunDrawing.rvn", backend / "SkiaDrawingContext.rvn", bench / "Managed.rvn", bench / "ManagedMain.rvn"])
    cli = [engine_dir / "neoclr", "run", managed, *runtime_context]
    commands = {"aot": [native], "jit": [*cli, "--execution", "jit", "--jit-compiler", codegen],
                "interpreter": [*cli, "--execution", "interpreter", "--instructions", "100000000"]}
    rows = []
    for engine, command in commands.items():
        result = subprocess.run(command, check=True, stdout=subprocess.PIPE, text=True, timeout=180)
        pairs = list(csv.reader(result.stdout.splitlines()))
        if [row[0] for row in pairs] != [str(i) for i in range(1, 17)]:
            raise ValueError(f"{engine}: incomplete render benchmark: {result.stdout}")
        rows.extend((engine, *row) for row in pairs)
    with (build / "render-cost.csv").open("w", newline="") as stream:
        writer = csv.writer(stream, lineterminator="\n")
        writer.writerow(("engine", "pair", "direct_ms_per_frame", "context_ms_per_frame"))
        writer.writerows(rows)
