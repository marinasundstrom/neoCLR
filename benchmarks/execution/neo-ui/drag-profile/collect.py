"""Profile an already-built macOS Neo.UI benchmark from this diagnostic worktree."""
import argparse
import csv
import os
from pathlib import Path
import re
import subprocess

ROOT = Path(__file__).resolve().parents[4]
SAMPLE = ROOT / "samples/neo-ui"
MODES = {
    "interpreter": {},
    "jit": {},
    "board-source": {"NEO_UI_PROFILE_SOURCE": "PaintBoard"},
    "all-source": {"NEO_UI_PROFILE_SOURCE": "*"},
    "direct-scalar": {"NEOCLR_DIRECT_SCALAR": "1"},
    "reuse-identity": {"NEOCLR_REUSE_IDENTITY": "1"},
}
TIMINGS = re.compile(r"^drag (?:draw|dispatch-to-draw-end) n=60 median=([\d.]+) ms p95=([\d.]+) ms$", re.M)


def run(mode, launch, output, sdk, sample_stacks):
    engine = "interpreter" if mode == "interpreter" else "jit"
    binaries = ROOT / "target/release"
    core = sdk / "lib/System.Runtime.dll"
    command = [binaries / "neoclr", "run", "build/BenchmarkManaged.dll", "--execution", engine,
               "--instructions", "100000000", "--system", sdk / "lib/System.runtime.neox",
               "--object-root", core, "--module", core]
    if engine == "jit":
        command.extend(["--jit-compiler", binaries / "neoclr-codegen"])
    environment = dict(os.environ)
    for name in ("NEOCLR_DIRECT_SCALAR", "NEOCLR_REUSE_IDENTITY", "NEO_UI_PROFILE_SOURCE",
                 "NEO_UI_SAMPLE_DRAG", "NEOCLR_DEMAND_TRACE", "NEOCLR_WARM_PROMOTE",
                 "NEOCLR_WARM_NONLEAF", "NEOCLR_PUBLICATION_COUNTS"):
        environment.pop(name, None)
    environment.update(MODES[mode])
    if sample_stacks:
        environment["NEO_UI_SAMPLE_DRAG"] = "1"

    prefix = output / f"{'sample-' if sample_stacks else ''}{mode}-{launch}"
    profiler = None
    with subprocess.Popen(command, cwd=SAMPLE, env=environment, text=True,
                          stdout=subprocess.PIPE, stderr=subprocess.STDOUT) as guest:
        with prefix.with_suffix(".log").open("w") as log:
            for line in guest.stdout:
                log.write(line)
                if line.startswith("PROFILE_DRAG "):
                    pid = int(line.split()[1])
                    profiler = subprocess.Popen(["sample", str(pid), "5", "1",
                                                 "-file", prefix.with_suffix(".stacks")])
        status = guest.wait()
    if profiler and profiler.wait() != 0:
        raise RuntimeError(f"sampling failed for {prefix}")
    log = prefix.with_suffix(".log").read_text()
    pairs = TIMINGS.findall(log)
    if status or len(pairs) != 2 or "reset after resize" not in log or "Verified live sun coordinates" not in log:
        raise RuntimeError(f"window verification failed, see {prefix}.log")
    print(f"{mode}, launch {launch}, drag median {pairs[1][0]} ms", flush=True)
    return [mode, launch, *pairs[0], *pairs[1]]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("phase", choices=["timing", "stacks"])
    parser.add_argument("--sdk", default=os.environ.get("NeoClrBundleRoot"), type=Path,
                        required="NeoClrBundleRoot" not in os.environ)
    args = parser.parse_args()
    output = SAMPLE / "build/profile"
    output.mkdir(parents=True, exist_ok=True)
    if args.phase == "stacks":
        for i in range(3):
            order = ["jit", "interpreter"] if i % 2 == 0 else ["interpreter", "jit"]
            for mode in order:
                run(mode, i + 1, output, args.sdk.resolve(), True)
    else:
        modes = list(MODES)
        with (output / "timings.csv").open("w") as stream:
            writer = csv.writer(stream, lineterminator="\n")
            writer.writerow(["mode", "round", "draw_median_ms", "draw_p95_ms",
                             "dispatch_median_ms", "dispatch_p95_ms"])
            for i in range(len(modes)):
                for mode in modes[i:] + modes[:i]:
                    writer.writerow(run(mode, i + 1, output, args.sdk.resolve(), False))
                    stream.flush()


if __name__ == "__main__":
    main()
