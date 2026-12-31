"""Smoke the installed-style CLI, its silent success path, and a GC across frames."""
import argparse
import os
from pathlib import Path
import subprocess

parser = argparse.ArgumentParser(description=__doc__)
for flag in ("cli","backend","sdk","host","suite"):
    parser.add_argument("--"+flag,required=True,type=Path)
args=parser.parse_args()
env={k:v for k,v in os.environ.items() if not k.startswith("NEOCLR_")}
lib=args.sdk/"lib"
flags=["--execution","demand-jit","--jit-compiler",args.backend,"--jit-host",args.host,
       "--system",lib/"System.runtime.neox","--module",lib/"System.Runtime.dll",
       "--object-root",lib/"System.Runtime.dll"]
for name,path,status,output in [
    ("hello",args.suite/"hello/bin/neoclr/hello.dll",0,"Hello, World!\n"),
    ("gc",Path(__file__).with_name("gc.neoil"),42,"")
]:
    p=subprocess.run([args.cli,"run",path,*flags],env=env,capture_output=True,text=True,timeout=60)
    if (p.returncode,p.stdout,p.stderr)!=(status,output,""):
        raise ValueError((name,p.returncode,p.stdout,p.stderr))
    print(name,status,flush=True)
bad=subprocess.run([args.cli,"run",Path(__file__).with_name("malformed.neoil"),*flags],
                   env={**env,"NEOCLR_DEMAND_TRACE":"1"},capture_output=True,text=True,timeout=60)
if bad.returncode!=1 or bad.stdout or 'expected storage String' not in bad.stderr or 'ENTRY_PUBLISHED' in bad.stderr:
    raise ValueError(('invalid unused body',bad.returncode,bad.stdout,bad.stderr))
print("invalid unused body rejected before publication")
with_roots=subprocess.run([args.cli,"run",path,*flags,"--reflection-roots",args.suite/"http/bin/neoclr/http.reflection.json"],
                          env=env,capture_output=True,text=True,timeout=60)
if with_roots.returncode!=1 or with_roots.stdout or "retains loaded metadata" not in with_roots.stderr:
    raise ValueError(('explicit retention policy',with_roots.returncode,with_roots.stdout,with_roots.stderr))
print("closed-image policy rejected")
