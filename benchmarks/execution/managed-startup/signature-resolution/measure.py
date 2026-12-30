"""Measure verifier stack-effect resolution on macOS, with process high-water RSS."""
import argparse
import filecmp
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import time

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from run import EXPECTED, command, port_number, response, sha


def trial(args, case, engine, signature, directory):
    port = port_number() if case == "http" else 0
    cmd, env = command(args, case, engine, port)
    env.pop("SIGNATURE_ONLY", None)
    env.pop("FLOW_BORROW", None)
    if signature or args.argument_flow:
        env["SIGNATURE_ONLY"] = "1"
    if signature and args.argument_flow:
        env["FLOW_BORROW"] = "1"
    env["SIGNATURE_AUDIT_DIR"] = str(directory)
    with tempfile.TemporaryFile() as log:
        proc = subprocess.Popen(cmd, env=env, stdout=log, stderr=subprocess.STDOUT)
        try:
            if case == "http":
                deadline = time.monotonic() + 1200
                while f"LISTENING {port}".encode() not in os.pread(log.fileno(), 65536, 0):
                    if proc.poll() is not None or time.monotonic() > deadline:
                        raise RuntimeError(os.pread(log.fileno(), 65536, 0))
                    time.sleep(.1)
                response(case, port)
                proc.terminate()
            _, status, usage = os.wait4(proc.pid, 0)
            proc.returncode = os.waitstatus_to_exitcode(status)
        finally:
            if proc.poll() is None:
                proc.kill()
                proc.wait()
        log.seek(0)
        lines = log.read().decode().splitlines()
    assert proc.returncode == (-15 if case == "http" else 0), lines
    phases = {}
    diagnostics, stdout = [], []
    for line in lines:
        if line.startswith("LINK_PHASE "):
            _, group, _, *values = line.split()
            sums = phases.setdefault(group, [0] * len(values))
            phases[group] = [a + int(b) for a, b in zip(sums, values)]
        elif line.startswith("RESOLUTION "):
            counters = json.loads(line.split(" ", 1)[1])
        elif line.startswith("warning:"):
            diagnostics.append(line)
        elif line != f"LISTENING {port}":
            stdout.append(line)
    assert stdout == ([] if case == "http" else EXPECTED[case].splitlines()), stdout
    assert set(phases) == {"total", "typed"}
    return dict(case=case, engine=engine, signature=signature, phases=phases,
                counters=counters, peak_rss_bytes=usage.ru_maxrss, diagnostics=diagnostics)


def main(args):
    with args.results.open("x") as out, tempfile.TemporaryDirectory() as work:
        def save(row):
            print(json.dumps(row), file=out, flush=True)

        save(dict(executable_sha256=sha(args.codegen), host_sha256=sha(args.host),
                  phase_columns=["cpu_ns", "elapsed_ns", "alloc_calls", "requested_bytes"],
                  counters=["full_requests", "stack_effect_requests", "borrowed_candidates",
                            "function_clones", "nonempty_body_clones", "instructions_cloned",
                            "stack_effect_resolution_cpu_ns"] + (
                                ["flow_borrowed", "flow_materialized", "flow_resolution_cpu_ns"]
                                if args.argument_flow else [])))
        for case in ("entry", "collections", "reflection", "http"):
            dirs = [Path(work) / str(i) for i in range(2)]
            for directory in dirs:
                directory.mkdir(exist_ok=True)
            for engine in ("eager", "lazy"):
                for r in range(1 if case == "http" else 2):
                    first = bool((r + (engine == "lazy")) % 2)
                    pair = []
                    for signature in (first, not first):
                        row = trial(args, case, engine, signature, dirs[int(signature)])
                        save(dict(repeat=r + 1, **row))
                        pair.append(row)
                        print(case, engine, signature, r, flush=True)
                    assert pair[0]["diagnostics"] == pair[1]["diagnostics"]
                    hashes = {}
                    for name in ("selected.json", "report.json"):
                        assert filecmp.cmp(dirs[0]/name, dirs[1]/name, shallow=False)
                        hashes[name] = sha(dirs[0]/name)
                    save(dict(case=case, engine=engine, repeat=r + 1, hashes=hashes))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    for key in ("out", "sdk", "codegen", "host", "results"):
        parser.add_argument("--" + key, type=Path, required=True)
    parser.add_argument("--argument-flow", action="store_true",
                        help="compare flow borrowing with stack-effect borrowing enabled in both policies")
    main(parser.parse_args())
