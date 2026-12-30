"""Fingerprint the actual executables and assemblies used for the startup runs."""
import json
from pathlib import Path
import shutil
import subprocess
from run import CASES, POLICIES, command, parser, sha

def output(*args):
    return subprocess.check_output(args,text=True).strip()

if __name__ == '__main__':
    args = parser().parse_args()
    binaries = {'codegen':args.codegen, 'host':args.host, 'dotnet':shutil.which('dotnet')}
    inputs = {}
    for case in CASES:
        neo, _ = command(args,case,'lazy',0)
        core, _ = command(args,case,'default',0)
        binaries[f'{case}.neo'] = neo[3]
        binaries[f'{case}.net'] = core[1]
        for i,flag in enumerate(neo):
            if flag in ('--module','--system','--reflection-roots'):
                path = Path(neo[i+1])
                binaries[path.name] = path
        config = Path(core[1]).with_suffix('.runtimeconfig.json')
        inputs[case] = json.loads(config.read_text())
    dotnet = Path(binaries['dotnet']).resolve().parent
    for name in ('libclrjit.dylib','libcoreclr.dylib','System.Private.CoreLib.dll'):
        binaries[name] = dotnet/'shared/Microsoft.NETCore.App/11.0.0'/name
    binaries['Npgsql.dll'] = Path(core[1]).with_name('Npgsql.dll')
    record = dict(machine=output('sysctl','-n','machdep.cpu.brand_string'),os=output('sw_vers'),
                  dotnet=output('dotnet','--info').split('Other architectures found:')[0].replace(str(dotnet),'<DOTNET_ROOT>').strip(),rvnc=output('rvnc','--version'),
                  trace=output('dotnet-trace','--version'),native=output('xcrun','xctrace','version'),
                  policies=POLICIES,configs=inputs,sha256={k:sha(p) for k,p in binaries.items()})
    args.results.write_text(json.dumps(record,indent=2)+'\n')
