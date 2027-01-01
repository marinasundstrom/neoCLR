"""Publish the installed WebHello project, then serve two requests from the native executable alone."""
import argparse
import http.client
import os
from pathlib import Path
import shutil
import socket
import subprocess
import tempfile
import time

def check_server(binary, config, directory):
    executable = directory / binary.name
    shutil.copy2(binary, executable)
    shutil.copy2(config, directory / "appsettings.toml")
    with socket.socket() as reserve:
        reserve.bind(("127.0.0.1", 0))
        port = reserve.getsockname()[1]
    process = subprocess.Popen([executable], cwd=directory,
                               env={**os.environ, "Server__Port": str(port)})
    try:
        deadline = time.monotonic() + 60
        for name in ("Ada", "Linus"):
            while True:
                if process.poll() is not None:
                    raise RuntimeError(f"WebHello exited with {process.returncode} before responding")
                connection = http.client.HTTPConnection("127.0.0.1", port, timeout=15)
                try:
                    connection.request("GET", "/hello/" + name, headers={"Accept": "text/plain"})
                    response = connection.getresponse()
                    body = response.read()
                    if response.status != 200 or body != f"Hello, {name}!".encode():
                        raise RuntimeError(f"Unexpected response: {response.status} {body!r}")
                    print(f"GET /hello/{name} -> {response.status} {body.decode()}", flush=True)
                    break
                except ConnectionRefusedError:
                    if time.monotonic() >= deadline:
                        raise
                    time.sleep(0.1)
                finally:
                    connection.close()
    finally:
        if process.poll() is None:
            process.terminate()
        try:
            process.wait(timeout=5)
        except subprocess.TimeoutExpired:
            process.kill()
            process.wait()

if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("sdk", type=Path)
    args = parser.parse_args()
    sdk = args.sdk.resolve()
    windows = os.name == "nt"
    rid = "win-x64" if windows else "linux-x64"
    compiler = sdk / ("sdk/bin/rvnc.cmd" if windows else "sdk/bin/rvnc")
    runtime = sdk / ("bin/neoclr.exe" if windows else "bin/neoclr")
    with tempfile.TemporaryDirectory(prefix="native HTTP ") as tmp:
        work = Path(tmp)
        project = work / "source"
        shutil.copytree(sdk / "samples/web/hello", project)
        env = {**os.environ, "NeoClrBundleRoot": str(sdk)}
        subprocess.run([compiler, "neoclr", "--project", project / "WebHello.rvnproj",
                        "--no-build-references"], check=True, env=env)
        assembly = project / "bin/neoclr/WebHello.dll"
        shutil.copy2(project / "WebHello.retention.json", assembly.with_suffix(".retention.json"))
        subprocess.run([runtime, "publish", "-r", rid, "--profile", "http", assembly],
                       env=env, check=True)
        executable = assembly.parent / "publish" / rid / ("WebHello.exe" if windows else "WebHello")
        assembly.unlink()
        deployed = work / "deployed"
        deployed.mkdir()
        check_server(executable, project / "appsettings.toml", deployed)
