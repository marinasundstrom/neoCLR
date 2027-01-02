"""Read-only checks for the SDK selected by neo."""
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys


def probe(*args):
    result = subprocess.run(args, capture_output=True, text=True, errors="replace", timeout=15)
    if result.returncode:
        reason = (result.stderr or result.stdout).strip().splitlines()
        raise ValueError(reason[0] if reason else f"exit code {result.returncode}")
    return result.stdout.strip()


def doctor(root):
    failures = []
    warnings = []

    def check(label, run, advice):
        try:
            detail = run()
            print(f"OK    {label}" + (f" ({detail})" if detail else ""))
        except (OSError, ValueError, subprocess.TimeoutExpired) as error:
            failures.append(label)
            print(f"FAIL  {label}: {error}. {advice}")

    def require(path):
        if not path.is_file() or not path.stat().st_size:
            raise ValueError(f"missing or empty {path.relative_to(root)}")

    def sdk_version():
        version = root / "sdk/VERSION"
        require(version)
        require(root / "sdk/sdk/Raven.Core.dll")
        require(root / "sdk/sdk/build/Raven.Language.targets")
        return version.read_text().strip()

    def catalog():
        data = json.loads((root / "lib/bundle.json").read_text(encoding="utf-8"))
        names = data.get("assemblyNames") if isinstance(data, dict) else None
        if not isinstance(names, list) or "System.Runtime" not in names:
            raise ValueError("invalid lib/bundle.json assemblyNames")
        for name in names:
            if not isinstance(name, str) or not name or "/" in name or "\\" in name:
                raise ValueError("invalid assembly name in lib/bundle.json")
            require(root / "lib" / (name + ".dll"))
        require(root / "lib/NeoCLR.ClassLibrary.props")
        require(root / "lib/System.runtime.neox")
        return f"{len(names)} assemblies"

    host = root / "bin" / ("neoclr.exe" if os.name == "nt" else "neoclr")
    compiler = root / "sdk/tools/rvnc/rvnc.dll"

    def dotnet_sdks():
        versions = [line.split()[0] for line in probe("dotnet", "--list-sdks").splitlines() if line.strip()]
        if not versions:
            raise ValueError("no .NET SDK found")
        return ", ".join(versions)

    def host_help():
        probe(host, "--help")

    def compiler_version():
        require(compiler)
        require(compiler.parent / "Raven.CodeAnalysis.dll")
        require(compiler.parent / "Raven.CodeAnalysis.NeoClr.dll")
        require(compiler.parent / "NeoCLR.Metadata.Experimental.dll")
        return probe("dotnet", compiler, "--version")

    def manifest():
        path = root / "manifest.json"
        if not path.exists() and (root / "native-build-kit.json").is_file():
            path = root / "native-build-kit.json"
        data = json.loads(path.read_text(encoding="utf-8"))
        source = path.name
        if source == "native-build-kit.json" and (
            not isinstance(data, dict) or data.get("layout") != "flat-sdk"
        ):
            raise ValueError("invalid native-build-kit.json layout")
        files = data.get("files") if isinstance(data, dict) else None
        if not isinstance(files, dict) or not files:
            raise ValueError(f"invalid {source} files")
        checked = 0
        for path in (host, compiler, compiler.parent / "Raven.CodeAnalysis.NeoClr.dll",
                     root / "lib/bundle.json"):
            name = path.relative_to(root).as_posix()
            if name in files and path.is_file():
                checked += 1
                if hashlib.sha256(path.read_bytes()).hexdigest() != files[name]:
                    warnings.append(f"{name} differs from {source}. Verify any local replacement.")

        if not checked:
            raise ValueError(f"no matching SDK entries in {source}")
        return f"{source}, {checked} checked"

    repair = "Reinstall the SDK or select another with neo sdk use <directory>."
    if sys.version_info < (3, 9):
        print("FAIL  Install Python 3.9 or later for project tooling.")
        return 1
    print("OK    Python", sys.version.split()[0])
    check("Raven SDK", sdk_version, repair)
    check("neoCLR host", host_help, repair)
    check(".NET SDKs", dotnet_sdks, "Install the .NET SDK required by your Raven SDK.")
    check("Raven compiler", compiler_version, "Check the .NET runtime and SDK installation.")
    check("Class library", catalog, repair)
    check("Release manifest", manifest, repair)
    for warning in warnings:
        print("WARN ", warning)
    suffix = "" if len(warnings) == 1 else "s"
    print(f"{len(failures)} failed, {len(warnings)} warning{suffix}")
    return int(bool(failures))


if __name__ == "__main__":
    sys.exit(doctor(Path(sys.argv[1])))
