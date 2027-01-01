"""Measure one local macOS native server process. Browser mode requires Playwright."""
import argparse
from contextlib import contextmanager
from http.client import HTTPConnection
import json
from pathlib import Path
import socket
import subprocess
import tempfile
import time


@contextmanager
def serve(binary, cwd, db_port):
    with socket.socket() as sock:
        sock.bind(("127.0.0.1", 0))
        port = sock.getsockname()[1]
    command = [binary, str(port)]
    if db_port:
        command.append(str(db_port))
    with tempfile.TemporaryFile() as log:
        start = time.perf_counter()
        proc = subprocess.Popen(command, cwd=cwd, stdout=log, stderr=log)
        try:
            while proc.poll() is None and time.perf_counter() - start < 90:
                try:
                    with socket.create_connection(("127.0.0.1", port), timeout=.5):
                        break
                except OSError:
                    time.sleep(.02)
            else:
                log.seek(0)
                raise RuntimeError(log.read().decode(errors="replace")[-2000:])
            yield proc.pid, port, (time.perf_counter() - start) * 1000
        finally:
            if proc.poll() is None:
                proc.terminate()
            proc.wait(timeout=30)


def cpu_ms(pid):
    value = subprocess.check_output(["ps", "-p", str(pid), "-o", "time="], text=True)
    total = 0.
    for field in value.strip().split(":"):
        total = 60 * total + float(field)
    return 1000 * total


def home(port):
    conn = HTTPConnection("127.0.0.1", port, timeout=60)
    start = time.perf_counter()
    try:
        conn.request("GET", "/")
        response = conn.getresponse()
        body = response.read()
        assert response.status == 200 and b"<h1>Parcel quote</h1>" in body
        return (time.perf_counter() - start) * 1000
    finally:
        conn.close()


def browser_quotes(args, port, pid):
    from playwright.sync_api import sync_playwright
    rows = []
    with sync_playwright() as pw:
        browser = pw.chromium.launch(executable_path=args.browser)
        context = browser.new_context(locale="sv-SE", java_script_enabled=False,
                                      extra_http_headers={"Accept-Language": "sv-SE"})
        page = context.new_page()
        page.goto(f"http://127.0.0.1:{port}/")
        for _ in range(args.count):
            page.locator("#country").select_option("SE")
            page.locator("#weight").fill("2.5")
            page.locator("#priceUnit").select_option("lb")
            before = cpu_ms(pid)
            with page.expect_navigation(wait_until="load") as navigation:
                page.get_by_role("button", name="Beräkna pris").click()
            cpu = cpu_ms(pid) - before
            response = navigation.value
            assert response.status == 200 and response.request.method == "POST"
            assert response.request.post_data == "country=SE&weight=2.5&priceUnit=lb"
            assert page.locator(".result strong").inner_text().replace("\u00a0", " ") == "120,00 SEK"
            row = page.evaluate("""() => {
                const n = performance.getEntriesByType('navigation')[0];
                return {ttfb_ms: n.responseStart - n.requestStart, html_end_ms: n.responseEnd,
                    load_ms: n.loadEventEnd, resources: performance.getEntriesByType('resource').map(e => ({
                        path: new URL(e.name).pathname, type: e.initiatorType, start_ms: e.startTime,
                        end_ms: e.responseEnd, transfer_bytes: e.transferSize
                    }))};
            }""")
            row["server_cpu_ms"] = cpu
            rows.append(row)
        browser.close()
    return rows


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("binary", type=Path)
    parser.add_argument("--cwd", type=Path)
    parser.add_argument("--browser", help="Chromium executable for the full Shipping form")
    parser.add_argument("--db-port", type=int, default=5432)
    parser.add_argument("--count", type=int, default=8)
    args = parser.parse_args()
    with serve(args.binary.resolve(), args.cwd, args.db_port if args.browser else None) as (pid, port, ready):
        result = {"listener_ms": ready}
        if args.browser:
            result["quotes"] = browser_quotes(args, port, pid)
        else:
            result["first_home_ms"] = home(port)
            for _ in range(3):
                home(port)
            before = cpu_ms(pid)
            result["warm_home_ms"] = [home(port) for _ in range(args.count)]
            result["batch_cpu_ms"] = cpu_ms(pid) - before
        print(json.dumps(result, indent=2))
