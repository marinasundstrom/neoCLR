"""Build the fallible decoder and filter in separate assemblies and run its consumer on both engines."""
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
fixture = Path(__file__).resolve().parent / "fallible-decoder"

with tempfile.TemporaryDirectory() as directory:
    work = Path(directory)
    contract = build(compiler, sdk, work, "Cursors", (fixture / "Contract.rvn").read_text(), [])
    for name, declaration, expected in [
        ("Missing", "Experiments.Cursors.Cursor {\n    type Item = int\n}", "Missing binding for Cursor::Error"),
        ("Conflict", "Experiments.Cursors.Cursor<int, int>, Experiments.Cursors.Cursor<int, string> {}", "Conflicting bindings for Cursor::Error"),
    ]:
        try:
            build(compiler, sdk, work, name, f"public struct Invalid : {declaration}", [contract], capture_output=True)
        except subprocess.CalledProcessError as error:
            diagnostic = error.stdout + error.stderr
            if "RAV0479" not in diagnostic or expected not in diagnostic:
                raise AssertionError(diagnostic) from error
        else:
            raise AssertionError(f"accepted invalid {name} binding")
    decoder = build(compiler, sdk, work, "Decoding", (fixture / "Decoder.rvn").read_text(), [contract])
    adapter = build(compiler, sdk, work, "Filtering", (fixture / "Filter.rvn").read_text(), [contract])
    app = build(compiler, sdk, work, "Consumer", (fixture / "Main.rvn").read_text(), [contract, decoder, adapter], True)
    core = sdk / "lib/System.Runtime.dll"
    for engine in ("interpreter", "jit"):
        output = subprocess.check_output([sdk / "bin/neoclr", "run", app, "--execution", engine,
                                          "--system", sdk / "lib/System.runtime.neox", "--object-root", core,
                                          "--module", core, "--module", contract,
                                          "--module", decoder, "--module", adapter], text=True)
        if output.splitlines() != ["Fallible filter verified"]:
            raise AssertionError((engine, output))
        print(f"{engine}: {output.strip()}", flush=True)
