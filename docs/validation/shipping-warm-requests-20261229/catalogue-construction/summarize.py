"""Verify construction evidence; invoke with the directory containing the five fresh runs."""
import json
import sys
from collections import Counter
from pathlib import Path


def summarize(root):
    previous = Path(__file__).resolve().parents[1] / "relationship-catalogue/results.json"
    frozen = json.loads(previous.read_text())
    reference = None
    samples = {}
    diagnostics = {}
    for label in ("direct1", "measured1", "direct2", "measured2", "audit"):
        path = root / label
        run = json.loads((path / "run.json").read_text())
        lines = (path / "profile.log").read_bytes()
        assert run["inputs"] == frozen["inputs"] and run["engine"] == "lazy"
        assert run["selected"] == frozen["selected_on_demand"]
        assert run["tokens"] == frozen["projected_tokens"] and run["warnings"] == frozen["warnings"]
        assert run["OWNED"] == [[71576]]
        if label.startswith("direct"):
            assert run["executable"] == frozen["binary"]
        elif "measured1" in samples:
            assert run["executable"] == samples["measured1"]["executable"]
        stages = run["milestones"]
        sample = dict(executable=run["executable"], milestones={}, peak_rss_bytes=run["peak_rss_bytes"],
                      preparation_cpu_ns=run["prep_cpu_ns"] + sum(n for n, in run["REMAP_CPU"]),
                      helper_publication_cpu_ns=sum(n for n, in run["PAIR_ROOT_CPU"]))
        for stage, m in stages.items():
            if stage != "listener":
                assert m["verified"] == frozen["body_hashes"][stage]
            queries = m["queries"]
            identities = [r[:3] for r in queries]
            if reference is not None:
                assert identities == [r[:3] for r in reference[stage]["queries"]]
            result = sample["milestones"][stage] = dict(cpu_s=m["cpu_s"], elapsed_s=m["elapsed_s"],
                                                        calls=len(queries), distinct=len(set(map(tuple, identities))))
            seen = set()
            repeated_cpu = 0
            for s, t, _, ns in queries:
                if (s, t) in seen:
                    repeated_cpu += ns
                seen.add((s,t))
            result.update(first_query_cpu_ns=queries[0][3], repeated_query_cpu_ns=repeated_cpu)
            if not label.startswith("direct"):
                uses = [row.split()[1:] for row in lines[:m["log_bytes"]].splitlines()
                        if row.startswith(b"EDGE_USE ")]
                assert len(uses) == len(queries)
                assert all(int(answer) == 1 for _, _, answer, _ in uses)
                kinds = Counter(k.decode() for _, _, _, k in uses)
                unique = Counter(k.decode() for _, _, k in {(s,t,k) for s,t,_,k in uses})
                result.update(answer_kinds=dict(kinds),distinct_by_kind=dict(unique))
        if reference is None:
            reference = stages
        if not label.startswith("direct"):
            phase = {}
            for row in lines.decode().splitlines():
                key, _, rest = row.partition(" ")
                if key == "PHASE":
                    name, *counts = rest.split()
                    values = phase.setdefault(name, [0]*5)
                    for i, value in enumerate(counts):
                        values[i] += int(value)
                if key in ("EDGES","RULES","LEAVES","CLOSURES"):
                    diagnostics.setdefault(label,[]).append(row)
            sample["phases"] = {name:dict(zip(("cpu_ns","allocations","requested_bytes",
                                               "evaluated_pairs","matching_pairs"), values))
                                 for name,values in phase.items()}
        if label == "audit":
            assert run["ALL_PAIRS"] == [frozen["audited_pairs_and_positives"]]
            assert [r[:3] for r in run["challenge"]] == [r[:3] for r in frozen["reversed_query"]]
        samples[label] = sample
    assert diagnostics["measured1"] == diagnostics["measured2"]
    for phase, first in samples["measured1"]["phases"].items():
        second = samples["measured2"]["phases"][phase]
        assert all(first[k] == second[k] for k in first if k != "cpu_ns")
    return dict(control_reference="../relationship-catalogue/results.json", inputs=frozen["inputs"],
                selected=frozen["selected_on_demand"],tokens=frozen["projected_tokens"],
                responses=frozen["body_hashes"], warnings=frozen["warnings"],
                audited_pairs_and_positives=frozen["audited_pairs_and_positives"],
                reversed_query=[r[:3] for r in frozen["reversed_query"]], retained_bytes=71576,
                diagnostics=diagnostics, runs=samples)


if __name__ == "__main__":
    print(json.dumps(summarize(Path(sys.argv[1])),indent=2))
