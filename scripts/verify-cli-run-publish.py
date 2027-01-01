#!/usr/bin/env python3
"""Qualify an installed neoCLR CLI with the Echo sample and a matching native build kit."""
import argparse
import hashlib
import os
from pathlib import Path
import shutil
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[1]
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--cli", type=Path, required=True)
parser.add_argument("--kit", type=Path, help="override installed native kit discovery")
parser.add_argument("--rvnc", default="rvnc")
parser.add_argument("-r", choices=("osx-arm64", "linux-x64", "win-x64"), required=True)
args = parser.parse_args()
cli = args.cli.resolve()
env = {key: value for key, value in os.environ.items() if not key.startswith("NEOCLR_")}
env["NeoClrBundleRoot"] = str(cli.parent.parent)
if args.kit:
    env["NEOCLR_NATIVE_BUILD_KIT"] = str(args.kit.resolve())
guest = ["two words", "", "café", "--interpreter", "--", "--gc"]
expected = "".join(value + "\n" for value in guest)


def check_output(command):
    result = subprocess.run(command, env=env, capture_output=True, text=True, encoding="utf-8", timeout=180)
    if (result.returncode, result.stdout, result.stderr) != (0, expected, ""):
        raise RuntimeError((command, result.returncode, result.stdout, result.stderr))


with tempfile.TemporaryDirectory(prefix="neoclr cli ") as tmp:
    project = Path(tmp) / "source"
    shutil.copytree((cli.parent.parent / "samples/cli-arguments" if args.r != "osx-arm64" else ROOT / "samples/cli-arguments"), project, ignore=shutil.ignore_patterns("bin", "obj"))
    subprocess.run([args.rvnc, "neoclr", "--project", project / "Echo.rvnproj", "--no-build-references"],
                   env=env, check=True, timeout=180)
    assembly = Path(tmp) / "Echo.dll"
    shutil.copy2(project / "bin/neoclr/Echo.dll", assembly)
    shutil.rmtree(project)
    for policy in ([], ["--interpreter"]):
        check_output([cli, "run", *policy, assembly, "--", *guest])

    publish = [cli, "publish", "-r", args.r, assembly]
    subprocess.run(publish, env=env, check=True, timeout=1200)
    native = Path(tmp) / "publish" / args.r / ("Echo.exe" if args.r == "win-x64" else "Echo")
    assembly.rename(assembly.with_suffix(".original"))
    check_output([native, *guest])
    digest = hashlib.sha256(native.read_bytes()).digest()
    assembly.write_bytes(b"invalid assembly")
    failed = subprocess.run(publish, env=env, capture_output=True, timeout=180)
    if failed.returncode == 0 or hashlib.sha256(native.read_bytes()).digest() != digest:
        raise RuntimeError("Failed republish did not preserve the previous executable")
    print("Both run modes and the AOT executable preserved all arguments. Failed republish preserved the binary.")
