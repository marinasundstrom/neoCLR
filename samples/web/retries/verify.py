"""Build the paired Neo.Web/HttpClient sample and run it on both engines."""
import argparse
import os
from pathlib import Path
import subprocess
import tempfile
import xml.etree.ElementTree as ET

sample = Path(__file__).resolve().parent
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--bundle", type=Path, required=True)
parser.add_argument("--compiler", type=Path, required=True, help="Raven rvnc.dll")
parser.add_argument("--runtime", type=Path, required=True)
parser.add_argument("--jit-host", type=Path, required=True)
parser.add_argument("--jit-compiler", type=Path, required=True)
args = parser.parse_args()
bundle = args.bundle.resolve()
lib = bundle / "lib"
subprocess.run(["dotnet", args.compiler, "neoclr", "--project", sample / "WebRetries.rvnproj"],
               env=dict(os.environ, NeoClrBundleRoot=str(bundle)), check=True)
command = [args.runtime.resolve(), "run", sample / "bin/neoclr/WebRetries.dll",
           "--system", lib / "System.runtime.neox", "--object-root", lib / "System.Runtime.dll"]


def add_dependencies(project, included):
    if project.stem in included:
        return
    included.add(project.stem)
    for reference in ET.parse(project).iter("ProjectReference"):
        add_dependencies((project.parent / reference.attrib["Include"]).resolve(), included)
    command.extend(["--module", lib / (project.stem + ".dll")])


add_dependencies(sample.parents[2] / "extensions/Neo.Web/src/Neo.Web/Neo.Web.rvnproj", set())

expected = [
    "Server GET /report -> 503 (Retry-After: 1)",
    "Server GET /report -> 200",
    "Client received 200: Report ready",
]
with tempfile.TemporaryDirectory() as working:
    for mode in ("interpreter", "jit"):
        flags = (["--instructions", "200000000"] if mode == "interpreter" else
                 ["--jit-host", args.jit_host.resolve(), "--jit-compiler", args.jit_compiler.resolve()])
        result = subprocess.run([*command, "--execution", mode, *flags], cwd=working,
                                stdout=subprocess.PIPE, text=True, timeout=1800)
        print(result.stdout, end="", flush=True)
        if result.returncode or result.stdout.splitlines() != expected:
            raise SystemExit(f"{mode} did not complete the expected retry exchange")
        print(f"{mode} passed", flush=True)
