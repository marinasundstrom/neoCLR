"""Replay HTTP application edits and malformed fixtures against frozen semantic oracles."""
import argparse
import hashlib
import json
from pathlib import Path
import runpy
import sys

suite = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(suite / "framework-flow"))
policy = argparse.ArgumentParser(add_help=False)
policy.add_argument("--promote", type=int)
policy.add_argument("--reuse-identity",action="store_true")
policy.add_argument("--direct-scalar", action="store_true")
policy.add_argument("--nonleaf", action="store_true")
experiment, rest = policy.parse_known_args()
sys.argv[1:] = rest
overrides = {}
if experiment.reuse_identity:
    overrides["NEOCLR_REUSE_IDENTITY"]="1"
if experiment.promote:
    overrides["NEOCLR_WARM_PROMOTE"] = str(experiment.promote)
if experiment.direct_scalar:
    overrides["NEOCLR_DIRECT_SCALAR"] = "1"
if experiment.nonleaf:
    overrides["NEOCLR_WARM_NONLEAF"] = "1"
driver = runpy.run_path(str(suite / "framework-flow/qualify.py"))
# Original declarations provide the publication boundary even when the VM has
# synthesized concrete adapter IL for the same source member and signature.
bodyless = set()
if experiment.promote:
    import cbor2
    for library in (driver["args"].sdk / "lib").glob("*.dll"):
        image = library.read_bytes()
        if image.startswith(b"NEOX"):
            module = cbor2.loads(image[32:])
            bodyless.update((module["name"], index) for index, method in enumerate(module["functions"])
                            if not method["body"])
golden = json.loads((suite / "declaring-identity/results.json").read_text())["runs"]
cases = {r["case"]: r for r in golden if r["mode"] == "full"}
for index, (case, expected) in enumerate(cases.items()):
    outcome = driver["run"](case, "direct", bad="error" in expected, concurrent_first=case == "base", overrides=overrides)
    for field in ("report", "error", "constructors"):
        if outcome.get(field) != expected.get(field):
            raise AssertionError((case, field, expected.get(field), outcome.get(field)))
    log = driver["args"].work / f"{index:02}-{case}-direct.log"
    rows = [line for line in log.read_text().splitlines() if line.startswith("ENTRY_PUBLISHED ")]
    if hashlib.sha256("\n".join(rows).encode()).hexdigest() != expected["publications"]:
        raise AssertionError(f"{case}: native publication sequence differs")
    published = [json.loads(line.split(" ", 3)[3]) for line in log.read_text().splitlines()
                 if line.startswith("FRAMEWORK_PUBLICATION ")]
    if any((identity[0]["module"], identity[0]["index"]) in bodyless for identity in published):
        raise AssertionError(f"{case}: published synthesized IL using a bodyless declaration")
    keys = [json.dumps(identity, sort_keys=True) for identity in published]
    if len(set(keys)) != len(keys) or ("error" in expected and keys):
        raise AssertionError(f"{case}: duplicate or premature framework publication")
    if case == "base" and experiment.promote and not keys:
        raise AssertionError("The promotion trial did not compile a framework method")
    if len(set(rows)) != len(rows):
        raise AssertionError(f"{case}: repeated publication of an application method")
