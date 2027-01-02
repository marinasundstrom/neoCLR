"""Exercise the build witness against a private copy of a framework-enabled SDK."""
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile


def verify(sdk, root):
    neo = sdk / "bin" / ("neo.exe" if os.name == "nt" else "neo")
    env = dict(os.environ, NeoClrBundleRoot=str(sdk), NEO_TRACE_BUILD="1")

    def invoke(*args, expected_success=True):
        result = subprocess.run([neo, *args], cwd=root, env=env, capture_output=True, text=True, timeout=180)
        assert (result.returncode == 0) == expected_success, result
        if not expected_success:
            assert not any(line.startswith(("PASS ", "FAIL ")) for line in result.stdout.splitlines()), result
        return result

    def test(expected_hits):
        result = invoke("test")
        assert result.stderr.count("before opening workspace") == expected_hits, result
        return result.stdout

    invoke("init", "--tests", "--name", "Greeting")
    test(0)
    test(2)
    source = root / "test/GreetingTests.rvn"
    original = source.read_bytes()
    stamp = source.stat().st_mtime_ns
    source.write_text("invalid Raven source")
    os.utime(source, ns=(stamp, stamp))
    invoke("test", expected_success=False)
    source.write_bytes(original)
    assert "Tests: 1, passed: 1" in invoke("test").stdout

    extra = root / "test/Added.rvn"
    extra.write_text('import Neo.Testing.*\nimport System.*\n[Test]\n'
                     'func Added() -> Result<unit, TestFailure> => Assert.True(true, "ok")\n')
    assert "Tests: 2, passed: 2" in test(1)
    extra.unlink()
    assert "Tests: 1, passed: 1" in test(1)

    worker, = (root / "obj/neo/test-projects").glob("*/bin/neoclr/TestWorker.dll")
    worker.write_bytes(b"damaged worker")
    test(1)
    test(2)
    plugin = sdk / "sdk/frameworks/Neo.Testing.SourceGenerator.dll"
    certificate = plugin.with_name(plugin.name + ".compilation-only.sha256")
    original = certificate.read_bytes()
    certificate.write_text("no matching certificate")
    test(1)
    certificate.write_bytes(original)
    # Both the projection and worker must notice a changed compiler tool set.
    shutil.copy2(plugin, sdk / "sdk/tools/rvnc/FeedbackProbe.dll")
    test(0)
    test(2)

    manifest = root / "raven.toml"
    original = manifest.read_text()
    manifest.write_text(original.replace('name = "Greeting"', 'name = "Renamed"'))
    renamed = invoke("test")
    assert "Renamed.dll" in renamed.stdout and "Tests: 1, passed: 1" in renamed.stdout
    manifest.write_text("[project")
    invoke("test", expected_success=False)


with tempfile.TemporaryDirectory() as directory:
    work = Path(directory)
    sdk = work / "sdk"
    shutil.copytree(Path(sys.argv[1]).resolve(), sdk)
    (work / "app").mkdir()
    verify(sdk, work / "app")
print("Verified test source membership, failed builds, damaged outputs, generator qualification and compiler changes.")
