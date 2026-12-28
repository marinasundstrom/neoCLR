"""Cross-assembly test of the experimental erased range signatures."""
import argparse
import json
import os
import runpy
import re
from pathlib import Path
import subprocess
import sys
import tempfile

here = Path(__file__).resolve().parent
sys.path.insert(0, str(here.parents[2] / "validation/associated-types"))
from native_build import build

parser = argparse.ArgumentParser(description=__doc__)
for key in ["compiler", "sdk", "bin", "probe"]:
    parser.add_argument("--" + key, type=lambda s: Path(s).resolve(), required=True)
args = parser.parse_args()
os.environ["RAVEN_EXPERIMENT_RANGE_SIGNATURES"] = "1"
with tempfile.TemporaryDirectory() as tmp:
    work = Path(tmp)
    def compile(name, file, refs, executable=False):
        return build(args.compiler, args.sdk, work, name, (here / file).read_text(), refs, executable)
    marker = compile("RangeMetadata", "Attribute.rvn", [])
    library = compile("RangeContracts", "Contracts.rvn", [marker])
    assembly_listing = work / "contracts.neoil"
    subprocess.run([args.bin / "neoclr", "disassemble", library, assembly_listing], check=True)
    listing = assembly_listing.read_text()
    metadata, _ = json.JSONDecoder().raw_decode(listing[listing.index("{"):])
    progress = next(t for t in metadata["types"] if t.get("origin", {}).get("name") == "Demo.Progress.Progress")
    fields = {f["name"]: f["ty"] for f in progress["fields"]}
    for name in ("NamedLevel", "InlineLevel"):
        if fields.get(f"<{name}>k__BackingField") != "Int32":
            raise AssertionError(f"Expected Int32 backing storage for {name}")
    for name in ("NamedField", "InlineField", "PlainField"):
        if fields.get(name) != "Int32":
            raise AssertionError(f"Expected Int32 storage for {name}")
    app = compile("RangeConsumer", "Consumer.rvn", [marker, library], True)
    subprocess.run(["dotnet", args.probe, work / "RangeConsumer/RangeConsumer.rvnproj", "--signature-ranges"],
                   check=True, env=dict(os.environ, NeoClrBundleRoot=str(args.sdk)))
    rejected = {
        "BadNamedProperty": "func Set(p: Progress) { p.NamedLevel = 101 }",
        "BadGetter": "public class BadGetter { val Level: int is 0..=100 => 101 }",
        "BadInitializer": "public class BadInitializer { var Level: int is 0..=100 { get; set; } = 101 }",
        "BadNamedField": "func SetField(p: Progress) { p.NamedField = 101 }",
        "BadInlineField": "func ResetField(p: Progress) { p.InlineField = -1 }",
        "BadCompoundField": "func RaiseField(p: Progress) { p.NamedField += 1 }",
        "BadFieldInitializer": "public class BadFieldInitializer { field Level: int is 0..=100 = 101 }",
        "BadCompound": "func Raise(p: Progress) { p.NamedLevel += 1 }",
        "BadInlineProperty": "func Reset(p: Progress) { p.InlineLevel = -1 }",
        "BadNamed": "func BadNamed() -> Percentage => Progress.Named(101)",
        "BadInline": "func BadInline() -> int => Progress.Inline(101)",
        "BadTail": "public class BadTail { static func Invalid() -> int is 0..=100 { 101 } }",
        "BadExplicit": "public class BadExplicit { static func Invalid() -> int is 0..=100 { return 101 } }",
        "BadReturn": "public class BadReturn { static func Invalid() -> int is 0..=100 => 101 }",
    }
    sources = {f"{name}.rvn": "import Demo.Progress.*\n" + body for name, body in rejected.items()}
    sources["BadReference.rvn"] = "import Demo.Progress.*\nfunc Replace(ref n: int) { n = 101 }\nfunc Escape(p: Progress) { Replace(ref p.NamedField) }"
    sources["ImplicitExtraction.rvn"] = "import Demo.Progress.*\nfunc Extract(p: Progress) -> int => p.NamedField"
    sources["ImplicitReturnExtraction.rvn"] = "import Demo.Progress.*\nfunc ExtractResult() -> int => Progress.Named(42)"
    try:
        build(args.compiler, args.sdk, work, "Rejected", sources, [marker, library], capture_output=True)
    except subprocess.CalledProcessError as error:
        diagnostics = re.findall(r"/(\w+)\.rvn\(\d+,\d+\): error (\w+):", error.stdout + error.stderr)
        expected = {(name, "RAVX102") for name in rejected if name not in ("BadCompound", "BadCompoundField")}
        expected.update({("BadCompound", "RAV0024"), ("BadCompoundField", "RAV0024"),
                         ("BadReference", "RAVX103"), ("ImplicitExtraction", "RAV1503"),
                         ("ImplicitReturnExtraction", "RAV1503")})
        if set(diagnostics) != expected:
            raise AssertionError(error.stdout + error.stderr) from error
    else:
        raise AssertionError("Invalid input or result unexpectedly compiled")
    print(f"Verified {len(expected)} rejected calls, writes, initializers and results")

    core = args.sdk / "lib/System.Runtime.dll"
    scripts = here.parents[3] / "scripts"
    resolve = runpy.run_path(str(scripts / "build-native-project.py"))["resolve_project_retention"]
    roots = runpy.run_path(str(scripts / "run-native-sample.py"))["reflection_roots"]
    policy = resolve(args.bin / "neoclr", library,
                     [{"name": "Demo.Progress.Progress", "retain": ["invokeMethods", "properties"]}],
                     lambda cmd: subprocess.run(cmd, check=True), [], roots)
    retention = json.loads(policy.read_text())
    owner, = retention["types"]
    owner.update(fields=True, fieldGetters=True, fieldSetters=True)
    policy.write_text(json.dumps(retention))
    for engine in ("interpreter", "jit"):
        command = [args.bin / "neoclr", "run", app, "--execution", engine, "--system",
                   args.sdk / "lib/System.runtime.neox", "--object-root", core, "--module", core,
                   "--module", marker, "--module", library]
        if engine == "jit":
            command += ["--reflection-roots", policy,
                        "--jit-host", args.sdk / "bin/neoclr-jit-host.dylib",
                        "--jit-compiler", args.bin / "neoclr-codegen"]
        subprocess.run(command, check=True)
        print(engine, "passed", flush=True)
