"""Build Neo.Web and exercise a separate loopback consumer."""
import argparse
import os
from pathlib import Path
import subprocess
import tempfile
from xml.etree import ElementTree

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--sdk", required=True, type=Path)
parser.add_argument("--compiler", required=True, type=Path)
parser.add_argument("--hover-probe", type=Path)
args = parser.parse_args()
here = Path(__file__).resolve().parent
sdk = args.sdk.resolve()
lib = sdk / "lib"
project = here / "Consumer.rvnproj"
env = dict(os.environ, NeoClrBundleRoot=str(sdk))
for target in [here / "Neo.Web.rvnproj", project]:
    subprocess.run(["dotnet", args.compiler.resolve(), "neoclr", "--project", target], env=env, check=True)
if args.hover_probe:
    subprocess.run(["dotnet", args.hover_probe.resolve(), project, "--request"], env=env, check=True)

built = here / "bin/neoclr"
command = [sdk / "bin/neoclr", "run", built / "Consumer.dll", "--system",
           lib / "System.runtime.neox", "--object-root", lib / "System.Runtime.dll"]
seen = set()


def include(project):
    if project.stem in seen:
        return
    seen.add(project.stem)
    for dependency in ElementTree.parse(project).iter("ProjectReference"):
        include((project.parent / dependency.attrib["Include"]).resolve())
    directory = built if project.stem == "Neo.Web" else lib
    command.extend(["--module", directory / (project.stem + ".dll")])


include(here.parents[3] / "extensions/Neo.Web/src/Neo.Web/Neo.Web.rvnproj")
with tempfile.TemporaryDirectory() as working:
    for engine in ("interpreter", "jit"):
        flags = ["--instructions", "200000000"] if engine == "interpreter" else []
        result = subprocess.run([*command, "--execution", engine, *flags],
                                cwd=working, text=True, stdout=subprocess.PIPE, timeout=1800 if engine == "jit" else 600, check=True)
        if "RequestDelegate served lambda and function" not in result.stdout.splitlines():
            raise AssertionError(f"{engine}: {result.stdout}")
        print(f"{engine}: middleware, mapped endpoint and terminal responses verified", flush=True)
