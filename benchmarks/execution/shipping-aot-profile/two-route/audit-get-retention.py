"""Audit selected, lowered and linked body symbols in a macOS native publish."""
import argparse
import hashlib
import json
from pathlib import Path
import re
from runpy import run_path
import subprocess

label = run_path(str(Path(__file__).with_name("compare-routes.py")))["label"]
METHODS = (
    "HandlerPlan.Create", "HandlerPlan.Bind", "HandlerPlan.ReadFormArgument",
    "FilteredEndpoint.Execute", "HttpServerRequest.ReadForm", "HttpFormReader.Multipart",
    "HttpFormReader.UrlEncoded", "XmlBodyBuffer.Read", "JsonHttpInputFormatter.Read",
    "XmlHttpInputFormatter.Read", "JsonHttpOutputFormatter.Write", "XmlHttpOutputFormatter.Write",
)


def symbols(path):
    listing = subprocess.check_output(["nm", "-n", str(path)], text=True)
    return {int(i) for i in re.findall(r"^[0-9a-f]+ [tT] _neoclr_value_(\d+)$", listing, re.M)}


def audit(work):
    build = json.loads((work / "build.json").read_text())
    command = next(c for c in build["commands"] if c["phase"] == "native-compilation")
    selection = json.loads(command["stdout"])
    names = {r["compiledIndex"]: label(r["name"]) for r in selection["functions"]}
    lowered = symbols(work / "app.o")
    linked = symbols(work / "app")
    if linked - lowered or names.keys() - lowered:
        raise ValueError("Selected, lowered or linked body indices do not agree")
    methods = {}
    for method in METHODS:
        selected = {i for i, name in names.items() if name.endswith("." + method)}
        methods[method] = {"selected": len(selected), "linked": len(selected & linked)}
    dispatch = {}
    for row in selection["interfaceDispatch"]:
        name = names[row["contractCompiledIndex"]]
        if name.endswith(("HttpOutputFormatter.Write", "HttpInputFormatter.Read")):
            dispatch[name] = sorted({names[t["functionCompiledIndex"]] for t in row["targets"]})
    return {
        "assembly_sha256": hashlib.sha256((work / "app.dll").read_bytes()).hexdigest(),
        "selection_sha256": hashlib.sha256(command["stdout"].encode()).hexdigest(),
        "executable_bytes": (work / "app").stat().st_size,
        "object_bytes": (work / "app.o").stat().st_size,
        "selected_methods": len(names), "selected_types": len(selection["types"]),
        "lowered_bodies": len(lowered), "linked_bodies": len(linked),
        "methods": methods, "formatter_dispatch": dispatch,
    }


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("work", type=Path, help="publish directory with build.json, app.o and app")
    print(json.dumps(audit(parser.parse_args().work), indent=2))
