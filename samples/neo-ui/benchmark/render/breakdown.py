"""Generate controlled variants of the authored board and benchmark them on managed engines."""
import csv
from pathlib import Path
import subprocess


def measure_layers(build, compile_raven, run, engine_dir, runtime_context, model):
    bench = Path("benchmark/render")
    backend = Path("../../extensions/Neo.UI.Skia/src")
    source = Path("src/SunDrawing.rvn").read_text().replace("-> unit {", "-> unit {\n    if model < 0 { return }", 1)
    variants = []
    for name, receiver, rect, ellipse in [
        ("DirectBoard", "long", "FillRectangle(context, ", "FillEllipse(context, "),
        ("TokenBoard", "long", "ContextRect(context, ", "ContextEllipse(context, "),
        ("ConcreteBoard", "SkiaDrawingContext", "context.ConcreteRect(", "context.ConcreteEllipse("),
        ("VirtualBoard", "DrawingContext", "context.FillRectangle(", "context.FillEllipse("),
        ("PaintBoard", "DrawingContext", "FillRectangle(context, ", "FillEllipse(context, "),
    ]:
        body = source.replace("PaintBoard(", name + "(").replace("context: DrawingContext", "context: " + receiver)
        if name == "DirectBoard":
            body = body.replace("import Neo.UI.*", "import Bench.Direct.*")
        else:
            body = body.replace("import Neo.UI.*", "import Neo.UI.*\nimport Neo.UI.Skia.*")
        path = build / (name + ".layers.g.rvn")
        path.write_text(body.replace("FillRectangle(context, ", rect).replace("FillEllipse(context, ", ellipse))
        variants.append(path)

    # The nonvirtual twins use the production override bodies on the same receiver.
    original = (backend / "SkiaDrawingContext.rvn").read_text()
    start = original.index("    override func FillRectangle")
    end = original.index("\n}", start)
    twins = original[start:end].replace("override func FillRectangle", "func ConcreteRect").replace(
        "override func FillEllipse", "func ConcreteEllipse")
    receiver = build / "SkiaDrawingContext.layers.g.rvn"
    receiver.write_text(original[:end] + "\n" + twins + original[end:])
    run("Timing host", ["clang++", "-std=c++17", "-O2", "-dynamiclib", bench / "host.cpp",
        build / "libNeoSkiaRaster.dylib", "-Wl,-install_name,@rpath/libRenderBench.dylib",
        "-Wl,-rpath,@loader_path", "-o", build / "libRenderBench.dylib"])
    assembly = compile_raven("RenderLayers", [*model, build / "Geometry.g.rvn", build / "MainWindow.g.rvn",
        "src/MainWindow.xaml.rvn", "src/Scene.rvn", backend / "ContextBackend.rvn", receiver, bench / "Direct.rvn",
        bench / "Batch.rvn", bench / "Managed.rvn", *variants, bench / "Breakdown.rvn"])
    columns = ["engine", "launch", "block", "direct", "token", "concrete", "virtual", "helper", "full",
               "empty_direct", "empty_full", "empty_token", "empty_concrete"]
    with (build / "render-layers.csv").open("w", newline="") as stream:
        writer = csv.writer(stream, lineterminator="\n")
        writer.writerow(columns)
        for launch in range(1, 4):
            engines = ["jit", "interpreter"] if launch % 2 else ["interpreter", "jit"]
            for engine in engines:
                options = (["--jit-compiler", engine_dir / "neoclr-codegen"] if engine == "jit" else
                           ["--instructions", "100000000"])
                command = [engine_dir / "neoclr", "run", assembly, *runtime_context, "--execution", engine, *options]
                result = subprocess.run(command, check=True, stdout=subprocess.PIPE, text=True, timeout=180)
                rows = list(csv.reader(result.stdout.splitlines()))
                if [row[0] for row in rows] != [str(i) for i in range(1, 21)] or any(len(row) != 11 for row in rows):
                    raise ValueError(f"{engine}: incomplete render breakdown")
                writer.writerows((engine, launch, *row) for row in rows)
                print(f"Render breakdown: {engine} launch {launch} passed", flush=True)
