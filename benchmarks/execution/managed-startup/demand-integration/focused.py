"""Replay HTTP application edits and malformed fixtures against frozen semantic oracles."""
import hashlib
import json
from pathlib import Path
import runpy
import sys

suite = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(suite / "framework-flow"))
driver = runpy.run_path(str(suite / "framework-flow/qualify.py"))
golden = json.loads((suite / "declaring-identity/results.json").read_text())["runs"]
cases = {r["case"]: r for r in golden if r["mode"] == "full"}
for index, (case, expected) in enumerate(cases.items()):
    outcome = driver["run"](case, "direct", bad="error" in expected, concurrent_first=case == "base")
    for field in ("report", "error", "constructors"):
        if outcome.get(field) != expected.get(field):
            raise AssertionError((case, field, expected.get(field), outcome.get(field)))
    log = driver["args"].work / f"{index:02}-{case}-direct.log"
    rows = [line for line in log.read_text().splitlines() if line.startswith("ENTRY_PUBLISHED ")]
    if hashlib.sha256("\n".join(rows).encode()).hexdigest() != expected["publications"]:
        raise AssertionError(f"{case}: native publication sequence differs")
    if len(set(rows)) != len(rows):
        raise AssertionError(f"{case}: repeated publication of an application method")
