"""Alternate the execution tier of byte-identical PaintBoard methods on neighboring drag frames."""
import csv
import os
from pathlib import Path
import re
from statistics import median
import subprocess

from collect import MODES, ROOT, SAMPLE

BUILD = Path("build")
DIAGNOSTIC = BUILD / "paired"
ASSEMBLY = DIAGNOSTIC / "Comparison.dll"


def build_pair(sdk):
    DIAGNOSTIC.mkdir(exist_ok=True)
    scene = Path("src/Scene.rvn").read_text()
    start = scene.index("unsafe func PaintBoard(")
    end = scene.index("\n}", start) + 2
    body = scene[start:end]
    router = body[:body.index("{")] + """{
    if (model / 4) % 2 == 0 {
        ProfileBoardEven(canvas, paint, model, width, height)
    } else {
        ProfileBoardOdd(canvas, paint, model, width, height)
    }
}"""
    copies = [body.replace("func PaintBoard", "func ProfileBoard" + parity) for parity in ("Even", "Odd")]
    (DIAGNOSTIC / "Scene.rvn").write_text(scene[:start] + "\n".join([router, *copies]) + scene[end:])
    (DIAGNOSTIC / "Main.rvn").write_text(Path("src/BenchmarkManaged.rvn").read_text().replace(
        "libCanvasBenchmark.dylib", "libPairedBenchmark.dylib"))
    host = Path("src/CanvasWindow.mm").read_text()
    insertion = "        dragSamples.append(view, start);"
    assert host.count(insertion) == 1
    (DIAGNOSTIC / "CanvasWindow.mm").write_text(host.replace(insertion, insertion + """
        fprintf(stderr, "DRAG_FRAME %d %d %.6f %.6f\\n", step, view.state, view.drawMs, view.finishedMs - start);
"""))
    ext = ROOT / "extensions"
    sources = [ext / "Neo.Skia/Raster.rvn", DIAGNOSTIC / "Scene.rvn", BUILD / "Geometry.g.rvn",
               ext / "Neo.Skia/Layers.rvn", ext / "Neo.UI/src/PropertyValues.rvn", ext / "Neo.UI/src/ButtonInput.rvn",
               ext / "Neo.UI.Skia/src/ButtonRenderer.rvn", ext / "Neo.UI.Skia/src/TextRenderer.rvn",
               BUILD / "Callbacks.native.g.rvn", BUILD / "View.native.g.rvn", "src/Window.rvn", DIAGNOSTIC / "Main.rvn"]
    subprocess.run([sdk / "bin/rvnc", "neoclr", "-o", ASSEMBLY, "--native-core-reference",
                    sdk / "lib/System.Runtime.dll", *sources], check=True)
    subprocess.run(["clang++", "-std=c++17", "-O2", "-fobjc-arc", "-dynamiclib", "-DCANVAS_MANAGED_HOST",
                    "-Ibuild", "-iquote", "src", DIAGNOSTIC / "CanvasWindow.mm", "src/BenchmarkManaged.mm", BUILD / "libNeoSkiaRaster.dylib",
                    "-framework", "Cocoa", "-framework", "QuartzCore", "-Wl,-rpath,@loader_path",
                    "-o", BUILD / "libPairedBenchmark.dylib"], check=True)
    listing = subprocess.check_output([sdk / "bin/neoclr", "disassemble", ASSEMBLY], text=True)
    def method_code(name):
        return listing.split(f'"name": "{name}"', 1)[1].split(".code", 1)[1].split(".end", 1)[0]
    assert method_code("ProfileBoardEven") == method_code("ProfileBoardOdd")


def main():
    sdk = Path(os.environ["NeoClrBundleRoot"]).resolve()
    os.chdir(SAMPLE)
    build_pair(sdk)
    out = BUILD / "profile"
    out.mkdir(exist_ok=True)
    binaries = ROOT / "target/release"
    core = sdk / "lib/System.Runtime.dll"
    command = [binaries / "neoclr", "run", ASSEMBLY, "--execution", "jit", "--jit-compiler",
               binaries / "neoclr-codegen", "--instructions", "100000000", "--system",
               sdk / "lib/System.runtime.neox", "--object-root", core, "--module", core]
    order = [("Even", False), ("Odd", True), ("Odd", False), ("Even", True)]
    with (out / "neighbors.csv").open("w") as stream:
        writer = csv.writer(stream, lineterminator="\n")
        writer.writerow(["round", "reuse_identity", "source_parity", "step", "state", "board_tier", "draw_ms", "dispatch_ms"])
        for launch, (parity, reuse) in enumerate(order + list(reversed(order)), 1):
            env = {**os.environ, "NEO_UI_PROFILE_SOURCE": "ProfileBoard" + parity}
            for variable in ("NEOCLR_DIRECT_SCALAR", "NEOCLR_REUSE_IDENTITY", "NEO_UI_SAMPLE_DRAG",
                             "NEOCLR_DEMAND_TRACE", "NEOCLR_WARM_PROMOTE", "NEOCLR_WARM_NONLEAF"):
                env.pop(variable, None)
            if reuse:
                env.update(MODES["reuse-identity"])
            result = subprocess.run(command, env=env, stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
                                    text=True, timeout=180)
            (out / f"neighbors-{launch}.log").write_text(result.stdout)
            result.check_returncode()
            assert "Verified live sun coordinates" in result.stdout and "reset after resize" in result.stdout
            rows = re.findall(r"^DRAG_FRAME (\d+) (\d+) ([\d.]+) ([\d.]+)$", result.stdout, re.M)
            assert len(rows) == 60
            frames = []
            for step, state, draw, dispatch in rows:
                source = (int(state) // 4 % 2 == 0) == (parity == "Even")
                frames.append((source, float(draw)))
                writer.writerow([launch, int(reuse), parity, step, state, "source" if source else "jit", draw, dispatch])
            deltas = []
            for first, second in zip(frames[::2], frames[1::2]):
                assert first[0] != second[0]
                source, jit = (first, second) if first[0] else (second, first)
                deltas.append(jit[1] - source[1])
            print(f"Launch {launch}, median neighboring-frame difference {median(deltas):.3f} ms", flush=True)


if __name__ == "__main__":
    main()
