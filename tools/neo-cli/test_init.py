"""Exercise project creation with no SDK selected and with existing user files."""
import os
from pathlib import Path
import subprocess
import sys
import tempfile

cli = Path(sys.argv[1]).resolve()
with tempfile.TemporaryDirectory(prefix="Neo init ") as temp:
    root = Path(temp)
    env = {**os.environ, "NeoClrBundleRoot": str(root / "absent SDK")}

    def init(folder, *args, answers="", success=True):
        folder.mkdir(exist_ok=True)
        result = subprocess.run([cli, "init", *args], cwd=folder, env=env, input=answers,
                                capture_output=True, text=True, timeout=10)
        assert (result.returncode == 0) == success, result

    app = root / "Parcel"
    init(app)
    assert 'name = "Parcel"' in (app / "raven.toml").read_text()
    assert 'version = "0.1.0"' in (app / "raven.toml").read_text()
    assert (app / "src/Main.rvn").exists() and not (app / "test").exists()
    init(app, "--tests", success=False)
    assert not (app / "test").exists()

    init(root / "reserved", "--name", "CON.txt", success=False)
    assert not list((root / "reserved").iterdir())

    named = root / "scripted"
    init(named, "--name", "Trip", "--version", "1.2.3", "--tests")
    assert 'version = "1.2.3"' in (named / "raven.toml").read_text()
    prompted = root / "prompted"
    init(prompted, "--interactive", answers="Trip\n1.2.3\nmaybe\nyes\n")
    for path in ("src/Main.rvn", "raven.toml", "src/Greeting.rvn", "test/GreetingTests.rvn"):
        assert (named / path).read_bytes() == (prompted / path).read_bytes()
    init(root / "no-tests", "--interactive", answers="\n\n\n")
    assert not (root / "no-tests/test").exists()
    init(root / "cancelled", "--interactive", success=False)
    assert not list((root / "cancelled").iterdir())

    conflict = root / "unrelated"
    (conflict / "test").mkdir(parents=True)
    (conflict / "test/GreetingTests.rvn").write_text("existing")
    init(conflict, "--tests", success=False)
    assert list(conflict.iterdir()) == [conflict / "test"]
    assert (conflict / "test/GreetingTests.rvn").read_text() == "existing"
