"""Start a loopback peer and pass its origin to the supplied neoCLR command."""
from collections import defaultdict
from datetime import datetime, timedelta, timezone
from email.utils import format_datetime
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import subprocess
import sys
import threading
import time

# Each entry describes one allowed sequence of requests on the wire.
cases = {
    "/default": ("GET", [503]),
    "/items": ("GET", [503, 503, 200]),
    "/head": ("HEAD", [429, 200]),
    "/stream": ("GET", [503, 200]),
    "/exhausted": ("GET", [503, 503, 503]),
    "/post": ("POST", [503]),
    "/bad-gateway": ("GET", [502]),
    "/too-long": ("GET", [429]),
    "/invalid": ("GET", [503]),
    "/duplicate": ("GET", [503]),
    "/drop": ("GET", [None]),
    "/date-delay": ("GET", [503, 200]),
    "/date": ("GET", [503, 200]),
    "/obsolete": ("GET", [503, 200]),
    "/asctime": ("GET", [503, 200]),
    "/future": ("GET", [503]),
    "/budget": ("GET", [503]),
}


class Peer(BaseHTTPRequestHandler):
    protocol_version = "HTTP/1.1"

    def respond(self):
        method, statuses = cases[self.path]
        assert self.command == method
        if self.path not in ("/default", "/budget"):
            assert self.headers.get_all("X-Attempt") == ["observed"]
        attempts = self.server.attempts[self.path]
        attempts.append(time.monotonic())
        status = statuses[len(attempts) - 1]
        request = self.rfile.read(int(self.headers.get("Content-Length", 0)))
        assert request == {"/post": b"create", "/body": b"payload"}.get(self.path, b"")
        if status is None:
            self.close_connection = True
            return
        self.send_response(status)
        if self.path == "/duplicate":
            self.send_header("Retry-After", "0")
            self.send_header("Retry-After", "0")
        if self.path == "/date-delay" and status == 503:
            target = (datetime.now(timezone.utc) + timedelta(seconds=2)).replace(microsecond=0)
            self.send_header("Retry-After", format_datetime(target, usegmt=True))
            self.server.date_deadline = time.monotonic() + target.timestamp() - time.time()
        after = {
            "/head": "1",
            "/budget": "4",
            "/too-long": "99999999999999999999999999",
            "/invalid": "1.5",
            "/date": "Sun, 06 Nov 1994 08:49:37 GMT",
            "/obsolete": "Sunday, 06-Nov-94 08:49:37 GMT",
            "/asctime": "Sun Nov  6 08:49:37 1994",
            "/future": format_datetime(datetime.now(timezone.utc) + timedelta(days=1), usegmt=True),
        }.get(self.path)
        if status != 200 and after:
            self.send_header("Retry-After", after)
        if self.path == "/stream":
            assert self.headers.get_all("X-Example") == ["kept"]
            if status == 503:
                self.send_header("Content-Length", "100")
                self.send_header("Connection", "close")
                self.end_headers()
                self.connection.settimeout(10)
                assert self.rfile.read(1) == b""
                self.server.discarded.set()
                return
        body = b"recovered" if status == 200 else b"busy"
        self.send_header("Content-Length", str(len(body)))
        self.send_header("Connection", "close")
        self.end_headers()
        if self.command != "HEAD":
            self.wfile.write(body)

    do_GET = do_HEAD = do_POST = respond


def verify(command):
    with ThreadingHTTPServer(("127.0.0.1", 0), Peer) as peer:
        peer.attempts = defaultdict(list)
        peer.discarded = threading.Event()
        thread = threading.Thread(target=peer.serve_forever)
        thread.start()
        try:
            origin = f"http://127.0.0.1:{peer.server_port}"
            subprocess.run([*command, "--", origin], check=True, timeout=600)
        finally:
            peer.shutdown()
            thread.join()
    assert {path: len(times) for path, times in peer.attempts.items()} == {
        path: len(statuses) for path, (_, statuses) in cases.items()
    }
    assert peer.discarded.is_set()
    assert peer.attempts["/date-delay"][1] >= peer.date_deadline - 0.005
    first, second, third = peer.attempts["/items"]
    assert second - first >= 0.095 and third - second >= 0.195
    first, second = peer.attempts["/head"]
    assert second - first >= 0.995


if __name__ == "__main__":
    verify(sys.argv[1:])
