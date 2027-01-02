"""Measure warm requests against a local shipping sample with the seeded PostgreSQL rates."""
import argparse
from collections import Counter
from concurrent.futures import ThreadPoolExecutor
from http.client import HTTPConnection, HTTPException
from math import ceil
from statistics import median
from time import perf_counter

ROUTES = [
    ("/", "text/html", None, b"<form"),
    ("/api/weight?grams=1250", "application/json", None, b"1.25"),
    ("/api/shipment?grams=1250", "application/xml", None, b"urn:shipping"),
    ("/quote", "text/html", b"country=SE&weight=2.5", b"120"),
]


def request(port, route):
    path, media, body, marker = route
    conn = HTTPConnection("127.0.0.1", port, timeout=60)
    start = perf_counter()
    try:
        headers = {"Accept": media, "Connection": "close", "Accept-Language": "en-US"}
        if body is not None:
            headers["Content-Type"] = "application/x-www-form-urlencoded"
        conn.request("GET" if body is None else "POST", path, body=body, headers=headers)
        response = conn.getresponse()
        data = response.read()
        elapsed = (perf_counter() - start) * 1000
        if response.status != 200:
            return path, elapsed, f"HTTP {response.status}"
        if response.headers.get_content_type() != media or marker not in data:
            return path, elapsed, "unexpected response body or media type"
        return path, elapsed, None
    except (OSError, HTTPException) as error:
        return path, (perf_counter() - start) * 1000, type(error).__name__
    finally:
        conn.close()


def benchmark(port, clients, rounds):
    work = ROUTES * rounds
    with ThreadPoolExecutor(max_workers=clients) as pool:
        start = perf_counter()
        samples = list(pool.map(lambda route: request(port, route), work))
        seconds = perf_counter() - start
    errors = Counter((path, error) for path, _, error in samples if error)
    succeeded = len(samples) - sum(errors.values())
    print(f"{clients} client(s), {succeeded}/{len(samples)} successful, {succeeded/seconds:.2f} successful requests/s")
    for path, *_ in ROUTES:
        times = sorted(t for route, t, error in samples if route == path and error is None)
        if times:
            print(f"  {path:<28} p50 {median(times):8.2f} ms  p95 {times[ceil(.95 * len(times))-1]:8.2f} ms")
    for (path, error), count in sorted(errors.items()):
        print(f"  {path}: {count} x {error}")
    return not errors


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("port", type=int)
    parser.add_argument("--rounds", type=int, default=10, help="measured requests per route and client setting")
    parser.add_argument("--clients", type=int, nargs="+", default=[1, 4])
    args = parser.parse_args()
    if args.rounds < 1 or min(args.clients) < 1:
        parser.error("rounds and client counts must be positive")
    for route in ROUTES * 2:
        path, _, error = request(args.port, route)
        if error:
            parser.exit(1, f"warm-up failed at {path}: {error}\n")
    passed = True
    for clients in args.clients:
        if not benchmark(args.port, clients, args.rounds):
            passed = False
    raise SystemExit(0 if passed else 1)
