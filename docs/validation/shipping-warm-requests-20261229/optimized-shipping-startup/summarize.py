"""Reconcile exclusive startup measurements, published bodies and the two specialization inventories."""
from collections import Counter, defaultdict
import hashlib
import json
from pathlib import Path
import re
import sys

CASES=("entry","hello","collections","reflection","di","http","database")
GROUP={
    "verify_projection":"Verification of selected execution projection",
    "load_inputs":"Metadata loading", "combined_link":"Original scopes and verification",
    "source_admission":"Original scopes and verification","combined_typed_verify":"Original scopes and verification",
    "specialization":"Generic specialization","fixed_point":"Fixed-point dispatch",
    "selection_admission":"Selected validation and materialization","selection_materialize":"Selected validation and materialization",
    "reflection_roots":"Reflection roots and source conformance","boxing":"Boxing projection",
    "reflection_helpers":"Reflection helper generation","reflection_query":"Reflection helper generation",
    "assignability_matrix":"Closed assignability matrix","subclass_matrix":"Closed subclass matrix","catalogue":"Experimental relationship catalogue",
    "backend_profile":"Backend type and dispatch profile","backend_admission":"Backend admission",
    "all_body_flow":"Stack flow for all selected bodies","native_gc_entry_support":"GC support and entry wrapper",
    "native_data_services":"Native data and service declarations","native_tokens":"Native handle inventory",
    "entry_slots":"Method-entry infrastructure","emit_trampolines":"Method-entry infrastructure",
    "declare_method_signatures":"Method-entry infrastructure","finalize_entry":"Method-entry infrastructure",
    "initial_import_validation":"Initial host import validation","worker_input_snapshot":"JIT snapshot and host",
    "worker_host_init":"JIT snapshot and host","export_link":"Diagnostic exports","export_plans":"Diagnostic exports",
    "drop_link_inputs":"Release link inputs","drop_link_scratch":"Release link inputs",
    "join_relocate":"Relocation and remaining projections","restore_identities":"Relocation and remaining projections",
    "bind_and_project":"Relocation and remaining projections","link_finish":"Relocation and remaining projections",
    "cli":"CLI and orchestration","link_setup":"CLI and orchestration","host_roots":"CLI and orchestration","report_options":"CLI and orchestration",
}
FIELDS=("elapsed_ns","cpu_ns","allocations","requested_bytes")
def obj(row):return dict(zip(FIELDS,map(int,row)))
def add(a,b):
    for i,v in enumerate(b):a[i]+=v

def load_run(folder):
    run=json.loads((folder/"run.json").read_text())
    lines=(folder/"profile.log").read_bytes()
    stages=[]
    inputs={}
    inventory={}
    for row in lines.decode().splitlines():
        bits=row.split()
        if row.startswith("STAGE "):stages.append((bits[1],list(map(int,bits[2:6])),int(bits[6])))
        if row.startswith("INPUT "):inputs[bits[1]]=list(map(int,bits[2:]))
        if row.startswith("MATRIX "):inventory[bits[1]]=list(map(int,bits[2:]))
        if row.startswith("FLOW_INVENTORY "):inventory["flow"]=list(map(int,bits[1:]))
        if row.startswith("ENTRIES "):inventory["entries"]=int(bits[1])
    if not stages:return run,None
    assert stages[-1][0]=="managed",stages[-1]
    groups=defaultdict(lambda:[0]*4)
    phases=[]
    backend = False
    for (name,start,_),(_,stop,_) in zip(stages,stages[1:]):
        delta=[b-a for a,b in zip(start,stop)]
        group="Original scopes and verification" if name.startswith("original_scope_") else GROUP[name]
        if name=="worker_input_snapshot":backend=True
        if backend and (name.startswith("original_scope_") or name in ("combined_typed_verify","verify_projection")):
            group="Verification of selected execution projection"
        add(groups[group],delta)
        phases.append(dict(phase=name,**obj(delta)))
    total=[b-a for a,b in zip(stages[0][1],stages[-1][1])]
    assert [sum(v[i] for v in groups.values()) for i in range(4)]==total
    result=dict(pre_entry=obj(total),groups={k:obj(v) for k,v in groups.items()},phases=phases,
                inputs_by_module=inputs,inventory=inventory, milestones={})
    boundaries=run["milestones"] or {"exit":{"log_bytes":len(lines),"elapsed_s":run["total_s"],"cpu_s":run["cpu_s"]}}
    for key,m in boundaries.items():
        events=lines[:m["log_bytes"]].rsplit(b"\n",1)[0].decode().splitlines()
        published=set();kernel=[[0]*4 for _ in range(3)]; refs=set(); sweeps=[]
        for row in events:
            if row.startswith("PUBLISHED "):
                idx=int(row.split()[1]); assert idx not in published; published.add(idx)
                spans=re.findall(r'\[[^]]+\]',row)
                assert len(spans)==3
                for a,b in zip(kernel,spans):add(a,json.loads(b))
            elif row.startswith("IMPORTS "):sweeps.append(list(map(int,row.split()[1:])))
            elif row.startswith("BODY_IMPORT "):refs.add(row.split()[2])
        assert 1+len(published)<=len(sweeps)<=2+len(published),(folder,key,len(sweeps),len(published))
        point=dict(verified=m.get("verified",run.get("verified_output")),published=sorted(published),compiled_count=len(published),first_use={
            k:obj(v) for k,v in zip(("lower","validate_imports","compile_and_publish"),kernel)},
            import_sweeps=len(sweeps),declarations_scanned=sum(s[0] for s in sweeps),symbol_lookups=sum(s[1] for s in sweeps),
            initial_scan=sweeps[0],last_scan=sweeps[-1],native_refs_from_published_bodies=len(refs),
            elapsed_s=m["elapsed_s"],cpu_s=m["cpu_s"])
        if "utc_ns" in m:
            point["post_entry"]=obj([m["utc_ns"]-stages[-1][2],round(m["cpu_s"]*1e9)-stages[-1][1][1],
                *([b-a for a,b in zip(stages[-1][1][2:],m["allocation"])] if m.get("allocation") else [0,0])])
        result["milestones"][key]=point
    return run,result

