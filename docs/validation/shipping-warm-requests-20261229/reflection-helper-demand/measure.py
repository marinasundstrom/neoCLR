"""Profile one fresh local Shipping LazyJIT process with the helper diagnostic patch."""
import argparse
import json
import os
from pathlib import Path
import socket
import subprocess
import sys
import time

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "implementation-row-reuse/shipping"))
from qualify import digest, verify


def main(args):
    with args.manifest.open() as stream:
        expected = json.loads(stream.readline())["inputs"]
    command = json.loads(args.command.read_text())
    actual = {Path(p).name: digest(Path(p)) for p in command[1:] if Path(p).is_file()}
    assert actual == expected and len(actual) == 26
    with socket.socket() as sock:
        sock.bind(("127.0.0.1", 0))
        port = sock.getsockname()[1]
    command[0] = str(args.binary.resolve())
    assert command[-4::2] == ["--jit-entry-argument"] * 2
    command[-3] = str(port)
    output = args.out.resolve()
    log = output / "profile.log"
    audit = output / "selected.json"
    env = {k: v for k, v in os.environ.items() if not k.startswith(("NEOCLR_", "HELPER_"))}
    env.pop("SHIPPING_DEMO_PASSWORD", None)
    env.update(NEOCLR_JIT_LAZY="1", HELPER_AUDIT=str(audit))
    result = dict(binary=digest(args.binary), inputs=actual, verified={})
    with log.open("xb") as sink:
        child = subprocess.Popen(command, cwd=args.cwd, env=env, stdout=sink, stderr=sink)
    try:
        deadline = time.monotonic() + 2400
        with log.open("rb") as stream:
            while True:
                offset = stream.tell()
                line = stream.readline()
                if line.startswith(b"LISTENING ") and line.endswith(b"\n"):
                    break
                if not line.endswith(b"\n"):
                    stream.seek(offset)
                    if child.poll() is not None or time.monotonic() >= deadline:
                        raise RuntimeError(f"No listener; see {log}")
                    time.sleep(.05)
            result["listener"] = stream.tell()
        for quote, name in [(False, "page"), (True, "quote")]:
            result["verified"][name] = verify(port, quote)
            result[name] = log.stat().st_size
    finally:
        if child.poll() is None:
            child.terminate()
            try:
                child.wait(timeout=15)
            except subprocess.TimeoutExpired:
                child.kill()
                child.wait()
    result["selected_sha256"] = digest(audit)
    assert result["selected_sha256"] == args.reference_hash
    (output / "run.json").write_text(json.dumps(result, indent=2) + "\n")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    for key in ["manifest", "command", "cwd", "binary", "out"]:
        parser.add_argument("--" + key, type=Path, required=True)
    parser.add_argument("--reference-hash", required=True)
    main(parser.parse_args())
