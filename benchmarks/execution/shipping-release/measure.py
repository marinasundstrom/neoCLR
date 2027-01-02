"""Measure Shipping on the JIT or native host with the same verified request sequence."""
import argparse
from collections import Counter
from concurrent.futures import ThreadPoolExecutor
from hashlib import sha256
from http.client import HTTPConnection, HTTPException
import json
from math import ceil
import os
from pathlib import Path
import platform
import socket
from statistics import median
import subprocess
import threading
import time

import psutil


def fingerprint(path):
    digest = sha256()
    with path.open("rb") as stream:
        for chunk in iter(lambda: stream.read(1024 * 1024), b""):
            digest.update(chunk)
    return digest.hexdigest()


def quote(port, expected):
    connection = HTTPConnection("127.0.0.1", port, timeout=60)
    start = time.perf_counter()
    try:
        connection.request("POST", "/quote", "country=SE&weight=2.5", {
            "Content-Type": "application/x-www-form-urlencoded",
            "Accept-Language": "en-US", "Connection": "close"})
        response = connection.getresponse()
        body = response.read()
        if response.status != 200:
            status = f"HTTP {response.status}"
        elif (sha256(body).hexdigest() != expected or
              "<strong>SEK 120.00</strong>" not in body.decode().replace("\xa0", " ")):
            status = "unexpected quote"
        else:
            status = "verified"
    except (OSError, HTTPException, UnicodeError) as error:
        status = type(error).__name__
    finally:
        connection.close()
    return status, 1000 * (time.perf_counter() - start)


def process_usage(server):
    processes = [server, *server.children(recursive=True)]
    rss = 0
    seconds = 0
    for process in processes:
        try:
            rss += process.memory_info().rss
            cpu = process.cpu_times()
            seconds += cpu.user + cpu.system
        except psutil.NoSuchProcess:
            continue
    return rss, seconds


