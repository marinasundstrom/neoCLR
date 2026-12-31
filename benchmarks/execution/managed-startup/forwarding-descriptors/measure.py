"""Measure the generic forwarding frontier on a fresh local HTTP server."""

import argparse
import http.client
import json
from pathlib import Path
import subprocess
import sys
import time

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from run import command, port_number, process_sample, sha

ASSEMBLY = '["http","1.0.0.0","","","0"]'
HELPERS = {"Forward", "ChooseFirst", "ChooseLast", "Pick"}


def request(port, name, expected):
    connection = http.client.HTTPConnection("127.0.0.1", port, timeout=120)
    try:
        connection.request("GET", "/hello/" + name)
        reply = connection.getresponse()
        body = reply.read()
        assert (reply.status, body) == (200, expected.encode()), (reply.status, body)
    finally:
        connection.close()


def run(args):
    port = port_number()
    argv, env = command(args, "http", "lazy", port)
    env["NEOCLR_FORWARD_FRONTIER"] = args.policy + "|" + ASSEMBLY
    env["NEOCLR_FIRST_CALL_COUNTS"] = "1"
    result = {
        "policy": args.policy,
        "inputs": {Path(a).name: sha(Path(a)) for a in argv if Path(a).is_file()},
    }
    start = time.monotonic()
    with args.log.open("xb") as stream:
        process = subprocess.Popen(
            argv, env=env, stdout=stream, stderr=subprocess.STDOUT
        )
    try:
        if args.invalid or args.policy in ("cut", "rows"):
            status = process.wait(timeout=600)
            lines = args.log.read_text().splitlines()
            assert status != 0 and not any(
                l.startswith(
                    ("STARTING", "LISTENING", "SELECTED_COUNT", "COMPILED_COUNT")
                )
                for l in lines
            )
            assert lines[-1].startswith("neoclr-codegen:"), lines[-5:]
            return dict(
                result,
                error=lines[-1],
                exit_status=status,
                elapsed=time.monotonic() - start,
                frontier=[
                    l for l in lines if l.startswith(("FRONTIER", "LINK_COUNTS"))
                ],
            )

        stages = {}

        def mark(name, end=None):
            lines = args.log.read_text().splitlines()
            if end is not None:
                lines = lines[: lines.index(end) + 1]
            mapping = {}
            published = []
            for line in lines:
                if line.startswith("FRONTIER selected "):
                    _, _, index, method, arguments = line.split(maxsplit=4)
                    mapping[int(index)] = (method, tuple(json.loads(arguments)))
                if line.startswith("FRONTIER publish "):
                    index = int(line.rsplit(" ", 1)[1])
                    if index in mapping:
                        published.append(mapping[index])
            watched = [(m, a) for m, a in published if m in HELPERS]
            assert len(set(watched)) == len(watched)
            assert all(a == ("String",) for m, a in watched)
            stages[name] = dict(
                elapsed=time.monotonic() - start,
                **process_sample(process.pid),
                prepared_entries=int(
                    next(
                        l.split()[-1] for l in lines if l.startswith("SELECTED_COUNT ")
                    )
                ),
                compiled=sum(l.startswith("FRONTIER publish ") for l in lines),
                published=[m for m, _ in watched],
            )

        with args.log.open() as stream:
            for marker, key in [
                ("COMPILED_COUNT 1", "entry"),
                ("STARTING", "first_log"),
                ("ROUTES READY", "routes"),
                (f"LISTENING {port}", "listener"),
            ]:
                while True:
                    pos = stream.tell()
                    line = stream.readline()
                    if line.endswith("\n"):
                        if line.rstrip() == marker:
                            break
                        continue
                    stream.seek(pos)
                    if process.poll() is not None or time.monotonic() - start > 600:
                        raise RuntimeError(args.log.read_text()[-1500:])
                    time.sleep(0.005)
                mark(key, marker)
                assert not stages[key]["published"]
        for key, name, expected in [
            ("first_response", "Ada", "Hello, Ada!"),
            ("repeat", "Ada", "Hello, Ada!"),
            ("other_branch", "Lin", "Hello, other!"),
        ]:
            request(port, name, expected)
            mark(key)
            required = {"Forward", "Pick", "ChooseFirst"}
            if key == "other_branch":
                required.add("ChooseLast")
            assert set(stages[key]["published"]) == required, stages[key]
        return dict(
            result,
            stages=stages,
            frontier=[
                l
                for l in args.log.read_text().splitlines()
                if l.startswith(("FRONTIER ", "LINK_COUNTS"))
                and not l.startswith("FRONTIER publish")
            ],
        )
    finally:
        if process.poll() is None:
            process.terminate()
        process.wait(timeout=20)


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    for key in ("out", "sdk", "host", "codegen", "log"):
        p.add_argument("--" + key, type=Path, required=True)
    p.add_argument(
        "--policy", choices=("cut", "rows", "resume", "observe"), required=True
    )
    p.add_argument("--invalid", action="store_true")
    print(json.dumps(run(p.parse_args()), indent=2))
