"""Measure warmed guest batches. Supply absolute or relative tool and bundle paths."""
import argparse
from pathlib import Path
import re
from statistics import median
import subprocess
import time

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--runtime", type=Path, required=True)
parser.add_argument("--bundle", type=Path, required=True)
parser.add_argument("--engine", choices=("interpreter", "jit"), required=True)
parser.add_argument("--jit-host", type=Path)
parser.add_argument("--jit-compiler", type=Path)
args = parser.parse_args()
lib = args.bundle / "lib"
guest = Path(__file__).parent / "bin/neoclr/FormatProbe.dll"
command = [args.runtime, "run", guest, "--execution", args.engine, "--system", lib / "System.runtime.neox",
           "--object-root", lib / "System.Runtime.dll", "--module", lib / "System.Runtime.dll"]
if args.engine == "jit":
    if not args.jit_host or not args.jit_compiler:
        parser.error("JIT requires --jit-host and --jit-compiler")
    command += ["--jit-host", args.jit_host, "--jit-compiler", args.jit_compiler]
else:
    command += ["--gc-stats", "--instructions", "400000000"]


def expect_line(child, expected):
    line = child.stdout.readline()
    if line.strip() != expected:
        child.stdin.close()
        raise RuntimeError(f"Expected {expected!r}, received {line!r}. {child.stderr.read()}")


def measure(mode, count, parts, fragment):
    with subprocess.Popen([*command, "--", mode, f"{count:02d}", str(parts), fragment],
                          stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE,
                          text=True, encoding="utf-8") as child:
        expect_line(child, "ready")
        elapsed = []
        for _ in range(3):
            start = time.perf_counter_ns()
            child.stdin.write("run\n")
            child.stdin.flush()
            expect_line(child, "ok")
            elapsed.append(time.perf_counter_ns() - start)
        _, diagnostics = child.communicate("quit\n")
        if child.returncode:
            raise RuntimeError(diagnostics)
        objects = re.search(r"GC: allocated=(\d+)", diagnostics)
        native = re.search(r"FormatProbe GC: objects=(\d+) bytes=(\d+)", diagnostics)
        if native:
            return median(elapsed), int(native[1]), int(native[2])
        return median(elapsed), int(objects[1]) if objects else None, None


print("case,parts,batch_size,median_us_per_render,tracked_objects_per_render,native_payload_bytes_per_render", flush=True)
cases = [(mode, 1, "", mode) for mode in ("direct", "materialized")]
for label, text in (("ascii", "abcdefghijklmnop"), ("unicode", "ée\u0301👩‍💻")):
    assert len(text.encode("utf-8")) == 16
    for parts in (8, 64):
        for mode in ("append", "concat", "join"):
            cases.append((mode, parts, text, f"{mode}-{label}"))
for mode, parts, fragment, name in cases:
    count = 8 if parts > 1 else 32
    # Same validation, rounds, warmup and guest I/O, with an empty timed loop.
    overhead, baseline, base_bytes = measure(mode, 0, parts, fragment)
    measured, total, total_bytes = measure(mode, count, parts, fragment)
    allocation = "" if total is None else f"{(total - baseline) / (3 * count):.2f}"
    payload = "" if total_bytes is None else f"{(total_bytes - base_bytes) / (3 * count):.2f}"
    print(f"{name},{parts},{count},{(measured - overhead) / (count * 1000):.2f},{allocation},{payload}", flush=True)
