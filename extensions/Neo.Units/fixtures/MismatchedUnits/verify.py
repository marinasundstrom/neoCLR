"""Check both cross-assembly errors with NeoClrBundleRoot set to a bundle containing Neo.Units."""
from pathlib import Path
import subprocess
import sys

project = Path(__file__).with_name("MismatchedUnits.rvnproj")
run = subprocess.run(
    ["dotnet", sys.argv[1], "neoclr", "--project", project, "--no-build-references"],
    stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True,
)
errors = [line.partition(": error ")[2] for line in run.stdout.splitlines() if ": error " in line]
expected = [
    "RAV0481: 'FormatQuantity' expects 'LengthUnit' for 'Length::Unit', but received 'SpeedUnit'",
    "RAV0481: 'FormatQuantity' expects 'SpeedUnit' for 'Speed::Unit', but received 'LengthUnit'",
]
if run.returncode == 0 or sorted(errors) != sorted(expected):
    sys.exit(run.stdout or "Expected two associated type errors.")
print(*errors, sep="\n")
