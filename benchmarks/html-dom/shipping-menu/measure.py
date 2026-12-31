"""Measure the country binding in the Shipping page using the development SDK."""
import argparse
import os
from pathlib import Path
import shutil
import statistics
import subprocess
import tempfile

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
SHIPPING = ROOT / "samples/web/shipping"
BASELINE = "9f70f7c49:samples/web/shipping/quote.html"
MODES = ("template replacements", "parse, rebuild and write", "rebuild and write", "prepared markup")
MODULES = ("System.Runtime", "System.Data", "System.Networking", "System.Web",
           "Neo.Localization", "Neo.Localization.Abstractions", "Neo.DependencyInjection.Abstractions")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--execution", choices=("interpreter", "jit"), required=True)
    args = parser.parse_args()
    sdk = Path(os.environ["NeoClrBundleRoot"]).resolve()
    lib = sdk / "lib"
    subprocess.run([sdk / "bin/rvnc", "neoclr", "--project", HERE / "ShippingMenu.rvnproj"], check=True)
    cmd = [sdk / "bin/neoclr", "run", HERE / "bin/neoclr/ShippingMenu.dll", "--execution", args.execution,
           "--system", lib / "System.runtime.neox", "--object-root", lib / "System.Runtime.dll"]
    for name in MODULES:
        cmd.extend(["--module", lib / (name + ".dll")])
    if args.execution == "interpreter":
        cmd.extend(["--instructions", "2000000000"])
    else:
        cmd.extend(["--jit-compiler", sdk / "bin/neoclr-codegen"])
        host = next((sdk / "bin").glob("*neoclr-jit-host.*"), None)
        if host is not None:
            cmd.extend(["--jit-host", host])
    with tempfile.TemporaryDirectory() as temp:
        work = Path(temp)
        baseline = subprocess.check_output(["git", "show", BASELINE], cwd=ROOT)
        (work / "baseline.html").write_bytes(baseline)
        shutil.copy(SHIPPING / "quote.html", work)
        shutil.copytree(SHIPPING / "resources", work / "resources")
        output = subprocess.check_output(cmd, cwd=work, text=True)
    times = [[] for _ in MODES]
    for line in output.splitlines():
        print(line)
        if line.startswith("prepare,"):
            continue
        _, mode, _, ticks = line.split(",")
        times[int(mode)].append(int(ticks) / 10000)
    for name, samples in zip(MODES, times):
        if len(samples) != 20:
            raise ValueError(f"{name}: expected 20 measurements, got {len(samples)}")
        print(f"{name}: median {statistics.median(samples):.4f} ms")


if __name__ == "__main__":
    main()
