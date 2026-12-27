"""Run the built StaticFiles fixture through the supplied neoCLR command."""
import http.client
import os
import signal
from pathlib import Path
import subprocess
import sys
import tempfile


def verify(port):
    def request(method, path, status, content=None, media=None, length=None):
        connection = http.client.HTTPConnection("127.0.0.1", port, timeout=60)
        try:
            connection.request(method, path)
            response = connection.getresponse()
            body = response.read()
            assert response.status == status, (method, path, response.status)
            if content is not None:
                assert body == content, (method, path, len(body))
            if media:
                assert response.getheader("Content-Type") == media, path
            if length is not None:
                assert response.getheader("Content-Length") == str(length), path
        finally:
            connection.close()

    data = bytes(range(256)) * 17
    request("GET", "/img/logo.PNG?v=2", 200, data, "image/png", len(data))
    request("HEAD", "/img/logo.PNG", 200, b"", "image/png", len(data))
    request("GET", "/empty.css", 200, b"", "text/css", 0)
    request("HEAD", "/large.jpg", 200, b"", "image/jpeg", 131073)
    request("HEAD", "/exact.txt", 200, b"", "text/plain", 1048576)
    request("GET", "/oversized.txt", 500)
    request("POST", "/img/logo.PNG", 418)
    for path in ["/missing.txt", "/img", "/folder.txt", "/private.ini", "/.private.txt",
                 "/../outside.txt", "/%2e%2e/outside.txt", "//outside.txt"]:
        request("GET", path, 418)


def main(command):
    with tempfile.TemporaryDirectory() as working:
        root = Path(working) / "public"
        (root / "img").mkdir(parents=True)
        (root / "img/logo.PNG").write_bytes(bytes(range(256)) * 17)
        (root / "empty.css").touch()
        (root / "large.jpg").write_bytes(bytes(131073))
        for name, length in [("exact.txt", 1048576), ("oversized.txt", 1048577)]:
            with (root / name).open("wb") as file:
                file.truncate(length)
        (root / "folder.txt").mkdir()
        for name in ["private.ini", ".private.txt", "../outside.txt"]:
            (root / name).write_bytes(b"private")
        process = subprocess.Popen([*command, str(root)], stdout=subprocess.PIPE, text=True,
                                   start_new_session=os.name == "posix")
        try:
            line = process.stdout.readline()
            assert line.startswith("LISTENING "), line
            verify(int(line.split()[1]))
        finally:
            if process.poll() is None:
                if os.name == "posix":
                    os.killpg(process.pid, signal.SIGTERM)
                else:
                    subprocess.run(["taskkill", "/F", "/T", "/PID", str(process.pid)], check=False)
                process.wait(timeout=30)
    print("Static file middleware checks passed")


if __name__ == "__main__":
    main(sys.argv[1:])
