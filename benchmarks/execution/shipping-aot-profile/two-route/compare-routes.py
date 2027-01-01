"""Compare the native publisher's form-only and two-route build.json reports."""
import argparse
from collections import Counter
import json
from pathlib import Path
import re


def label(name):
    name = re.sub(r"NeoMetadata_[A-F0-9]{64}\.", "", name)
    return re.sub(
        r"\b(?:T|N|M|F)_([0-9A-F_]*)",
        lambda m: ".".join(bytes.fromhex(t).decode() for t in m[1].split("_") if t),
        name,
    )


def read(path):
    report = json.loads(path.read_text())
    command = next(c for c in report["commands"] if c["phase"] == "native-compilation")
    return json.loads(command["stdout"])


def inventory(report):
    modules = {}
    for item in report["specialization"]["methods"]:
        if item.get("sourceOrigin"):
            modules[item["definition"]["module"]] = item["sourceOrigin"]["module"]
    for row in report["sourceMetadata"]["types"]:
        decl = row["declaration"]
        if decl.get("definition") and decl.get("origin"):
            modules[decl["definition"]["module"]] = decl["origin"]["module"]
    modules[report["module"]] = "Quote.dll"

    owners, families, definitions = Counter(), Counter(), Counter()
    sql_arguments = Counter()
    names = {}
    for row in report["functions"]:
        definition = row["definition"]
        module = modules.get(definition["module"], definition["module"])
        name = label(row["name"])
        names[row["compiledIndex"]] = name
        owners[module] += 1
        if module.endswith(".dll"):
            family = name.split("..ctor")[0] if "..ctor" in name else name.rpartition(".")[0]
            families[(module, family)] += 1
            arguments = label(json.dumps([row.get("typeArguments"), row.get("methodArguments")]))
            if "System.Data.Sql." in arguments or "System.Data.PostgreSql." in arguments:
                sql_arguments[module] += 1
            if module != "Quote.dll":
                identity = (definition["module"], definition["revision"], definition["index"])
                definitions[identity] += 1
    bindings = set()
    for dispatch in report["interfaceDispatch"]:
        contract = names[dispatch["contractCompiledIndex"]]
        for target in dispatch["targets"]:
            bindings.add((contract, names[target["functionCompiledIndex"]]))
    return owners, families, definitions, bindings, sql_arguments


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("form", type=Path)
    parser.add_argument("quote", type=Path)
    args = parser.parse_args()
    form, quote = read(args.form), read(args.quote)
    first, last = inventory(form), inventory(quote)
    for name in ("functions", "types", "hostRoots", "interfaceDispatch", "classVirtualDispatch"):
        print(name, len(form[name]), len(quote[name]))
    for key in ("functionCloneCount", "typeCount"):
        print(key, form["specialization"][key], quote["specialization"][key])
    for owner in sorted(first[0].keys() | last[0].keys()):
        print("module", owner, first[0][owner], last[0][owner])
    for family, count in (last[1] - first[1]).most_common(25):
        print("family increase", *family, count)
    print("New framework definitions", len(last[2].keys() - first[2].keys()))
    print("Removed framework definitions", len(first[2].keys() - last[2].keys()))
    for module in sorted(first[4].keys() | last[4].keys()):
        print("explicit SQL type arguments", module, first[4][module], last[4][module])
    for contract, target in sorted(last[3] - first[3]):
        if "Postgres" in target:
            print("new provider dispatch", contract, "->", target)


if __name__ == "__main__":
    main()
