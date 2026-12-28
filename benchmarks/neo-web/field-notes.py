"""Compare two listening Field Notes instances on loopback."""
import argparse
from http.client import HTTPConnection
from statistics import median
from time import perf_counter_ns


STYLE_HEADERS = {
    "Connection": "keep-alive",
    "sec-ch-ua": '"Chromium";v="143", "Not A(Brand";v="24"',
    "sec-ch-ua-mobile": "?0",
    "sec-ch-ua-platform": '"macOS"',
    "User-Agent": "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 "
                  "(KHTML, like Gecko) Chrome/143.0.0.0 Safari/537.36",
    "Accept": "text/css,*/*;q=0.1",
    "Sec-Fetch-Site": "same-origin",
    "Sec-Fetch-Mode": "no-cors",
    "Sec-Fetch-Dest": "style",
    "Referer": "http://127.0.0.1/field-notes",
    "Accept-Encoding": "gzip, deflate, br, zstd",
    "Accept-Language": "en-US,en;q=0.9",
}

CASES = [
    ("home", "/", {}),
    ("post", "/field-notes", {}),
    ("stylesheet", "/site.css", {}),
    ("stylesheet with browser-like headers", "/site.css", STYLE_HEADERS),
]


def read(port, path, headers):
    connection = HTTPConnection("127.0.0.1", port, timeout=60)
    try:
        start = perf_counter_ns()
        connection.request("GET", path, headers=headers)
        response = connection.getresponse()
        header_ms = (perf_counter_ns() - start) / 1e6
        body = response.read()
        total_ms = (perf_counter_ns() - start) / 1e6
        if response.status != 200:
            raise RuntimeError(f"{port}{path} returned {response.status}")
        return body, response.getheader("Content-Type"), header_ms, total_ms
    finally:
        connection.close()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("baseline", type=int)
    parser.add_argument("candidate", type=int)
    parser.add_argument("--rounds", type=int, default=10)
    args = parser.parse_args()
    if args.rounds < 1 or args.baseline == args.candidate:
        parser.error("Provide two different ports and at least one measured round.")
    ports = [args.baseline, args.candidate]
    measurements = {(case, port): [] for case, _, _ in CASES for port in ports}
    for iteration in range(-2, args.rounds):
        for offset in range(len(CASES)):
            case, path, headers = CASES[(iteration + offset) % len(CASES)]
            responses = [read(port, path, headers) for port in ports]
            if responses[0][:2] != responses[1][:2]:
                raise RuntimeError(f"Different content for {case}")
            if iteration >= 0:
                for port, response in zip(ports, responses):
                    measurements[case, port].append(response[2:])
        ports.reverse()
    for case, _, _ in CASES:
        for port in (args.baseline, args.candidate):
            headers, complete = zip(*measurements[case, port])
            print(f"{case:36} {port}  headers {median(headers):8.2f} ms  "
                  f"complete {median(complete):8.2f} ms")


if __name__ == "__main__":
    main()
