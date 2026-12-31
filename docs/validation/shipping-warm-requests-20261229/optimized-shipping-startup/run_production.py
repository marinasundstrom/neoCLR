"""Fresh production LazyJIT launch using the Shipping and managed-startup fixture drivers."""
import argparse
import json
import os
from pathlib import Path
import struct
import subprocess
import sys
import time
from types import SimpleNamespace

HERE=Path(__file__).resolve().parent
REPO=HERE.parents[3]
sys.path.insert(0,str(REPO/"benchmarks/execution/managed-startup"))
from run import EXPECTED, WEB, command, port_number, process_sample, response, sha
import importlib.util
spec=importlib.util.spec_from_file_location("shipping_control",HERE.parent/"relationship-catalogue/measure.py")
shipping=importlib.util.module_from_spec(spec)
spec.loader.exec_module(shipping)


def run(args):
    folder=args.dest.resolve()
    folder.mkdir()
    port=port_number()
    if args.case=="shipping":
        cmd=json.loads(args.shipping_command.read_text())
        cmd[0]=str(args.binary.resolve())
        cmd[-3]=str(port)
        if args.matched_host:
            old=next(i for i,f in enumerate(cmd) if f.endswith(".dylib"))
            cmd[old]=str(args.host.resolve())
        env=dict(os.environ)
    else:
        config=SimpleNamespace(out=args.suite,sdk=args.sdk,host=args.host,codegen=args.binary.resolve())
        cmd,env=command(config,args.case,"lazy",port)
    env={k:v for k,v in env.items() if not k.startswith(("RC_","NEOCLR_","STARTUP_","PAIR_","CATALOGUE_","HELPER_"))}
    env.pop("SHIPPING_DEMO_PASSWORD",None)
    env["NEOCLR_JIT_LAZY"]="1"
    if args.mode=="traffic":
        env.update(STARTUP_COUNTS_FILE=str(folder/"counters"),STARTUP_PLAN_DIR=str(folder))
    inputs={Path(f).name:sha(Path(f)) for f in cmd[1:] if Path(f).is_file()}
    frozen=json.loads((HERE.parent/"relationship-catalogue/results.json").read_text())
    if args.case=="shipping":
        if args.matched_host:
            expected={k:v for k,v in frozen["inputs"].items() if not k.endswith(".dylib")}
            assert {k:v for k,v in inputs.items() if not k.endswith(".dylib")}==expected
        else:
            assert inputs==frozen["inputs"]
    record=dict(case=args.case,mode=args.mode,binary=sha(args.binary),inputs=inputs,milestones={})
    log=folder/"profile.log"
    def snapshot(key,verified):
        stamp=time.monotonic()-start
        utc=time.time_ns()
        counts=list(struct.unpack("=QQ",(folder/"counters").read_bytes())) if args.mode=="traffic" else None
        record["milestones"][key]=dict(elapsed_s=stamp,utc_ns=utc,allocation=counts,verified=verified,
                                       log_bytes=log.stat().st_size,**process_sample(child.pid))
    with log.open("xb") as sink:
        start=time.monotonic()
        child=subprocess.Popen(cmd,cwd=args.assets,env=env,stdout=sink,stderr=sink)
    try:
        if args.case in (*WEB,"shipping"):
            with log.open("rb") as stream:
                while True:
                    pos=stream.tell()
                    line=stream.readline()
                    if line.startswith(b"LISTENING ") and line.endswith(b"\n"):break
                    if not line.endswith(b"\n"):
                        stream.seek(pos)
                        if child.poll() is not None or time.monotonic()-start>1800:
                            raise RuntimeError(f"No listener (status {child.returncode}); see {log}")
                        time.sleep(.025)
            snapshot("listener",True)
            if args.case=="shipping":
                for key in ("page","quote"):
                    digest=shipping.verify(port,key=="quote")
                    assert digest==frozen["body_hashes"][key]
                    snapshot(key,digest)
            else:
                response(args.case,port)
                snapshot("page",True)
            child.terminate()
        _,status,usage=os.wait4(child.pid,0)
        child.returncode=os.waitstatus_to_exitcode(status)
        record.update(total_s=time.monotonic()-start,cpu_s=usage.ru_utime+usage.ru_stime,peak_rss=usage.ru_maxrss)
        if args.case not in (*WEB,"shipping"):
            lines=log.read_text().splitlines()
            program=[l for l in lines if not l.startswith(("STAGE ","INPUT ","IMPORTS ","PUBLISHED ","BODY_IMPORT ","ENTRIES ","FLOW_INVENTORY ","MATRIX ","warning: ","JIT_RESULT "))]
            assert child.returncode==0 and program==EXPECTED[args.case].splitlines(),(child.returncode,program[:8])
            record["verified_output"]=program
        record["warnings"]=[l for l in log.read_text().splitlines() if l.startswith("warning:")]
        if args.case=="shipping":
            assert record["warnings"]==frozen["warnings"]
        (folder/"run.json").write_text(json.dumps(record,indent=2)+"\n")
    finally:
        if child.poll() is None:child.kill();child.wait()


if __name__=="__main__":
    p=argparse.ArgumentParser(description=__doc__)
    for k in ("binary","dest","assets","shipping-command","suite","sdk","host"):p.add_argument("--"+k,type=Path,required=True)
    p.add_argument("--matched-host",action="store_true")
    p.add_argument("--case",required=True)
    p.add_argument("--mode",choices=("plain","time","traffic"),required=True)
    run(p.parse_args())
