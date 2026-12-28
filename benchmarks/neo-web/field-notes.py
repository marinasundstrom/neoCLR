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
    ("home", "GET", "/", {}),
    ("post", "GET", "/field-notes", {}),
    ("stylesheet", "GET", "/site.css", {}),
    ("stylesheet with browser-like headers", "GET", "/site.css", STYLE_HEADERS),
]


def read(port, method, path, headers, expected_status=200):
    connection = HTTPConnection("127.0.0.1", port, timeout=60)
    try:
        start = perf_counter_ns()
        connection.request(method, path, headers=headers)
        response = connection.getresponse()
        header_ms = (perf_counter_ns() - start) / 1e6
        body = response.read()
        total_ms = (perf_counter_ns() - start) / 1e6
        if response.status != expected_status:
            raise RuntimeError(f"{port}{path} returned {response.status}, expected {expected_status}")
        if (method == "HEAD" or expected_status == 304) and body:
            raise RuntimeError(f"Unexpected body for {method} {response.status}")
        return body, response.getheader("Content-Type"), response.getheader("ETag"), header_ms, total_ms
    finally:
        connection.close()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("baseline", type=int)
    parser.add_argument("candidate", type=int)
    parser.add_argument("--rounds", type=int, default=10)
    parser.add_argument("--validators", action="store_true", help="Compare HEAD and matching conditional GET only")
    args = parser.parse_args()
    if args.rounds < 1 or args.baseline == args.candidate:
        parser.error("Provide two different ports and at least one measured round.")
    ports = [args.baseline, args.candidate]
    cases = CASES
    tags = {}
    if args.validators:
        cases = [("HEAD", "HEAD", "/site.css", {}), ("conditional GET", "GET", "/site.css", {})]
        for port in ports:
            tags[port] = read(port, "GET", "/site.css", {})[2]
            if not tags[port]:
                raise RuntimeError(f"Missing stylesheet ETag on port {port}")
    measurements = {(case, port): [] for case, _, _, _ in cases for port in ports}
    for iteration in range(-2, args.rounds):
        for offset in range(len(cases)):
            case, method, path, headers = cases[(iteration + offset) % len(cases)]
            responses = []
            for port in ports:
                conditional = args.validators and method == "GET"
                request_headers = {"If-None-Match": tags[port]} if conditional else headers
                response = read(port, method, path, request_headers, 304 if conditional else 200)
                if args.validators and response[2] != tags[port]:
                    raise RuntimeError(f"Validator changed on port {port}")
                responses.append(response)
            if responses[0][:2] != responses[1][:2]:
                raise RuntimeError(f"Different content for {case}")
            if iteration >= 0:
                for port, response in zip(ports, responses):
                    measurements[case, port].append(response[3:])
        ports.reverse()
    for case, _, _, _ in cases:
        for port in (args.baseline, args.candidate):
            headers, complete = zip(*measurements[case, port])
            print(f"{case:36} {port}  headers {median(headers):8.2f} ms  "
                  f"complete {median(complete):8.2f} ms")


if __name__ == "__main__":
    main()
