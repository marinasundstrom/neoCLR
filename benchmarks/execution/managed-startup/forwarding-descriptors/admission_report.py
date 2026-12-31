"""Reconcile the two local admission policies on byte-identical inputs."""

import json
from pathlib import Path
import sys


def report(folder):
    def read(name):
        return json.loads((folder / f"{name}.json").read_text())

    control = read("control")
    demand = read("qualified")
    inputs = control.pop("inputs")
    assert demand.pop("inputs") == inputs
    for stage, observed in control["stages"].items():
        candidate = demand["stages"][stage]
        assert candidate["published"] == observed["published"]
        # The client may observe a response while server cleanup is still compiling.
        assert candidate["prepared_entries"] == observed["prepared_entries"]
    failures = {}
    for case in ("untaken-target", "unused-substitution", "transitive-body", "multiple"):
        baseline, projected = [read(f"{case}-{mode}") for mode in ("observe", "demand")]
        assert baseline["inputs"] == projected["inputs"]
        assert baseline["exit_status"] == projected["exit_status"] == 1
        assert baseline["error"] == projected["error"]
        assert not baseline["frontier"] and not projected["frontier"]
        failures[case] = dict(image=baseline["inputs"]["http.dll"], error=baseline["error"])
    return dict(inputs=inputs, control=control, demand=demand, load_errors=failures)


if __name__ == "__main__":
    print(json.dumps(report(Path(sys.argv[1])), indent=2))
