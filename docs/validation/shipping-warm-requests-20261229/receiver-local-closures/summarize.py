"""Verify direct and receiver-local comparisons against frozen Shipping evidence."""
import json
from pathlib import Path
import sys


def summarize(root):
    d = Path(__file__).resolve().parents[1]
    reference = json.loads((d / "relationship-catalogue/results.json").read_text())
    labels = ["row-direct1", "row-reuse1", "row-reuse2", "row-direct2", "row-detail", "row-audit"]
    samples = {}
    statements = {}
    expected_queries = {}
    executable = None
    for name in labels:
        folder = root / name
        run = json.loads((folder / "run.json").read_text())
        assert (run["inputs"],run["selected"],run["tokens"],run["warnings"]) == (
            reference["inputs"],reference["selected_on_demand"],reference["projected_tokens"],reference["warnings"])
        assert run["deferred"] and run["engine"] == "lazy" and run["OWNED"] == [[71576]]
        if executable is None:
            executable = run["executable"]
        assert run["executable"] == executable
        phases = {}
        closures = {}
        edges = None
        temp = None
        for line in (folder / "profile.log").read_text().splitlines():
            fields = line.split()
            if fields[:1] == ["PHASE"]:
                values = phases.setdefault(fields[1],[0]*5)
                for i, value in enumerate(fields[2:]):
                    values[i] += int(value)
            if fields[:1] == ["CLOSURE_WORK"]:
                calls, hits = map(int, fields[2:])
                closures[fields[1]] = dict(requests=calls, existing_lookup_hits=hits,
                                           uncached_traversals=calls-hits)
            if fields[:1] == ["TEMP"]:
                temp = dict(zip(("builder_peak","builder_exit","max_row_increase",
                                 "max_owned_views","prepared_rows"),map(int,fields[1:])))
            if fields[:1] == ["EDGES"]:
                edges = list(map(int,fields[1:]))
        assert edges == [56,4846,5214,2539,7577] and temp is not None
        assert set(closures) == {"ordinary","composition","variant"}
        scope = {}
        for stage, m in run["milestones"].items():
            if stage != "listener":
                assert m["verified"] == reference["body_hashes"][stage]
            queries = [q[:3] for q in m["queries"]]
            assert queries == expected_queries.setdefault(stage,queries)
            seen = set()
            repeated = 0
            for source, target, _, cpu in m["queries"]:
                if (source,target) in seen:
                    repeated += cpu
                seen.add((source,target))
            scope[stage] = dict(elapsed_s=m["elapsed_s"],cpu_s=m["cpu_s"],calls=len(queries),
                                distinct=len(seen),first_query_cpu_ns=m["queries"][0][3],
                                repeated_query_cpu_ns=repeated)
        if name == "row-audit":
            assert run["ALL_PAIRS"] == [reference["audited_pairs_and_positives"]]
            assert [q[:3] for q in run["challenge"]] == [q[:3] for q in reference["reversed_query"]]
        samples[name] = dict(phases={k:dict(zip(("cpu_ns","allocations","requested_bytes",
                                   "tested_pairs","matched_pairs"),v)) for k,v in phases.items()},
                               closures=closures, temporary_requested_bytes=temp, edges=edges,
                               preparation_cpu_ns=run["prep_cpu_ns"]+sum(v for v, in run["REMAP_CPU"]),
                               peak_rss_bytes=run["peak_rss_bytes"],milestones=scope)
        if name not in ("row-audit","row-detail"):
            stable = dict(closures=closures, pairs_and_allocation={k:v[1:] for k,v in phases.items()},
                          prepared_rows=temp["prepared_rows"],peak_owned=temp["max_owned_views"])
            assert stable == statements.setdefault(name[:-1],stable)
    direct = samples["row-detail"]
    reuse = samples["row-audit"]
    assert direct["temporary_requested_bytes"]["prepared_rows"] == 0
    assert reuse["temporary_requested_bytes"]["prepared_rows"] > 0
    assert direct["closures"]["variant"]["requests"] > reuse["closures"]["variant"]["requests"]
    assert direct["phases"]["variant"]["requested_bytes"] > reuse["phases"]["variant"]["requested_bytes"]
    assert direct["phases"]["composition"]["tested_pairs"] == reuse["phases"]["composition"]["tested_pairs"]
    return dict(binary=executable,inputs=reference["inputs"],selected=reference["selected_on_demand"],
                tokens=reference["projected_tokens"],responses=reference["body_hashes"],
                warnings=reference["warnings"],retained_bytes=71576,
                audit=reference["audited_pairs_and_positives"],
                reversed_query=[q[:3] for q in reference["reversed_query"]],runs=samples)


if __name__ == "__main__":
    print(json.dumps(summarize(Path(sys.argv[1])),indent=2))
