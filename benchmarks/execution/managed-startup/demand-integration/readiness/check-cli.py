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
flags=["--jit-compiler",args.backend,"--jit-host",args.host,
       "--system",lib/"System.runtime.neox","--module",lib/"System.Runtime.dll",
       "--object-root",lib/"System.Runtime.dll"]
for name,path,status,output,policy in [
    ("hello",args.suite/"hello/bin/neoclr/hello.dll",0,"Hello, World!\n",[]),
    ("explicit JIT",args.suite/"hello/bin/neoclr/hello.dll",0,"Hello, World!\n",["--execution","jit"]),
    ("legacy spelling",args.suite/"hello/bin/neoclr/hello.dll",0,"Hello, World!\n",["--execution","demand-jit"]),
    ("closed JIT",args.suite/"hello/bin/neoclr/hello.dll",0,"Hello, World!\n",["--execution","closed-jit"]),
    ("gc",Path(__file__).with_name("gc.neoil"),42,"",[])
]:
    p=subprocess.run([args.cli,"run",path,*policy,*flags],env=env,capture_output=True,text=True,timeout=60)
    if (p.returncode,p.stdout,p.stderr)!=(status,output,""):
        raise ValueError((name,p.returncode,p.stdout,p.stderr))
    print(name,status,flush=True)
for budget, expected_status in [(1, 1), (1000, 42)]:
    result=subprocess.run([args.cli, "run", Path(__file__).with_name("gc.neoil"),
                           *flags, "--instructions", str(budget)], env=env,
                          capture_output=True, text=True, timeout=60)
    if result.returncode != expected_status or (budget == 1 and "InstructionLimitExceeded" not in result.stderr):
        raise ValueError(("invocation budget", budget, result.returncode, result.stderr))
print("JIT instruction budget enforced across the call")
for limits, expected_status in [
    ([], 42),
    (["--array-elements", "32767"], 1),
    (["--array-bytes", "128"], 1),
]:
    result = subprocess.run(
        [args.cli, "run", Path(__file__).with_name("live-arrays.neoil"), *flags, *limits],
        env=env, capture_output=True, text=True, timeout=60,
    )
    if result.returncode != expected_status or (expected_status == 1 and "ArrayLimitExceeded" not in result.stderr):
        raise ValueError(("live array budget", limits, result.returncode, result.stderr))
print("JIT live array budgets enforced")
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
retired=subprocess.run([args.cli,"run",args.suite/"hello/bin/neoclr/hello.dll",
                        "--execution","closed-jit",*flags],env={**env,"NEOCLR_JIT_LAZY":"0"},
                       capture_output=True,text=True,timeout=60)
if retired.returncode!=1 or retired.stdout or "EagerJIT is retired" not in retired.stderr:
    raise ValueError(("retired eager selector",retired.returncode,retired.stdout,retired.stderr))
print("retired eager selector rejected")
