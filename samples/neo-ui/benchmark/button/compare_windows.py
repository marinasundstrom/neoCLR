"""Run two full-window managed assemblies on the same AppKit and Skia host."""
import argparse
import csv
import os
from pathlib import Path
import re
import subprocess


def compare(before, after, engine_dir, output, rounds):
    lib = Path(os.environ["NeoClrBundleRoot"]).resolve() / "lib"
    runtime = engine_dir.resolve() / "neoclr"
    env = os.environ.copy()
    env.pop("NEO_UI_INTERACTIVE", None)
    logs = output.parent / (output.stem + "-logs")
    logs.mkdir(parents=True, exist_ok=True)
    with output.open("x", newline="") as stream:
        writer = csv.writer(stream, lineterminator="\n")
        writer.writerow(["pair", "engine", "position", "version", "scale", "workload", "phase",
                         "samples", "median_ms", "p95_ms"])
        for pair in range(1, rounds + 1):
            engines = ("jit", "interpreter") if pair % 2 else ("interpreter", "jit")
            for engine in engines:
                versions = [("before", before), ("after", after)]
                after_first = "interpreter" if pair % 2 else "jit"
                if engine == after_first:
                    versions.reverse()
                for position, (version, assembly) in enumerate(versions, 1):
                    flags = (["--jit-compiler", runtime.with_name("neoclr-codegen")] if engine == "jit"
                             else ["--instructions", "100000000"])
                    cmd = [runtime, "run", assembly, "--execution", engine, *flags, "--system",
                           lib / "System.runtime.neox", "--object-root", lib / "System.Runtime.dll",
                           "--module", lib / "System.Runtime.dll"]
                    result = subprocess.run(cmd, env=env, stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
                                            text=True, timeout=180)
                    (logs / f"{pair}-{engine}-{version}.log").write_text(result.stdout)
                    result.check_returncode()
                    scale = re.search(r"backing scale ([\d.]+)", result.stdout)
                    rows = re.findall(r"^(drag|resize) (draw|dispatch-to-draw-end) n=(\d+) median=([\d.]+) ms p95=([\d.]+) ms$",
                                      result.stdout, re.M)
                    expected = {(w, p, n) for w, n in [("drag", "60"), ("resize", "30")]
                                for p in ["draw", "dispatch-to-draw-end"]}
                    checks = ["Verified live sun coordinates", "Verified XAML button colors", "reset after resize"]
                    if (not scale or len(rows) != 4 or {r[:3] for r in rows} != expected
                            or not all(check in result.stdout for check in checks)):
                        raise ValueError(f"{engine}/{version}: incomplete window benchmark")
                    writer.writerows((pair, engine, position, version, scale[1], *row) for row in rows)
                    stream.flush()
                    print(f"pair {pair} {engine} {version}: verified drag, resize and reset", flush=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("before", "after", "engine_dir", "output"):
        parser.add_argument(name, type=Path)
    parser.add_argument("--rounds", type=int, default=6)
    args = parser.parse_args()
    if args.rounds < 2 or args.rounds % 2:
        parser.error("--rounds must be a positive even count to balance launch order")
    compare(args.before, args.after, args.engine_dir, args.output, args.rounds)
