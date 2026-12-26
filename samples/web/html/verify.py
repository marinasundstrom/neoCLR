"""Run a built HtmlPages command against a disposable copy of the sample pages."""
import http.client
import os
from pathlib import Path
import queue
import shutil
import signal
import subprocess
import sys
import tempfile
import threading
import time
from urllib.parse import urlsplit


def fetch(port, path):
    connection = http.client.HTTPConnection("127.0.0.1", port, timeout=30)
    try:
        # The sample's cache only accepts unnegotiated requests.
        connection.putrequest("GET", path, skip_accept_encoding=True)
        connection.endheaders()
        response = connection.getresponse()
        return (response.status, response.getheader("Cache-Status"),
                response.getheader("Content-Type"), response.read())
    finally:
        connection.close()


def verify(port, pages, wait_line):
    miss = "NeoWeb; fwd=uri-miss; stored"
    hit = "NeoWeb; hit"

    def page(path, state, html):
        actual = fetch(port, path)
        expected = (200, state, "text/html; charset=utf-8", html.encode("utf-8"))
        if actual != expected:
            raise AssertionError(f"{path}: expected {expected!r}, got {actual!r}")

    def unavailable(path, status):
        actual, state, _, _ = fetch(port, path)
        if actual != status or state is not None:
            raise AssertionError(f"{path}: expected {status} without a cache entry, got {actual}, {state}")

    original = '<h1>Café &amp; 茶</h1><p>Read <a href="/read?q=茶&amp;page=1">the &lt;guide&gt;</a> on this page.</p>'
    page("/live", None, original)
    page("/cached", miss, original)
    page("/cached", hit, original)
    page("/about", miss, "<h1>About</h1>")
    page("/about", hit, "<h1>About</h1>")

    idle = pages / "idle.md"
    idle.write_bytes(b"# Idle")
    page("/idle", miss, "<h1>Idle</h1>")
    page("/idle", hit, "<h1>Idle</h1>")
    idle.unlink()
    # No GET observes the deletion. Recreating identical bytes must still miss.
    wait_line("Removed cached page /idle", 30)
    idle.write_bytes(b"# Idle")
    page("/idle", miss, "<h1>Idle</h1>")

    source = pages / "about.md"
    stat = source.stat()
    source.write_bytes(b"# Paris\n")
    os.utime(source, ns=(stat.st_atime_ns, stat.st_mtime_ns))
    page("/about", miss, "<h1>Paris</h1>")
    page("/about", hit, "<h1>Paris</h1>")
    page("/cached", hit, original)

    source.unlink()
    unavailable("/about", 404)
    unavailable("/about", 404)
    page("/cached", hit, original)
    source.write_bytes(b"# Recreated\n")
    page("/about", miss, "<h1>Recreated</h1>")
    source.write_bytes(b"\xff")
    unavailable("/about", 500)
    replacement = pages / "replacement.tmp"
    replacement.write_bytes(b"# Replaced\n")
    replacement.replace(source)
    page("/about", miss, "<h1>Replaced</h1>")

    unavailable("/new-page", 404)
    (pages / "new-page.md").write_bytes(b"New <page>")
    page("/new-page", miss, "<p>New &lt;page&gt;</p>")
    page("/new-page", hit, "<p>New &lt;page&gt;</p>")
    (pages / "new-page.md").rename(pages / "moved.md")
    unavailable("/new-page", 404)
    page("/moved", miss, "<p>New &lt;page&gt;</p>")
    unavailable("/about.md", 404)
    (pages / "cached.md").unlink()
    unavailable("/live", 404)
    unavailable("/cached", 404)


def main(command):
    if not command:
        raise SystemExit("Usage: python3 verify.py <HtmlPages command, including any runtime flags>")
    with tempfile.TemporaryDirectory() as working:
        pages = Path(working) / "pages"
        shutil.copytree(Path(__file__).with_name("pages"), pages)
        process = subprocess.Popen([*command, str(pages), "0"], stdout=subprocess.PIPE,
                                   text=True, start_new_session=os.name == "posix")
        messages = queue.Queue()

        def read_output():
            for line in process.stdout:
                messages.put(line.rstrip())
            messages.put(None)

        def wait_line(prefix, timeout):
            deadline = time.monotonic() + timeout
            while True:
                try:
                    line = messages.get(timeout=max(0, deadline - time.monotonic()))
                except queue.Empty:
                    raise RuntimeError(f"Timed out waiting for {prefix!r}") from None
                if line is None:
                    raise RuntimeError(f"Server exited before {prefix!r}")
                if line.startswith(prefix):
                    return line

        threading.Thread(target=read_output, daemon=True).start()
        try:
            address = wait_line("LISTENING ", 1800).split(" ", 1)[1]
            verify(urlsplit(address).port, pages, wait_line)
        finally:
            if process.poll() is None:
                if os.name == "posix":
                    os.killpg(process.pid, signal.SIGTERM)
                else:
                    subprocess.run(["taskkill", "/F", "/T", "/PID", str(process.pid)], check=False)
                process.wait(timeout=30)
    print("File-backed Markdown checks passed")


if __name__ == "__main__":
    main(sys.argv[1:])
