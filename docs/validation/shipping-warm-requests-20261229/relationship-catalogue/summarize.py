"""Check frozen inputs, complete outputs, diagnostics and relationship traces across launches."""
import json
from pathlib import Path
import sys
from compare_exports import compare


def load(folder):
    return json.loads((folder / "run.json").read_text())


def summarize(root):
    labels = ["eager-1", "pair-1", "compact-1", "compact-2", "pair-2", "eager-2", "compact-eagerjit"]
    runs = {label: load(root / ("run-" + label)) for label in labels}
    baseline = runs["eager-1"]
    previous = Path(__file__).resolve().parents[1] / "assignability-demand/results.json"
    frozen = json.loads(previous.read_text())
    assert baseline["selected"] == frozen["run"]["selected_sha256"]
    assert baseline["inputs"] == frozen["run"]["inputs"]
    reference = baseline["milestones"]
    data = {}
    for label, run in runs.items():
        assert run["inputs"] == baseline["inputs"] and run["executable"] == baseline["executable"]
        assert run["descriptors"] == 3434 and run["warnings"] == baseline["warnings"]
        control = baseline if run["policy"] == "eager" else runs["pair-1"]
        assert run["selected"] == control["selected"] and run["tokens"] == control["tokens"]
        for milestone, m in run["milestones"].items():
            assert m["verified"] == reference[milestone]["verified"]
            assert [q[:3] for q in m["queries"]] == [q[:3] for q in reference[milestone]["queries"]]
        q = run["milestones"]["quote"]["queries"]
        assert len(q) == 32 and all(answer == 1 for _, _, answer, _ in q)
        seen = set()
        repeats = []
        for source,target,_,duration in q:
            if (source,target) in seen:
                repeats.append(duration)
            seen.add((source,target))
        assert len(seen) == 18 and len(repeats) == 14
        data[label] = dict(phase_cpu_ms=run["prep_cpu_ns"]/1e6,
                           remap_cpu_ms=sum(row[0] for row in run["REMAP_CPU"])/1e6,
                           first_query_ms=q[0][3]/1e6, repeated_14_queries_ms=sum(repeats)/1e6,
                           all_32_queries_ms=sum(row[3] for row in q)/1e6,
                           root_publication_cpu_ms=sum(row[0] for row in run["PAIR_ROOT_CPU"])/1e6,
                           catalogue_bytes=run["OWNED"], clone_malloc_delta=run["CLONE_MALLOC_DELTA"],
                           handles_malloc_delta=run["HANDLE_MALLOC_DELTA"], peak_rss_bytes=run["peak_rss_bytes"],
                           milestones={s:{k:m[k] for k in ("elapsed_s","cpu_s","resident_bytes")}
                                       for s,m in run["milestones"].items()})
    audit = load(root / "run-audit-final")
    assert audit["inputs"] == baseline["inputs"] and audit["executable"] == baseline["executable"]
    assert audit["selected"] == runs["compact-1"]["selected"] and audit["tokens"] == runs["compact-1"]["tokens"]
    assert audit["warnings"] == baseline["warnings"] and audit["ALL_PAIRS"][0][0] == 3434**2
    assert audit["milestones"]["page"]["verified"] == reference["page"]["verified"]
    s,t = reference["quote"]["queries"][-1][:2]
    assert [t,s,0] in [row[:3] for row in audit["challenge"]]
    return dict(binary=baseline["executable"], inputs=baseline["inputs"], warnings=baseline["warnings"],
                selected_matrix=baseline["selected"], selected_on_demand=runs["compact-1"]["selected"],
                matrix_tokens=baseline["tokens"], projected_tokens=runs["compact-1"]["tokens"],
                export_comparison=compare(root/"run-eager-1",root/"run-compact-1"), body_hashes={s:m["verified"] for s,m in reference.items() if s!="listener"},
                audited_pairs_and_positives=audit["ALL_PAIRS"][0],reversed_query=audit["challenge"],runs=data)


if __name__ == "__main__":
    print(json.dumps(summarize(Path(sys.argv[1])), indent=2))
