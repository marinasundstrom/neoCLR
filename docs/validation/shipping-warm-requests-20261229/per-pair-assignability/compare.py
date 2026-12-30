"""Check the two traces and summarize the matched clocks. Pass eager and per-pair timed directories followed by their challenge directories."""
from collections import Counter
import json
from pathlib import Path
import sys


def warnings(folder):
    return [s for s in (folder / "profile.log").read_text().splitlines() if s.startswith("warning:")]


def compare(eager, pair, eager_challenge, pair_challenge):
    runs = [json.loads((folder / "run.json").read_text()) for folder in (eager, pair)]
    a, b = runs
    assert a["policy"] == "eager" and b["policy"] == "pair"
    assert a["executable"] == b["executable"] and a["inputs"] == b["inputs"]
    assert a["descriptors"] == b["descriptors"] == 3434
    assert warnings(eager) == warnings(pair)
    # A generated continuation can change later native token positions. Check the
    # one-to-one relationship of observed handles in source and target positions.
    correspondence = {}
    for milestone in ("listener", "page", "quote"):
        am, bm = [r["milestones"][milestone] for r in runs]
        assert am["verified"] == bm["verified"]
        assert len(am["queries"]) == len(bm["queries"])
        for (s, t, answer, _), (x, y, other, _) in zip(am["queries"], bm["queries"]):
            assert answer == other == 1
            for old, new in ((s, x), (t, y)):
                assert correspondence.setdefault(old, new) == new
    assert len(set(correspondence.values())) == len(correspondence)
    reference = Path(__file__).resolve().parents[1] / "assignability-demand/results.json"
    previous = json.loads(reference.read_text())
    assert previous["run"]["inputs"] == a["inputs"]
    assert all(k == v for k, v in correspondence.items())
    for r in runs:
        begin = 0
        for stage in ("listener", "page", "quote"):
            queries = r["milestones"][stage]["queries"]
            seen = Counter((s, t, bool(answer)) for s, t, answer, _ in queries[begin:])
            expected = {(p["source"], p["target"], p["answer"]): p[stage]
                        for p in previous["pairs"] if p[stage]}
            assert seen == expected
            begin = len(queries)
    for r, folder in zip(runs, (eager_challenge, pair_challenge)):
        audit = json.loads((folder / "run.json").read_text())
        assert audit["executable"] == r["executable"] and audit["inputs"] == r["inputs"]
        assert audit["policy"] == r["policy"]
        assert audit["milestones"]["page"]["verified"] == r["milestones"]["page"]["verified"]
        assert warnings(folder) == warnings(eager)
        for stage in ("listener", "page"):
            assert [q[:3] for q in audit["milestones"][stage]["queries"]] == [
                q[:3] for q in r["milestones"][stage]["queries"]]
        r["challenge"] = audit["challenge"]
        r["repeat"] = {name: {k: m[k] for k in ("elapsed_s", "cpu_s", "resident_bytes")}
                       for name, m in audit["milestones"].items()}
        r["repeat"]["preparation_cpu_s"] = audit["prep_cpu_ns"] / 1e9
        r["repeat"]["root_publication_cpu_ms"] = audit["root_publication_cpu_ns"] / 1e6
        queries = r["milestones"]["quote"]["queries"]
        assert len(queries) == 32 and len({(s,t) for s,t,_,_ in queries}) == 18
        s, t = queries[-1][:2]
        assert s != t and [t, s, 0] in [row[:3] for row in r["challenge"]]

    def summarize(r):
        data = dict(preparation_cpu_s=r["prep_cpu_ns"] / 1e9,
                    root_publication_cpu_ms=r["root_publication_cpu_ns"] / 1e6)
        for milestone, m in r["milestones"].items():
            data[milestone] = {k:v for k,v in m.items() if k not in ("log_bytes", "queries")}
            q = m["queries"]
            data[milestone].update(query_count=len(q), cumulative_query_cpu_ms=sum(row[3] for row in q)/1e6)
        data["first_query_cpu_ms"] = r["milestones"]["quote"]["queries"][0][3]/1e6
        data["first_negative_cpu_ms"] = next(row[3] for row in r["challenge"] if not row[2])/1e6
        data["repeat_through_page"] = r["repeat"]
        return data

    return dict(binary=a["executable"], descriptors=a["descriptors"], inputs=a["inputs"],
                warnings=warnings(eager), identical_observed_handles=all(k==v for k,v in correspondence.items()),
                eager=summarize(a), pair=summarize(b),
                traces={r["policy"]:dict(through_quote=r["milestones"]["quote"]["queries"],
                                          negative_challenge=r["challenge"]) for r in runs})


if __name__ == "__main__":
    print(json.dumps(compare(*map(Path, sys.argv[1:])), indent=2))
