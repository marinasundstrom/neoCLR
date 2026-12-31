"""Reconcile traces and negative controls before recording qualification results."""

import json
from pathlib import Path
import sys


def summarize(folder):
    def read(name):
        return json.loads((folder / (name + ".json")).read_text())

    control, trial, race = map(read, ("direct", "trial", "race"))
    assert control["inputs"] == trial["inputs"]
    # The race uses a fresh executable rebuilt after source formatting.
    assets = lambda r: {
        k: v
        for k, v in r["inputs"].items()
        if k not in ("prototype", "final-prototype")
    }
    assert assets(trial) == assets(race)
    errors = {}
    for case in ("invalid-local", "invalid-substitution"):
        direct = read(case + "-direct")
        candidate = read(case + "-trial")
        assert direct == candidate and direct["exit_code"] != 0
        assert direct["diagnostics"] and direct["diagnostics"][-1]
        errors[case] = direct
    return dict(
        control=control,
        prototype=trial,
        simultaneous_clients=race,
        load_failures=errors,
    )


if __name__ == "__main__":
    print(json.dumps(summarize(Path(sys.argv[1])), indent=2))
