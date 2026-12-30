"""Compare two complete (selected module, report) JSON audit exports."""
import hashlib
import json
import re
import sys
from collections import Counter
from pathlib import Path


def encoded(value):
    return json.dumps(value, separators=(",", ":"), sort_keys=True)


def digest(value):
    return hashlib.sha256(encoded(value).encode()).hexdigest()


def inspect(path):
    raw = path.read_bytes()
    export_hash = hashlib.sha256(raw).hexdigest()
    module, report = json.loads(raw)
    del raw
    spec = report["specialization"]
    shapes = {row["expandedIndex"]: row for row in spec["types"]}

    def declared(value):
        def replace_shape(match):
            row = shapes[int(match[1])]
            return "<" + encoded(row["arguments"]) + ">"
        return re.sub(r"\$aot_shape_(\d+)", replace_shape, encoded(value))

    def function(index):
        row = report["functions"][index]
        body = module["functions"][index]
        assert row["compiledIndex"] == index
        return declared([row["name"], row.get("typeArguments"), row.get("methodArguments"),
                         body["instance"], body["parameters"], body["returns"]])

    def receiver(index):
        return declared(module["types"][index]["name"])

    def targets(row):
        return [[receiver(t["typeCompiledIndex"]), function(t["functionCompiledIndex"])]
                for t in row["targets"]] if "targets" in row else function(row["functionCompiledIndex"])

    tables = {name: rows for name, rows in report.items() if name.endswith("Dispatch")}
    def kind(row):
        # The closed contract identity already includes both sets of type arguments.
        return re.sub(r"\$aot_method_\d+$", "", row["kind"]) if "kind" in row else None

    dispatch = {name: [[function(row["contractCompiledIndex"]), kind(row), row.get("primitive"),
                        targets(row)] for row in rows] for name, rows in tables.items()}
    roots = [[row["reason"], function(row["compiledIndex"])] for row in report["hostRoots"]]
    methods = Counter(function(i) for i, row in enumerate(report["functions"])
                      if not row["name"].startswith("$"))
    return methods, {
        "export_sha256": export_hash,
        "final": {key: len(module[key]) for key in ("assemblies", "types", "functions")},
        "selection": {key: len(report[key]) for key in ("types","functions","excludedTypes","excludedFunctions","hostRoots")},
        "specialization": {k: len(v) if isinstance(v, list) else v for k,v in spec.items() if k != "policy"},
        "dispatch": {k: {"rows":len(rows), "targets":sum(len(r.get("targets",[r])) for r in rows),
                         "ordered_target_identities":digest(dispatch[k])} for k,rows in tables.items()},
        "dispatch_raw":digest(tables), "host_root_names_and_signatures":digest(roots),
        "reflection_retention":digest(report["reflectionRetention"]),
        "dynamic_access":digest(report["dynamicAccess"]),
    }


if __name__ == "__main__":
    (before,old),(after,new) = [inspect(Path(p)) for p in sys.argv[1:]]
    print(json.dumps(dict(old=old, new=new, added=list((after-before).elements()),
                          removed=list((before-after).elements())), indent=2))
