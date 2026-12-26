"""Run the supplied neoCLR command and issue exactly one loopback GET."""
import http.client
import socket
import subprocess
import sys
import threading


def verify(command):
    with subprocess.Popen(command, stdout=subprocess.PIPE, text=True) as server:
        watchdog = threading.Timer(600, server.kill)
        watchdog.start()
        control = None
        requested = False
        passed = False
        try:
            for line in server.stdout:
                print(line, end="", flush=True)
                if line.startswith("CONTROL "):
                    control = socket.create_connection(("127.0.0.1", int(line[8:])), timeout=20)
                if line.startswith("PORT "):
                    if requested:
                        raise AssertionError("Server announced a second listener")
                    requested = True
                    client = http.client.HTTPConnection("127.0.0.1", int(line[5:]), timeout=20)
                    try:
                        client.request("GET", "/recovered")
                        control.sendall(b"1")
                        response = client.getresponse()
                        if (response.status, response.read()) != (200, b"recovered"):
                            raise AssertionError("Unexpected response from recovered listener")
                    finally:
                        client.close()
                if line.strip() == "Accept recovery passed":
                    passed = True
            if server.wait() or not (requested and passed):
                raise SystemExit("Accept recovery fixture failed")
        finally:
            if control is not None:
                control.close()
            watchdog.cancel()
            if server.poll() is None:
                server.kill()


if __name__ == "__main__":
    verify(sys.argv[1:])
