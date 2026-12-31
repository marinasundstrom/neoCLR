"""Summarize serial phase boundaries and per-method LazyJIT worker observations."""
from collections import defaultdict
import re
import struct


def snapshot(lines, counts_file):
    clocks = []
    worker = [0] * 5
    imports = [0] * 3
    heap_peak = 0
    worker_count = 0
    resolver_wait = []
    socket_polls = []
    worker_wall = 0
    for line in lines:
        words = line.split()
        if not words:
            continue
        if words[0] == "STAGE":
            clocks.append((words[1], tuple(map(int, words[2:6]))))
        elif words[0] == "WORKER":
            worker_count += 1
            for i, value in enumerate(words[2:]):
                worker[i] += int(value)
        elif words[0] == "RESOLVER_WAIT":
            resolver_wait.append(int(words[2]))
        elif words[0] == "SOCKET_POLL":
            socket_polls.append((int(words[1]), int(words[2])))
        elif words[0] == "PUBLISHED":
            worker_wall += sum(map(int, re.findall(r"\[(\d+),", line)))
        elif words[0] == "HIGHWATER":
            heap_peak = max(heap_peak, int(words[2]))
        elif words[0] == "IMPORTS":
            imports[0] += 1
            imports[1] += int(words[1])
            imports[2] += int(words[2])
    if not clocks or clocks[-1][0] != "managed":
        raise RuntimeError("missing managed handoff or unexpected concurrent phase marker")
    rows = phase_totals(clocks)
    result = dict(worker_publications=worker_count, worker=dict(zip(
        ("lowering_cpu_ns", "import_cpu_ns", "codegen_cpu_ns", "finalization_cpu_ns", "native_bytes"), worker)),
        import_sweeps=imports[0], declarations_scanned=imports[1], imports_checked=imports[2],
        pre_entry_peak_rss_bytes=heap_peak)
    result["worker_elapsed_ns"] = worker_wall
    if resolver_wait:
        result["resolver"] = dict(returns=len(resolver_wait), blocked_ns=sum(resolver_wait),
                                  longest_ns=max(resolver_wait))
    if socket_polls:
        result["socket_poll"] = dict(calls=len(socket_polls), elapsed_ns=sum(v for v, _ in socket_polls),
                                     timeouts=sum(r == 0 for _, r in socket_polls),
                                     ready=sum(r > 0 for _, r in socket_polls))
    if counts_file is not None:
        result["rust_allocations"], result["rust_requested_bytes"] = struct.unpack("=QQ", counts_file.read_bytes())
    return result, rows


def phase_totals(clocks):
    phases = defaultdict(lambda: [0]*4)
    projection = False
    for (phase, start), (_, end) in zip(clocks, clocks[1:]):
        if phase == "verify_projection":
            projection = True
        if projection and (phase.startswith("original_scope_") or phase == "combined_typed_verify"):
            phase = "projected_" + phase.removeprefix("original_scope_")
        for i in range(4):
            phases[phase][i] += end[i] - start[i]
    assert all(v >= 0 for row in phases.values() for v in row)
    keys = ("elapsed_ns", "process_cpu_ns", "rust_allocations", "rust_requested_bytes")
    rows = {name: dict(zip(keys, row)) for name, row in phases.items()}
    return rows
