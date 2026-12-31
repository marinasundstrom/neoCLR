"""Check the two execution policies and produce the compact qualification report."""

import json
from pathlib import Path
import sys


def compare(folder):
    def read(name):
        return json.loads((folder / (name + ".json")).read_text())

    control, candidate = read("desc-control"), read("desc-candidate")
    assert control["inputs"] == candidate["inputs"]
    assert control["response"] == candidate["response"] == "Hello, Ada!"
    cases = {}
    for case in (
        "invalid-local",
        "invalid-substitution",
        "invalid-definition",
        "invalid-both",
    ):
        baseline, experiment = read("ctrl-" + case), read("desc-" + case)
        assert baseline == experiment and baseline["exit_code"] == 1
        cases[case] = baseline

    def summary(run):
        stages = run["milestones"]
        passes = stages["entry_body_published"]["specialization_passes"]
        milestones = {}
        for name, row in stages.items():
            assert row["specialization_passes"] == passes
            milestones[name] = {
                k: v for k, v in row.items() if k != "specialization_passes"
            }
        return dict(passes=passes, milestones=milestones)

    base, trial = summary(control), summary(candidate)
    assert len(base["passes"]) == len(trial["passes"]) > 0
    for direct, descriptors in zip(base["passes"], trial["passes"]):
        for metric in ("resolutions", "visited", "generic"):
            assert direct[metric] == descriptors[metric]
        assert direct["descriptors"] == 0 and descriptors["descriptors"] == 2
        assert descriptors["full"] + 2 == direct["full"]

    for key in base["milestones"]:
        before, after = base["milestones"][key], trial["milestones"][key]
        assert before["selected"] == after["selected"]
        assert before["events"] == after["events"]
        assert after["identity_materializations"] == (
            ["[String]"] if key in ("first_response", "second_response") else []
        )
    return dict(
        inputs=control["inputs"],
        response=control["response"],
        control=base,
        descriptors=trial,
        invalid_inputs=cases,
    )


if __name__ == "__main__":
    print(json.dumps(compare(Path(sys.argv[1])), indent=2))
