"""Profile one private ShippingQuotes process built with the compilation probes."""
import argparse
import hashlib
from http.client import HTTPConnection
import json
import os
from pathlib import Path
import re
import signal
import socket
import subprocess
import time


def request(port, quote):
    connection = HTTPConnection("127.0.0.1", port, timeout=180)
    try:
        headers = {"Accept-Language": "en-US", "Connection": "close"}
        if quote:
            headers["Content-Type"] = "application/x-www-form-urlencoded"
            connection.request("POST", "/quote", "country=SE&weight=2.5", headers)
        else:
            connection.request("GET", "/", headers=headers)
        with connection.getresponse() as response:
            marker = b"120.00" if quote else b"Parcel quote"
            if response.status != 200 or marker not in response.read():
                raise RuntimeError(f"Unexpected shipping response, HTTP {response.status}")
    finally:
        connection.close()


def run(mode, port, log, command):
    env = os.environ.copy()
    env.pop("NEOCLR_JIT_LAZY", None)
    if mode == "lazy":
        env["NEOCLR_JIT_LAZY"] = "1"
    with socket.socket() as check:
        check.bind(("127.0.0.1", port))
    # Parent markers and child events use the same append-only log. Snapshot
    # at the app's listener message without making an HTTP readiness request.
    log.touch(exist_ok=False)
    with log.open("ab", buffering=0) as writer, log.open("rb") as reader:
        proc = subprocess.Popen(command, env=env, stdout=writer, stderr=subprocess.STDOUT,
                                start_new_session=True)
        try:
            deadline = time.monotonic() + 2700
            pending = b""
            marker = f"LISTENING http://127.0.0.1:{port}\n".encode()
            while marker not in pending:
                if proc.poll() is not None or time.monotonic() > deadline:
                    raise RuntimeError(f"Listener failed to start. See {log}")
                pending = pending[-len(marker):] + reader.read()
                if marker not in pending:
                    time.sleep(.05)
            for i in range(1, 101):
                request(port, quote=(i % 2 == 0))
                stage = {1: "first_page", 2: "first_quote", 100: "request_100"}.get(i)
                if stage:
                    writer.write(f"JIT_MARK {stage}\n".encode())
        finally:
            if proc.poll() is None:
                os.killpg(proc.pid, signal.SIGTERM)
            try:
                proc.wait(timeout=10)
            except subprocess.TimeoutExpired:
                os.killpg(proc.pid, signal.SIGKILL)
                proc.wait()


def summarize(mode, port, log):
    categories = ("body", "trampoline", "helper")
    totals = {k: dict(count=0, cpu_ns=0, code_bytes=0) for k in categories}
    stages = {}
    seen = set()
    body_ids = set()
    trampoline_ids = set()
    for line in log.read_text().splitlines():
        if line.startswith("JIT_COMPILE "):
            _, symbol, cpu, size = line.split()
            if symbol in seen:
                raise ValueError(f"Duplicate compiled symbol {symbol}")
            seen.add(symbol)
            named = re.fullmatch(r"neoclr_(value|lazy_body)_(\d+)", symbol)
            category = "helper"
            if named:
                prefix, index = named.groups()
                if mode == "eager" and prefix != "value":
                    raise ValueError(f"Unexpected eager symbol {symbol}")
                category = "trampoline" if mode == "lazy" and prefix == "value" else "body"
                (trampoline_ids if category == "trampoline" else body_ids).add(int(index))
            row = totals[category]
            row["count"] += 1
            row["cpu_ns"] += int(cpu)
            row["code_bytes"] += int(size)
        elif line.startswith("JIT_MARK ") or line == f"LISTENING http://127.0.0.1:{port}":
            stage = line.split()[1] if line.startswith("JIT_MARK ") else "listener"
            if stage in stages:
                raise ValueError(f"Duplicate milestone {stage}")
            stages[stage] = {k: v.copy() for k, v in totals.items()}
    if list(stages) != ["link_complete", "managed_host_entry", "listener", "first_page",
                        "first_quote", "request_100"]:
        raise ValueError(f"Incomplete or unordered milestones: {list(stages)}")
    if mode == "lazy" and not body_ids <= trampoline_ids:
        raise ValueError("Missing trampoline for compiled body")
    inventory = sorted(trampoline_ids if mode == "lazy" else body_ids)
    if not inventory:
        raise ValueError("Missing selected methods")
    inventory_hash = hashlib.sha256(json.dumps(inventory).encode()).hexdigest()
    return dict(mode=mode, selected_method_ids_sha256=inventory_hash, stages=stages)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("mode", choices=("eager", "lazy"))
    parser.add_argument("port", type=int)
    parser.add_argument("log", type=Path)
    parser.add_argument("command", nargs=argparse.REMAINDER)
    args = parser.parse_args()
    command = args.command[1:] if args.command[:1] == ["--"] else args.command
    if not command:
        parser.error("supply the private server command")
    run(args.mode, args.port, args.log, command)
    print(json.dumps(summarize(args.mode, args.port, args.log), indent=2))
