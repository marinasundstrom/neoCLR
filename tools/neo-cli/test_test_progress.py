"""Verify progress ordering independently of clocks, for a packaged Neo.Testing."""
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import xml.etree.ElementTree as ET

sdk = Path(sys.argv[1]).resolve()
env = dict(os.environ, NeoClrBundleRoot=str(sdk), NEO_TEST_PROGRESS="1", NEO_TEST_COLOR="0")
host = sdk / "bin" / ("neoclr.exe" if os.name == "nt" else "neoclr")
with tempfile.TemporaryDirectory() as directory:
    root = Path(directory)
    project = root / "Progress.rvnproj"
    project.write_text((sdk / "samples/frameworks/testing/Example.rvnproj").read_text())
    for method in ("Run", "RunAsync"):
        async_main = method == "RunAsync"
        main = "async func Main(args: string[]) -> Task<int>" if async_main else "func Main(args: string[]) -> int"
        (root / "Main.rvn").write_text(f"""
import System.*
import Neo.Testing.*
import System.Concurrency.Tasks.*
{main} {{
    let suite = TestSuite()
    suite.Add("first", "first", () => Assert.Equal(1, 1))
    suite.Skip("second", "second", "fixture skip")
    suite.Add("third", "third", () => {{
        Console.WriteLine("inside third")
        return Assert.Equal(1, 2)
    }})
    return {"await " if async_main else ""}TestRunner.{method}(suite, args)
}}
""")
        subprocess.run(["dotnet", sdk / "sdk/tools/rvnc/rvnc.dll", "neoclr", "--project", project],
                       env=env, check=True)
        for engine in ("jit", "interpreter"):
            report = root / "results.xml"
            result = subprocess.run([host, "run", root / "bin/neoclr/Progress.dll", "--execution", engine,
                                     "--", "--junit", report], env=env, capture_output=True, text=True)
            assert result.returncode == 1, result
            lines = result.stdout.splitlines()
            assert lines[:5] == ["RUN  first", "PASS first", "SKIP second: fixture skip", "RUN  third", "inside third"], lines
            assert len(lines) == 8 and lines[5].startswith("FAIL third:"), lines
            assert lines[6] == "Tests: 3, passed: 1, failed: 1, skipped: 1" and lines[7].startswith("Finished in:"), lines
            xml = ET.parse(report).getroot()
            assert [xml.get(k) for k in ("tests", "failures", "skipped")] == ["3", "1", "1"]
print("Verified synchronous and asynchronous progress, summary and JUnit on both engines.")
