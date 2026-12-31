"""Measure application output and verify the cold helper events on loopback."""

import argparse
from collections import Counter
from concurrent.futures import ThreadPoolExecutor
from threading import Barrier
import json
from pathlib import Path
import subprocess
import sys
import time
from types import SimpleNamespace

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from run import command, port_number, process_sample, response, sha

FIRST = "FIRST_CALL "
ORDINARY = "OrdinarySuffix []"
CLOSED = "ClosedIdentity [String]"
UNUSED = "ClosedIdentity [Int32]"


def run(args):
    port = port_number()
    config = SimpleNamespace(
        out=args.suite.resolve(),
        sdk=args.sdk.resolve(),
        host=args.host.resolve(),
        codegen=args.binary.resolve(),
    )
    argv, env = command(config, "http", "lazy", port)
    if args.experiment:
        env["NEOCLR_EXPERIMENT_FIRST_CALL"] = "OrdinarySuffix,ClosedIdentity"
    if args.counts:
        env["NEOCLR_FIRST_CALL_COUNTS"] = "1"
    if args.descriptors:
        env["NEOCLR_VERIFIED_IDENTITY_DESCRIPTOR"] = "1"
    fingerprint = {Path(f).name: sha(Path(f)) for f in argv if Path(f).is_file()}
    rows = {}
    start = time.monotonic()
    with args.log.open("xb") as log:
        proc = subprocess.Popen(argv, env=env, stdout=log, stderr=subprocess.STDOUT)

    def mark(name, boundary=None):
        elapsed = time.monotonic() - start
        lines = args.log.read_text().splitlines()
        if boundary is not None:
            lines = lines[: lines.index(boundary.decode()) + 1]
        events = [line[len(FIRST) :] for line in lines if line.startswith(FIRST)]
        rows[name] = dict(elapsed_s=elapsed, events=events, **process_sample(proc.pid))
        if args.counts:

            def numbers(prefix):
                return [
                    int(line.split()[-1]) for line in lines if line.startswith(prefix)
                ]

            rows[name]["selected"] = numbers("SELECTED_COUNT ")[-1]
            rows[name]["compiled"] = numbers("COMPILED_COUNT ")[-1]
            rows[name]["specialization_passes"] = [
                dict(
                    (k, int(v))
                    for k, v in (part.split("=") for part in line.split()[1:])
                )
                for line in lines
                if line.startswith("LINK_COUNTS ")
            ]
            rows[name]["identity_materializations"] = [
                line.split(maxsplit=2)[2]
                for line in lines
                if line.startswith("DESCRIPTOR_MATERIALIZE ")
            ]
            if args.descriptors:
                assert all(
                    row["descriptors"] == 2
                    for row in rows[name]["specialization_passes"]
                )
                assert rows[name]["identity_materializations"] == (
                    ["[String]"]
                    if name
                    in ("first_response", "second_response", "both_cold_clients")
                    else []
                )
        return Counter(events)

    expected = Counter()
    if args.experiment:
        expected.update("descriptor " + target for target in (ORDINARY, CLOSED, UNUSED))
    try:
        if args.invalid:
            assert proc.wait(timeout=600) != 0
            lines = args.log.read_text().splitlines()
            assert lines and all(
                line not in ("STARTING", "ROUTES READY")
                and not line.startswith(("LISTENING ", FIRST))
                for line in lines
            )
            return dict(
                inputs=fingerprint, exit_code=proc.returncode, diagnostics=lines
            )
        with args.log.open("rb") as stream:
            markers = (
                (b"STARTING", "first_log"),
                (b"ROUTES READY", "routes"),
                (f"LISTENING {port}".encode(), "listener"),
            )
            if args.counts:
                markers = ((b"COMPILED_COUNT 1", "entry_body_published"),) + markers
            for marker, key in markers:
                while True:
                    pos = stream.tell()
                    line = stream.readline()
                    if line.endswith(b"\n"):
                        if line.rstrip() == marker:
                            break
                        continue
                    stream.seek(pos)
                    if proc.poll() is not None or time.monotonic() - start > 600:
                        raise RuntimeError(
                            f"Missing {key}: {args.log.read_text()[-2500:]}"
                        )
                    time.sleep(0.005)
                assert mark(key, marker) == expected
        if args.experiment:
            for event in ("resolve", "publish"):
                expected.update(event + " " + target for target in (ORDINARY, CLOSED))
        if args.race:
            start_together = Barrier(2)

            def request():
                start_together.wait(timeout=10)
                response("http", port)

            with ThreadPoolExecutor(max_workers=2) as pool:
                clients = [pool.submit(request) for _ in range(2)]
                for client in clients:
                    client.result(timeout=120)
            assert mark("both_cold_clients") == expected
            return dict(inputs=fingerprint, milestones=rows, response="Hello, Ada!")
        for key in ("first_response", "second_response"):
            response("http", port)
            assert mark(key) == expected, rows[key]
        return dict(inputs=fingerprint, milestones=rows, response="Hello, Ada!")
    finally:
        if proc.poll() is None:
            proc.terminate()
        proc.wait(timeout=20)


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    for key in ("suite", "sdk", "host", "binary", "log"):
        p.add_argument("--" + key, type=Path, required=True)
    p.add_argument("--counts", action="store_true")
    p.add_argument("--descriptors", action="store_true")
    p.add_argument("--experiment", action="store_true")
    p.add_argument("--invalid", action="store_true")
    p.add_argument("--race", action="store_true")
    print(json.dumps(run(p.parse_args()), indent=2))
