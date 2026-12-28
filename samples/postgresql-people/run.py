"""Build the PostgreSQL macro sample and run it using the selected SDK."""
import argparse
import json
import os
from pathlib import Path
import runpy
import subprocess

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--execution", choices=("interpreter", "jit"), default="interpreter")
parser.add_argument("--port", type=int, help="Query PostgreSQL on this loopback port")
args = parser.parse_args()
if not os.environ.get("NeoClrBundleRoot"):
    parser.error("Set NeoClrBundleRoot to the SDK bundle directory")
bundle = Path(os.environ["NeoClrBundleRoot"]).resolve()
sample = Path(__file__).resolve().parent
manifest = json.loads((bundle / "manifest.json").read_text())
runtime = bundle / manifest["runtime"]
assembly = sample / "bin/neoclr/PostgresPeople.dll"

def run(command):
    return subprocess.run(list(map(str, command)), cwd=sample, check=True)

run(["dotnet", bundle / "sdk/tools/rvnc/rvnc.dll", "neoclr", "--project",
     sample / "PostgresPeople.rvnproj"])
command = [runtime, "run", assembly, "--execution", args.execution,
           "--system", bundle / manifest["runtimeSeed"], "--object-root", bundle / manifest["objectRoot"]]
for module in manifest["modules"]:
    command.extend(["--module", bundle / module])
if args.execution == "interpreter":
    command.extend(["--instructions", "100000000"])
elif args.port is not None:
    roots = runpy.run_path(str(bundle / "tools/run-native-sample.py"))["reflection_roots"]
    command.extend(roots(runtime, assembly, ["Person"], run, json_mapping=True))
if args.port is not None:
    command.extend(["--", args.port])
run(command)
