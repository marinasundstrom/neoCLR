"""Measure Shipping country-menu rendering with Neo.Benchmarking."""
import argparse
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
SHIPPING = ROOT / "samples/web/shipping"
BASELINE = "9f70f7c49:samples/web/shipping/quote.html"
sys.path.insert(0, str(ROOT / "benchmarks/framework"))
from runner import run, sha


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--execution", choices=("interpreter", "jit"), required=True)
    parser.add_argument("--output", type=Path, help="New raw JSON report path")
    parser.add_argument("--filter", help="Exact case, e.g. prepared.SE")
    parser.add_argument("--trait", help="Exact key=value, e.g. country=SE")
    args = parser.parse_args()
    output = (args.output or Path(f"shipping-menu-{args.execution}.json")).resolve()
    sdk = Path(os.environ["NeoClrBundleRoot"]).resolve()
    lib = sdk / "lib"
    project = HERE / "ShippingMenu.rvnproj"
    subprocess.run(["dotnet", sdk / "sdk/tools/rvnc/rvnc.dll", "neoclr", "--project", project,
                    "--no-build-references"], check=True)
    assembly = HERE / "bin/neoclr/ShippingMenu.dll"
    runtime = sdk / "bin" / ("neoclr.exe" if os.name == "nt" else "neoclr")
    modules = [lib / (name + ".dll") for name in json.loads((lib / "bundle.json").read_text())["assemblyNames"]]
    modules.append(assembly.with_name("Neo.Benchmarking.dll"))
    command = [str(runtime), "run", str(assembly), "--execution", args.execution,
               "--system", str(lib / "System.runtime.neox"), "--object-root", str(lib / "System.Runtime.dll")]
    for module in modules:
        command.extend(["--module", str(module)])
    if args.execution == "interpreter":
        command.extend(["--instructions", "2000000000"])
    with tempfile.TemporaryDirectory() as temp:
        work = Path(temp)
        (work / "baseline.html").write_bytes(subprocess.check_output(["git", "show", BASELINE], cwd=ROOT))
        shutil.copy(SHIPPING / "assets/quote.html", work)
        shutil.copytree(SHIPPING / "resources", work / "resources")
        listing = subprocess.check_output([*command, "--", "--list"], cwd=work, text=True).splitlines()
        if listing[0] != "NEOBENCH/1 CASES" or listing[-1] != "NEOBENCH/1 END" or len(set(listing[1:-1])) != 16:
            raise ValueError("Invalid Shipping menu inventory")
        subprocess.run([*command, "--", "--prepare"], cwd=work, check=True)
        files = [project, assembly, HERE / "Main.rvn", SHIPPING / "src/CountryMenu.rvn", runtime,
                 lib / "System.runtime.neox", *modules, *[p for p in work.rglob("*") if p.is_file()]]
        manifest = work / "manifest.json"
        manifest.write_text(json.dumps(dict(schemaVersion=1, cases=listing[1:-1],
                                            commands={args.execution: command},
                                            inputs={str(p): sha(p) for p in files})))
        previous = Path.cwd()
        try:
            os.chdir(work)
            run(manifest, output, warmups=1, operations=1, selected=args.filter,
                measurement="steady-state", trait=args.trait)
        finally:
            os.chdir(previous)


if __name__ == "__main__":
    main()
