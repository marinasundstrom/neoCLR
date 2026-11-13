#!/usr/bin/env python3
"""Overlay source-built logging and its runtime prerequisite onto a verified bundle."""
import argparse
import hashlib
import json
from pathlib import Path
import shutil
import xml.etree.ElementTree as ET

ROOT = Path(__file__).resolve().parents[3]
p = argparse.ArgumentParser(description=__doc__)
p.add_argument('--base-bundle', type=Path, required=True)
p.add_argument('--output', type=Path, required=True)
a = p.parse_args()
output = a.output.resolve()
shutil.copytree(a.base_bundle.resolve(), output)
lib = output / 'lib'
projects = [ROOT / 'runtime/System.Runtime/src/System.Runtime'] + [
    ROOT / 'extensions/Neo.Logging/src' / name for name in ('Neo.Logging', 'Neo.Logging.Configuration')]
sha = lambda path: hashlib.sha256(path.read_bytes()).hexdigest()
sources = {}
for project in projects:
    for suffix in ('.dll', '.xml', '.docs'):
        source = project / 'bin/neoclr' / (project.name + suffix)
        target = lib / source.name
        if source.is_dir():
            if target.exists(): shutil.rmtree(target)
            shutil.copytree(source, target)
        else:
            shutil.copy2(source, target)
    sources.update({str(path.relative_to(ROOT)): sha(path) for path in project.rglob('*.rvn')})
new = 'Neo.Logging.Configuration'
props = lib / 'NeoCLR.ClassLibrary.props'
tree = ET.parse(props)
if not any(r.get('Include') == new for r in tree.getroot().iter('Reference')):
    ref = ET.SubElement(ET.SubElement(tree.getroot(), 'ItemGroup'), 'Reference', Include=new)
    ET.SubElement(ref, 'HintPath').text = '$(MSBuildThisFileDirectory)' + new + '.dll'
tree.write(props, encoding='unicode')
evidence = json.loads((lib / 'build-evidence.json').read_text())
evidence['sourceRevision'] = 'logging-source-sha256:' + hashlib.sha256(json.dumps(sources, sort_keys=True).encode()).hexdigest()
evidence['loggingConfiguration'] = dict(sources=sources, compilerSha256=sha(output / 'sdk/tools/rvnc/rvnc.dll'),
    note='Runtime/Logging rebuilt; verified other libraries retained. Neo.Web rebuilt by its validation harness.')
(lib / 'build-evidence.json').write_text(json.dumps(evidence, indent=2) + '\n')
for directory, name in ((lib, 'bundle.json'), (output, 'manifest.json')):
    path = directory / name
    data = json.loads(path.read_text())
    if name == 'bundle.json':
        names = data['assemblyNames']
        if new not in names: names.insert(names.index('Neo.Configuration.EnvironmentVariables') + 1, new)
        data['documentation'][new] = dict(xml=new + '.xml', markdown=new + '.docs')
    elif 'lib/' + new + '.dll' not in data['modules']:
        data['modules'].insert(data['modules'].index('lib/Neo.Configuration.EnvironmentVariables.dll') + 1, 'lib/' + new + '.dll')
    data['files'] = {str(f.relative_to(directory)): sha(f) for f in directory.rglob('*') if f.is_file() and f != path}
    path.write_text(json.dumps(data, indent=2) + '\n')
print(output)
