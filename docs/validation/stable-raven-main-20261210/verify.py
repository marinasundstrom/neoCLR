from pathlib import Path
import subprocess,os,json,time
base=Path(__file__).parent
compiler=base/'raven/src/Raven.Compiler/bin/Debug/net10.0/rvnc.dll'
env={k:v for k,v in os.environ.items() if not k.lower().startswith(('raven','neoclr'))}
results=[]
for fmt in ['Native','ExtendedCli']:
 command=['dotnet',str(compiler),'neoclr','--project',str(base/fmt/'System.Runtime.rvnproj')]
 start=time.monotonic()
 try:
  result=subprocess.run(command,cwd=base,env=env,capture_output=True,text=True,timeout=300)
  text=result.stdout+result.stderr;code=result.returncode
 except subprocess.TimeoutExpired as e:
  text=str(e);code='timeout'
 (base/(fmt+'-System.Runtime.log')).write_text(text)
 results.append(dict(format=fmt,command=command,exitCode=code,seconds=round(time.monotonic()-start,2)))
 (base/'core-results.json').write_text(json.dumps(results,indent=2)+'\n')
 print(fmt,code,text[-3000:],flush=True)
