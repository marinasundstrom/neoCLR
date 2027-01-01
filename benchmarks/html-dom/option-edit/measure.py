"""Build a private copy of the DOM with the experimental row overlay."""
import argparse
import os
import re
from pathlib import Path
import shutil
import subprocess
import tempfile

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
WEB = ROOT / "runtime/System.Web/src/System.Web/System/Web"
PROJECT = """<Project Sdk="Microsoft.NET.Sdk">
  <Import Project="$(NeoClrBundleRoot)/lib/NeoCLR.ClassLibrary.props" />
  <PropertyGroup><TargetFramework>net10.0</TargetFramework><AssemblyName>OptionEdit</AssemblyName>
    <OutputType>Exe</OutputType><EnableDefaultCompileItems>false</EnableDefaultCompileItems></PropertyGroup>
  <ItemGroup><Compile Include="**/*.rvn" /></ItemGroup>
</Project>"""


def measure(engine, extras, probe):
    sdk = Path(os.environ["NeoClrBundleRoot"]).resolve()
    lib = sdk / "lib"
    with tempfile.TemporaryDirectory() as directory:
        work = Path(directory)
        for namespace in ("Html", "Dom"):
            shutil.copytree(WEB / namespace, work / namespace)
        subprocess.run(["git", "apply", HERE / "overlay.patch"], cwd=work, check=True)
        for path in work.rglob("*.rvn"):
            path.write_text(path.read_text().replace("System.Web.", "Experiment.Web."))
        shutil.copy(HERE / "Form.rvn", work)
        shutil.copy(HERE / ("Retention.rvn" if probe else "Main.rvn"), work)
        if not probe and engine == "interpreter":
            shutil.copy(HERE / "counts.rvn", work)
        elif not probe:
            (work / "counts.rvn").write_text("func Allocations() -> long => 0L\nfunc MeasureRetention(source: string) { }\n")
        project = work / "OptionEdit.rvnproj"
        project.write_text(PROJECT)
        subprocess.run([sdk / "bin/rvnc", "neoclr", "--project", project], cwd=work, check=True)
        cmd = [sdk / "bin/neoclr", "run", work / "bin/neoclr/OptionEdit.dll", "--execution", engine,
               "--system", lib / "System.runtime.neox", "--object-root", lib / "System.Runtime.dll"]
        for name in ("System.Runtime", "System.Data", "System.Networking", "System.Web"):
            cmd.extend(["--module", lib / (name + ".dll")])
        if engine == "interpreter":
            cmd.extend(["--instructions", "2000000000"])
        else:
            cmd.extend(["--jit-compiler", sdk / "bin/neoclr-codegen"])
            host = next((sdk / "bin").glob("*neoclr-jit-host.*"), None)
            if host:
                cmd.extend(["--jit-host", host])
        template = (ROOT / "samples/web/shipping/quote.html").read_text()
        anchor = '<option value="FR"'
        assert template.count(anchor) == 1
        for extra in extras:
            siblings = "".join(f'<option value="x{i}">Extra {i}</option>' for i in range(extra))
            (work / "form.html").write_text(template.replace(anchor, siblings + anchor))
            print(f"options,{3 + extra}", flush=True)
            if probe:
                cli, compiler, host = map(Path.resolve, probe)
                probe_cmd = [cli, *cmd[1:cmd.index("--jit-compiler")], "--jit-compiler", compiler,
                             "--jit-host", host, "--instructions", "2000000000"]
                run = subprocess.run(probe_cmd, cwd=work, text=True, capture_output=True)
                sweeps = re.findall(r"^retention-sweep (\d+) (\d+)$", run.stderr, re.M)
                if run.returncode or len(sweeps) != 9:
                    raise RuntimeError(run.stderr[-4000:])
                for mode in range(3):
                    objects, size = map(int, sweeps[3 * mode + 1])
                    if not objects or not size or sweeps[3 * mode + 2] != ("0", "0"):
                        raise ValueError(f"Unexpected retention sweeps: {sweeps}")
                    print(f"retained,{mode},{objects},{size}", flush=True)
            else:
                subprocess.run(cmd, cwd=work, check=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--execution", choices=("jit", "interpreter"), required=True)
    parser.add_argument("--extra", nargs="+", type=int, default=[0, 32])
    parser.add_argument("--probe", type=Path, nargs=3, metavar=("CLI", "CODEGEN", "HOST"),
                        help="Measure retained bytes with the instrumented demand JIT used by ../retention")
    args = parser.parse_args()
    if args.probe and args.execution != "jit":
        parser.error("--probe requires --execution jit")
    measure(args.execution, args.extra, args.probe)
