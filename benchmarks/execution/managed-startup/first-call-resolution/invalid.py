"""Make two same-size negative controls from the compiled fixture (requires cbor2)."""

import argparse
import copy
from pathlib import Path
import shutil
import cbor2


def make(suite, dest):
    image = suite / "http/bin/neoclr/http.dll"
    raw = image.read_bytes()
    assert raw[:4] == b"NEOX"
    module = cbor2.loads(raw[32:])
    (unused,) = (
        f for f in module["functions"] if f.get("origin", {}).get("name") == "Unvisited"
    )
    original = unused["body"]
    encoded = cbor2.dumps(original)
    assert raw.count(encoded) == 1
    for case in ("invalid-local", "invalid-substitution"):
        body = copy.deepcopy(original)
        if case == "invalid-local":
            (op,) = (o for o in body if o["op"] == "ldloca")
            op["arg"] = 7
        else:
            (call,) = (
                o["arg"]
                for o in body
                if o["op"] == "call" and o["arg"].get("generic_arguments")
            )
            assert call["generic_arguments"] == ["Int32"] and call["parameters"] == [
                "Int32"
            ]
            call["generic_arguments"] = ["Int64"]
        new = cbor2.dumps(body)
        assert len(new) == len(encoded)
        folder = dest / case / "http/bin/neoclr"
        folder.mkdir(parents=True, exist_ok=True)
        (folder / image.name).write_bytes(raw.replace(encoded, new))
        shutil.copyfile(
            image.with_suffix(".reflection.json"), folder / "http.reflection.json"
        )

    (identity,) = (
        f
        for f in module["functions"]
        if f.get("origin", {}).get("name") == "ClosedIdentity"
    )
    original_function = cbor2.dumps(identity)
    assert raw.count(original_function) == 1
    damaged = copy.deepcopy(identity)
    assert damaged["body"] == [{"op": "ldarg", "arg": 0}, {"op": "ret"}]
    damaged["body"][0]["arg"] = 1
    replacement = cbor2.dumps(damaged)
    assert len(original_function) == len(replacement)
    for case, source in (
        ("invalid-definition", raw),
        (
            "invalid-both",
            (dest / "invalid-local/http/bin/neoclr/http.dll").read_bytes(),
        ),
    ):
        folder = dest / case / "http/bin/neoclr"
        folder.mkdir(parents=True, exist_ok=True)
        (folder / image.name).write_bytes(
            source.replace(original_function, replacement)
        )
        shutil.copyfile(
            image.with_suffix(".reflection.json"), folder / "http.reflection.json"
        )


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("suite", type=Path)
    p.add_argument("dest", type=Path)
    a = p.parse_args()
    make(a.suite, a.dest)
