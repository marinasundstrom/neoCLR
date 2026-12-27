"""Build and run HtmlPages against the selected development SDK."""
import argparse
import json
import os
from pathlib import Path
import subprocess
import sys


SAMPLE = Path(__file__).resolve().parents[1]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("action", choices=("build", "serve", "verify"))
    parser.add_argument("--execution", choices=("interpreter", "jit"), default="interpreter")
    parser.add_argument("--port", type=int, default=5080)
    args = parser.parse_args()

    sdk = os.environ.get("MARKDOWN_RAVEN_SDK") or os.environ.get("RAVEN_SDK_ROOT")
    if sdk:
        bundle = (SAMPLE / Path(sdk).expanduser()).resolve().parent
    elif os.environ.get("NeoClrBundleRoot"):
        bundle = Path(os.environ["NeoClrBundleRoot"]).expanduser().resolve()
    else:
        parser.error("Set raven.sdkPath in VS Code User Settings to the development bundle's sdk directory, or set NeoClrBundleRoot to the bundle.")

    compiler = bundle / "sdk/tools/rvnc/rvnc.dll"
    if not compiler.is_file():
        parser.error(f"Cannot find the Raven compiler at {compiler}")
    subprocess.run(["dotnet", compiler, "neoclr", "--project", SAMPLE / "HtmlPages.rvnproj"],
                   env={**os.environ, "NeoClrBundleRoot": str(bundle)}, cwd=SAMPLE, check=True)
    if args.action == "build":
        return 0

    runtime = bundle / "bin" / ("neoclr.exe" if os.name == "nt" else "neoclr")
    command = [runtime, "run", SAMPLE / "bin/neoclr/HtmlPages.dll", "--execution", args.execution]
    if args.execution == "interpreter":
        lib = bundle / "lib"
        catalog = json.loads((lib / "bundle.json").read_text(encoding="utf-8"))
        command.extend(["--system", lib / catalog["runtimeSeed"],
                        "--object-root", lib / (catalog["objectAssembly"] + ".dll"),
                        "--instructions", "2000000000"])
        for name in catalog["assemblyNames"]:
            command.extend(["--module", lib / (name + ".dll")])
    command.append("--")
    if args.action == "verify":
        return subprocess.call([sys.executable, SAMPLE / "verify.py", *command])
    command.extend([SAMPLE / "pages", str(args.port)])
    if os.name == "posix":
        os.execv(runtime, command)
    return subprocess.call(command)


if __name__ == "__main__":
    sys.exit(main())
