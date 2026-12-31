"""Summarize the three-policy Shipping comparison from the loopback runner's files."""
import argparse
import json
import sys
from pathlib import Path
from statistics import median

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "warm"))
from summarize import label as method_name

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("parent", type=Path)
args = parser.parse_args()
control = json.loads((Path(__file__).resolve().parents[1] / "results.json").read_text())
summary = {"fingerprints": control["fingerprints"], "runs": {}}

for path in sorted(args.parent.glob("neo-warm-scalar-*/results.json")):
    name = path.parent.name.removeprefix("neo-warm-scalar-")
    if name == "proof":
        continue
    record = json.loads(path.read_text())
    for key in ("inputs", "assets"):
        assert record[key] == control["fingerprints"][key]
    assert "failure" not in record and len(record["concurrent_seconds"]) == 4
    warm = record["responses"][4:]
    marks = record["milestones"]
    row = dict(binary=record["executable"], promote=record["promote"],
               direct=record["direct_scalar"], counters=record["counters"],
               milestone_seconds={k: marks[k]["seconds"] for k in (
                   "first_application_log", "listener_announcement", "first_page", "first_quote")},
               warm_home_ms=median(warm[::2])*1000, warm_quote_ms=median(warm[1::2])*1000,
               alternating_requests=len(warm), alternating_requests_per_second=len(warm)/sum(warm),
               route_requests=len(record["route_latencies"]), route_cpu_s=record["route_cpu"],
               route_elapsed_s=record["route_elapsed"], peak_rss_bytes=record["peak_rss_bytes"],
               framework_publications_by_first_quote=0, framework_publication_elapsed_ms=0)
    sites = {}
    progress = []
    methods = []
    publications = []
    emissions = []
    for line in (path.parent / "process.log").open():
        if line.startswith("NATIVE_EMISSION_NS "):
            emissions.append(int(line.split()[1]))
        elif line.startswith("ENTRY_PUBLISHED "):
            publications.append(None)
        elif line.startswith("FRAMEWORK_PUBLICATION "):
            publications.append(int(line.split(" ", 2)[1]))
        elif line.startswith("ALLOC_SITE "):
            _, site, calls, size = line.split()
            sites.setdefault(int(site), []).append((int(calls), int(size)))
        elif line.startswith("SCALAR_PROGRESS "):
            progress.append(list(map(int, line.split()[1:])))
        elif line.startswith("WARM_METHODS "):
            methods.append(json.loads(line.split(" ", 1)[1]))
    costs = [ns for ns in publications[:marks["first_quote"]["compiled"]] if ns is not None]
    row.update(framework_publications_by_first_quote=len(costs), framework_publication_elapsed_ms=sum(costs)/1e6)
    if emissions:
        assert len(emissions) == len(publications)
        row["native_emission_at_first_quote_ms"] = sum(emissions[:marks["first_quote"]["compiled"]])/1e6
    if progress:
        def delta(snapshots):
            before, after = snapshots[-2:]
            return [b-a for a,b in zip(before, after)]
        row["batch_blocks_instructions_callbacks"] = delta(progress)
        row["batch_allocation_calls_bytes"] = {
            label: delta(sites[index]) for index, label in enumerate(
                ("other", "identity_and_abi", "scalar_guard_and_commit", "owned_resolve"))}
    if methods:
        prev, current = methods[-2:]
        row["batch_methods"] = {
            method_name(key): delta([prev.get(key, [0,0]), values])
            for key, values in current.items()
            if "HttpServer.EncodeResponse#" in method_name(key) or ("ArrayList" in method_name(key) and ".Add#" in method_name(key))}
    summary["runs"][name] = row
print(json.dumps(summary, indent=2))
