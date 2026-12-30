"""Join first trampoline demands to the function inventory of the exact linked image."""
import argparse
from collections import Counter, defaultdict
import json
from pathlib import Path


def inventory(module, report, phases):
    functions = module["functions"]
    names = [f["name"] for f in functions]
    for row in report["functions"]:
        names[row["compiledIndex"]] = row["name"]
    families = {}
    for i, name in enumerate(names):
        service = name.removeprefix("neoCLR.Runtime.")
        if name in phases:
            family = name
        elif name.startswith("$RuntimeQuery."):
            parent = names[int(name.split(".")[1])]
            family = "queries.generic_application" if "TypeApplyGenericArgument" in parent else parent
        elif name.startswith("$FunctionInfo."):
            family = "early.function_snapshots"
        elif name.startswith("$runtime.attribute_snapshot_"):
            family = "early.snapshots"
        elif name.startswith("$aot_box_query_"):
            family = "scalar_queries"
        elif name.startswith("$aot_box_"):
            family = "boxing"
        elif name.startswith("$aot_union_object_"):
            family = "union_objects"
        elif name.startswith("$aot_nonmatching_char_box"):
            family = "char_tests"
        elif not name.startswith("neoCLR.Runtime."):
            continue
        elif service.startswith("TypeApplyGenericArgument"):
            family = "queries.generic_application"
        elif service.startswith("ReflectionArray"):
            family = "arrays"
        elif service.startswith("InvokeFunction"):
            family = "function_invocation"
        elif service == "FunctionInfo":
            family = "selected_snapshots"
        elif service == "ObjectTypeHandle":
            family = "object_type"
        elif service.startswith("ReflectionCollection"):
            family = "early.collections"
        elif service.startswith("ReflectionProperty"):
            family = "early.properties"
        elif service.startswith(("ReflectionConstructor", "ReflectionInvoke", "ReflectionConstructArgs")):
            family = "early.constructors"
        elif service.startswith("ReflectionConstruct"):
            family = "early.construction"
        elif service.startswith("ReflectionField"):
            family = "early.fields"
        elif service.startswith("ReflectionEnum"):
            family = "early.enums"
        elif service.startswith("Enum"):
            family = "enum_queries"
        elif service == "ValueTypeHandle":
            family = "erased_values"
        elif service in {"MemberCustomAttributes", "ModuleAssembly", "ModuleMemberCustomAttributes",
                         "TypeBaseType", "TypeConstructors", "TypeElementType", "TypeProperties"}:
            family = "early.snapshots"
        else:
            continue
        families[i] = family
    return families


def analyze(folder):
    run = json.loads((folder / "run.json").read_text())
    phases = defaultdict(list)
    uses = defaultdict(list)
    offset = 0
    milestones = ["listener", "page", "quote"]
    for raw in (folder / "profile.log").read_bytes().splitlines(keepends=True):
        offset += len(raw)
        line = raw.decode().strip().split()
        if line[:1] == ["FAMILY"]:
            phases[line[1]].append(dict(zip(("cpu_ns", "elapsed_ns", "allocation_calls", "requested_bytes"),
                                            map(int, line[2:]))))
        if line[:1] == ["USE"] and offset <= run["quote"]:
            stage = next(key for key in milestones if offset <= run[key])
            uses[stage].append(int(line[1]))
    module, report = json.loads((folder / "selected.json").read_bytes())
    families = inventory(module, report, phases)
    prepared = Counter(families.values())
    first_ids = [i for stage in milestones for i in uses[stage]]
    assert len(set(first_ids)) == len(first_ids) and all(0 <= i < len(module["functions"]) for i in first_ids)
    demand = {name: dict(prepared=n, **{stage:sum(families.get(i) == name for i in uses[stage])
                                        for stage in milestones}) for name,n in sorted(prepared.items())}
    names = {r["compiledIndex"]: r["name"] for r in report["functions"]}
    first_helpers = {
        stage: [dict(index=i, family=families[i], name=names.get(i, module["functions"][i]["name"]))
                for i in uses[stage] if i in families]
        for stage in milestones
    }
    return dict(run=run, phases=dict(phases), demand=demand, first_helpers=first_helpers, first_use_ids=dict(uses),
                jit_inputs=len(module["functions"]), binding_descriptors=[
                    {k:v for k,v in row.items() if k in {"name", "descriptorCount", "openDescriptorCount", "transitionCount"}}
                    for row in report["nativeBindings"] if "descriptorCount" in row or "transitionCount" in row])


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("folder", type=Path)
    print(json.dumps(analyze(parser.parse_args().folder), indent=2))
