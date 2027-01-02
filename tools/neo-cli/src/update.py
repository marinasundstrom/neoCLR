"""Install an independent CLI release and atomically switch the per-user launcher."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import shutil
import subprocess
import sys
import tempfile
from urllib.request import urlopen


REPO = "marinasundstrom/neoCLR"
PREFIX = "neo-cli-v"


def version(text):
    if not re.fullmatch(r"(?:0|[1-9][0-9]*)(?:\.(?:0|[1-9][0-9]*)){2}", text):
        raise ValueError(f"Expected a stable version such as 0.1.0, got {text!r}")
    return tuple(map(int, text.split(".")))


def metadata(target):
    url = f"https://api.github.com/repos/{REPO}/releases"
    if target:
        with urlopen(f"{url}/tags/{PREFIX}{target}", timeout=30) as reply:
            release = json.load(reply)
        if release["tag_name"] == PREFIX + target and not release["draft"] and not release["prerelease"]:
            return release
    else:
        page = 1
        candidates = []
        while True:
            with urlopen(f"{url}?per_page=100&page={page}", timeout=30) as reply:
                batch = json.load(reply)
            for item in batch:
                if not item["draft"] and not item["prerelease"] and re.fullmatch(
                        PREFIX + r"[0-9]+\.[0-9]+\.[0-9]+", item["tag_name"]):
                    candidates.append(item)
            if len(batch) < 100:
                break
            page += 1
        if candidates:
            return max(candidates, key=lambda x: version(x["tag_name"][len(PREFIX):]))
    raise ValueError("No matching standalone Neo CLI release has been published")


def main():
    current = sys.argv[1]
    parser = argparse.ArgumentParser(prog="neo self")
    commands = parser.add_subparsers(dest="action", required=True)
    update = commands.add_parser("update")
    update.add_argument("--version", help="select an exact stable release")
    update.add_argument("--from-dir", type=Path, help="install from a trusted local release with SHA256SUMS")
    opts = parser.parse_args(sys.argv[2:])
    if opts.version:
        version(opts.version)
    windows = os.name == "nt"
    rid = {("Darwin", "arm64"): "osx-arm64", ("Linux", "x86_64"): "linux-x64",
           ("Windows", "amd64"): "win-x64"}.get((platform.system(), platform.machine().lower()))
    if not rid:
        raise ValueError("No standalone CLI artifact for this platform")
    asset = "neo-cli-" + rid + (".exe" if windows else "")
    if opts.from_dir:
        if not opts.version:
            parser.error("--from-dir requires --version")
        selected = opts.version
        entries = [line.split() for line in (opts.from_dir / "SHA256SUMS").read_text().splitlines()]
        expected, = [parts[0] for parts in entries if len(parts) == 2 and parts[1] == asset]
    else:
        release = metadata(opts.version)
        selected = release["tag_name"][len(PREFIX):]
        item, = [a for a in release["assets"] if a["name"] == asset]
        expected = (item.get("digest") or "").removeprefix("sha256:")
    if not re.fullmatch("[0-9a-f]{64}", expected):
        raise ValueError(f"Missing SHA-256 digest for {asset}")
    if not opts.version and version(selected) < version(current):
        print(f"Installed neo {current} is newer than the latest release {selected}")
        return
    home = Path(os.environ.get("NEO_CLI_HOME", Path.home() / ".neo")).expanduser().resolve()
    bindir = home / "bin"
    bindir.mkdir(parents=True, exist_ok=True)
    # The content hash keeps versions immutable even during concurrent updates.
    name = "neo-" + selected + "-" + expected + (".exe" if windows else "")
    binary = home / "versions" / name
    binary.parent.mkdir(exist_ok=True)
    launcher = bindir / ("neo.cmd" if windows else "neo")
    with tempfile.TemporaryDirectory(dir=home) as tmp:
        staging = Path(tmp) / asset
        if not binary.is_file() or hashlib.sha256(binary.read_bytes()).hexdigest() != expected:
            source = (opts.from_dir / asset).open("rb") if opts.from_dir else urlopen(item["browser_download_url"], timeout=60)
            with source, staging.open("wb") as target:
                shutil.copyfileobj(source, target)
            if hashlib.sha256(staging.read_bytes()).hexdigest() != expected:
                raise ValueError("CLI download failed its SHA-256 check")
            staging.chmod(0o755)
            identity = subprocess.check_output([staging, "--version"], text=True, timeout=15).strip()
            if identity != "neo " + selected:
                raise ValueError(f"Unexpected CLI identity: {identity}")
            os.replace(staging, binary)
        shim = Path(tmp) / "launcher"
        shim.write_text(('@echo off\n"%~dp0..\\versions\\' + name + '" %*\n') if windows else
                        ('#!/bin/sh\nexec "$(dirname "$0")/../versions/' + name + '" "$@"\n'))
        shim.chmod(0o755)
        os.replace(shim, launcher)
    print(f"Installed neo {selected} at {launcher}")
    if not shutil.which("neo") or Path(shutil.which("neo")).resolve() != launcher:
        print(f"Put {bindir} first on PATH to use this installation.")


if __name__ == "__main__":
    try:
        main()
    except (OSError, ValueError, subprocess.SubprocessError) as error:
        sys.exit(str(error))
