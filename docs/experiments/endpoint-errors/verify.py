"""Run the compiled consumer against a development SDK containing the tested Neo.Web."""
import argparse
import json
import runpy
from pathlib import Path
import subprocess
import tempfile
from xml.etree import ElementTree

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--sdk", type=Path, required=True)
parser.add_argument("--engine", choices=["interpreter", "jit"], required=True)
args = parser.parse_args()
here = Path(__file__).resolve().parent
sdk = args.sdk.resolve()
lib = sdk / "lib"
command = [
    sdk / "bin/neoclr", "run", here / "bin/neoclr/Consumer.dll",
    "--system", lib / "System.runtime.neox", "--object-root", lib / "System.Runtime.dll",
    "--execution", args.engine,
]
seen = set()


def include(project):
    if project.stem in seen:
        return
    seen.add(project.stem)
    for dependency in ElementTree.parse(project).iter("ProjectReference"):
        include(project.parent / dependency.attrib["Include"])
    command.extend(["--module", lib / (project.stem + ".dll")])


include(here.parents[2] / "extensions/Neo.Web/src/Neo.Web/Neo.Web.rvnproj")
if args.engine == "interpreter":
    command.extend(["--instructions", "200000000"])
else:
    resolve_roots = runpy.run_path(str(here.parents[2] / "scripts/run-native-sample.py"))["reflection_roots"]
    policy = json.loads((here / "Consumer.retention.json").read_text())
    command.extend(resolve_roots(command[0], command[2], [], subprocess.check_call,
                                 module_attributes=policy["modules"]))
with tempfile.TemporaryDirectory() as working:
    for arguments, code, message in [
        ([], 0, "Passed Neo.Web endpoint error checks"),
        (["--", "duplicate"], 1, "Ambiguous route: /items/{id}"),
    ]:
        result = subprocess.run([*command, *arguments], cwd=working, text=True, capture_output=True)
        output = result.stdout if code == 0 else result.stderr
        if result.returncode != code or message not in output.splitlines():
            raise SystemExit(f"{args.engine}: exit {result.returncode}\n{result.stdout}{result.stderr}")
        print(f"{args.engine} returned {code}: {message}", flush=True)
