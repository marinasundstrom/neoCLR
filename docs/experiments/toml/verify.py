"""Feed the upstream TOML 1.1 manifest through one neoCLR guest process."""
import json
import math
import re
from pathlib import Path
import subprocess
import sys


def equivalent(actual, expected):
    if isinstance(expected, list):
        return isinstance(actual, list) and len(actual) == len(expected) and all(
            equivalent(a, e) for a, e in zip(actual, expected))
    if actual.keys() != expected.keys():
        return False
    if isinstance(expected.get("type"), str):
        kind = expected["type"]
        if actual["type"] != kind:
            return False
        a, e = actual["value"], expected["value"]
        if kind == "float":
            return float(a) == float(e) or math.isnan(float(a)) and math.isnan(float(e))
        if kind.startswith("datetime") or kind == "time-local":
            def normalize(s):
                s = s.lower().replace(" ", "t").replace("z", "+00:00")
                prefix = s.index("t") + 1 if "t" in s else 0
                if len(s) == prefix + 5 or s[prefix + 5:prefix + 6] in ("+", "-"):
                    s = s[:prefix + 5] + ":00" + s[prefix + 5:]
                return re.sub(r"\.(\d+)", lambda m: ("." + m[1].rstrip("0")).rstrip("."), s)
            return normalize(a) == normalize(e)
        return a == e
    return all(equivalent(actual[k], v) for k, v in expected.items())


root = Path(sys.argv[1]).resolve() / "tests"
names = [n for n in (root / "files-toml-1.1.0").read_text().splitlines() if n.endswith(".toml")]
for name in names:
    (root / name).read_bytes()  # A missing corpus file must fail qualification.
run = subprocess.run(sys.argv[2:], input="".join(str(root / n) + "\n" for n in names),
                     stdout=subprocess.PIPE, text=True)
rows = run.stdout.split("\n")
if rows[-1] == "":
    rows.pop()
failures = []
for name, row in zip(names, rows):
    valid = name.startswith("valid/")
    if row.startswith("invalid"):
        if valid:
            failures.append((name, row))
    elif not valid or not equivalent(json.loads(row), json.loads((root / name).with_suffix(".json").read_text())):
        failures.append((name, row))
for name, observed in failures:
    print(name, observed)
print(f"{len(rows)}/{len(names)} documents returned, {len(failures)} mismatches")
if len(rows) < len(names):
    print("Next document:", names[len(rows)])
sys.exit(bool(run.returncode or failures or len(rows) != len(names)))
