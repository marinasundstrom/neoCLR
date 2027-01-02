"""Verify offline installation, dispatch and failure recovery without an SDK."""
import hashlib
import os
from pathlib import Path
import platform
import shutil
import subprocess
import sys
import tempfile

exe = Path(sys.argv[1]).resolve()
identity = subprocess.check_output([exe, "--version"], text=True).strip()
version = identity.split()[1]
rid = {"Darwin": "osx-arm64", "Linux": "linux-x64", "Windows": "win-x64"}[platform.system()]
with tempfile.TemporaryDirectory(prefix="Neo update ") as directory:
    root = Path(directory)
    home = root / "user home"
    env = {**os.environ, "NEO_CLI_HOME": str(home)}
    asset = root / ("neo-cli-" + rid + exe.suffix)
    shutil.copyfile(exe, asset)
    checksum = hashlib.sha256(asset.read_bytes()).hexdigest()
    sums = root / "SHA256SUMS"
    sums.write_text(f"{checksum}  {asset.name}\n")
    args = ["self", "update", "--version", version, "--from-dir", str(root)]
    subprocess.run([exe, *args], env=env, check=True)
    shim = home / "bin" / ("neo.cmd" if os.name == "nt" else "neo")
    assert subprocess.check_output([shim, "--version"], env=env, text=True).strip() == identity
    sums.write_text(f"{'0' * 64}  {asset.name}\n")
    rejected = subprocess.run([shim, *args], env=env, capture_output=True, text=True)
    assert rejected.returncode and "SHA-256" in rejected.stderr, rejected
    assert subprocess.check_output([shim, "--version"], env=env, text=True).strip() == identity
