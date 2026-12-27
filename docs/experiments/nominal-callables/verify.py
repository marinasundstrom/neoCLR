"""Verify the nominal callable experiment with a matching compiler and rebuilt SDK."""
import argparse
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile

here = Path(__file__).resolve().parent
sys.path.insert(0, str(here.parents[1] / "validation/associated-types"))
from native_build import build

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--compiler", required=True, type=Path)
parser.add_argument("--sdk", required=True, type=Path)
parser.add_argument("--hover-probe", type=Path, help="Built Raven HoverProbe.dll")
args = parser.parse_args()
compiler, sdk = args.compiler.resolve(), args.sdk.resolve()
with tempfile.TemporaryDirectory() as temp:
    work = Path(temp)
    library = build(compiler, sdk, work, "Arithmetic", (here / "Operations.rvn").read_text(), [])
    app = build(compiler, sdk, work, "Consumer", (here / "Main.rvn").read_text(), [library], True)
    if args.hover_probe:
        consumer = work / "Consumer"
        (consumer / "Consumer.rvn").write_text((here / "Main.rvn").read_text())
        subprocess.run(["dotnet", args.hover_probe.resolve(), consumer / "Consumer.rvnproj"],
                       env=dict(os.environ, NeoClrBundleRoot=str(sdk)), check=True)

    for engine in ("interpreter", "jit"):
        subprocess.run([sdk / "bin/neoclr", "run", app, "--execution", engine,
                        "--system", sdk / "lib/System.runtime.neox",
                        "--object-root", sdk / "lib/System.Runtime.dll",
                        "--module", sdk / "lib/System.Runtime.dll", "--module", library], check=True)

    for name, body, diagnostic, details in [
        ("Ambiguous", "Kind((left, right) => left + right)", "RAV0121", ["Adder<int>", "Multiplier<int>"]),
        ("Distinct", "let a: Adder<int> = (x, y) => x + y\n    let b: Multiplier<int> = a", "RAV1504", ["Adder<int>", "Multiplier<int>"]),
        ("InvalidBound", "let a: Adder<string> = (x, y) => x + y", "RAV0320", ["string", "Number"]),
    ]:
        source = f"import System.*\nimport Experiments.Arithmetic.*\nfunc Main() {{\n    {body}\n}}"
        try:
            build(compiler, sdk, work, name, source, [library], True, capture_output=True)
        except subprocess.CalledProcessError as error:
            messages = re.findall(r"error (RAV\d+): (.*)", error.stdout + error.stderr)
            if not any(code == diagnostic and all(detail in message for detail in details)
                       for code, message in messages):
                raise AssertionError(error.stdout + error.stderr) from error
            print(f"{name}: {diagnostic}")
        else:
            raise AssertionError(f"{name} unexpectedly compiled")
