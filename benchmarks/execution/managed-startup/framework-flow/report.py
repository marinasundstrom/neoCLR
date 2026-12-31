"""Package raw qualification results, producer row identities and managed input hashes."""
import argparse
import hashlib
import json
from pathlib import Path

import cbor2


def package(work, sdk):
    dependency = sdk / "lib/System.Runtime.dll"
    functions = cbor2.loads(dependency.read_bytes()[32:])["functions"]
    receipt = (work / "cache/facts").read_bytes()
    assert hashlib.sha256(receipt[:-32]).digest() == receipt[-32:]
    methods = []
    for offset in range(80, len(receipt) - 32, 72):
        row = int.from_bytes(receipt[offset:offset + 4], "little")
        f = functions[row]
        methods.append({
            "row": row,
            "name": f.get("origin", {}).get("name", f["name"]),
            "kind": "forwarder" if any(receipt[offset+36:offset+68]) else "leaf",
        })
    runs = json.loads((work / "runs.json").read_text())
    for i, record in enumerate(runs):
        log = work / f"{i:02}-{record['case']}-{record['mode']}.log"
        publications = [line for line in log.read_text().splitlines() if line.startswith("ENTRY_PUBLISHED ")]
        record["publication_count"] = len(publications)
        record["publication_digest"] = hashlib.sha256("\n".join(publications).encode()).hexdigest()
    for r in runs:
        if r["case"] == "constructor":
            assert r["constructors"] == ["1384", "true"]
        if r["case"] == "base" and "report" in r:
            assert r["constructors"] == ["1383", "false"]
        if r["mode"] == "direct":
            continue
        direct = next(a for a in runs if a["case"] == r["case"] and a["mode"] == "direct")
        assert r.get("report") == direct.get("report") and r["publication_digest"] == direct["publication_digest"]
        assert r.get("error") == direct.get("error")
    changed = list(work.glob("*/http/bin/neoclr/http.dll")) + [work / "sdk/lib/System.Runtime.dll"]
    return {
        "inputs_sha256": json.loads((work / "fingerprints.json").read_text()),
        "variant_sha256": {str(p.relative_to(work)): hashlib.sha256(p.read_bytes()).hexdigest() for p in sorted(changed)},
        "receipt_bytes": len(receipt),
        "rows": methods,
        "cost_columns": ["elapsed_ns", "process_cpu_ns", "requested_allocations", "requested_bytes"],
        "runs": runs,
    }


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--work", type=Path, required=True)
    p.add_argument("--sdk", type=Path, required=True)
    p.add_argument("--output", type=Path, required=True)
    args = p.parse_args()
    args.output.write_text(json.dumps(package(args.work, args.sdk), indent=2) + "\n")
