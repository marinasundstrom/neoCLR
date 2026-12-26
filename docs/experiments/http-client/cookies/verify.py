"""Verify the cookie fields on the wire, including a retry after Set-Cookie."""
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import subprocess
import sys
import threading

# Target, expected Cookie, status, individual Set-Cookie header fields.
steps = [
    ("/app/login", None, 503, ["session=old; HttpOnly", "root=yes; Path=/",
                              "locked=tls; Secure; Path=/", "foreign=no; Domain=example.org"]),
    ("/app/login", "session=old; root=yes", 200, ["session=new"]),
    ("/app/profile?tab=1", "manual=yes; session=new; root=yes", 200,
     ["root=deleted; Path=/; Max-Age=0; Expires=Wed, 09 Jun 2038 10:18:14 GMT",
      "expired=bad; Expires=Sun, 06 Nov 1994 08:49:37 GMT"]),
    ("/application", None, 200, []),
    ("/app/profile", "session=new", 200, []),
    ("/app/isolated", None, 200, []),
    ("/shared/login", None, 200, ["shared=yes; Domain=127.0.0.1"]),
    ("/shared/read", "shared=yes", 200, []),
    ("/shared/manual", "manual=yes", 200, ["shared=no"]),
    ("/shared/read", "shared=yes", 200, []),
]


class Peer(BaseHTTPRequestHandler):
    protocol_version = "HTTP/1.1"

    def do_GET(self):
        path, cookie, status, fields = steps[self.server.seen]
        self.server.seen += 1
        assert self.path == path
        assert self.headers.get_all("Cookie") == ([cookie] if cookie else None)
        self.send_response(status)
        for field in fields:
            self.send_header("Set-Cookie", field)
        self.send_header("Content-Length", "0")
        self.send_header("Connection", "close")
        self.end_headers()


with ThreadingHTTPServer(("127.0.0.1", 0), Peer) as peer:
    peer.seen = 0
    thread = threading.Thread(target=peer.serve_forever)
    thread.start()
    try:
        subprocess.run([*sys.argv[1:], "--", f"http://127.0.0.1:{peer.server_port}"], check=True)
        assert peer.seen == len(steps)
    finally:
        peer.shutdown()
        thread.join()
