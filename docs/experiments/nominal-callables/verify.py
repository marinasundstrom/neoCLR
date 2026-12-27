"""Verify the nominal callable experiment with a matching compiler and rebuilt SDK."""
import argparse
import hashlib
import json
import shutil
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile
from xml.etree import ElementTree as XML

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
    # The fixture declares its numeric types alongside Number without adding test APIs to the SDK.
    source_project = here / "core/System.Runtime.rvnproj"
    project = XML.parse(source_project)
    for item in project.iter("Compile"):
        item.set("Include", str(source_project.parent / item.attrib["Include"]))
    contracts = project.find(".//RavenNeoClrRuntimeContracts")
    contracts.text = str((source_project.parent / contracts.text).resolve())
    fixture = work / "core/System.Runtime.rvnproj"
    fixture.parent.mkdir()
    project.write(fixture)
    subprocess.run(["dotnet", compiler, "neoclr", "--project", fixture],
                   env=dict(os.environ, NeoClrBundleRoot=str(sdk)), check=True)
    source_sdk = sdk
    sdk = work / "sdk"
    (sdk / "lib").mkdir(parents=True)
    (sdk / "bin").symlink_to(source_sdk / "bin", target_is_directory=True)
    for artifact in (source_sdk / "lib").iterdir():
        if artifact.name not in {"System.Runtime.dll", "bundle.json"}:
            (sdk / "lib" / artifact.name).symlink_to(artifact, target_is_directory=artifact.is_dir())
    core = sdk / "lib/System.Runtime.dll"
    shutil.copyfile(fixture.parent / "bin/neoclr/System.Runtime.dll", core)
    manifest = json.loads((source_sdk / "lib/bundle.json").read_text())
    manifest["files"][core.name] = hashlib.sha256(core.read_bytes()).hexdigest()
    (sdk / "lib/bundle.json").write_text(json.dumps(manifest))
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

    # Compare every diagnostic with its source line, including the accepted
    # conversions in the same file. An unrelated failure must fail the fixture.
    positions = (here / "Positions.rvn").read_text()
    expected = {"func ReturnShape": "RAV1503", "func WrongArity": "RAV1503",
                "func ChangeIdentity": "RAV1503", "let rejectedArgument": "RAV1503",
                "let rejectedConstraint": "RAV0320"}
    expected_lines = sorted((i, code) for i, line in enumerate(positions.splitlines(), 1)
                            for prefix, code in expected.items() if line.strip().startswith(prefix))
    try:
        build(compiler, sdk, work, "Positions", positions, [library], True, capture_output=True)
    except subprocess.CalledProcessError as error:
        actual = re.findall(r"Positions\.rvn\((\d+),\d+\): error (\w+):", error.stdout + error.stderr)
        if sorted((int(i), code) for i, code in actual) != expected_lines:
            raise AssertionError(error.stdout + error.stderr) from error
    else:
        raise AssertionError("Invalid callable conversions compiled")

    for name, bound in [("SignatureBound", "(int, int) -> int"), ("NominalBound", "Adder<int>")]:
        source = ("import System.*\nimport Experiments.Arithmetic.*\n"
                  f"func KeepBound<F>(value: F) -> F where F: {bound} => value\nfunc Main() {{}}")
        try:
            build(compiler, sdk, work, name, source, [library], True, capture_output=True)
        except subprocess.CalledProcessError as error:
            if "error NEOMETA001:" not in error.stdout + error.stderr or "KeepBound" not in error.stdout + error.stderr:
                raise AssertionError(error.stdout + error.stderr) from error
        else:
            raise AssertionError(f"Unsupported constraint {bound} compiled")
    print("Callable parameter, return and constraint diagnostics passed")
