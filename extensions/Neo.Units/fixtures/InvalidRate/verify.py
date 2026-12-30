"""Check the unsupported rate operands with NeoClrBundleRoot set to a bundle containing Neo.Units."""
from pathlib import Path
import subprocess
import sys

project = Path(__file__).with_name("InvalidRate.rvnproj")
run = subprocess.run(
    ["dotnet", sys.argv[1], "neoclr", "--project", project, "--no-build-references"],
    stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True,
)
errors = [line.partition(": error ")[2] for line in run.stdout.splitlines() if ": error " in line]
expected = [
    "RAV0024: '*' is not supported for 'Rate<Money, Mass>' and 'Duration'.",
    "RAV0024: '/' is not supported for 'Duration' and 'Duration'.",
    "RAV0024: '/' is not supported for 'Money' and 'Temperature'.",
    "RAV0024: '/' is not supported for 'Money' and 'LengthUnit'.",
]
if run.returncode == 0 or sorted(errors) != sorted(expected):
    sys.exit(run.stdout or "Expected the unsupported rate operations to fail.")
print(*errors, sep="\n")
