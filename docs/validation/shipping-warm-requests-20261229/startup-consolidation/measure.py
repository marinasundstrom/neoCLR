"""Serial macOS LazyJIT Shipping qualification using archived executables and inputs."""
import argparse
import ctypes
import hashlib
import json
import os
from pathlib import Path
import re
import socket
import subprocess
import sys
import time

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "implementation-row-reuse/shipping"))
from qualify import digest, process_sample, verify


def jit_worker(pid):
    # Darwin PROC_PIDLISTTHREADS returns pthread handles for PROC_PIDTHREADINFO.
    lib = ctypes.CDLL("/usr/lib/libproc.dylib")
    info = lib.proc_pidinfo
    info.argtypes = [ctypes.c_int, ctypes.c_int, ctypes.c_uint64, ctypes.c_void_p, ctypes.c_int]
    ids = (ctypes.c_uint64 * 64)()
    n = info(pid, 6, 0, ids, ctypes.sizeof(ids))
    # proc_threadinfo: two uint64, eight int32, 64-byte name.
    buf = ctypes.create_string_buffer(112)
    for tid in ids[:max(n,0)//8]:
        if info(pid, 5, tid, buf, len(buf)) == len(buf) and buf.raw[48:].split(b'\0')[0] == b'neoclr-jit':
            return True
    return False


def host():
    vm = subprocess.check_output(["vm_stat"], text=True)
    values = {k:int(v) for k,v in re.findall(r"^([^:\n]+):\s+(\d+)\.",vm,re.M)}
    return dict(load=os.getloadavg(), swap=subprocess.check_output(
        ["sysctl","-n","vm.swapusage"],text=True).strip(), page_size=int(re.search(r"page size of (\d+)",vm)[1]),
        vm={k:values[k] for k in ("Pages occupied by compressor","Swapins","Swapouts","Pageins","Pageouts")})


def trial(args, binary, label, cmd, inputs, i):
    with socket.socket() as sock:
        sock.bind(("127.0.0.1",0))
        port=sock.getsockname()[1]
    command=cmd.copy()
    command[0]=str(binary)
    command[-3]=str(port)
    assert all(digest(Path(p))==h for p,h in inputs.items())
    env={k:v for k,v in os.environ.items() if not k.startswith(("NEOCLR_", "TARGET_"))}
    env.update(NEOCLR_JIT_LAZY="1", TARGET_MODE="direct")
    result=dict(binary=label, binary_sha256=digest(binary), account_routes=bool(env.get("SHIPPING_DEMO_PASSWORD")), host_start=host())
    log=args.out / f"launch-{i}.log"
    def mark():
        return dict(elapsed_s=round(time.monotonic()-start,3), **process_sample(child.pid))
    with log.open("wb") as stream:
        start=time.monotonic()
        child=subprocess.Popen(command,cwd=args.cwd,env=env,stdout=stream,stderr=stream)
    try:
        with log.open() as stream:
            while "listener" not in result:
                if child.poll() is not None or time.monotonic()-start>2400:
                    raise RuntimeError(f"listener failed: {log}")
                if "jit_worker" not in result and jit_worker(child.pid):
                    result["jit_worker"]=mark()
                for line in stream:
                    if line.startswith("LISTENING http://"):
                        result["listener"]=mark()
                time.sleep(.1)
        for quote,key in [(False,"page"),(True,"quote")]:
            value=verify(port,quote)
            result[key]=dict(verified=value,**mark())
        result["host_end"]=host()
        result["dispatch"]=[json.loads(line[7:]) for line in log.read_text().splitlines() if line.startswith("TARGET ")]
        for line in log.read_text().splitlines():
            if line.startswith("LINK "):
                result["link"]=json.loads(line[5:])
        return result
    finally:
        if child.poll() is None:
            child.terminate()
            try:child.wait(timeout=15)
            except subprocess.TimeoutExpired:child.kill();child.wait()


def main(args):
    cmd=json.loads(args.command.read_text())
    assert cmd[-4::2]==["--jit-entry-argument"]*2
    inputs={p:digest(Path(p)) for p in cmd[1:] if Path(p).is_file()}
    assert len(inputs)==26
    with (args.out/"launches.jsonl").open("x") as f:
        print(json.dumps(dict(inputs={Path(p).name:h for p,h in inputs.items()})),file=f,flush=True)
        for i,label in enumerate(["historical","production","production","historical"]):
            result=trial(args,getattr(args,label),label,cmd,inputs,i)
            print(json.dumps(result),file=f,flush=True)
            print(i,label,result["page"],flush=True)


if __name__=="__main__":
    parser=argparse.ArgumentParser(description=__doc__)
    for key in ["command","cwd","out","historical","production"]:
        parser.add_argument("--"+key,required=True,type=Path)
    main(parser.parse_args())
