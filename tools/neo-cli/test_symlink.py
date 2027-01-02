"""Exercise Unix PATH symlinks for both SDK discovery and sibling host dispatch."""
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile


def script(path, body):
    path.write_text("#!/bin/sh\n" + body + "\n")
    path.chmod(0o755)


with tempfile.TemporaryDirectory(prefix="Neo symlinks ") as directory:
    root = Path(directory).resolve()
    sdk = root / "installed sdk"
    tools = sdk / "bin"
    launchers = root / "launchers"
    tools.mkdir(parents=True)
    launchers.mkdir()
    shutil.copy2(sys.argv[1], tools / "neo")
    (launchers / "neo").symlink_to("active")
    (launchers / "active").symlink_to("../installed sdk/bin/neo")
    script(tools / "neoclr", 'echo "installed host: $*"')
    script(launchers / "neoclr", "exit 97")
    script(launchers / "dotnet", 'printf "%s\\n" "$NeoClrBundleRoot" "$@"')
    (root / "raven.toml").touch()
    env = dict(os.environ, PATH=str(launchers), NEO_CLI_HOME=str(root / "config"))
    env.pop("NeoClrBundleRoot", None)

    def invoke(*args):
        return subprocess.check_output(["neo", *args], env=env, cwd=root, text=True).splitlines()

    forwarded = invoke("run", "--", "first argument")
    assert forwarded[:2] == [str(sdk), str(sdk / "sdk/tools/rvnc/rvnc.dll")], forwarded
    assert forwarded[-5:] == [str(tools / "neoclr"), "--execution", "jit", "--", "first argument"], forwarded
    assert invoke("Trip.dll") == ["installed host: Trip.dll"]
