"""Compile a generic parsing library and call both overloads from a separate app."""
import argparse
from pathlib import Path
import subprocess
import tempfile

from native_build import build

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--compiler", required=True, type=Path)
parser.add_argument("--sdk", required=True, type=Path)
args = parser.parse_args()
compiler, sdk = args.compiler.resolve(), args.sdk.resolve()
fixture = Path(__file__).resolve().parent / "parsable"
core = sdk / "lib/System.Runtime.dll"
with tempfile.TemporaryDirectory() as directory:
    work = Path(directory)
    reader = build(compiler, sdk, work, "Reader", (fixture / "Reader.rvn").read_text(), [])
    app = build(compiler, sdk, work, "UseReader", (fixture / "UseReader.rvn").read_text(), [reader], True)
    for engine in ("interpreter", "jit"):
        output = subprocess.check_output(
            [sdk / "bin/neoclr", "run", app, "--execution", engine,
             "--system", sdk / "lib/System.runtime.neox", "--object-root", core,
             "--module", core, "--module", reader], text=True)
        if output.splitlines() != ["12.50"]:
            raise AssertionError((engine, output))
        print(f"{engine}: {output.strip()}", flush=True)
