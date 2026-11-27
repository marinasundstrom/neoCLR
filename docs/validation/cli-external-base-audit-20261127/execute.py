from pathlib import Path
import subprocess,json
root=Path.cwd();out=root/'target/cli-external-base-audit-20261127';folder=out/'Native/bin/neoclr'
core=root/'runtime/System.Runtime/src/System.Runtime/bin/neoclr/System.Runtime.dll'
base=[root/'target/debug/neoclr','run',folder/'ExternalBaseConsumer.dll','--module',core,'--module',folder/'ExternalBase.dll','--system',root/'target/cli-full-core-qualification-20261126/Seed.neoil','--object-root',core]
results=[]
for engine in ('interpreter','jit'):
    command=base+['--execution',engine]
    if engine=='interpreter':command+=['--show-result']
    else:command+=['--jit-compiler',root/'target/debug/neoclr-codegen','--jit-host',root/'target/structural-value-20261114/staging-final/bundle/bin/neoclr-jit-host.dylib']
    command=list(map(str,command));r=subprocess.run(command,capture_output=True,text=True)
    (out/f'native-{engine}.log').write_text(r.stdout+r.stderr)
    results.append(dict(engine=engine,command=command,exitCode=r.returncode));print(engine,r.returncode,(r.stdout+r.stderr)[-1500:],flush=True)
(out/'execution.json').write_text(json.dumps(results,indent=2)+'\n')