def measure_launch(command, assets, pg_port, expected, log, windows):
    with socket.socket() as reserve:
        reserve.bind(("127.0.0.1", 0))
        port = reserve.getsockname()[1]
    result = {"windows": []}
    started = time.perf_counter()
    env = os.environ.copy()
    for setting in ("NEOCLR_WARM_PROMOTE", "NEOCLR_WARM_NONLEAF", "NEOCLR_DIRECT_SCALAR",
                    "NEOCLR_DEMAND_TRACE", "NEOCLR_PUBLICATION_COUNTS"):
        env.pop(setting, None)
    env.update(SHIPPING_DATABASE_HOST="127.0.0.1", SHIPPING_LISTEN_ADDRESS="127.0.0.1",
               SHIPPING_DEMO_PASSWORD="")
    with log.open("wb") as stream:
        proc = subprocess.Popen([*command, str(port), str(pg_port)], cwd=assets, stdout=stream,
                                stderr=subprocess.STDOUT, env=env)
        server = psutil.Process(proc.pid)
        stop = threading.Event()
        peak = 0

        def sample_memory():
            nonlocal peak
            while not stop.is_set():
                try:
                    peak = max(peak, process_usage(server)[0])
                except psutil.NoSuchProcess:
                    return
                stop.wait(.1)

        sampler = threading.Thread(target=sample_memory)
        sampler.start()
        try:
            while f"LISTENING http://127.0.0.1:{port}".encode() not in log.read_bytes():
                if proc.poll() is not None or time.perf_counter() - started >= 180:
                    raise RuntimeError(f"Shipping failed to listen: {log.read_bytes()[-500:]!r}")
                time.sleep(.01)
            result["listenerSeconds"] = time.perf_counter() - started
            status, elapsed = quote(port, expected)
            result["launchToQuoteSeconds"] = time.perf_counter() - started
            result["firstQuoteMs"] = elapsed
            if status != "verified":
                raise RuntimeError(f"First quote: {status}")
            for clients, count in windows:
                with ThreadPoolExecutor(clients) as pool:
                    _, cpu = process_usage(server)
                    start = time.perf_counter()
                    replies = list(pool.map(lambda _: quote(port, expected), range(count)))
                    wall = time.perf_counter() - start
                    if proc.poll() is None:
                        end_rss, end_cpu = process_usage(server)
                        cpu_seconds = end_cpu - cpu
                    else:
                        end_rss, cpu_seconds = None, None
                outcomes = Counter(outcome for outcome, _ in replies)
                times = sorted(ms for outcome, ms in replies if outcome == "verified")
                result["windows"].append(dict(clients=clients, requests=count, outcomes=outcomes,
                    elapsedSeconds=wall, processCpuSeconds=cpu_seconds, endRssBytes=end_rss,
                    verifiedPerSecond=len(times)/wall, verifiedP50ms=median(times) if times else None,
                    verifiedP95ms=times[ceil(.95*len(times))-1] if times else None))
                if len(times) != count:
                    raise RuntimeError(f"Window at {clients} clients: {outcomes}")
        except (RuntimeError, psutil.Error) as error:
            result["error"] = str(error)
        finally:
            stop.set()
            sampler.join()
            result["peakSampledRssBytes"] = peak
            if proc.poll() is None:
                try:
                    children = server.children(recursive=True)
                except psutil.NoSuchProcess:
                    children = []
                for child in children:
                    try:
                        child.terminate()
                    except psutil.NoSuchProcess:
                        pass
                proc.terminate()
            proc.wait(timeout=15)
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--engine", choices=["native", "jit"], default="native")
    parser.add_argument("--workload", choices=["release", "qualification"], default="release")
    parser.add_argument("--neo", type=Path, required=True)
    parser.add_argument("--rid", choices=["osx-arm64", "linux-x64", "win-x64"], required=True)
    parser.add_argument("--inputs", type=Path, required=True, help="frozen managed assembly, framework and asset archive")
    parser.add_argument("--sdk-archive", type=Path, required=True)
    parser.add_argument("--assembly", required=True, type=Path)
    parser.add_argument("--assets", required=True, type=Path)
    parser.add_argument("--pg-port", required=True, type=int)
    parser.add_argument("--expected-quote-sha256", required=True)
    parser.add_argument("--output", required=True, type=Path, help="new directory")
    args = parser.parse_args()
    args.output.mkdir(parents=True, exist_ok=False)
    report = dict(protocol=2, engine=args.engine, workload=args.workload, rid=args.rid, host=platform.platform(), cpu=platform.processor(),
                  logicalCpus=os.cpu_count(), sdkSHA256=fingerprint(args.sdk_archive),
                  inputsSHA256=fingerprint(args.inputs), assemblySHA256=fingerprint(args.assembly),
                  expectedQuoteSHA256=args.expected_quote_sha256, launches=[])
    # Older frozen inputs kept the quote and account templates at the project root.
    if (args.assets / "assets/quote.html").is_file():
        asset_files = []
        folders = ("assets", "public", "resources")
    else:
        asset_files = [args.assets / "quote.html"]
        folders = ("account", "public", "resources")
    for folder in folders:
        asset_files.extend(sorted(p for p in (args.assets / folder).rglob("*") if p.is_file()))
    report["assetsSHA256"] = {p.relative_to(args.assets).as_posix(): fingerprint(p) for p in asset_files}
    framework = args.neo.resolve().parents[1] / "lib"
    report["frameworkSHA256"] = {p.name: fingerprint(p) for p in sorted(framework.glob("*.dll"))}
    if not report["frameworkSHA256"]:
        parser.error("Expected the installed neo executable under the SDK bin directory")
    if args.engine == "native":
        dest = (args.output / "publish").resolve()
        cmd = [args.neo.resolve(), "publish", "-r", args.rid, "--profile", "http", "-o", dest, args.assembly.resolve()]
        with (args.output / "publish.log").open("wb") as log:
            start = time.perf_counter()
            subprocess.run(cmd, check=True, stdout=log, stderr=subprocess.STDOUT)
            report["publishSeconds"] = time.perf_counter() - start
        binary = dest / (args.assembly.stem + (".exe" if args.rid == "win-x64" else ""))
        report.update(executableBytes=binary.stat().st_size, executableSHA256=fingerprint(binary))
        command = [binary]
    else:
        suffix = ".exe" if args.rid == "win-x64" else ""
        host = args.neo.resolve().with_name("neoclr" + suffix)
        backend = host.with_name("neoclr-codegen" + suffix)
        report["jitBinariesSHA256"] = {p.name: fingerprint(p) for p in (host, backend)}
        command = [host, "run", args.assembly.resolve()]
        if args.workload == "release":
            report["instructionLimit"] = 2_000_000_000
            command.extend(["--instructions", str(report["instructionLimit"])])
        command.append("--")
    windows = ([(1, 8), (1, 100), (4, 400), (8, 400), (1, 100)] if args.workload == "release"
               else [(1, 12), (4, 24), (8, 24), (1, 8)])
    for number in range(1, 4):
        result = measure_launch(command, args.assets.resolve(), args.pg_port, args.expected_quote_sha256,
                                args.output / f"launch-{number}.log", windows)
        report["launches"].append(result)
        (args.output / "results.json").write_text(json.dumps(report, indent=2) + "\n")
        if "error" in result:
            raise SystemExit(result["error"])


if __name__ == "__main__":
    main()
