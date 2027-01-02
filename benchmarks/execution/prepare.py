#!/usr/bin/env python3
"""Prepare current-bundle CPU and JSON cases for the external benchmark runner."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
from xml.sax.saxutils import quoteattr

ROOT=Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "benchmarks/framework"))
from host import target, cpu_description
def sha(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()

def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument('--bundle',type=Path,required=True)
    p.add_argument('--output',type=Path,required=True)
    p.add_argument('--mode', action='append', choices=('interpreter', 'jit', 'aot'),
                   help='Prepare this engine (repeatable); defaults to interpreter and JIT')
    a=p.parse_args()
    modes = a.mode or ['interpreter', 'jit']
    if len(set(modes)) != len(modes):
        p.error('Specify each mode once')
    host = target() if 'aot' in modes else None
    root,out=a.bundle.resolve(),a.output.resolve()
    m=json.loads((root/'manifest.json').read_text())
    for name,digest in m['files'].items():
        if sha(root/name)!=digest:
            raise ValueError('Bundle drift: '+name)
    out.mkdir(parents=True,exist_ok=False)
    project=out/'project';project.mkdir()
    sources=[ROOT/'benchmarks/execution/Worker.rvn',ROOT/'benchmarks/framework/Worker.rvn']
    for index,source in enumerate(sources):
        (project/f'Source{index}.rvn').write_bytes(source.read_bytes())
    (project/'App.rvnproj').write_text('<Project Sdk="Microsoft.NET.Sdk"><Import Project='+quoteattr(str(root/'lib/NeoCLR.ClassLibrary.props'))+'/><PropertyGroup><TargetFramework>net10.0</TargetFramework><OutputType>Exe</OutputType><AssemblyName>App</AssemblyName></PropertyGroup></Project>')
    inputs = {str(root/name): digest for name, digest in m['files'].items()}
    project_file = project / 'App.rvnproj'
    assembly = project / 'bin/neoclr/App.dll'
    compiler = root / 'sdk/tools/rvnc/rvnc.dll'
    commands = {}
    with (out / 'build.log').open('w') as log:
        if host:
            native = out / 'native'
            subprocess.run([sys.executable, str(ROOT / 'scripts/build-native-project.py'),
                            '--profile', host['console'], '--project', str(project_file),
                            '--bundle', str(root), '--aot', str(root/m['jit']['compiler']),
                            '--output', str(native), '--byte-array-limit', str(m['jit']['byteArrayLimit']),
                            '--command-timeout', '600'], stdout=log, stderr=subprocess.STDOUT, check=True)
            assembly = native / 'app.dll'
            executable = native / host['executable']
            commands['aot'] = [str(executable)]
            inputs[str(executable)] = sha(executable)
            inputs.update(json.loads((native/'build.json').read_text())['inputs'])
        else:
            subprocess.run(['dotnet', str(compiler), 'neoclr', '--project', str(project_file)],
                           env={**os.environ, 'NeoClrBundleRoot': str(root)},
                           stdout=log, stderr=subprocess.STDOUT, check=True)
    for mode in modes:
        if mode == 'aot':
            continue
        command = [str(root/m['runtime']), 'run', str(assembly), '--execution', mode,
                   '--system', str(root/m['runtimeSeed']), '--object-root', str(root/m['objectRoot'])]
        for module in m['modules']:
            command.extend(['--module', str(root/module)])
        if mode == 'interpreter':
            command.extend(['--instructions', '100000000'])
        commands[mode] = command
    for path in [Path(__file__).resolve(), ROOT/'benchmarks/framework/host.py', *sources,
                 project_file, root/'manifest.json', assembly, *project.glob('Source*.rvn')]:
        inputs[str(path)] = sha(path)
    report = dict(schemaVersion=1, commands=commands, benchmarkConfig={'modes': modes},
                  host=host, cpu=cpu_description(), cases=['control','cpu.sum.small','cpu.sum','json.serialize','json.deserialize'],
                  inputs=inputs)
    (out/'manifest.json').write_text(json.dumps(report,indent=2)+'\n')
    print(out/'manifest.json')

if __name__=='__main__':
    main()
