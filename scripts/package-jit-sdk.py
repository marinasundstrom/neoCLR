#!/usr/bin/env python3
"""Stage a native x64 SDK using the managed inputs from a matching framework kit."""
import argparse
import json
import runpy
from pathlib import Path
import shutil
import tarfile
import tempfile

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--rid", required=True, choices=("linux-x64", "win-x64"))
parser.add_argument("--kit", required=True, type=Path, help="extracted native build kit")
parser.add_argument("--framework", type=Path, help="override the entire managed framework with one qualified build")
parser.add_argument("--bin", required=True, type=Path, help="native cargo output directory")
parser.add_argument("--console-aot", action="store_true", help="include the native console publish driver and host sources")
parser.add_argument("--output", required=True, type=Path)
args = parser.parse_args()
bundle = args.kit / "bundle"
with tempfile.TemporaryDirectory() as tmp:
    sdk = Path(tmp) / f"neoclr-{args.rid}"
    (sdk / "bin").mkdir(parents=True)
    for name in ("neoclr", "neoclr-codegen"):
        native = args.bin / (name + ".exe" if args.rid == "win-x64" else name)
        with native.open("rb") as stream:
            if args.rid == "win-x64":
                if stream.read(2) != b"MZ":
                    parser.error(f"{native} must be a Windows executable")
                stream.seek(0x3c)
                stream.seek(int.from_bytes(stream.read(4), "little"))
                if stream.read(6) != b"PE\0\0\x64\x86":
                    parser.error(f"{native} must be an AMD64 PE executable")
            else:
                header = stream.read(20)
                if header[:6] != b"\x7fELF\x02\x01" or header[18:20] != b"\x3e\x00":
                    parser.error(f"{native} must be a little-endian x86-64 ELF binary")
        shutil.copy2(native, sdk / "bin")
    shutil.copytree(args.framework or bundle / "lib", sdk / "lib")
    for item in ("third-party", "sdk/sdk"):
        shutil.copytree(bundle / item, sdk / item)
    shutil.copytree(args.kit / "samples/cli-arguments", sdk / "samples/cli-arguments")
    shutil.copytree(args.kit / "licenses", sdk / "licenses")
    shutil.copy2(args.kit / "dependency-licenses.json", sdk)
    for item in ("LICENSE", "THIRD_PARTY_NOTICES.md"):
        shutil.copy2(bundle / item, sdk)
    (sdk / "sdk/bin").mkdir(parents=True)
    if args.rid == "win-x64":
        (sdk / "sdk/bin/rvnc.cmd").write_text(
            '@echo off\ndotnet "%~dp0..\\tools\\rvnc\\rvnc.dll" %*\n', encoding="ascii")
    else:
        shutil.copy2(bundle / "sdk/bin/rvnc", sdk / "sdk/bin")
    shutil.copy2(bundle / "sdk/VERSION", sdk / "sdk")
    shutil.copytree(bundle / "sdk/tools/rvnc", sdk / "sdk/tools/rvnc",
                    ignore=shutil.ignore_patterns("rvnc", "RavenDoc", "*.pdb"))
    if args.console_aot:
        driver = runpy.run_path(str(Path(__file__).with_name("build-native-project.py")))
        files = {}
        for source in driver["support_files"]():
            name = source.relative_to(driver["ROOT"]).as_posix()
            (sdk / name).parent.mkdir(parents=True, exist_ok=True)
            shutil.copy2(source, sdk / name)
            files[name] = driver["sha"](sdk / name)
        backend = "bin/neoclr-codegen.exe" if args.rid == "win-x64" else "bin/neoclr-codegen"
        providers = ("neoclr_native_tls", "neoclr_filewatch_provider")
        for provider in providers:
            archive = provider + ".lib" if args.rid == "win-x64" else "lib" + provider + ".a"
            shutil.copy2(args.bin / archive, sdk / "lib" / archive)
            files["lib/" + archive] = driver["sha"](sdk / "lib" / archive)
        for name in (backend, "lib/bundle.json"):
            files[name] = driver["sha"](sdk / name)
        profile = "windows-console" if args.rid == "win-x64" else "linux-console"
        kit = dict(format="neoclr-native-build-kit-v1", layout="flat-sdk",
                   profiles=[driver["PROFILES"][profile]], files=files)
        (sdk / "native-build-kit.json").write_text(json.dumps(kit, indent=2) + "\n")
    with tarfile.open(args.output, "w:gz") as archive:
        archive.add(sdk, arcname=sdk.name)
