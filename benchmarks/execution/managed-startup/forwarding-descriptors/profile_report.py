"""Reconcile one timing run and one allocation run of the same diagnostic build."""
import argparse
import json
from runtime_profile import phase_totals
from pathlib import Path


def load(folder, mode):
    name = f"phase-{mode}"
    run = json.loads((folder / f"{name}.json").read_text())
    lines = (folder / f"{name}.log").read_text().splitlines()
    calls = []
    evidence = []
    boundaries = []
    peak = 0
    for line in lines:
        words = line.split()
        if not words:
            continue
        if words[0] == "WORKER":
            i, lower, imports, codegen, finalize, size = map(int, words[1:])
            calls.append(dict(slot=i, worker_cpu_ns=lower + imports + codegen + finalize,
                lowering_ns=lower, imports_ns=imports, codegen_ns=codegen,
                finalization_ns=finalize, native_bytes=size))
        elif words[0] in ("INPUT", "MATRIX", "LINK_COUNTS", "ENTRIES"):
            evidence.append(line)
        elif words[0] == "HIGHWATER":
            peak = int(words[2])
        elif words[0] == "STAGE":
            boundaries.append(dict(name=words[1], elapsed_ns=int(words[2]),
                process_cpu_ns=int(words[3]), rust_allocations=int(words[4]),
                rust_requested_bytes=int(words[5]), peak_rss_bytes=peak))
    assert len({c["slot"] for c in calls}) == len(calls)
    assert len(calls) == run["stages"]["forty_warm_requests"]["compiled"]
    assert sum(c["native_bytes"] for c in calls) > 0
    run["slowest_publications"] = sorted(calls, key=lambda row: -row["worker_cpu_ns"])[:12]
    run["pre_entry"] = phase_totals([
        (b["name"], [b[k] for k in ("elapsed_ns", "process_cpu_ns", "rust_allocations", "rust_requested_bytes")])
        for b in boundaries])
    run["boundaries"] = boundaries
    run["workload"] = evidence
    return run


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("folder", type=Path)
    folder = parser.parse_args().folder
    timing, traffic = [load(folder, mode) for mode in ("time", "traffic")]
    assert timing["inputs"] == traffic["inputs"] and timing["workload"] == traffic["workload"]
    assert timing["pre_entry"].keys() == traffic["pre_entry"].keys()
    assert sum(r["rust_allocations"] for r in timing["pre_entry"].values()) == 0
    assert sum(r["rust_allocations"] for r in traffic["pre_entry"].values()) > 0
    waits = load(folder, "waits")
    assert all(waits["inputs"][k] == v for k, v in timing["inputs"].items()
               if k not in ("phase-final", "gc-host.dylib"))
    final = waits["stages"]["forty_warm_requests"]["runtime"]
    assert final["resolver"]["returns"] == final["worker_publications"]
    assert final["socket_poll"]["calls"] > 0
    print(json.dumps(dict(timing=timing, allocation=traffic, waits=waits), indent=2))
