"""Qualify two MSVC HTTP hosts linked to one Shipping object against a seeded database."""
import argparse
from collections import Counter
from concurrent.futures import ThreadPoolExecutor
import hashlib
import http.client
import json
import math
from pathlib import Path
import runpy
import socket
import statistics
import subprocess
import time


def digest(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def request(port):
    connection = http.client.HTTPConnection("127.0.0.1", port, timeout=90)
    start = time.perf_counter()
    try:
        connection.request("POST", "/quote", "country=SE&weight=2.5", {
            "Content-Type": "application/x-www-form-urlencoded",
            "Accept-Language": "en-US", "Connection": "close"})
        response = connection.getresponse()
        body = response.read()
        status = str(response.status)
        if response.status == 200 and "<strong>SEK 120.00</strong>" not in body.decode().replace("\xa0", " "):
            raise ValueError(f"Unexpected quote {body[-1000:]!r}")
        return status, hashlib.sha256(body).hexdigest(), (time.perf_counter() - start) * 1000
    finally:
        connection.close()


def measure(binary, assets, pg_port, windows, evidence, label, rows, expected):
    with socket.socket() as reserve:
        reserve.bind(("127.0.0.1", 0))
        port = reserve.getsockname()[1]
    with (evidence / f"{label}.log").open("w") as log:
        process = subprocess.Popen([binary, str(port), str(pg_port)], cwd=assets,
                                   stdout=log, stderr=subprocess.STDOUT)
        try:
            deadline = time.monotonic() + 60
            while True:
                if process.poll() is not None:
                    raise RuntimeError(f"Shipping exited with {process.returncode}")
                try:
                    status, fingerprint, _ = request(port)
                    break
                except ConnectionRefusedError:
                    if time.monotonic() >= deadline:
                        raise
                    time.sleep(.1)
            if status != "200" or (expected and fingerprint != expected):
                raise ValueError("First quote differed across collectors")
            for clients, count in windows:
                with ThreadPoolExecutor(max_workers=clients) as pool:
                    start = time.perf_counter()
                    results = list(pool.map(request, [port] * count))
                    elapsed = time.perf_counter() - start
                counts = Counter(r[0] for r in results)
                times = sorted(ms for status, body, ms in results if status == "200")
                if not times or any(body != fingerprint for status, body, ms in results if status == "200"):
                    raise ValueError("Quote response changed within the window")
                memory = subprocess.check_output(["powershell", "-NoProfile", "-Command",
                    f"$p=Get-Process -Id {process.pid}; $p.WorkingSet64; $p.PeakWorkingSet64"], text=True).split()
                row = dict(policy=label, clients=clients, count=count, responses=counts, elapsed=elapsed,
                           verifiedP50ms=statistics.median(times), verifiedP95ms=times[math.ceil(.95 * len(times))-1],
                           workingSetBytes=int(memory[0]), peakWorkingSetBytes=int(memory[1]), responseSHA256=fingerprint)
                rows.append(row)
                (evidence / "windows.json").write_text(json.dumps(rows, indent=2))
                print(row, flush=True)
                if counts.keys() - ({"200", "503"} if label.startswith("stress") and clients >= 4 else {"200"}):
                    raise ValueError("Unexpected response status")
            return fingerprint
        finally:
            if process.poll() is None:
                process.terminate()
            process.wait(timeout=15)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("sdk", type=Path)
    parser.add_argument("sample", type=Path)
    parser.add_argument("pg_port", type=int)
    parser.add_argument("evidence", type=Path)
    args = parser.parse_args()
    sdk, sample, evidence = (p.resolve() for p in (args.sdk, args.sample, args.evidence))
    evidence.mkdir()
    assembly = sample / "bin/neoclr/ShippingQuotes.dll"
    driver = runpy.run_path(str(sdk / "scripts/build-native-project.py"))
    work = evidence / "stress"
    try:
        stress = driver["build"](assembly, sdk, sdk / "bin/neoclr-codegen.exe", work,
            profile=driver["PROFILES"]["windows-http"], precompiled=True,
            retention_file=sample / "ShippingQuotes.retention.json", command_timeout=2400)
    finally:
        if (work / "build.json").exists():
            report = json.loads((work / "build.json").read_text())
            if not report["passed"]:
                (evidence / "build-error.log").write_text(str(report.get("error", ""))[-32000:])
    assert report["gcPolicy"] == "stress" and report["cryptography"]
    recipe = next(c["command"] for c in report["commands"] if c["phase"] == "host-compile-link")
    paced = evidence / "paced.exe"
    assert recipe.count(str(work / "app.obj")) == 1 and "/DNEOCLR_GC_PACED" not in recipe
    output = recipe.index("/Fe:" + str(work / "app.pending.exe"))
    recipe[output] = "/Fe:" + str(paced)
    subprocess.run([recipe[0], "/DNEOCLR_GC_PACED", *recipe[1:]], cwd=assembly.parent, check=True)
    (evidence / "artifacts.json").write_text(json.dumps({
        path.name: digest(path) for path in (assembly, work / "app.obj", stress, paced)}, indent=2))
    rows = []
    matched = [(1, 4), (4, 12), (8, 8), (4, 12)]
    expected = measure(stress, sample, args.pg_port, matched, evidence, "stress", rows, None)
    measure(paced, sample, args.pg_port, matched + [(4, 400)] * 3 + [(8, 400), (1, 100)],
            evidence, "paced", rows, expected)
    for binary, label in ((paced, "paced-repeat"), (stress, "stress-repeat")):
        measure(binary, sample, args.pg_port, [(1, 4), (4, 8)], evidence, label, rows, expected)


if __name__ == "__main__":
    main()
