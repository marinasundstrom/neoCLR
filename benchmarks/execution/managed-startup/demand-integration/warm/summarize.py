"""Summarize private Shipping runs, audit publication keys, and rank warm methods."""
import argparse
import json
from pathlib import Path
import re
from statistics import median

import cbor2
from stacks import summarize as stack_counts


def label(name):
    """Render the canonical encoded names in the frozen Raven output."""
    def decode(match):
        return bytes.fromhex(match[1]).decode("utf-8")
    name = re.sub(r"NeoMetadata_[0-9A-F]{64}\.", "", name)
    name = re.sub(r"(?:T_|F_|M_|N_)([0-9A-F]+)(?=[._#]|$)", decode, name)
    name = re.sub(r"(?<=>)([0-9A-F]+)(?=[_#.]|$)", decode, name)
    return re.sub(r"_([0-9A-F]{2,})(?=[_#.]|$)", lambda m: "." + decode(m), name)


def summarize(args):
    control = json.loads((Path(__file__).resolve().parents[1] / "results.json").read_text())
    sources = {}
    for dll in args.inputs.glob("*.dll"):
        data = cbor2.loads(dll.read_bytes()[32:])
        sources[data["name"]] = data["functions"]
        if dll.name == "ShippingQuotes.dll":
            application = data["name"]
    output = {"reference": "ed625f6e6", "runs": {}, "warm_methods": {}, "stacks": {}}
    output["rejected_trials"] = {}
    for path in sorted(args.runs.glob("neo-warm-*/results.json")):
        name = path.parent.name.removeprefix("neo-warm-")
        data = json.loads(path.read_text())
        if "failure" in data:
            lines = (path.parent / "process.log").read_text().splitlines()
            terminal = next((i for i,l in enumerate(lines) if l.startswith("neoclr-codegen:")), len(lines))
            output["rejected_trials"][name] = dict(binary=data["executable"], verified=len(data["responses"]),
                                                    failure=data["failure"], diagnostic=lines[terminal:terminal+4])
            continue
        if "route_latencies" not in data:
            continue
        for key in ("inputs", "assets"):
            assert data[key] == control["fingerprints"][key]
        measures = data["milestones"]
        if any(tag in name for tag in ("-first", "-hot", "-native", "first-", "hot-")):
            for snapshot in measures.values():
                if "source_host_methods" in snapshot:
                    snapshot["source_only_at_snapshot"] = snapshot.pop("source_host_methods")
        requests = data["responses"][4:]
        row = dict(binary=data["executable"], cpu_s=data["cpu_s"], rss_mib=data["peak_rss_bytes"]/2**20,
                   milestones={k: v for k, v in measures.items() if k != "managed_entry_witness"},
                   warm_home_ms=median(requests[::2])*1000, warm_quote_ms=median(requests[1::2])*1000,
                   sequential_rps=len(requests)/sum(requests), route_cpu_s=data.get("route_cpu"),
                   route_elapsed_s=data["route_elapsed"], route_requests=len(data["route_latencies"]),
                   concurrent_requests=len(data["concurrent_seconds"]))
        output["runs"][name] = row
        snapshots, keys, events = [], set(), []
        for line in (path.parent / "process.log").open():
            if line.startswith("WARM_METHODS "):
                snapshots.append(json.loads(line[13:]))
            if line.startswith("ENTRY_PUBLISHED "):
                events.append(0)
            if line.startswith("FRAMEWORK_PUBLICATION "):
                fields = line.rstrip().split(" ", 3)
                # The earlier narrow-leaf pilot logged display names and elapsed ns.
                if not fields[3].startswith("["):
                    continue
                ns, _, identity = fields[1:]
                assert identity not in keys
                keys.add(identity)
                owner = json.loads(identity)[0]
                source = sources[owner["module"]][owner["index"]]
                if not source["body"]:
                    raise ValueError(f"{name}: published an argument-dependent or bodyless declaration")
                events.append(int(ns))
        if keys:
            row["publication_ms"] = {
                k: sum(events[:measures[k]["compiled"]])/1e6
                for k in ("listener_announcement", "first_page", "first_quote", "sustained", "route_end")
            }
            row["framework_publications"] = len(keys)
        if name.startswith("methods-"):
            before, after = snapshots[-2:]
            rows = []
            app_ns = 0
            for method, (calls, ns) in after.items():
                previous_calls, previous_ns = before.get(method, (0, 0))
                calls -= previous_calls
                ns -= previous_ns
                if ns or calls:
                    rows.append(dict(method=label(method), invocations=calls, cpu_ms=ns/1e6))
                    if method.startswith(application):
                        app_ns += ns
            output["warm_methods"][name] = dict(
                top_cpu=sorted(rows, key=lambda x:-x["cpu_ms"])[:15],
                top_calls=sorted(rows, key=lambda x:-x["invocations"])[:10],
                invocations=sum(r["invocations"] for r in rows),
                attributed_cpu_ms=sum(r["cpu_ms"] for r in rows), application_cpu_ms=app_ns/1e6)
        if name.startswith("stacks-"):
            output["stacks"][name] = stack_counts(path.parent/"stacks.txt")
    output["focused"] = {}
    for mode in ("default", "first", "hot"):
        fixture = args.runs / ("neo-warm-fixture-" + mode)
        if (fixture / "runs.json").exists():
            checks = json.loads((fixture / "runs.json").read_text())
            output["focused"][mode] = {r["case"]: r.get("error", r.get("report")) for r in checks}
    return output


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--inputs", required=True, type=Path)
    parser.add_argument("--runs", required=True, type=Path)
    print(json.dumps(summarize(parser.parse_args()), indent=2))
