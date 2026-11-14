#!/usr/bin/env python3
"""Overlay async append and the migrated synchronous consumers onto a verified bundle."""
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
projects = [ROOT / 'runtime/System.Runtime/src/System.Runtime',
    ROOT / 'extensions/Neo.Logging/src/Neo.Logging',
    ROOT / 'extensions/Neo.Configuration/src/Neo.Configuration.Json',
    ROOT / 'extensions/Neo.Localization/src/Neo.Localization']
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
evidence = json.loads((lib / 'build-evidence.json').read_text())
evidence['sourceRevision'] = 'async-append-source-sha256:' + hashlib.sha256(json.dumps(sources, sort_keys=True).encode()).hexdigest()
evidence['asyncFileAppend'] = dict(sources=sources, compilerSha256=sha(output / 'sdk/tools/rvnc/rvnc.dll'),
    note='Runtime plus JSON configuration, logging and localization rebuilt; unaffected verified libraries retained.')
(lib / 'build-evidence.json').write_text(json.dumps(evidence, indent=2) + '\n')
for directory, name in ((lib, 'bundle.json'), (output, 'manifest.json')):
    path = directory / name
    data = json.loads(path.read_text())
    data['files'] = {str(f.relative_to(directory)): sha(f) for f in directory.rglob('*') if f.is_file() and f != path}
    path.write_text(json.dumps(data, indent=2) + '\n')
print(output)
