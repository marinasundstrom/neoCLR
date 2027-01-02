"""Check the reported SDK and the winning selection rule across two installs."""
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

with tempfile.TemporaryDirectory(prefix="Neo SDK selection ") as tmp:
    root = Path(tmp).resolve()
    first, second = root / "first", root / "second"
    suffix = ".exe" if os.name == "nt" else ""
    for sdk in (first, second):
        (sdk / "bin").mkdir(parents=True)
        (sdk / "bin" / ("neoclr" + suffix)).touch()
        (sdk / "sdk").mkdir()
        (sdk / "sdk/VERSION").write_text(sdk.name)
    neo = first / "bin" / ("neo" + suffix)
    shutil.copy2(sys.argv[1], neo)
    env = {**os.environ, "NEO_CLI_HOME": str(root / "config")}
    env.pop("NeoClrBundleRoot", None)

    def verify(expected, reason, *args):
        lines = subprocess.check_output([neo, *args, "sdk", "info"], env=env, text=True).splitlines()
        reported = lines[0].removeprefix("SDK root: ")
        assert Path(reported).samefile(expected), lines
        if os.name == "nt":
            assert not reported.startswith("\\\\?"), lines
        assert lines[1:] == ["Selected by: " + reason, "Raven SDK version: " + expected.name], lines

    verify(first, "next to the neo executable")
    subprocess.run([neo, "sdk", "use", second], env=env, check=True)
    verify(second, "neo sdk use")
    env["NeoClrBundleRoot"] = str(first)
    verify(first, "NeoClrBundleRoot")
    verify(second, "--sdk", "--sdk", second)
    del env["NeoClrBundleRoot"]
    shutil.rmtree(second)
    failure = subprocess.run([neo, "sdk", "info"], env=env, text=True, capture_output=True)
    assert failure.returncode and "Missing neoCLR host" in failure.stderr, failure
