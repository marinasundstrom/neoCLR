"""Qualify the standalone CLI against both reference layouts using an installed SDK."""
from concurrent.futures import ThreadPoolExecutor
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
    with ThreadPoolExecutor(max_workers=2) as pool:
        tests = [pool.submit(run, parcel, "test", "--interpreter") for _ in range(2)]
        for job in tests:
            output = job.result().stdout
            assert "Tests: 3, passed: 3" in output
            assert "Build output: " in output and "Native build output: " not in output
    assert len(list((parcel / "obj/neo").glob("test-projects/*/Main.rvn"))) == 1
    worker, = (parcel / "obj/neo/test-projects").glob("*/bin/neoclr/TestWorker.dll")
    stamp = worker.stat().st_mtime_ns
    env["NEO_TRACE_BUILD"] = "1"
    repeated = run(parcel, "test", "--interpreter")
    if (sdk / "sdk/tools/rvnc/neoclr-test-project-v1").is_file():
        assert worker.stat().st_mtime_ns == stamp
        assert repeated.stderr.count("before opening workspace") == 2, repeated.stderr
    del env["NEO_TRACE_BUILD"]
    assert not (parcel / "artifacts").exists()
    run(parcel, "benchmark", "--interpreter", "--category", "packing")
    report, = (parcel / "bin/benchmarks").glob("*/results.json")
    assert json.loads(report.read_text())["selectedCases"] == ["CountCartons"]
    (parcel / "raven.toml").unlink()
    (parcel / "test").rename(parcel / "checks")
    assert run(parcel, "run", "--interpreter").stdout.splitlines()[-1] == "3"
    assert (parcel / "bin/neoclr/App.dll").is_file()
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
    run(quote, "build", "--solution", "../Parcels.slnx")
    shared = solution / "artifacts/bin"
    assert (shared / "Packing/neoclr/Packing.dll").is_file()
    exe = shared / "Quote/neoclr/Quote.dll"
    assert exe.with_suffix(".deps.json").is_file() and (exe.parent / "Packing.dll").is_file()
    assert run(root, exe, "--interpreter").stdout.strip() == "24"
    assert not (quote / "artifacts").exists()
    assert run(solution, quote / "bin/neoclr/Quote.dll", "--interpreter").stdout.strip() == "24"
    if (sdk / "sdk/tools/rvnc/neoclr-test-project-v1").is_file():
        # This executable has a private project reference. Build its library
        # view for tests and keep the normal runnable application intact.
        (quote / "test").mkdir()
        (quote / "test/QuoteTests.rvn").write_text(
            'import Neo.Testing.*\nimport System.*\nimport Packing.*\n'
            '[Test]\nfunc `the current packing dependency is used`() -> Result<unit, TestFailure> => '
            'Assert.Equal(24, Carton.Capacity())\n')
        assert "Tests: 1, passed: 1" in run(quote, "test", "--interpreter").stdout
        assert run(quote, "run", "--interpreter").stdout.splitlines()[-1] == "24"
        lib.write_text(lib.read_text().replace("24", "25"))
        assert "FAIL " in run(quote, "test", "--interpreter", check=False).stdout
        lib.write_text("invalid Raven source")
        broken = run(quote, "test", "--interpreter", check=False)
        assert broken.returncode and "PASS " not in broken.stdout and "FAIL " not in broken.stdout
    lib.write_text("invalid Raven source")
    assert run(quote, "build", check=False).returncode
    print("Convention discovery, reports, exit codes and one-way sibling rebuild passed.")
