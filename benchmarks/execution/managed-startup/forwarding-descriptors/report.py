"""Reconcile local, instrumented runs while retaining ordered evidence."""

import json
from pathlib import Path
import sys


def report(folder):
    def read(case, policy):
        return json.loads((folder / f"qualified-{case}-{policy}.json").read_text())

    runs = {mode: read("suite", mode) for mode in ("observe", "resume", "cut", "rows")}
    fingerprints = runs["observe"]["inputs"]
    for row in runs.values():
        assert row.pop("inputs") == fingerprints

    def passes(run):
        return [s for s in run["frontier"] if s.startswith("LINK_COUNTS")]

    assert passes(runs["observe"]) == passes(runs["resume"])
    for stage, control in runs["observe"]["stages"].items():
        deferred = runs["resume"]["stages"][stage]
        assert control["prepared_entries"] == deferred["prepared_entries"]
        assert control["published"] == deferred["published"]

    for mode in ("cut", "rows"):
        frontier = runs[mode]["frontier"]
        assert any("signature_row" in line for line in frontier)
        assert not any(line.startswith("FRONTIER body Pick ") for line in frontier)
    for mode in ("observe", "resume"):
        assert any("FRONTIER body Pick [Int32]" == l for l in runs[mode]["frontier"])
    verified = [
        line
        for line in runs["rows"]["frontier"]
        if line.startswith("FRONTIER caller_verified")
    ]
    for closed in ("Int32", "String"):
        assert (
            f"FRONTIER caller_verified Forward {closed} instructions=10 bodyless_calls=2"
            in verified
        )
    assert (
        "closed-world selection does not support generic calls" in runs["cut"]["error"]
    )
    assert runs["rows"]["exit_status"] == 1
    assert runs["rows"]["error"].endswith("instruction 0: empty body")
    diagnostics = {}
    for case in (
        "untaken-target",
        "unused-substitution",
        "transitive-body",
        "multiple",
    ):
        by_policy = [read(case, mode) for mode in runs]
        assert len({r["error"] for r in by_policy}) == 1
        assert all(
            r["inputs"] == by_policy[0]["inputs"]
            and r["exit_status"] == 1
            and not r["frontier"]
            for r in by_policy
        )
        diagnostics[case] = dict(
            error=by_policy[0]["error"], image=by_policy[0]["inputs"]["http.dll"]
        )
    return dict(inputs=fingerprints, configurations=runs, load_failures=diagnostics)


if __name__ == "__main__":
    print(json.dumps(report(Path(sys.argv[1])), indent=2))
