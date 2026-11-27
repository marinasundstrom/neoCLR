"""Regenerate engine observations after --string-scope-audit fixture generation."""
from pathlib import Path
import json
import subprocess

root = Path(__file__).resolve().parents[3]
output = root / "target/cli-string-scope-audit-20261127"
core = root / "target/cli-method-bounds-20261121/full-core/bin/neoclr/System.Runtime.dll"
for scenario in ("SameReference", "RepeatedLiteral", "NullArrayLoad"):
    for engine in ("interpreter", "jit"):
        command = [str(root / "target/debug/neoclr"), "run", str(output / (scenario + ".dll")),
                   "--module", str(core), "--object-root", str(core), "--system",
                   str(root / "target/cli-full-core-qualification-20261126/Seed.neoil"),
                   "--execution", engine]
        if engine == "interpreter":
            command += ["--show-result"]
        else:
            command += ["--jit-compiler", str(root / "target/debug/neoclr-codegen"),
                        "--jit-host", str(root / "target/structural-value-20261114/staging-final/bundle/bin/neoclr-jit-host.dylib")]
        result = subprocess.run(command, capture_output=True, text=True, cwd=root)
        report = dict(scenario=scenario, engine=engine, exit=result.returncode,
                      stdout=result.stdout, stderr=result.stderr)
        (output / (scenario + "-" + engine + ".json")).write_text(json.dumps(report, indent=2) + "\n")
        print(json.dumps(report), flush=True)
