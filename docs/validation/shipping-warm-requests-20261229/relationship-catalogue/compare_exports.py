"""Verify the full link export, allowing only regeneration of the assignability body family."""
from collections import Counter
import json
from pathlib import Path
import sys


def compare(matrix, candidate):
    old, old_report = json.loads((matrix / "selected.json").read_bytes())
    new, new_report = json.loads((candidate / "selected.json").read_bytes())
    assert old_report == new_report
    left, right = old.pop("functions"), new.pop("functions")
    assert old == new
    query, = [r for r in old_report["nativeBindings"] if r["name"] == "neoCLR.Runtime.ReflectionAssignable"]
    root = query["compiledIndex"]
    prefix = f"$RuntimeQuery.{root}."

    def retained(funcs):
        return [(i,f) for i,f in enumerate(funcs) if i != root and not f["name"].startswith(prefix)]

    a, b = retained(left), retained(right)
    assert [f["name"] for _,f in a] == [f["name"] for _,f in b]
    moved = {(g["definition"]["module"],g["definition"]["revision"],j):i
             for (i,f),(j,g) in zip(a,b) if i != j}
    assert all(f["name"].startswith("$RuntimeQuery.") for (i,f),(j,g) in zip(a,b) if i != j)

    def relocate(obj):
        if isinstance(obj, dict):
            if set(obj) == {"module","revision","index"}:
                key = (obj["module"],obj["revision"],obj["index"])
                if key in moved:
                    obj["index"] = moved[key]
            else:
                for v in obj.values():
                    relocate(v)
        elif isinstance(obj,list):
            for v in obj:
                relocate(v)

    for (_,f),(_,g) in zip(a,b):
        if f != g:
            relocate(g)
        assert f == g, f["name"]
    assert {k:v for k,v in left[root].items() if k != "body"} == {
        k:v for k,v in right[root].items() if k != "body"}
    aa, ab = json.loads((matrix / "selected.tokens.json").read_bytes())
    ba, bb = json.loads((candidate / "selected.tokens.json").read_bytes())
    def identities(items):
        return Counter(json.dumps(v,sort_keys=True) for v in items)
    assert identities(aa) == identities(ba) and ab == bb
    return dict(unchanged_report=True, other_functions=len(a), relocated_definitions=len(moved),
                matrix_assignability_bodies=len(left)-len(a), projected_assignability_bodies=len(right)-len(b),
                reordered_closed_handles=sum(s!=t for s,t in zip(aa,ba)), open_handles=len(ab))


if __name__ == "__main__":
    print(json.dumps(compare(*map(Path,sys.argv[1:])),indent=2))
