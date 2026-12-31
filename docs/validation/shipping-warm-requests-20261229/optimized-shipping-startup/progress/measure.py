"""Measure application-owned output and the first two complete responses on loopback."""
import argparse
import json
import os
from pathlib import Path
import selectors
import subprocess
import sys
import time
from types import SimpleNamespace

repo = Path(__file__).resolve().parents[5]
sys.path.insert(0, str(repo / "benchmarks/execution/managed-startup"))
from run import command, port_number, process_sample, response, sha

def measure(args):
    port = port_number()
    config = SimpleNamespace(out=args.suite.resolve(), sdk=args.sdk.resolve(),
                             host=args.host.resolve(), codegen=args.binary.resolve())
    argv, env = command(config, "http", "lazy", port)
    inputs = {Path(f).name: sha(Path(f)) for f in argv if Path(f).is_file()}
    rows = {}
    start = time.monotonic_ns()
    proc = subprocess.Popen(argv, env=env, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
    def mark(name):
        elapsed = (time.monotonic_ns() - start) / 1e9
        rows[name] = dict(elapsed_s=elapsed, **process_sample(proc.pid))
    try:
        # Keep stdout distinct from runtime diagnostics. These lines are written by Main.
        with selectors.DefaultSelector() as selector:
            selector.register(proc.stdout, selectors.EVENT_READ)
            pending = b""
            for name, line in (("first_application_output", b"STARTING"), ("routes_registered", b"ROUTES READY"),
                               ("listener", f"LISTENING {port}".encode())):
                while b"\n" not in pending:
                    if not selector.select(timeout=600):
                        raise RuntimeError(f"Timed out waiting for {name}")
                    block = os.read(proc.stdout.fileno(), 4096)
                    if not block:
                        raise RuntimeError(f"Application ended before {name}: {proc.stderr.read()[-2000:]!r}")
                    pending += block
                actual, pending = pending.split(b"\n", 1)
                assert actual.rstrip(b"\r") == line, (actual, line)
                mark(name)
        for name in ("first_verified_response", "second_verified_response"):
            response("http", port)
            mark(name)
        print(json.dumps(dict(inputs=inputs, milestones=rows, expected="Hello, Ada!"), indent=2))
    finally:
        if proc.poll() is None:
            proc.terminate()
        proc.wait(timeout=20)

if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("binary","host","suite","sdk"):
        parser.add_argument("--"+name, type=Path, required=True)
    measure(parser.parse_args())
