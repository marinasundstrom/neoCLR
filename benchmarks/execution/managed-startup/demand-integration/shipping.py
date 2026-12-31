"""Run one private Shipping process on loopback and verify its PostgreSQL quote."""
import argparse
from concurrent.futures import ThreadPoolExecutor
import hashlib
import json
import os
from pathlib import Path
import signal
import socket
import subprocess
import sys
import threading
import time

ROOT = Path(__file__).resolve().parents[4]
REFERENCE = ROOT / "docs/validation/shipping-warm-requests-20261229/relationship-catalogue"
sys.path.insert(0, str(REFERENCE))
from measure import verify


def digest(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()


def process_cpu(pid):
    # macOS ps reports accumulated process CPU to hundredths of a second.
    fields = subprocess.check_output(["ps", "-p", str(pid), "-o", "time="], text=True)
    total = 0.0
    for part in fields.strip().split(":"):
        total = total * 60 + float(part)
    return total


def run(args):
    control = json.loads((REFERENCE / "results.json").read_text())
    command = json.loads(args.command.read_text())
    if args.input_dir:
        command = [str(args.input_dir / item) if item.endswith((".dll", ".neox", ".json")) else item
                   for item in command]
    command[0] = str(args.binary.resolve())
    host_index = next(i for i, value in enumerate(command) if value.endswith(".dylib"))
    if args.mode == "aot":
        del command[host_index]
    else:
        command[host_index] = str(args.host.resolve())
    inputs = {Path(p).name: digest(p) for p in command[1:] if Path(p).is_file()}
    frozen_inputs = {k: v for k, v in control["inputs"].items() if not k.endswith(".dylib")}
    if {k: v for k, v in inputs.items() if not k.endswith(".dylib")} != frozen_inputs:
        raise ValueError("Managed inputs or retention roots differ from the frozen workload")
    assets = {str(p.relative_to(args.assets)): digest(p) for p in args.assets.rglob("*") if p.is_file()}
    with socket.socket() as reserve:
        reserve.bind(("127.0.0.1", 0))
        port = reserve.getsockname()[1]
    command[-3] = str(port)
    if args.mode == "aot":
        report = json.loads(args.native_build_report.read_text())
        if not report["passed"] or report["artifacts"]["app"] != digest(args.binary):
            raise ValueError("Native executable differs from its successful build report")
        built = {Path(path).name: fingerprint for path, fingerprint in report["inputs"].items()}
        if any(built.get(name) != fingerprint for name, fingerprint in frozen_inputs.items()):
            raise ValueError("Native build inputs differ from the frozen workload")
        command = [command[0], str(port), command[-1]]
    if args.mode == "interpreter":
        # The CLI consumes the same explicit load set. Reflection metadata is
        # retained by construction; the native host and roots file are JIT inputs.
        flags = [value for i, key in enumerate(command) if key in ("--system","--module","--object-root")
                 for value in (key,command[i+1])]
        command = [command[0], "run", command[command.index("--closed-world")+1],
                   "--execution","interpreter","--instructions","100000000",*flags,"--",str(port),command[-1]]
    env = {k: v for k, v in os.environ.items()
           if not k.startswith(("NEOCLR_", "STARTUP_", "SHIPPING_DEMO_"))}
    env["NEOCLR_JIT_LAZY"] = "1"
    if args.counters:
        env["NEOCLR_QUALIFY"] = "1"
    if args.mode == "demand":
        if "--reflection-roots" in command:
            index = command.index("--reflection-roots")
            del command[index:index + 2]
        command.insert(1, "--jit-demand")
        if not args.publication_counts:
            env["NEOCLR_DEMAND_TRACE"] = "1"
    if args.publication_counts:
        env["NEOCLR_PUBLICATION_COUNTS"]="1"
    if args.promote is not None:
        env["NEOCLR_WARM_PROMOTE"] = str(args.promote)
    if args.direct_scalar:
        env["NEOCLR_DIRECT_SCALAR"] = "1"
    if args.nonleaf:
        env["NEOCLR_WARM_NONLEAF"] = "1"
    if args.allocation_detail:
        env["NEOCLR_WARM_ALLOC_DETAIL"] = "1"
    if args.identity_audit:
        env["NEOCLR_IDENTITY_AUDIT"]="1"
    if args.reuse_identity:
        env["NEOCLR_REUSE_IDENTITY"]="1"
    if args.method_profile:
        env["NEOCLR_WARM_PROFILE"] = "1"
    args.dest.mkdir()
    record = dict(mode=args.mode, direct_scalar=args.direct_scalar, promote=args.promote, executable=digest(args.binary), inputs=inputs, assets=assets,
                  counters=args.counters, milestones={}, responses=[])
    start = time.monotonic()
    process = subprocess.Popen(command, cwd=args.assets, env=env, stdout=subprocess.PIPE,
                               stderr=subprocess.STDOUT, text=True)
    ready = threading.Event()
    sampled = threading.Event()
    counts = {"compiled": 0} if args.mode == "aot" else {}
    allocations = None

    def mark(name):
        record["milestones"][name] = dict(seconds=time.monotonic() - start, **counts)

    def read():
        nonlocal counts, allocations
        with (args.dest / "process.log").open("w") as log:
            for line in process.stdout:
                log.write(line)
                words = line.split()
                if line.startswith("ENTRY_COUNTS "):
                    counts = dict(zip(("descriptors", "prepared", "dispatch", "compiled",
                                       "materialized"), map(int, words[1:])))
                    # A promoted body can already have executed in the source tier.
                    name = "source_only_at_snapshot" if args.promote else "source_host_methods"
                    counts[name] = counts["prepared"] - counts["compiled"]
                elif line.startswith("DEMAND_COMPILED "):
                    counts = {"compiled": int(words[1])}
                elif line.startswith("LAZY_COMPILED "):
                    counts = dict(zip(("compiled", "selected"), map(int, words[1:])))
                elif line.startswith("HOST_ALLOC "):
                    allocations = list(map(int, words[1:]))
                    sampled.set()
                elif line.startswith("MANAGED_ENTRY "):
                    mark("managed_entry_witness")
                elif line.startswith("LISTENING "):
                    mark("first_application_log")
                    mark("listener_announcement")
                    ready.set()
        ready.set()

    def sample(name):
        if args.counters:
            sampled.clear()
            os.kill(process.pid, signal.SIGUSR1)
            if not sampled.wait(5):
                raise RuntimeError("Allocator counters unavailable")
            record["milestones"][name]["allocator_calls_requested_bytes"] = allocations

    def request(quote):
        before = time.monotonic()
        actual = verify(port, quote)
        if actual != control["body_hashes"]["quote" if quote else "page"]:
            raise ValueError("Response differs from frozen Shipping body")
        return time.monotonic() - before

    reader = threading.Thread(target=read)
    reader.start()
    try:
        if not ready.wait(1200) or "listener_announcement" not in record["milestones"]:
            raise RuntimeError("Shipping exited or failed to announce its listener")
        sample("listener_announcement")
        if args.publication_counts:
            record["milestones"]["listener_announcement"]["process_cpu_s"] = process_cpu(process.pid)
        for index in range(4 + args.requests):
            record["responses"].append(request(index % 2 == 1))
            if index < 4:
                name = ("first_page", "first_quote", "repeat_page", "repeat_quote")[index]
                mark(name)
                sample(name)
                if args.publication_counts:
                    record["milestones"][name]["process_cpu_s"] = process_cpu(process.pid)
                if index == 3:
                    repeat_cpu = process_cpu(process.pid)
        mark("sustained")
        sample("sustained")
        record["sustained_process_cpu_s"] = process_cpu(process.pid) - repeat_cpu
        if args.warm_route:
            quote = args.warm_route == "quote"
            sampler = None
            if args.stack_sample:
                sampler = subprocess.Popen(["/usr/bin/sample", str(process.pid), "6", "1",
                                            "-file", str(args.dest / "stacks.txt")])
            mark("route_start")
            sample("route_start")
            before_cpu = process_cpu(process.pid)
            start_batch = time.monotonic()
            record["route_latencies"] = [request(quote) for _ in range(args.batch_size)]
            record["route_elapsed"] = time.monotonic() - start_batch
            record["route_cpu"] = process_cpu(process.pid) - before_cpu
            mark("route_end")
            sample("route_end")
            if sampler and sampler.wait(30):
                raise RuntimeError("Stack sampling failed")
        with ThreadPoolExecutor(max_workers=4) as clients:
            record["concurrent_seconds"] = list(clients.map(request, [False, True, False, True]))
    except Exception as error:
        record["failure"] = str(error)
        reader.join(timeout=3)  # Drain a terminal runtime diagnostic before teardown.
        raise
    finally:
        try:
            os.kill(process.pid, signal.SIGTERM)
        except ProcessLookupError:
            pass
        _, status, usage = os.wait4(process.pid, 0)
        process.returncode = os.waitstatus_to_exitcode(status)
        reader.join()
        record.update(status=process.returncode, cpu_s=usage.ru_utime + usage.ru_stime,
                      peak_rss_bytes=usage.ru_maxrss)
        (args.dest / "results.json").write_text(json.dumps(record, indent=2) + "\n")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--command", type=Path, default=Path(__file__).with_name("command.json"))
    parser.add_argument("--input-dir", type=Path, help="directory containing the frozen load set")
    for name in ("binary", "assets", "dest"):
        parser.add_argument("--" + name, type=Path, required=True)
    parser.add_argument("--host", type=Path)
    parser.add_argument("--native-build-report", type=Path, help="successful native build.json for the AOT executable")
    parser.add_argument("--mode", choices=("production", "demand", "interpreter", "aot"), required=True)
    parser.add_argument("--requests", type=int, default=32)
    parser.add_argument("--counters", action="store_true")
    parser.add_argument("--warm-route", choices=("home", "quote"))
    parser.add_argument("--batch-size", type=int, default=32)
    parser.add_argument("--stack-sample", action="store_true")
    parser.add_argument("--method-profile", action="store_true")
    parser.add_argument("--publication-counts", action="store_true")
    parser.add_argument("--allocation-detail", action="store_true")
    parser.add_argument("--identity-audit", action="store_true")
    parser.add_argument("--reuse-identity",action="store_true")
    parser.add_argument("--direct-scalar", action="store_true")
    parser.add_argument("--nonleaf", action="store_true")
    parser.add_argument("--promote", type=int)
    args = parser.parse_args()
    if args.mode == "aot" and not args.native_build_report:
        parser.error("--mode aot requires --native-build-report")
    if args.mode != "aot" and not args.host:
        parser.error("--host is required for the managed comparison")
    if args.mode == "aot" and args.counters:
        parser.error("The AOT executable has no SIGUSR1 sampling hook")
    if args.requests < 0 or args.batch_size < 1:
        parser.error("Request counts must be nonnegative and batch size must be positive")
    if args.stack_sample and not args.warm_route:
        parser.error("--stack-sample needs a warm route")
    if args.method_profile and not args.counters:
        parser.error("--method-profile needs --counters to collect snapshots")
    if args.mode == "interpreter" and args.counters:
        parser.error("The standalone interpreter has no SIGUSR1 sampling hook")
    if args.allocation_detail and not args.counters:
        parser.error("--allocation-detail requires --counters")
    if args.identity_audit and not args.counters:
        parser.error("--identity-audit requires --counters")
    if args.direct_scalar and args.mode != "demand":
        parser.error("--direct-scalar needs --mode demand")
    if args.nonleaf and not args.promote:
        parser.error("--nonleaf needs --promote")
    if args.promote is not None and (args.promote < 1 or args.mode != "demand"):
        parser.error("--promote needs a positive threshold and --mode demand")
    run(args)
