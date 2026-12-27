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
from urllib.parse import urlsplit


def fetch(port, path):
    connection = http.client.HTTPConnection("127.0.0.1", port, timeout=30)
    try:
        connection.request("GET", path)
        response = connection.getresponse()
        return response.status, response.getheader("Content-Type"), response.read()
    finally:
        connection.close()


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
