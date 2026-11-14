#!/usr/bin/env python3
"""Overlay options libraries onto a verified bundle."""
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
p.add_argument('--codegen', type=Path, required=True, help='Source-built code generator with the 2,048-type budget')
a = p.parse_args()
output = a.output.resolve()
shutil.copytree(a.base_bundle.resolve(), output)
lib = output / 'lib'
shutil.copy2(a.codegen.resolve(), output / 'bin' / a.codegen.name)
names = ('Neo.Options.Abstractions', 'Neo.Options', 'Neo.Options.Configuration')
projects = [ROOT / 'extensions/Neo.Options/src' / name for name in names]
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
    sources.update({str(path.relative_to(ROOT)): sha(path) for path in project.rglob('*.rvn') if not {'bin', 'obj'}.intersection(path.parts)})
props = lib / 'NeoCLR.ClassLibrary.props'
tree = ET.parse(props)
for name in names:
    if not any(r.get('Include') == name for r in tree.getroot().iter('Reference')):
        ref = ET.SubElement(ET.SubElement(tree.getroot(), 'ItemGroup'), 'Reference', Include=name)
        ET.SubElement(ref, 'HintPath').text = '$(MSBuildThisFileDirectory)' + name + '.dll'
tree.write(props, encoding='unicode')
evidence = json.loads((lib / 'build-evidence.json').read_text())
evidence['sourceRevision'] = 'options-source-sha256:' + hashlib.sha256(json.dumps(sources, sort_keys=True).encode()).hexdigest()
evidence['optionsFoundation'] = dict(sources=sources, compilerSha256=sha(output / 'sdk/tools/rvnc/rvnc.dll'),
    note='Options abstractions, implementation and Configuration adapter built; verified asynchronous logging bundle retained.')
(lib / 'build-evidence.json').write_text(json.dumps(evidence, indent=2) + '\n')
for directory, name in ((lib, 'bundle.json'), (output, 'manifest.json')):
    path = directory / name
    data = json.loads(path.read_text())
    for module in names:
        if name == 'bundle.json':
            if module not in data['assemblyNames']: data['assemblyNames'].append(module)
            data['documentation'][module] = dict(xml=module + '.xml', markdown=module + '.docs')
        elif 'lib/' + module + '.dll' not in data['modules']:
            data['modules'].append('lib/' + module + '.dll')
    data['files'] = {str(f.relative_to(directory)): sha(f) for f in directory.rglob('*') if f.is_file() and f != path}
    path.write_text(json.dumps(data, indent=2) + '\n')
print(output)
