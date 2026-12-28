"""Run a built HtmlPages command against a disposable copy of the sample pages."""
import http.client
from email.utils import formatdate
import os
from pathlib import Path
import queue
import shutil
import signal
import subprocess
import sys
import tempfile
import threading
from urllib.parse import urlsplit


def fetch(port, path):
    connection = http.client.HTTPConnection("127.0.0.1", port, timeout=30)
    try:
        connection.request("GET", path)
        response = connection.getresponse()
        return response.status, response.getheader("Content-Type"), response.read()
    finally:
        connection.close()


def verify_static_file(port, asset):
    def request(method="GET", headers=None):
        connection = http.client.HTTPConnection("127.0.0.1", port, timeout=30)
        try:
            connection.request(method, "/site.css", headers=headers or {})
            response = connection.getresponse()
            return response.status, response.headers, response.read()
        finally:
            connection.close()

    original = asset.read_bytes()
    timestamp = 1700000000
    os.utime(asset, (timestamp, timestamp))
    status, headers, body = request()
    tag = headers["ETag"]
    modified = formatdate(timestamp, usegmt=True)
    assert status == 200 and body == original and tag.startswith('W/"')
    assert headers["Last-Modified"] == modified
    status, head, body = request("HEAD")
    assert status == 200 and not body and head["ETag"] == tag
    assert head["Content-Length"] == str(len(original)) and head["Last-Modified"] == modified
    for condition in ({"If-None-Match": '"unrelated,tag", ' + tag[2:]},
                      {"If-None-Match": "*"}, {"If-Modified-Since": modified}):
        for method in ("GET", "HEAD"):
            status, headers, body = request(method, condition)
            assert status == 304 and not body and headers["Content-Length"] is None
            assert headers["ETag"] == tag and headers["Last-Modified"] == modified
    for condition in ({"If-None-Match": '"stale"', "If-Modified-Since": modified},
                      {"If-Modified-Since": "invalid"}, {"If-Modified-Since": formatdate(timestamp - 1, usegmt=True)},
                      {"If-Modified-Since": "Fri, 31 Dec 9999 23:59:59 GMT"}, {"Range": "bytes=0-1"}):
        assert request(headers=condition)[::2] == (200, original)
    replacement = asset.with_suffix(".tmp")
    replacement.write_bytes(b"x" * len(original))
    os.utime(replacement, ns=(timestamp * 10**9 + 500000000,) * 2)
    replacement.replace(asset)
    status, headers, body = request(headers={"If-None-Match": tag})
    assert status == 200 and body == b"x" * len(original)
    assert headers["ETag"] != tag and headers["Last-Modified"] == modified
    # Exercise multiple transport reads and the exact existing static-body limit.
    payload = bytes(range(256)) * 48
    asset.write_bytes(payload)
    status, headers, body = request()
    assert status == 200 and body == payload and headers["Content-Length"] == str(len(payload))
    with asset.open("r+b") as output:
        output.truncate(1048576)
    assert request("HEAD")[1]["Content-Length"] == "1048576"
    with asset.open("ab") as output:
        output.write(b"x")
    assert request("HEAD")[0] == 500


def verify(port, pages):
    def page(path, title, html):
        actual = fetch(port, path)
        document = (
            '<!doctype html><html><head><meta name="viewport" content="width=device-width, initial-scale=1">'
            '<link rel="stylesheet" href="/site.css">'
            f'<title>{title}</title></head><body><header><a href="/">Field Notes</a>'
            f'<a href="/about">About</a></header><main>{html}</main></body></html>'
        )
        expected = (200, "text/html; charset=utf-8", document.encode("utf-8"))
        if actual != expected:
            raise AssertionError(f"{path}: expected {expected!r}, got {actual!r}")

    def status(path, expected):
        actual = fetch(port, path)[0]
        if actual != expected:
            raise AssertionError(f"{path}: expected {expected}, got {actual}")

    assert fetch(port, "/site.css") == (200, "text/css", (pages / "public/site.css").read_bytes())
    verify_static_file(port, pages / "public/site.css")
    status("/missing.css", 404)
    page("/", "Field Notes", '<h1>Field Notes</h1><h2>Recent posts</h2><ul><li><a href="/field-notes">A walk before breakfast</a></li></ul>')
    (pages / "index.md").write_text(
        "---\ntitle: Field Notes\nposts:\n  about: 'Café & <茶>'\n  field-notes: Notes\n---\n## Recent posts\n",
        encoding="utf-8",
    )
    page("/", "Field Notes", '<h1>Field Notes</h1><h2>Recent posts</h2><ul><li><a href="/about">Café &amp; &lt;茶&gt;</a></li><li><a href="/field-notes">Notes</a></li></ul>')
    post_status, _, post = fetch(port, "/field-notes")
    assert post_status == 200 and b'<header><a href="/">Field Notes</a>' in post
    (pages / "index.md").unlink()
    status("/", 404)
    page("/cached", "cached", '<h1>Café &amp; 茶</h1><p>Read <a href="/read?q=茶&amp;page=1">the &lt;guide&gt;</a> on this page.</p>')
    page("/about", "About the sample", "<h1>About the sample</h1><h2>How it works</h2>")
    source = pages / "about.md"
    source.write_text("---\ntitle: 'Café & </title>'\n---\nBody\n", encoding="utf-8")
    page("/about", "Café &amp; &lt;/title&gt;", "<h1>Café &amp; &lt;/title&gt;</h1><p>Body</p>")
    source.write_bytes(b"---\ntitle: 42\n---\n# Own heading\n")
    page("/about", "about", "<h1>Own heading</h1>")
    source.write_bytes(b"---\ntitle: [broken\n---\n")
    status("/about", 500)
    source.write_bytes(b"# Paris\n")
    page("/about", "about", "<h1>Paris</h1>")
    source.unlink()
    status("/about", 404)
    source.write_bytes(b"\xff")
    status("/about", 500)
    source.write_bytes(b"# Recreated\n")
    page("/about", "about", "<h1>Recreated</h1>")
    status("/about.md", 404)


def main(command):
    if not command:
        raise SystemExit("Usage: python3 verify.py <HtmlPages command, including any runtime flags>")
    with tempfile.TemporaryDirectory() as working:
        pages = Path(working) / "pages"
        shutil.copytree(Path(__file__).with_name("pages"), pages)
        process = subprocess.Popen([*command, str(pages), "0"], stdout=subprocess.PIPE,
                                   text=True, start_new_session=os.name == "posix")
        ready = queue.Queue()
        threading.Thread(target=lambda: ready.put(process.stdout.readline()), daemon=True).start()
        try:
            line = ready.get(timeout=1800)
            if not line.startswith("LISTENING "):
                raise RuntimeError(f"Server failed to start: {line!r}")
            verify(urlsplit(line.split()[1]).port, pages)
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
