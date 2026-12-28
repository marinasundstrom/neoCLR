"""Test formatter injection and typed outcome extraction against an imported contract."""
import argparse
import json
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
    for name, bindings, diagnostic in (
        ("Missing", "type Output = int", "Missing binding for Outcome::Residual"),
        ("Duplicate", "type Output = int\n    type Output = string\n    type Residual = string",
         "Multiple bindings for Outcome::Output"),
    ):
        source = f"union Invalid : Experiments.Contracts.Outcome {{\n    {bindings}\n    case Empty\n}}"
        try:
            build(compiler, sdk, work, name, source, [contract], capture_output=True)
        except subprocess.CalledProcessError as error:
            output = error.stdout + error.stderr
            if "RAV0479" not in output or diagnostic not in output:
                raise AssertionError(output) from error
        else:
            raise AssertionError(f"Expected {name} union binding to fail")
    extractor = build(compiler, sdk, work, "GenericExtraction", (fixture / "Extract.rvn").read_text(), [contract])
    manifest = json.loads((sdk / "lib/ownership.json").read_text())
    manifest["propagation"] = {"assemblyName": contract.stem, "interfaceTypeName": "Experiments.Contracts.Outcome`2"}
    manifest_path = work / "contracts.json"
    manifest_path.write_text(json.dumps(manifest))
    app = build(compiler, sdk, work, "Consumer", (fixture / "Main.rvn").read_text(), [contract, extractor], True, contracts=manifest_path)
    builtin = build(compiler, sdk, work, "CorePropagation", (fixture / "CorePropagation.rvn").read_text(), [], True)
    core = sdk / "lib/System.Runtime.dll"
    for image, modules, expected in (
        (app, [core, contract, extractor], "Formatter injection and outcome extraction passed"),
        (builtin, [core], "Result and Optional propagation passed"),
    ):
        for engine in ("interpreter", "jit"):
            command = [sdk / "bin/neoclr", "run", image, "--execution", engine,
                       "--system", sdk / "lib/System.runtime.neox", "--object-root", core]
            for module in modules:
                command.extend(["--module", module])
            output = subprocess.check_output(command, text=True)
            if output.splitlines() != [expected]:
                raise AssertionError((engine, output))
            print(f"{engine}: {output.strip()}", flush=True)
