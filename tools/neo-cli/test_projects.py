"""Qualify the standalone CLI against both reference layouts using an installed SDK."""
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

repo = Path(__file__).resolve().parents[2]
neo = Path(sys.argv[1]).resolve()
sdk = Path(sys.argv[2]).resolve()
with tempfile.TemporaryDirectory(prefix="Neo projects ") as tmp:
    root = Path(tmp)
    env = {**os.environ, "NEO_CLI_HOME": str(root / "config")}
    env.pop("NeoClrBundleRoot", None)

    def run(cwd, *args, check=True):
        result = subprocess.run([neo, *args], cwd=cwd, env=env, text=True, capture_output=True, timeout=300)
        if check and result.returncode:
            raise RuntimeError(result.stdout + result.stderr)
        return result

    run(root, "sdk", "use", sdk)
    ignore = shutil.ignore_patterns("bin", "obj", "artifacts")
    parcel = root / "parcel-count"
    shutil.copytree(repo / "samples/cli/parcel-count", parcel, ignore=ignore)
    assert run(parcel, "run", "--interpreter").stdout.splitlines()[-1] == "3"
    assert "Tests: 3, passed: 3" in run(parcel, "test", "--interpreter").stdout
    (parcel / "raven.toml").unlink()
    (parcel / "test").rename(parcel / "checks")
    assert run(parcel, "run", "--interpreter").stdout.splitlines()[-1] == "3"
    assert "Tests: 3, passed: 3" in run(parcel, "test", "--test-dir", "checks", "--interpreter").stdout
    run(parcel, "benchmark", "--interpreter", "--artifacts-dir", "out", "--category", "packing")
    report, = (parcel / "out").glob("*/results.json")
    data = json.loads(report.read_text())
    assert data["passed"] and data["selectedCases"] == ["CountCartons"]
    checks = parcel / "checks/CartonTests.rvn"
    checks.write_text(checks.read_text().replace("Assert.Equal(3,", "Assert.Equal(99,"))
    assert run(parcel, "test", "--test-dir", "checks", "--interpreter", check=False).returncode

    solution = root / "parcel-solution"
    shutil.copytree(repo / "samples/cli/parcel-solution", solution, ignore=ignore)
    quote = solution / "Quote"
    assert run(quote, "run", "--interpreter").stdout.splitlines()[-1] == "12"
    deps = json.loads((quote / "bin/neoclr/Quote.deps.json").read_text())
    assert any(dep["identity"][0] == "Packing" for dep in deps["dependencies"])
    assert (quote / "bin/neoclr/Packing.dll").is_file()
    lib = solution / "Packing/src/Packing.rvn"
    lib.write_text(lib.read_text().replace("=> 12", "=> 24"))
    run(solution, "build", "--solution", "Parcels.slnx")
    assert run(solution, quote / "bin/neoclr/Quote.dll", "--interpreter").stdout.strip() == "24"
    lib.write_text("invalid Raven source")
    assert run(quote, "build", check=False).returncode
    print("Convention discovery, reports, exit codes and one-way sibling rebuild passed.")
