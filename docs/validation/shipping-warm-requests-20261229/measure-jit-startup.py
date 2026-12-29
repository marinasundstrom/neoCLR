"""Measure one private ShippingQuotes launch and its first-use and warm routes."""
import argparse
from concurrent.futures import ThreadPoolExecutor
from http.client import HTTPConnection
import json
import os
import signal
import socket
import sys
from statistics import median
import subprocess
from threading import Event
import time


def request(port, path, media, marker, body=None, sent=None):
    connection = HTTPConnection("127.0.0.1", port, timeout=180)
    try:
        headers = {"Accept": media, "Accept-Language": "en-US", "Connection": "close"}
        if body is not None:
            headers["Content-Type"] = "application/x-www-form-urlencoded"
        start = time.monotonic()
        connection.request("POST" if body else "GET", path, body=body, headers=headers)
        if sent:
            sent.set()
        with connection.getresponse() as response:
            data = response.read()
            if response.status != 200 or marker not in data:
                raise RuntimeError(f"{path} returned {response.status} or unexpected content")
        return (time.monotonic() - start) * 1000
    finally:
        if sent:
            sent.set()
        connection.close()


def measure(port, process, start):
    deadline = start + 3600
    while process.poll() is None and time.monotonic() < deadline:
        try:
            home = request(port, "/", "text/html", b"Parcel quote")
            break
        except ConnectionRefusedError:
            time.sleep(.25)
    else:
        raise RuntimeError(f"server exited ({process.poll()}) or missed launch deadline")
    first_reply = time.monotonic() - start

    def quote():
        return request(port, "/quote", "text/html", b"120.00", b"country=SE&weight=2.5")

    first_quote = quote()
    warm = [quote() for _ in range(20)]
    control = [request(port, "/", "text/html", b"Parcel quote") for _ in range(5)]
    url = "/api/shipment?grams=1250"
    sent = Event()
    with ThreadPoolExecutor(max_workers=1) as pool:
        cold = pool.submit(request, port, url, "application/json", b"1.25", sent=sent)
        sent.wait()
        time.sleep(.025)
        pending = not cold.done()
        overlap = request(port, "/", "text/html", b"Parcel quote")
        first_shipment = cold.result()
    return dict(first_reply_s=first_reply, home_ms=home, first_quote_ms=first_quote,
                warm_quote_ms=warm, warm_median_ms=median(warm), warm_p95_ms=sorted(warm)[18],
                warm_home_control_ms=control, cold_pending_at_home_start=pending,
                overlapping_home_ms=overlap, first_shipment_json_ms=first_shipment,
                second_shipment_json_ms=request(port, url, "application/json", b"1.25"))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("mode", choices=["eager", "lazy"])
    parser.add_argument("port", type=int)
    parser.add_argument("command", nargs=argparse.REMAINDER)
    args = parser.parse_args()
    command = args.command
    if command[:1] == ["--"]:
        command = command[1:]
    if not command:
        parser.error("supply the command to launch the server on the given private port")
    with socket.socket() as probe:
        probe.bind(("127.0.0.1", args.port))
    start = time.monotonic()
    process = subprocess.Popen(command, env=dict(os.environ, NEOCLR_JIT_LAZY=str(int(args.mode == "lazy"))),
                               start_new_session=True, stdout=sys.stderr)
    try:
        print(json.dumps(measure(args.port, process, start), indent=2))
    finally:
        if process.poll() is None:
            os.killpg(process.pid, signal.SIGTERM)
            try:
                process.wait(timeout=10)
            except subprocess.TimeoutExpired:
                os.killpg(process.pid, signal.SIGKILL)
                process.wait()
