"""Build two relocated native Raven apps and exercise their private load sets."""
import argparse
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile


def project(folder, name, source, references="", library=False):
    folder.mkdir()
    (folder / "Main.rvn").write_text(source)
    path = folder / (name + ".rvnproj")
    path.write_text(f'''<Project Sdk="Microsoft.NET.Sdk">
  <Import Project="$(NeoClrBundleRoot)/lib/NeoCLR.ClassLibrary.props"/>
  <PropertyGroup><TargetFramework>net10.0</TargetFramework>
    <AssemblyName>{name}</AssemblyName><OutputType>{"Library" if library else "Exe"}</OutputType>
    <EnableDefaultCompileItems>false</EnableDefaultCompileItems></PropertyGroup>
  <ItemGroup><Compile Include="Main.rvn"/>{references}</ItemGroup>
</Project>''')
    return path


def project_reference(name):
    return f'<ProjectReference Include="../{name}/{name}.rvnproj"/>'


def verify(work, compiler, runtime, env):
    sources = work / "original sources"
    sources.mkdir()
    project(sources / "Scale", "Scale", """namespace Scale
public class Metric { static func Factor() -> int => 1000 }
""", library=True)
    project(sources / "ParcelTools", "ParcelTools", """import Scale.*
namespace ParcelTools
public class Weights { static func InGrams() -> int => Metric.Factor() }
""", project_reference("Scale"), library=True)
    main = """import System.*
import ParcelTools.*
func Main() { Console.WriteLine(Weights.InGrams()) }
"""
    apps = []
    for mode in ("project", "assembly"):
        folder = sources / mode
        reference = project_reference("ParcelTools")
        if mode == "assembly":
            vendor = sources / "vendor"
            vendor.mkdir()
            for name in ("ParcelTools", "Scale"):
                shutil.copyfile(sources / name / "bin/neoclr" / (name + ".dll"), vendor / (name + ".dll"))
            reference = '<Reference Include="ParcelTools"><HintPath>../vendor/ParcelTools.dll</HintPath></Reference>'
        proj = project(folder, "Trip", main, reference)
        subprocess.run(["dotnet", compiler, "neoclr", "--project", proj], env=env, check=True)
        dest = work / ("relocated " + mode)
        shutil.copytree(folder / "bin/neoclr", dest)
        manifest = json.loads((dest / "Trip.deps.json").read_text())
        assert {x["path"] for x in manifest["dependencies"]} == {"ParcelTools.dll", "Scale.dll"}
        assert {p.name for p in dest.glob("*.dll")} == {"Trip.dll", "ParcelTools.dll", "Scale.dll"}
        apps.append(dest)
    (sources / "vendor/Scale.dll").unlink()
    failed = subprocess.run(["dotnet", compiler, "neoclr", "--project", proj], env=env,
                            capture_output=True, text=True)
    assert failed.returncode and "requires Scale" in failed.stderr, failed.stderr
    shutil.rmtree(sources)

    def launch(folder, interpreter=False, error=None):
        cmd = [str(runtime), "run"] + (["--interpreter"] if interpreter else []) + ["Trip.dll"]
        result = subprocess.run(cmd, env=env, cwd=folder, capture_output=True, text=True)
        if error is None:
            assert (result.returncode, result.stdout.strip()) == (0, "1000"), result.stderr
        else:
            assert result.returncode != 0 and error in result.stderr, result.stderr

    for folder in apps:
        sidecar = folder / "Trip.deps.json"
        original = sidecar.read_bytes()
        (folder / "Unrelated.dll").write_bytes(b"unused file")
        for interp in (False, True):
            launch(folder, interp)
        sidecar.unlink()
        for interp in (False, True):
            launch(folder, interp)
        # A partial manifest can give one dependency an explicit subdirectory
        # while leaving its transitive dependency beside the app.
        data = json.loads(original)
        (folder / "lib").mkdir()
        (folder / "ParcelTools.dll").rename(folder / "lib/ParcelTools.dll")
        entry = next(e for e in data["dependencies"] if e["path"] == "ParcelTools.dll")
        entry["path"] = "lib/ParcelTools.dll"
        sidecar.write_text(json.dumps({"version": 1, "dependencies": [entry]}))
        launch(folder)
        (folder / "lib/ParcelTools.dll").rename(folder / "ParcelTools.dll")
        data = json.loads(original)
        data["dependencies"][0]["path"] = "missing.dll"
        sidecar.write_text(json.dumps(data))
        launch(folder, error="Manifest dependency")
        data["dependencies"][0]["path"] = "Trip.dll"
        sidecar.write_text(json.dumps(data))
        launch(folder, error="identity mismatch")
        data["dependencies"][0]["path"] = "../Trip.dll"
        sidecar.write_text(json.dumps(data))
        launch(folder, error="Invalid private dependency path")
    print("Relocated project and DLL references passed on JIT and interpreter, with and without manifests.")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--compiler", type=Path, help="development rvnc.dll")
    parser.add_argument("--runtime", type=Path, help="development neoclr inside SDK bin")
    parser.add_argument("--bundle", type=Path, required=True, help="matching SDK framework root")
    args = parser.parse_args()
    with tempfile.TemporaryDirectory() as work:
        bundle = args.bundle.resolve()
        runtime = args.runtime.resolve() if args.runtime else "neoclr"
        compiler = args.compiler.resolve() if args.compiler else bundle / "sdk/tools/rvnc/rvnc.dll"
        env = {k: v for k, v in os.environ.items() if not k.upper().startswith("NEOCLR")}
        env["NeoClrBundleRoot"] = str(bundle)
        env["PATH"] = str(bundle / "bin") + os.pathsep + env["PATH"]
        if not args.runtime:
            # Windows searches the launching process PATH before creating a child.
            os.environ["PATH"] = env["PATH"]
            installed = shutil.which("neoclr", path=env["PATH"])
            if not installed or Path(installed).resolve().parent != bundle / "bin":
                parser.error("Expected neoclr from the supplied SDK")
        verify(Path(work), compiler, runtime, env)
