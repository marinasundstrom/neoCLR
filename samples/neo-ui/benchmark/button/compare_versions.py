"""Interleave timed blocks from two builds of ButtonCostManaged.dll on one runtime."""
import argparse
from contextlib import ExitStack
import csv
import os
from pathlib import Path
from statistics import median
import subprocess
from threading import Timer


def compare(before, after, engine_dir, output):
    lib = Path(os.environ["NeoClrBundleRoot"]).resolve() / "lib"
    runtime = engine_dir.resolve() / "neoclr"
    codegen = runtime.with_name("neoclr-codegen")
    env = dict(os.environ, NEO_UI_PAIR_BLOCKS="1")
    fields = ("original_input", "original_first", "original_repeat", "xaml_input", "xaml_first", "xaml_repeat")
    rows = []
    for launch in range(4):
        engines = ("jit", "interpreter") if launch % 2 == 0 else ("interpreter", "jit")
        for engine in engines:
            flags = ["--jit-compiler", codegen] if engine == "jit" else ["--instructions", "100000000"]
            with ExitStack() as stack:
                workers = {}
                builds = [("before", before), ("after", after)]
                if launch % 2:
                    builds.reverse()
                for version, assembly in builds:
                    command = [runtime, "run", assembly, "--system", lib / "System.runtime.neox",
                               "--module", lib / "System.Runtime.dll", "--object-root", lib / "System.Runtime.dll",
                               "--execution", engine, *flags]
                    proc = stack.enter_context(subprocess.Popen(command, env=env, stdin=subprocess.PIPE,
                                                               stdout=subprocess.PIPE, text=True))
                    stack.callback(proc.kill)
                    timer = Timer(240, proc.kill)
                    timer.start()
                    stack.callback(timer.cancel)
                    workers[version] = proc
                changes = []
                for block in range(1, 17):
                    # Both workers have finished warmup or the preceding block.
                    for proc in workers.values():
                        if proc.stdout.readline().strip() != "READY":
                            raise RuntimeError(f"{engine}: worker failed before block {block}")
                    samples = {}
                    for name, _ in (builds if block % 2 else reversed(builds)):
                        proc = workers[name]
                        proc.stdin.write("\n")
                        proc.stdin.flush()
                        events = [proc.stdout.readline().strip().split(",") for _ in range(7)]
                        if any(len(s) != 8 or s[:2] != [str(block), str(i)] for i, s in enumerate(events)):
                            raise ValueError(f"{engine}/{name}: incomplete block {block}")
                        average = [sum(float(s[i]) for s in events)/7 for i in range(2, 8)]
                        rows.append((engine, launch+1, name, block, *[f"{v:.6f}" for v in average]))
                        samples[name] = average[-1]
                    changes.append(samples["before"] - samples["after"])
                for proc in workers.values():
                    if proc.wait(timeout=30) != 0:
                        raise RuntimeError(f"{engine}: worker failed")
                print(f"{engine} launch {launch+1}: saved {median(changes):.1f} µs/repaint", flush=True)
    with output.open("w", newline="") as stream:
        writer = csv.writer(stream, lineterminator="\n")
        writer.writerow(["engine", "launch", "version", "block", *(f + "_us" for f in fields)])
        writer.writerows(rows)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("before", "after", "engine_dir", "output"):
        parser.add_argument(name, type=Path)
    args = parser.parse_args()
    compare(args.before, args.after, args.engine_dir, args.output)
