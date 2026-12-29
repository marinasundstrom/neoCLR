"""Measure one private ShippingQuotes process. Run each build serially on macOS."""
import argparse
import http.client
import json
import os
from pathlib import Path
import socket
import subprocess
from threading import Event, Thread
import time


def rss(pid):
    row = subprocess.check_output(["/bin/ps", "-o", "rss=", "-p", str(pid)], text=True)
    return int(row.strip())


def verify(port, path, marker, data=None):
    connection = http.client.HTTPConnection("127.0.0.1", port, timeout=180)
    try:
        connection.request("POST" if data else "GET", path, data, {
            "Content-Type": "application/x-www-form-urlencoded", "Accept-Language": "en-US",
        })
        response = connection.getresponse()
        assert response.status == 200 and marker in response.read(), path
    finally:
        connection.close()


def measure(args):
    with socket.socket() as check:
        check.bind(("127.0.0.1", args.port))
    with args.log.open("wb") as stream:
        process = subprocess.Popen(args.command, stdout=stream, stderr=stream,
                                   env=dict(os.environ, NEOCLR_JIT_LAZY=str(int(args.engine == "lazy"))))
    stop = Event()
    peaks = {}
    started = time.monotonic()
    def sample():
        while not stop.is_set() and process.poll() is None:
            current = rss(process.pid)
            log = args.log.read_text()
            starts = log.count("PROFILE_RSS pass_start")
            ends = log.count("PROFILE_RSS pass_end")
            if "LISTENING http://" in log:
                phase = "serving"
            elif "PROFILE_RSS link_complete" in log:
                phase = "post_link"
            elif starts > ends:
                phase = f"pass_{starts}"
            else:
                phase = f"before_pass_{starts + 1}" if starts < 2 else "finishing_link"
            if phase not in peaks or current > peaks[phase]["rss_kib"]:
                peaks[phase] = {"rss_kib": current, "elapsed_s": round(time.monotonic() - started, 2)}
            stop.wait(1)

    sampler = Thread(target=sample)
    sampler.start()
    try:
        deadline = time.monotonic() + 3600
        while True:
            log = args.log.read_text()
            answers = [s for s in log.splitlines() if s.startswith("PROFILE_ANSWER ")]
            # The timing-only binary emits four bins at the end of each pass.
            # Both passes precede native compilation on this shipping workload.
            if len(answers) == 8:
                return dict(probe=answers)
            if "LISTENING http://" in log:
                break
            if process.poll() is not None or time.monotonic() > deadline:
                raise RuntimeError(f"server unavailable; see {args.log}")
            time.sleep(.1)
        milestones = {"listener": rss(process.pid)}
        verify(args.port, "/", b"Parcel quote")
        milestones["page"] = rss(process.pid)
        verify(args.port, "/quote", b"120.00", "country=SE&weight=2.5")
        milestones["quote"] = rss(process.pid)
        stop.set()
        sampler.join()
        return dict(serving_rss_kib=milestones, sampled_peaks=peaks,
                    probe=[s for s in args.log.read_text().splitlines() if s.startswith("PROFILE_")])
    finally:
        stop.set()
        sampler.join()
        if process.poll() is None:
            process.terminate()
            process.wait()


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("engine", choices=["eager", "lazy"])
    parser.add_argument("port", type=int)
    parser.add_argument("log", type=Path)
    parser.add_argument("command", nargs=argparse.REMAINDER)
    args = parser.parse_args()
    if args.command[:1] == ["--"]:
        args.command = args.command[1:]
    print(json.dumps(measure(args), indent=2))
