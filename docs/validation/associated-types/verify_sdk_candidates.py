"""Test formatter injection and typed outcome extraction against an imported contract."""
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
fixture = Path(__file__).resolve().parent / "sdk-candidates"

with tempfile.TemporaryDirectory() as directory:
    work = Path(directory)
    contract = build(compiler, sdk, work, "CandidateContracts", (fixture / "Contract.rvn").read_text(), [])
    extractor = build(compiler, sdk, work, "GenericExtraction", (fixture / "Extract.rvn").read_text(), [contract])
    app = build(compiler, sdk, work, "Consumer", (fixture / "Main.rvn").read_text(), [contract, extractor], True)
    core = sdk / "lib/System.Runtime.dll"
    for engine in ("interpreter", "jit"):
        output = subprocess.check_output([sdk / "bin/neoclr", "run", app, "--execution", engine,
                                         "--system", sdk / "lib/System.runtime.neox", "--object-root", core,
                                         "--module", core, "--module", contract, "--module", extractor], text=True)
        if output.splitlines() != ["Formatter injection and outcome extraction passed"]:
            raise AssertionError((engine, output))
        print(f"{engine}: {output.strip()}", flush=True)
