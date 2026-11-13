#!/usr/bin/env python3
"""Overlay source-built configuration prerequisites onto a qualified compiler bundle."""
import argparse
import hashlib
import json
from pathlib import Path
import shutil

ROOT = Path(__file__).resolve().parents[3]
p = argparse.ArgumentParser(description=__doc__)
p.add_argument('--base-bundle', type=Path, required=True)
p.add_argument('--output', type=Path, required=True)
a = p.parse_args()
output = a.output.resolve()
shutil.copytree(a.base_bundle.resolve(), output)
lib = output / 'lib'
projects = [ROOT / f'runtime/{name}/src/{name}' for name in ('System.Runtime', 'System.Data')]
projects += [ROOT / f'extensions/Neo.Configuration/src/{name}' for name in (
    'Neo.Configuration.Abstractions', 'Neo.Configuration', 'Neo.Configuration.Json',
    'Neo.Configuration.EnvironmentVariables')]
sha = lambda path: hashlib.sha256(path.read_bytes()).hexdigest()
sources = {}
for project in projects:
    for suffix in ('.dll', '.xml', '.docs'):
        source = project / 'bin/neoclr' / (project.name + suffix)
        target = lib / source.name
        if source.is_dir():
            if target.exists():
                shutil.rmtree(target)
            shutil.copytree(source, target)
        else:
            shutil.copy2(source, target)
    sources.update({str(path.relative_to(ROOT)): sha(path) for path in project.rglob('*.rvn')})
evidence = json.loads((lib / 'build-evidence.json').read_text())
evidence['sourceRevision'] = 'configuration-source-sha256:' + hashlib.sha256(json.dumps(sources, sort_keys=True).encode()).hexdigest()
evidence['configurationEnvironment'] = dict(sources=sources,
    compilerSha256=sha(output / 'sdk/tools/rvnc/rvnc.dll'),
    note='Source-built Runtime/Data and Configuration assemblies; other libraries retained.')
(lib / 'build-evidence.json').write_text(json.dumps(evidence, indent=2) + '\n')
new = 'Neo.Configuration.EnvironmentVariables'
props = lib / 'NeoCLR.ClassLibrary.props'
text = props.read_text()
text = text.replace('</Project>', '<ItemGroup><Reference Include="' + new + '"><HintPath>$(MSBuildThisFileDirectory)' + new + '.dll</HintPath></Reference></ItemGroup></Project>')
props.write_text(text)
for directory, name in ((lib, 'bundle.json'), (output, 'manifest.json')):
    path = directory / name
    data = json.loads(path.read_text())
    if name == 'bundle.json':
        data['documentation'][new] = {'xml': new + '.xml', 'markdown': new + '.docs'}
        names = data['assemblyNames']
        if new not in names:
            names.insert(names.index('Neo.Configuration.Json') + 1, new)
    else:
        data['modules'].insert(data['modules'].index('lib/Neo.Configuration.Json.dll') + 1, 'lib/' + new + '.dll')
    data['files'] = {str(f.relative_to(directory)): sha(f) for f in directory.rglob('*') if f.is_file() and f != path}
    path.write_text(json.dumps(data, indent=2) + '\n')
print(output)
