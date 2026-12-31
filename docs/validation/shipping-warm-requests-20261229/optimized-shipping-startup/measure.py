"""Measure one fresh macOS Shipping LazyJIT launch and challenge the query after the quote."""
import argparse
import hashlib
import html
import re
import http.client
import json
import os
from pathlib import Path
import struct
import socket
import subprocess
import sys
import time

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "implementation-row-reuse/shipping"))
from qualify import digest, process_sample


def verify(port, quote):
    client = http.client.HTTPConnection("127.0.0.1", port, timeout=180)
    try:
        client.request("POST" if quote else "GET", "/quote" if quote else "/",
                       "country=SE&weight=2.5" if quote else None,
                       {"Accept-Language": "en-US", "Content-Type": "application/x-www-form-urlencoded"})
        response = client.getresponse()
        body = response.read()
        assert response.status == 200 and "text/html" in response.getheader("Content-Type","")
        if quote:
            prices = re.findall(r"<strong>([^<]*)</strong>", " ".join(html.unescape(body.decode()).split()))
            assert "SEK 120.00" in prices or "120.00 SEK" in prices, prices
        else:
            assert b"Parcel quote" in body and b'action="/quote"' in body
        return hashlib.sha256(body).hexdigest()
    finally:
        client.close()


def run(args):
    with args.manifest.open() as stream:
        expected = json.loads(stream.readline())["inputs"]
    command = json.loads(args.command.read_text())
    actual = {Path(p).name: digest(Path(p)) for p in command[1:] if Path(p).is_file()}
    assert actual == expected and len(actual) == 26
    with socket.socket() as sock:
        sock.bind(("127.0.0.1", 0))
        port = sock.getsockname()[1]
    command[0] = str(args.binary.resolve())
    assert command[-4::2] == ["--jit-entry-argument"] * 2
    command[-3] = str(port)
    output = args.out.resolve()
    output.mkdir()
    log = output / "profile.log"
    marker = output / "reverse"
    env = {k: v for k, v in os.environ.items() if not k.startswith(("NEOCLR_", "PAIR_", "HELPER_", "CATALOGUE_"))}
    env.pop("SHIPPING_DEMO_PASSWORD", None)
    env.update(NEOCLR_JIT_LAZY="1", PAIR_POLICY=args.policy, PAIR_REVERSE_MARKER=str(marker))
    if args.engine == "eager":
        del env["NEOCLR_JIT_LAZY"]
    if args.audit:
        env["CATALOGUE_AUDIT"] = "1"
    env.update(RC_ROW_REUSE="1",RC_LIGHT="1")
    if args.traffic:
        env.update(STARTUP_COUNTS_FILE=str(output/"counters"),STARTUP_PLAN_DIR=str(output))
    env["HELPER_AUDIT"] = str(output / "selected.json")
    result = dict(engine=args.engine, policy=args.policy, executable=digest(args.binary), inputs=actual, milestones={})
    with log.open("xb") as sink:
        start = time.monotonic()
        child = subprocess.Popen(command, cwd=args.cwd, env=env, stdout=sink, stderr=sink)

    def milestone(name, value):
        elapsed = time.monotonic() - start
        utc=time.time_ns()
        allocation=list(struct.unpack("=QQ",(output/"counters").read_bytes())) if args.traffic else None
        result["milestones"][name] = dict(utc_ns=utc, allocation=allocation,elapsed_s=elapsed, **process_sample(child.pid),
                                          verified=value, log_bytes=log.stat().st_size)

    try:
        with log.open("rb") as stream:
            while True:
                offset = stream.tell()
                line = stream.readline()
                if line.startswith(b"LISTENING ") and line.endswith(b"\n"):
                    break
                if not line.endswith(b"\n"):
                    stream.seek(offset)
                    if child.poll() is not None or time.monotonic() - start >= 1800:
                        raise RuntimeError(f"No listener; see {log}")
                    time.sleep(.05)
        milestone("listener", True)
        milestone("page", verify(port, False))
        if args.challenge:
            # The first quote resolves its rates service once. Later requests reuse it.
            marker.touch()
            client = http.client.HTTPConnection("127.0.0.1", port, timeout=60)
            try:
                client.request("POST", "/quote", "country=SE&weight=2.5",
                               {"Accept-Language": "en-US", "Content-Type": "application/x-www-form-urlencoded"})
                after_page = result["milestones"]["page"]["log_bytes"]
                deadline = time.monotonic() + 60
                while time.monotonic() < deadline:
                    rows = log.read_bytes()[after_page:].splitlines()
                    if any(row.startswith(b"PAIR ") and len(row.split()) == 5
                           and row.split()[3] == b"0" for row in rows):
                        break
                    if child.poll() is not None:
                        break
                    time.sleep(.02)
            finally:
                client.close()
        else:
            milestone("quote", verify(port, True))
        lines = log.read_bytes()
        for stage in result["milestones"].values():
            stage["queries"] = [list(map(int, row.split()[1:])) for row in
                                lines[:stage["log_bytes"]].splitlines() if row.startswith(b"PAIR ")]
        if args.challenge:
            result["challenge"] = [list(map(int, row.split()[1:])) for row in
                                   lines[result["milestones"]["page"]["log_bytes"]:].splitlines()
                                   if row.startswith(b"PAIR ")]
            assert any(row[2] == 0 for row in result["challenge"])
        prep, = [l.split() for l in lines.splitlines() if l.startswith(b"PREP ")]
        result["deferred"] = prep[1] == b"true"
        assert result["deferred"] == (args.policy in ("pair","compact"))
        result["descriptors"], result["prep_cpu_ns"] = map(int, prep[2:])
        for key in ("PAIR_ROOT_CPU", "CLONE_MALLOC_DELTA", "HANDLE_MALLOC_DELTA", "OWNED", "REMAP_CPU", "ALL_PAIRS"):
            result[key] = [list(map(int,l.split()[1:])) for l in lines.splitlines() if l.startswith(key.encode()+b" ")]
        result["warnings"] = [s for s in lines.decode().splitlines() if s.startswith("warning:")]
        result["selected"] = digest(output / "selected.json")
        result["tokens"] = digest(output / "selected.tokens.json")
        child.terminate()
        _, status, usage = os.wait4(child.pid, 0)
        child.returncode = os.waitstatus_to_exitcode(status)
        result["peak_rss_bytes"] = usage.ru_maxrss  # macOS wait4 reports bytes.
        (output / "run.json").write_text(json.dumps(result, indent=2) + "\n")
    finally:
        if child.poll() is None:
            child.terminate()
            try:
                child.wait(timeout=15)
            except subprocess.TimeoutExpired:
                child.kill()
                child.wait()


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    for key in ["manifest", "command", "cwd", "binary", "out"]:
        parser.add_argument("--" + key, type=Path, required=True)
    parser.add_argument("--policy", choices=["eager", "pair", "compact"], required=True)
    parser.add_argument("--traffic",action="store_true")
    parser.add_argument("--challenge", action="store_true")
    parser.add_argument("--audit", action="store_true")
    parser.add_argument("--engine", choices=["eager","lazy"], default="lazy")
    run(parser.parse_args())
