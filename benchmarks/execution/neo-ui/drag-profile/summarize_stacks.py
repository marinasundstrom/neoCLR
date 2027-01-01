"""Summarize exclusive samples under the drag-only AppKit drawing call."""
from collections import Counter
import csv
from pathlib import Path
import re
import sys


def category(frames):
    path = "\n".join(frames)
    leaf = frames[-1]
    if re.search(r"identity_for|serialize_identity|check_resolved|identity_and_abi", path):
        return "method identity and ABI check"
    if re.search(r"Published.*Body4step|demand_entry6invoke", leaf):
        return "JIT continuation or bridge (leaf)"
    if ("in <unknown binary>" in leaf and len(frames) >= 2
            and re.search(r"Published.*Body4step", frames[-2])):
        return "JIT continuation or bridge (leaf)"
    if "libNeoSkiaRaster" in path:
        return "inside Skia adapter"
    if re.search(r"NativeCall\d+invoke|NativeLibraries\d+prepare|libffi\d+middle", path):
        return "native import preparation or invocation"
    if re.search(r"interpret_instructions|drive_instructions", path):
        return "other managed execution"
    if "ui_draw " in path:
        return "entering or leaving drawing callback"
    return "native view drawing"


def samples(file):
    # The sample tree depth and exclusive counts follow the Shipping profile in
    # benchmarks/execution/managed-startup/demand-integration/warm/stacks.py.
    stack = []
    counts = Counter()
    main_thread = False

    def close():
        _, total, children, name = stack.pop()
        assert 0 <= children <= total
        frames = [node[3] for node in stack] + [name]
        draw = next((i for i, frame in enumerate(frames) if "-[SunsetView drawRect:]" in frame), None)
        if draw is not None and any("displayDraggedWindow(" in frame for frame in frames[:draw]):
            counts[category(frames[draw:])] += total - children

    for line in file.read_text().split("Sort by top of stack")[0].splitlines():
        match = re.match(r"^[ +!:|]*(\d+) (\S.*)", line)
        if not match:
            continue
        name = match[2]
        if name.startswith("Thread_"):
            if main_thread:
                break
            main_thread = "com.apple.main-thread" in name or name.endswith(": main")
        if not main_thread:
            continue
        depth = match.start(1)
        total = int(match[1])
        while stack and stack[-1][0] >= depth:
            close()
        if stack:
            stack[-1][2] += total
        stack.append([depth, total, 0, name])
    while stack:
        close()
    return counts


if __name__ == "__main__":
    directory = Path(sys.argv[1])
    writer = csv.writer(sys.stdout, lineterminator="\n")
    writer.writerow(["engine", "launch", "category", "samples"])
    for engine in ("jit", "interpreter"):
        for launch in range(1, 4):
            path = directory / f"sample-{engine}-{launch}.stacks"
            counts = samples(path)
            assert sum(counts.values()), f"no drag stacks in {path}"
            for name, count in sorted(counts.items()):
                writer.writerow([engine, launch, name, count])
