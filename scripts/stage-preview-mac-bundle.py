"""Refresh a verified seed bundle with a matching CLI, Raven compiler and framework."""
import argparse
import hashlib
import json
from pathlib import Path
import shutil
import subprocess
import sys


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def write_json(path, value):
    path.write_text(json.dumps(value, indent=2) + "\n")


parser = argparse.ArgumentParser(description=__doc__)
for name in ("seed", "framework", "compiler", "bin", "output"):
    parser.add_argument("--" + name, type=Path, required=True)
parser.add_argument("--base-release", required=True)
args = parser.parse_args()
bundle = args.output
bundle.mkdir(parents=True, exist_ok=False)
manifest = json.loads((args.seed / "manifest.json").read_text())
for name, expected in manifest["files"].items():
    source = args.seed / name
    if digest(source) != expected:
        raise ValueError(f"Incorrect seed file: {name}")
    if not name.startswith(("lib/", "sdk/tools/rvnc/")):
        (bundle / name).parent.mkdir(parents=True, exist_ok=True)
        shutil.copy2(source, bundle / name)

framework = json.loads((args.framework / "bundle.json").read_text())
for name, expected in framework["files"].items():
    if digest(args.framework / name) != expected:
        raise ValueError(f"Incorrect framework file: {name}")
shutil.copytree(args.framework, bundle / "lib")
shutil.copytree(args.compiler, bundle / "sdk/tools/rvnc",
                ignore=shutil.ignore_patterns("*.runtimeconfig.dev.json"))
for name in ("neo", "neoclr", "neoclr-codegen"):
    shutil.copy2(args.bin / name, bundle / "bin" / name)
subprocess.run([sys.executable, Path(__file__).with_name("stage-framework-tools.py"), bundle], check=True)
evidence = json.loads((args.framework / "build-evidence.json").read_text())
revision = subprocess.check_output(["git", "rev-parse", "HEAD"], text=True).strip()
if evidence["sourceRevision"] != revision:
    raise ValueError("Framework and runtime revisions differ")
provenance = json.loads((bundle / "provenance.json").read_text())
provenance.update(libraryBuild=evidence, declaredRuntimeRevision=revision,
                  runtimeSha256=digest(bundle / "bin/neoclr"), baseRelease=args.base_release)
write_json(bundle / "provenance.json", provenance)
manifest["modules"] = ["lib/" + name + ".dll" for name in framework["assemblyNames"]]
manifest["files"] = {p.relative_to(bundle).as_posix(): digest(p)
                     for p in sorted(bundle.rglob("*")) if p.is_file()}
write_json(bundle / "manifest.json", manifest)
