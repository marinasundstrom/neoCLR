"""Summarize paired button timings in microseconds per event or paint."""
import csv
from collections import defaultdict
from pathlib import Path
from statistics import mean, median
import sys

PHASES = ("hover", "press", "drag out", "drag back in", "release", "disable", "enable")


def metrics(row):
    oi, of, ore, xi, xf, xr = (float(row[f"{path}_{phase}_us"]) for path in ("original", "xaml")
                                for phase in ("input", "first", "repeat"))
    return (oi + of, xi + xf, xi + xf - oi - of, xi - oi, xr - ore, (xf - xr) - (of - ore))


def repaint_metrics(row):
    original, live, colors, face, original_face, empty = (
        float(row[key]) for key in ("original_us", "live_us", "colors_snapshot_us", "xaml_face_us",
                                    "original_face_us", "empty_us"))
    total = live - original
    reads = live - colors
    drawing = face - original_face
    return (original, live, total, reads, drawing, total - reads - drawing, face - empty)


def summarize(rows, engine, event=None, measure=metrics):
    blocks = defaultdict(list)
    for row in rows:
        if row["engine"] == engine and (event is None or int(row["event"]) == event):
            blocks[(row["launch"], row["block"])].append(measure(row))
    launches = defaultdict(list)
    for (launch, _), block in blocks.items():
        launches[launch].append(tuple(map(mean, zip(*block))))
    results = [tuple(map(median, zip(*blocks))) for blocks in launches.values()]
    return tuple(map(median, zip(*results))), [result[2] for result in results]


if __name__ == "__main__":
    with Path(sys.argv[1]).open() as source:
        rows = list(csv.DictReader(source))
    repaint = "colors_snapshot_us" in rows[0]
    if repaint:
        print("engine / event: original, live, paired delta, live appearance over saved colors, face delta, remainder, face over empty (µs)")
    else:
        print("engine / event: original total, XAML total, paired delta, input delta, repeat paint delta, first-paint premium delta (µs)")
    for engine in dict.fromkeys(row["engine"] for row in rows):
        for event, label in [(None, "all"), *enumerate(PHASES)]:
            summary, deltas = summarize(rows, engine, event, repaint_metrics if repaint else metrics)
            print(f"{engine} / {label}: " + ", ".join(f"{n:.3f}" for n in summary))
            if event is None:
                print("  total delta by launch: " + ", ".join(f"{n:.3f}" for n in deltas))
