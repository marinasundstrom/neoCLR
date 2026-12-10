from pathlib import Path
import subprocess,os,json,time,sys
base=Path(__file__).parent
compiler=base/'raven/src/Raven.Compiler/bin/Debug/net10.0/rvnc.dll'
root=Path('/Users/robert/Projects/neoclr')
env={k:v for k,v in os.environ.items() if not k.lower().startswith(('raven','neoclr'))}
results=[]
fmt=sys.argv[1]
def run(name,command):
 start=time.monotonic()
 try:
  result=subprocess.run([str(x) for x in command],cwd=base,env=env,capture_output=True,text=True,timeout=180)
  text=result.stdout+result.stderr;code=result.returncode
 except subprocess.TimeoutExpired as e:
  text=str(e);code='timeout'
 (base/(fmt+'-'+name+'.log')).write_text(text)
 results.append(dict(name=name,command=[str(x) for x in command],exitCode=code,seconds=round(time.monotonic()-start,2)))
 (base/(fmt+'-consumer-results.json')).write_text(json.dumps(results,indent=2)+'\n')
 print(fmt,name,code,text[-1800:],flush=True)
 return code
for name in ['Consumer','Collections']:
 if run(name+'-compile',['dotnet',compiler,'neoclr','--project',base/fmt/(name+'.rvnproj')]) != 0: continue
 for engine in ['interpreter','jit']:
  core=base/fmt/'bin/neoclr/System.Runtime.dll'
  command=[root/'target/debug/neoclr','run',base/fmt/('bin/neoclr/'+name+'.dll'),'--module',core,'--system',base/'Seed.neoil','--object-root',core,'--execution',engine]
  if engine=='jit':command+=['--jit-compiler',root/'target/debug/neoclr-codegen','--jit-host',root/'target/structural-value-20261114/staging-final/bundle/bin/neoclr-jit-host.dylib']
  else:command+=['--show-result']
  run(name+'-'+engine,command)
