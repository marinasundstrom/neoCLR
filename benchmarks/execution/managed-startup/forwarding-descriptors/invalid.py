"""Generate same-size corruptions of the local HTTP image. Requires cbor2."""

import copy
from pathlib import Path
import shutil
import sys
import cbor2


def make(suite, destination):
    image = suite / "http/bin/neoclr/http.dll"
    raw = image.read_bytes()
    assert raw.startswith(b"NEOX")
    methods = {
        f.get("origin", {}).get("name"): f for f in cbor2.loads(raw[32:])["functions"]
    }

    def change(data, name, mutate):
        function = methods[name]
        damaged = copy.deepcopy(function)
        mutate(damaged["body"])
        old, new = map(cbor2.dumps, (function, damaged))
        assert old != new and len(old) == len(new) and data.count(old) == 1
        return data.replace(old, new)

    def bad_callee(body):
        last = [op["arg"] for op in body if op["op"] == "call"][-1]
        last["name"] = last["name"][:-1] + "X"

    def bad_substitution(body):
        target = next(op["arg"] for op in body if op["op"] == "call")
        target["generic_arguments"] = ["Int64"]

    def bad_argument(body):
        body[0]["arg"] = 7

    missing = change(raw, "Forward", bad_callee)
    for name, data in (
        ("untaken-target", missing),
        ("unused-substitution", change(raw, "Unvisited", bad_substitution)),
        ("transitive-body", change(raw, "Pick", bad_argument)),
        ("multiple", change(missing, "Pick", bad_argument)),
    ):
        folder = destination / name / "http/bin/neoclr"
        folder.mkdir(parents=True, exist_ok=True)
        (folder / image.name).write_bytes(data)
        shutil.copyfile(
            image.with_suffix(".reflection.json"), folder / "http.reflection.json"
        )


if __name__ == "__main__":
    make(Path(sys.argv[1]), Path(sys.argv[2]))
