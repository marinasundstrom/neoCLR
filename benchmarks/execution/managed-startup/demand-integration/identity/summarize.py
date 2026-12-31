"""Summarize private Shipping processes. Audit rows describe the last homogeneous batch."""
import argparse
import json
from pathlib import Path
from statistics import median


def allocation_window(path, milestones):
    first, last = (milestones[key]["allocator_calls_requested_bytes"]
                   for key in ("route_start", "route_end"))
    window = {"batch_allocations": [b - a for a, b in zip(first, last)]}
    columns = ("requests", "distinct", "generic_requests", "located", "distinct_site_target",
               "allocation_calls", "requested_bytes", "serialization_thread_cpu_ns")
    audit = {}
    sites = {}
    with path.open() as log:
        for line in log:
            fields = line.split()
            if not fields:
                continue
            if fields[0] == "IDENTITY_AUDIT":
                audit[fields[1]] = dict(zip(columns, map(int, fields[2:])))
            elif fields[0] == "ALLOC_SITE":
                site, calls, size = map(int, fields[1:])
                sites.setdefault(site, []).append((calls, size))
            elif fields[0] == "HOST_ALLOC" and audit:
                window["batch_identity_audit"] = audit
                audit = {}
    window["batch_allocator_sites"] = {
        site: [b - a for a, b in zip(samples[-2], samples[-1])]
        for site, samples in sites.items()
    }
    return window


def summarize(path, reference):
    with path.open() as source:
        data = json.load(source)
    if "failure" in data or len(data["concurrent_seconds"]) != 4:
        raise ValueError(f"{path}: incomplete verification")
    if any(data[key] != reference[key] for key in ("inputs", "assets")):
        raise ValueError(f"{path}: input fingerprints changed")

    milestones = data["milestones"]
    responses = data["responses"][4:]
    row = {
        "executable": data["executable"],
        "peak_mib": data["peak_rss_bytes"] / 2**20,
        "process_cpu_s": data["cpu_s"],
        "sustained_cpu_s": data.get("sustained_process_cpu_s"),
        "sustained_requests": len(responses),
        "requests_per_s": len(responses) / sum(responses),
        "warm_home_ms": median(responses[::2]) * 1000,
        "warm_quote_ms": median(responses[1::2]) * 1000,
        "batch_requests": len(data["route_latencies"]),
        "batch_cpu_s": data["route_cpu"],
        "batch_elapsed_s": data["route_elapsed"],
        "concurrent_seconds": data["concurrent_seconds"],
        "milestones": {
            name: {key: event[key] for key in ("seconds", "compiled", "process_cpu_s") if key in event}
            for name, event in milestones.items()
        },
    }
    if data["counters"]:
        row.update(allocation_window(path.parent / "process.log", milestones))
    return row


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("parent", type=Path)
    parser.add_argument("prefix", choices=["neo-warm-id-", "neo-four-"])
    args = parser.parse_args()
    reference_file = Path(__file__).resolve().parents[1] / "results.json"
    reference = json.loads(reference_file.read_text())["fingerprints"]
    runs = {path.parent.name.removeprefix(args.prefix): summarize(path, reference)
            for path in sorted(args.parent.glob(args.prefix + "*/results.json"))}
    if not runs:
        parser.error("No completed runs found")
    shared = {key: reference[key] for key in ("inputs", "assets")}
    print(json.dumps({"fingerprints": shared, "runs": runs}, indent=2))
