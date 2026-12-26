"""Measure warmed guest batches. Supply absolute or relative tool and bundle paths."""
import argparse
from pathlib import Path
import os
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
parser.add_argument("--suite", choices=("copy", "all", "writer", "decimal", "grouped", "duration", "numeric", "composite", "interpolation"), default="copy")
parser.add_argument("--allocator-probe", type=Path, help="macOS interpreter malloc interposer for a separate counting pass")
args = parser.parse_args()
if args.allocator_probe and args.engine != "interpreter":
    parser.error("--allocator-probe requires the interpreter")
lib = args.bundle / "lib"
guest = Path(__file__).parent / "bin/neoclr/FormatProbe.dll"
if args.suite in ("writer", "decimal"):
    guest = Path(__file__).parent / "public/bin/neoclr/PublicWriter.dll"
if args.suite == "grouped":
    guest = Path(__file__).parent / "grouped/bin/neoclr/GroupedFloat.dll"
if args.suite == "duration":
    guest = Path(__file__).parent / "duration/bin/neoclr/DurationProbe.dll"
if args.suite == "numeric":
    guest = Path(__file__).parent / "numeric/bin/neoclr/NumericProbe.dll"
if args.suite == "composite":
    guest = Path(__file__).parent / "composite/bin/neoclr/CompositeProbe.dll"
if args.suite == "interpolation":
    guest = Path(__file__).parent / "interpolation/bin/neoclr/InterpolationProbe.dll"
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


def measure(mode, count, parts, fragment, allocator=False):
    env = os.environ.copy()
    if allocator:
        env["DYLD_INSERT_LIBRARIES"] = str(args.allocator_probe.resolve())
    with subprocess.Popen([*command, "--", mode, f"{count:02d}", str(parts), fragment],
                          stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE,
                          text=True, encoding="utf-8", env=env) as child:
        expect_line(child, "ready")
        elapsed = []
        for _ in range(3):
            start = time.perf_counter_ns()
            child.stdin.write("run\n")
            child.stdin.flush()
            expect_line(child, "ok")
            elapsed.append(time.perf_counter_ns() - start)
            child.stdin.write("check\n")
            child.stdin.flush()
            expect_line(child, "ok")
        _, diagnostics = child.communicate("quit\n")
        if child.returncode:
            raise RuntimeError(diagnostics)
        if allocator:
            malloc = re.search(r"FormatProbe malloc: calls=(\d+) bytes=(\d+)", diagnostics)
            if not malloc:
                raise RuntimeError("Missing malloc profile")
            return median(elapsed), int(malloc[1]), int(malloc[2])
        objects = re.search(r"GC: allocated=(\d+)", diagnostics)
        native = re.search(r"FormatProbe GC: objects=(\d+) bytes=(\d+)", diagnostics)
        if native:
            return median(elapsed), int(native[1]), int(native[2])
        return median(elapsed), int(objects[1]) if objects else None, None


print("case,parts,batch_size,median_us_per_render,tracked_objects_per_render,native_payload_bytes_per_render,host_calls_per_render,host_requested_bytes_per_render", flush=True)
cases = [(mode, 1, "", mode) for mode in ("direct", "materialized")] if args.suite == "all" else []
text_modes = ("append", "bulk", "join", "concat") if args.suite == "all" else ("append", "bulk", "join")
for label, text in (("ascii", "abcdefghijklmnop"), ("unicode", "ée\u0301👩‍💻")):
    assert len(text.encode("utf-8")) == 16
    for parts in (8, 64):
        for mode in text_modes:
            cases.append((mode, parts, text, f"{mode}-{label}"))
if args.suite == "writer":
    cases = [(mode, 1, "", mode) for mode in ("direct", "dispatch", "length")]
if args.suite == "decimal":
    cases = [(mode, 1, "", mode) for mode in ("divide", "number", "length")]
if args.suite == "grouped":
    cases = [(mode, 1, "", mode) for mode in ("single-swiss", "double-hindi")]
if args.suite == "duration":
    cases = [(mode, 1, "", mode) for mode in ("string", "bounded")]
if args.suite == "numeric":
    cases = [(mode, 1, "", mode) for mode in ("int-string", "int-copy", "int-direct", "double-string", "double-copy", "double-direct")]
if args.suite == "composite":
    cases = [(mode, 1, "", mode) for mode in ("plain", "aligned")]
if args.suite == "interpolation":
    cases = [(mode, 1, "", mode) for mode in ("concat", "plain", "composite", "formatted")]
for mode, parts, fragment, name in cases:
    count = 8 if parts > 1 or mode == "length" or args.suite == "decimal" else 32
    # Same validation, rounds, warmup and guest I/O, with an empty timed loop.
    _, baseline, base_bytes = measure(mode, 0, parts, fragment)
    measured, total, total_bytes = measure(mode, count, parts, fragment)
    allocation = "" if total is None else f"{(total - baseline) / (3 * count):.2f}"
    payload = "" if total_bytes is None else f"{(total_bytes - base_bytes) / (3 * count):.2f}"
    host_calls, host_bytes = "", ""
    if args.allocator_probe:
        _, base_calls, base_requested = measure(mode, 0, parts, fragment, True)
        _, calls, requested = measure(mode, count, parts, fragment, True)
        host_calls = f"{(calls - base_calls) / (3 * count):.2f}"
        host_bytes = f"{(requested - base_requested) / (3 * count):.2f}"
    print(f"{name},{parts},{count},{measured / (count * 1000):.2f},{allocation},{payload},{host_calls},{host_bytes}", flush=True)
