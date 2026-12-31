"""Measure the generic forwarding frontier on a fresh local HTTP server."""

import argparse
import http.client
import json
import statistics
from runtime_profile import snapshot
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
    if args.policy == "demand":
        env["NEOCLR_DEMAND_METHODS"] = "1"
    else:
        env["NEOCLR_FORWARD_FRONTIER"] = args.policy + "|" + ASSEMBLY
    if args.entry_audit:
        if args.policy != "demand":
            raise ValueError("the entry audit requires the admission policy")
        env["NEOCLR_AUDIT_ENTRY_DECLARATIONS"] = "1"
    env["NEOCLR_FIRST_CALL_COUNTS"] = "1"
    result = {
        "policy": args.policy,
        "inputs": {Path(a).name: sha(Path(a)) for a in argv if Path(a).is_file()},
    }
    counts_file = None
    if args.runtime_profile == "traffic":
        counts_file = args.log.with_suffix(".counters")
        env["STARTUP_COUNTS_FILE"] = str(counts_file)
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
            if args.invalid:
                assert not any(l.startswith(("JIT_ADMISSION ", "FRONTIER ", "JIT_PREP ", "LINK_COUNTS ")) for l in lines)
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
            events = {}
            for line in lines:
                if line.startswith("JIT_ADMISSION "):
                    _, event, _, method, arg = line.split()
                    events.setdefault(event, []).append((method, arg))
            if args.policy == "demand":
                assert len(events["admit"]) == 2 * len(HELPERS)
                assert set(events["admit"]) == {(m, a) for m in HELPERS for a in ("Int32", "String")}
                published = [(m, (a,)) for m, a in events.get("publish", [])]
                for event in ("materialize", "analysis", "frame"):
                    assert sorted(events.get(event, [])) == sorted(events.get("publish", [])), (name, events)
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
                compiled=sum(l.startswith("COMPILED_COUNT ") for l in lines),
                admission={event: len(methods) for event, methods in events.items()},
                published=[m for m, _ in watched],
            )

            if args.runtime_profile:
                observation, phases = snapshot(lines, counts_file)
                stages[name]["runtime"] = observation
                if name == "entry":
                    result["pre_entry"] = phases
            if args.gc_sample:
                collections = [
                    tuple(map(int, line.split()[1:]))
                    for line in lines if line.startswith("HEAP_COLLECTION ")
                ]
                assert all(status == 0 for _, _, _, status in collections)
                stages[name]["gc"] = dict(
                    collections=len(collections),
                    elapsed_ns=sum(row[0] for row in collections),
                    thread_cpu_ns=sum(row[1] for row in collections),
                    longest_ns=max((row[0] for row in collections), default=0),
                    reclaimed_bytes=sum(row[2] for row in collections),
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
                        if line.startswith("ENTRY_DECLARATIONS "):
                            result["entry_audit"] = json.loads(line.split(" ", 1)[1])
                            result["entry_audit"]["observed_seconds"] = time.monotonic() - start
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
            ("repeat_other", "Lin", "Hello, other!"),
        ]:
            request(port, name, expected)
            mark(key)
            required = {"Forward", "Pick", "ChooseFirst"}
            if key in ("other_branch", "repeat_other"):
                required.add("ChooseLast")
            assert set(stages[key]["published"]) == required, stages[key]
            if args.policy == "demand":
                assert stages[key]["admission"]["edge"] == len(required)
        if args.entry_audit:
            facts = result["entry_audit"]
            assert facts["callee_instructions"] == 0 and facts["source_instructions_removed"] > 0
            assert len(facts["subjects"]) >= 2 and sum(s["entry"] for s in facts["subjects"]) == 1
        if args.gc_sample:
            durations = []
            for _ in range(20):
                for name, expected in (("Ada", "Hello, Ada!"), ("Lin", "Hello, other!")):
                    before = time.monotonic_ns()
                    request(port, name, expected)
                    durations.append(time.monotonic_ns() - before)
            result["warm_latency_ns"] = dict(median=statistics.median(durations),
                p95=sorted(durations)[37], maximum=max(durations), requests=len(durations))
            mark("forty_warm_requests")
        return dict(
            result,
            stages=stages,
            frontier=[
                l
                for l in args.log.read_text().splitlines()
                if l.startswith(("FRONTIER ", "LINK_COUNTS", "JIT_PREP", "JIT_GC"))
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
        "--policy", choices=("cut", "rows", "resume", "observe", "demand"), required=True
    )
    p.add_argument("--entry-audit", action="store_true")
    p.add_argument("--runtime-profile", choices=("time", "traffic"), help="requires the phase-profile build")
    p.add_argument("--gc-sample", action="store_true", help="collect timed host GC events and exercise 40 warm requests")
    p.add_argument("--invalid", action="store_true")
    print(json.dumps(run(p.parse_args()), indent=2))
