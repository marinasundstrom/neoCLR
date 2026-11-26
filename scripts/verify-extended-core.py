#!/usr/bin/env python3
"""Build and qualify the full source core through extended CLI metadata."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import subprocess
import xml.etree.ElementTree as ET

ROOT = Path(__file__).resolve().parent.parent


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("compiler", "runtime", "jit-compiler", "jit-host", "output"):
        parser.add_argument("--" + name, type=Path, required=True)
    args = parser.parse_args()
    output = args.output.resolve()
    output.mkdir(parents=True, exist_ok=False)
    compiler, runtime = args.compiler.resolve(), args.runtime.resolve()
    jit_compiler, jit_host = args.jit_compiler.resolve(), args.jit_host.resolve()
    core_source = ROOT / "runtime/System.Runtime/src/System.Runtime"
    sample = ROOT / "samples/metadata-forwarding/full-core/Consumer.rvn"
    environment = dict(os.environ)
    # Use the explicit projects, not an inherited bootstrap/reference selection.
    for key in list(environment):
        if key.startswith("RavenNeoClr"):
            del environment[key]
    evidence = {
        "sourceRevision": subprocess.check_output(
            ["git", "rev-parse", "HEAD"], cwd=ROOT, text=True).strip(),
        "inputs": {str(p): digest(p) for p in
                   (compiler, runtime, jit_compiler, jit_host, sample,
                    compiler.parent / "NeoCLR.Metadata.Experimental.dll")},
        "commands": [],
    }

    def run(command, name, expected=0):
        result = subprocess.run(list(map(str, command)), cwd=ROOT, env=environment,
                                capture_output=True, text=True, timeout=600)
        (output / (name + ".stdout.txt")).write_text(result.stdout)
        (output / (name + ".stderr.txt")).write_text(result.stderr)
        evidence["commands"].append({
            "name": name, "command": result.args, "exitCode": result.returncode,
            "expectedExitCode": expected,
        })
        (output / "evidence.json").write_text(json.dumps(evidence, indent=2) + "\n")
        if result.returncode != expected:
            raise RuntimeError(f"{name} returned {result.returncode}, expected {expected}\n"
                               + result.stdout + result.stderr)

    core_dir = output / "core"
    core_dir.mkdir()
    project = ET.parse(core_source / "System.Runtime.rvnproj")
    properties = project.getroot().find("PropertyGroup")
    ET.SubElement(properties, "RavenNeoClrOutputFormat").text = "ExtendedCli"
    properties.find("RavenNeoClrRuntimeContracts").text = str(core_source / "ownership.json")
    for item in project.findall(".//Compile"):
        item.set("Include", str(core_source / item.get("Include")))
    core_project = core_dir / "System.Runtime.rvnproj"
    ET.indent(project)
    project.write(core_project, encoding="unicode")
    sources = sorted(core_source.glob("System/**/*.rvn")) + sorted(core_source.glob("neoCLR/**/*.rvn"))
    evidence["sourceFiles"] = {str(p.relative_to(ROOT)): digest(p) for p in sources}
    run(["dotnet", compiler, "neoclr", "--project", core_project], "core-build")
    core = core_dir / "bin/neoclr/System.Runtime.dll"

    consumer = output / "Consumer.rvnproj"
    graph = ET.Element("Project", Sdk="Microsoft.NET.Sdk")
    properties = ET.SubElement(graph, "PropertyGroup")
    for name, value in {
        "TargetFramework": "net10.0", "OutputType": "Exe",
        "AssemblyName": "RavenFullCoreConsumer", "EnableDefaultCompileItems": "false",
        "RavenTargetPlatform": "NeoCLR", "RavenMetadataFormat": "NeoCLR",
        "RavenNeoClrOutputFormat": "ExtendedCli",
        "RavenNeoClrNativeCoreReference": str(core),
        "RavenNeoClrRuntimeContracts": str(core_source / "ownership.json"),
    }.items():
        ET.SubElement(properties, name).text = value
    ET.SubElement(ET.SubElement(graph, "ItemGroup"), "Compile", Include=str(sample))
    tree = ET.ElementTree(graph)
    ET.indent(tree)
    tree.write(consumer, encoding="unicode")
    run(["dotnet", compiler, "neoclr", "--project", consumer], "consumer-build")
    app = output / "bin/neoclr/RavenFullCoreConsumer.dll"
    seed = output / "Seed.neoil"
    seed.write_text(".module System\n.references ()\n")
    load = ["--module", core, "--system", seed, "--object-root", core]
    run([runtime, "verify", app, *load], "verify")
    run([runtime, "run", app, "--execution", "interpreter", *load, "--show-result"],
        "interpreter", expected=42)
    run([runtime, "run", app, "--execution", "jit", "--jit-compiler", jit_compiler,
         "--jit-host", jit_host, *load], "native", expected=42)
    evidence["artifacts"] = {str(p.relative_to(output)): digest(p) for p in (core, app, seed)}
    evidence["qualified"] = "full-core load and verification; array and imported Math.Max consumer in both engines"
    (output / "evidence.json").write_text(json.dumps(evidence, indent=2) + "\n")
    print("PASS full extended core: build, consumer import, verification, interpreter and native execution")


if __name__ == "__main__":
    main()
