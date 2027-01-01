"""Build and run the macOS ARM64 raster experiment from the sample directory."""
import argparse
import hashlib
import os
import plistlib
import shutil
from pathlib import Path
from statistics import median
import subprocess
import time

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("engine", choices=["interpreter", "jit", "native", "c"])
parser.add_argument("--repeat", type=int, default=1, help="fresh processes per build")
parser.add_argument("--sample", choices=["circles", "afterglow", "window"], default="circles")
parser.add_argument("--benchmark", action="store_true", help="exercise native window drag and resize")
args = parser.parse_args()
windowed = args.sample == "window"
if windowed and args.engine != "native":
    parser.error("The window host uses the native compiler.")
if args.benchmark and not windowed:
    parser.error("--benchmark selects the window interaction benchmark.")
afterglow = args.sample == "afterglow"
if afterglow and args.engine == "c":
    parser.error("The C benchmark draws circles. Select native or interpreter for Afterglow.")
source = "Afterglow.rvn" if afterglow else "Main.rvn"
sources = ["AfterglowScene.rvn", source] if afterglow else [source]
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


def run(phase, command):
    start = time.perf_counter()
    subprocess.run(command, check=True)
    print(f"{phase}: {time.perf_counter() - start:.3f} s", flush=True)


def compile_raven(name, sources):
    output = build / (name + ".dll")
    output.unlink(missing_ok=True)
    run(name, [sdk / "bin/rvnc", "neoclr", "-o", output,
               "--native-core-reference", core, *sources])
    return output


run("Skia adapter", ["clang++", "-std=c++17", "-dynamiclib", "-O2",
    "-I", skia, binding / "raster.cpp", *(["WindowSurface.cpp"] if windowed else []), *sorted((skia / "out/Release-arm64").glob("*.a")),
    "-framework", "CoreGraphics", "-framework", "CoreFoundation", "-framework", "CoreText",
    "-framework", "Metal", "-framework", "Foundation", "-framework", "ImageIO",
    "-framework", "CoreServices", "-lz", "-Wl,-install_name,@rpath/libNeoSkiaRaster.dylib",
    "-o", build / "libNeoSkiaRaster.dylib"])
if windowed:
    assembly = compile_raven("Window", ["--library", binding / "Raster.rvn", "AfterglowScene.rvn", "ResetButton.rvn", "Window.rvn"])
    obj = build / "window.o"
    header = build / "window.h"
    obj.unlink(missing_ok=True)
    header.unlink(missing_ok=True)
    run("Window AOT", [sdk / "bin/neoclr-codegen", "--native-library", assembly, obj,
                       "--header", header, "--native-imports", *context])
    app = build / "Afterglow.app/Contents"
    macos = app / "MacOS"
    assets = app / "Resources/build"
    macos.mkdir(parents=True, exist_ok=True)
    assets.mkdir(parents=True, exist_ok=True)
    adapter = "libNeoSkiaRaster.dylib"
    staged_adapter = assets / (adapter + ".pending")
    shutil.copy2(build / adapter, staged_adapter)
    staged_adapter.replace(assets / adapter)
    (app / "Info.plist").write_bytes(plistlib.dumps({
        "CFBundleExecutable": "Afterglow", "CFBundleName": "Afterglow",
        "CFBundleIdentifier": "org.neoclr.samples.afterglow", "CFBundlePackageType": "APPL",
        "NSHighResolutionCapable": True,
    }))
    resolver = build / "imports.o"
    run("Native resolver", ["clang", "-O2", "-c", root / "runtime/native/interop/imports.c", "-o", resolver])
    executable = macos / "Afterglow"
    run("Window link", ["clang++", "-std=c++17", "-O2", "-fobjc-arc", "-I", build,
                        "AfterglowWindow.mm", obj, resolver, assets / adapter, "-framework", "Cocoa", "-framework", "QuartzCore",
                        "-Wl,-rpath,@executable_path/../Resources/build", "-o", executable])
    if args.benchmark:
        for _ in range(args.repeat):
            subprocess.run([executable, "--benchmark"], check=True, timeout=60)
    else:
        run("Open Afterglow", ["open", app.parent])
    raise SystemExit(0)

run("Sample instrumentation", ["clang", "-O2", "-dynamiclib", "sample.c",
    build / "libNeoSkiaRaster.dylib", "-Wl,-rpath,@loader_path", "-o", build / "libSample.dylib"])

if args.engine == "c":
    run("C baseline", ["clang", "-O2", "baseline.c", build / "libSample.dylib",
                       build / "libNeoSkiaRaster.dylib", "-Wl,-rpath,@executable_path",
                       "-o", build / "baseline"])
    command = [build / "baseline"]
elif args.engine == "native":
    assembly = compile_raven(args.sample.capitalize(), [binding / "Raster.rvn", *sources])
    (build / "app.o").unlink(missing_ok=True)
    run("Scalar AOT", [sdk / "bin/neoclr-codegen", assembly, "@entry", build / "app.o",
                       "--native-imports", *context])
    run("Link", ["clang", "-O2", "-I", root / "docs/experiments/aot-scalar",
                 root / "tools/native/interop-host.c", root / "runtime/native/interop/imports.c",
                 build / "app.o", "-o", build / args.sample])
    command = [build / args.sample]
else:
    library = compile_raven("Neo.Skia", ["--library", binding / "Raster.rvn"])
    assembly = compile_raven("SkiaSample", ["--reference", library, *sources])
    command = [sdk / "bin/neoclr", "run", assembly, "--execution", args.engine,
               "--module", library, *context]
    if args.engine == "interpreter":
        command += ["--instructions", "20000000"]

if afterglow:
    output = build / "afterglow.png"
    for _ in range(args.repeat):
        output.unlink(missing_ok=True)
        run("Afterglow", command)
        expected = "d45cbe1eb6fc5b77aa36208add1883290c871e3308c259a9bd7a6bfe4e4aaf5b"
        if hashlib.sha256(output.read_bytes()).hexdigest() != expected:
            raise SystemExit("Afterglow PNG mismatch")
    print(output.resolve())
    raise SystemExit(0)

output = build / "circles.ppm"
expected = "06a955b6a9ef31432d785f9027003b16ce14001afe0cba693bfd056cedde338e"
process_times = []
batch_times = []
for _ in range(args.repeat):
    output.unlink(missing_ok=True)
    start = time.perf_counter()
    completed = subprocess.run(command, stdout=subprocess.PIPE, text=True, check=True)
    process_times.append((time.perf_counter() - start) * 1000)
    print(completed.stdout, end="")
    batches = [float(line.split()[2]) for line in completed.stdout.splitlines()
               if line.startswith("draw batch: ")]
    if len(batches) != 7 or hashlib.sha256(output.read_bytes()).hexdigest() != expected:
        raise SystemExit("Batch count or raster mismatch")
    batch_times.extend(batches)

for label, values in [("draw batch", batch_times), ("process including export", process_times)]:
    print(f"{label} (n={len(values)}): median {median(values):.3f} ms, "
          f"range {min(values):.3f}–{max(values):.3f} ms")
print(f"Verified {output} ({expected})")