def details(folder,row):
    module,report=json.loads((folder/"selected.json").read_bytes())
    fs=module["functions"]
    assert row["inventory"]["entries"]==len(fs)
    candidates=Counter((f.get("origin") or {}).get("module","generated") for f in fs)
    spec={f["compiledIndex"] for f in report["functions"] if "methodArguments" in f}
    contracts={r["contractCompiledIndex"] for key in ("interfaceDispatch","classVirtualDispatch") for r in report.get(key,[])}
    dispatch_targets={t["functionCompiledIndex"] for key in ("interfaceDispatch","classVirtualDispatch")
                      for r in report.get(key,[]) for t in r["targets"]}
    roots={r["compiledIndex"] for r in report.get("hostRoots",[])}
    binds={r["compiledIndex"] for r in report.get("nativeBindings",[]) if "compiledIndex" in r}
    inventory=dict(selected=len(fs),selected_origins=dict(candidates),specialized_selected=len(spec),
                   dispatch_contracts=len(contracts),dispatch_targets=len(dispatch_targets),host_roots=len(roots),native_bindings=len(binds),
                   instruction_count=sum(len(f["body"]) for f in fs))
    def identity(m):return json.dumps([m["definition"],m.get("arguments"),m.get("typeArguments")],sort_keys=True)
    inventories=[]
    for path in sorted(folder.glob("expansion-*.json")):
        exp=json.loads(path.read_text())
        methods={identity(m) for m in exp["methods"]}
        shapes={identity(t) for t in exp["types"]}
        inventories.append((methods,shapes))
    inventory["pass_sizes"]=[[len(m),len(t)] for m,t in inventories]
    if len(inventories)==2:
        inventory["pass_overlap"]=[len(a&b) for a,b in zip(inventories[0],inventories[1])]
    use={}
    for key,point in row["milestones"].items():
        used=set(point["published"])
        assert all(i<len(fs) for i in used)
        use[key]=dict(by_module=dict(Counter((fs[i].get("origin") or {}).get("module","generated") for i in used)),
                      instructions_in_published_bodies=sum(len(fs[i]["body"]) for i in used),
                      compiled_count=len(used),specialized_selected=len(used&spec),dispatch_targets=len(used&dispatch_targets),
                      dispatch_contracts=len(used&contracts),host_roots=len(used&roots),native_bindings=len(used&binds))
    return dict(inventory=inventory,use=use)

def summarize(root):
    controls=json.loads((Path(__file__).resolve().parents[1]/"relationship-catalogue/results.json").read_text())
    runs={}; demands={}; fingerprint={}
    labels=["pipe-time1","pipe-alloc","prod-shipping-plain","prod-shipping-time","prod-shipping-traffic"]
    labels.extend("main-shipping-"+mode for mode in ("plain","time","traffic"))
    labels.extend("prod-"+c+"-"+mode for c in CASES for mode in ("time","traffic"))
    for label in labels:
        folder=root/label
        run,profile=load_run(folder)
        case=run.get("case","shipping")
        sig=run["inputs"]
        population="shipping-current-host" if label.startswith("main-shipping-") else case
        assert sig==fingerprint.setdefault(population,sig)
        if case=="shipping":
            exclude_host=lambda values:{k:v for k,v in values.items() if not k.endswith(".dylib")}
            assert exclude_host(sig)==exclude_host(controls["inputs"])
            if population=="shipping":assert sig==controls["inputs"]
            assert run["warnings"]==controls["warnings"]
            for key in ("page","quote"):assert run["milestones"][key]["verified"]==controls["body_hashes"][key]
        archived=dict(binary=run.get("binary",run.get("executable")),peak_rss=run.get("peak_rss",run.get("peak_rss_bytes")),
                      total_s=run.get("total_s"), cpu_s=run.get("cpu_s"))
        if profile:
            if label.endswith(("traffic","alloc")):
                demands[label]=details(folder,profile)
                selected=folder/"selected.json"
                archived["selected_export_sha256"]=hashlib.sha256(selected.read_bytes()).hexdigest()
                archived["selected_export_bytes"]=selected.stat().st_size
            for m in profile["milestones"].values():m.pop("published")
            archived.update(profile)
        else:
            archived["milestones"]=run["milestones"]
        runs[label]=archived
    assert runs["prod-shipping-traffic"]["selected_export_sha256"]==controls["selected_matrix"]
    for key in ("selected","tokens"):
        left=json.loads((root/"pipe-time1/run.json").read_text())
        right=json.loads((root/"pipe-alloc/run.json").read_text())
        assert left[key]==right[key]
    assert runs["pipe-alloc"]["selected_export_sha256"]==right["selected"]
    return dict(sources={"main":"77eec9ae7","matching_main_host":"ed5451a70","frozen":"97b130f08",
                         "catalogue_patch_series":"receiver-local-closures"},inputs=fingerprint,results=runs,demand=demands)

if __name__=="__main__":
    print(json.dumps(summarize(Path(sys.argv[1])),indent=2))
