"""Measure finished CPU draws from the real AppKit animation timer."""
import csv
import os
import subprocess


def measure_animation(engines, repeats, output):
    env = os.environ.copy()
    env.pop("NEO_UI_INTERACTIVE", None)
    env["NEO_UI_ANIMATION_BENCHMARK"] = "1"
    with output.open("w", newline="") as stream:
        writer = csv.writer(stream, lineterminator="\n")
        writer.writerow(("engine", "launch", "cycle", "phase", "elapsed_ms", "draw_ms", "x", "y"))
        for launch in range(repeats):
            offset = launch % len(engines)
            for engine, command in engines[offset:] + engines[:offset]:
                result = subprocess.run(command, env=env, capture_output=True, text=True, timeout=90)
                if result.returncode or "Verified two complete real-time animation cycles." not in result.stdout:
                    raise RuntimeError(f"{engine}: {result.stderr or result.stdout}")
                print(next(line for line in result.stdout.splitlines() if "backing scale" in line), flush=True)
                rows = [line.split(",")[1:] for line in result.stdout.splitlines() if line.startswith("FRAME,")]
                writer.writerows((engine, launch + 1, *row) for row in rows)
                stream.flush()
                print(f"{engine} launch {launch + 1}: {len(rows)} completed animation draws", flush=True)


def summarize(path):
    from collections import defaultdict
    from math import ceil
    from statistics import median

    legs = defaultdict(list)
    with path.open() as stream:
        for row in csv.DictReader(stream):
            key = row["engine"], row["launch"], row["cycle"], row["phase"]
            legs[key].append((float(row["elapsed_ms"]), float(row["draw_ms"])))

    def p95(values):
        return sorted(values)[ceil(len(values) * 0.95) - 1]

    print("engine,phase,draws,fps,median_gap_ms,p95_gap_ms,max_gap_ms,gaps_over_25ms_pct,median_draw_ms")
    for engine in dict.fromkeys(key[0] for key in legs):
        for phase in ("all", "sunrise-to-sunset", "sunset-to-night", "night-to-sunrise"):
            runs = [frames for (e, _, _, p), frames in legs.items() if e == engine and (phase == "all" or p == phase)]
            gaps = [b[0] - a[0] for frames in runs for a, b in zip(frames, frames[1:])]
            draws = [cost for frames in runs for _, cost in frames]
            fps = 1000 * len(draws) / sum(frames[-1][0] for frames in runs)
            metrics = [fps, median(gaps), p95(gaps), max(gaps), 100 * sum(g > 25 for g in gaps) / len(gaps), median(draws)]
            print(",".join([engine, phase, str(len(draws)), *(f"{value:.2f}" for value in metrics)]))


if __name__ == "__main__":
    from pathlib import Path
    import sys
    summarize(Path(sys.argv[1]))
