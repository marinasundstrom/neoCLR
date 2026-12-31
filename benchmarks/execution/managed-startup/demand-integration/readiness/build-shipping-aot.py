"""Publish the frozen Shipping load set with the native HTTP host and record provenance."""
import argparse
import hashlib
import json
from pathlib import Path
import runpy
import shutil
import subprocess
import tempfile
import time

ROOT = Path(__file__).resolve().parents[5]
REFERENCE = ROOT / "docs/validation/shipping-warm-requests-20261229/relationship-catalogue/results.json"


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--input-dir", type=Path, required=True)
    parser.add_argument("--bundle", type=Path, required=True, help="SDK providing the platform project and ownership metadata")
    parser.add_argument("--codegen", type=Path, required=True)
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument("--paced-output", type=Path, help="optionally link the same object with paced GC")
    args = parser.parse_args()
    inputs = args.input_dir.resolve()
    reference = json.loads(REFERENCE.read_text())["inputs"]
    for name, fingerprint in reference.items():
        if not name.endswith(".dylib") and digest(inputs / name) != fingerprint:
            raise ValueError(f"Frozen input differs: {name}")

    command = json.loads((Path(__file__).resolve().parents[1] / "command.json").read_text())
    core = ["System.Runtime", "System.Data", "System.Networking", "System.Web"]
    modules = [inputs / command[i + 1] for i, flag in enumerate(command)
               if flag == "--module" and Path(command[i + 1]).stem not in core]
    driver = runpy.run_path(str(ROOT / "scripts/build-native-project.py"))
    with tempfile.TemporaryDirectory() as stage:
        # Keep the managed load set fixed even when the installed SDK has newer DLLs.
        lib = Path(stage) / "lib"
        lib.mkdir()
        sdk_lib = args.bundle / "lib"
        catalog = json.loads((sdk_lib / "bundle.json").read_text())
        catalog["assemblyNames"] = core
        catalog["files"] = {}
        for name in [*(n + ".dll" for n in core), catalog["runtimeSeed"],
                     catalog["projectConfiguration"], "ownership.json"]:
            source = inputs / name if name in reference else sdk_lib / name
            shutil.copyfile(source, lib / name)
            catalog["files"][name] = digest(lib / name)
        (lib / "bundle.json").write_text(json.dumps(catalog))
        start = time.monotonic()
        driver["build"](inputs / "ShippingQuotes.dll", lib.parent, args.codegen.resolve(),
                        args.output.resolve(), profile=driver["PROFILES"]["http"],
                        precompiled=True, modules=modules,
                        reflection_roots=inputs / "ShippingQuotes.reflection.json",
                        command_timeout=1800)
        print(f"Native publish took {time.monotonic() - start:.2f} seconds")
        if args.paced_output:
            output = args.paced_output.resolve()
            output.mkdir(parents=True, exist_ok=False)
            report = json.loads((args.output / "build.json").read_text())
            host = next(row for row in report["commands"] if row["phase"] == "host-compile-link")
            flags = host["command"].copy()
            flags.insert(1, "-DNEOCLR_GC_PACED")
            flags[flags.index("-o") + 1] = str(output / "app")
            before = time.monotonic()
            subprocess.run(flags, check=True)
            host.update(command=flags, elapsedSeconds=time.monotonic() - before)
            report["gcMode"] = "paced"
            report["artifacts"]["app"] = digest(output / "app")
            dependencies = subprocess.check_output(["xcrun", "otool", "-L", str(output / "app")], text=True)
            if [line.split()[0] for line in dependencies.splitlines()[1:]] != report["dependencies"]:
                raise ValueError("Paced host dependencies differ from the default host")
            (output / "build.json").write_text(json.dumps(report, indent=2) + "\n")


if __name__ == "__main__":
    main()
