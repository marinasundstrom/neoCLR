#!/usr/bin/env python3
"""Overlay source-built configuration/logging libraries onto the verified prior bundle."""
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
sha = lambda p: hashlib.sha256(p.read_bytes()).hexdigest()
sources = {}
for family, names in [('Neo.Configuration', ['Neo.Configuration.Abstractions', 'Neo.Configuration', 'Neo.Configuration.Json']),
                      ('Neo.Logging', ['Neo.Logging', 'Neo.Logging.Configuration'])]:
    for name in names:
        project = ROOT / 'extensions' / family / 'src' / name
        for suffix in ('.dll', '.xml', '.docs'):
            source, target = project / 'bin/neoclr' / (name + suffix), lib / (name + suffix)
            if source.is_dir():
                shutil.rmtree(target, ignore_errors=True)
                shutil.copytree(source, target)
            else:
                shutil.copy2(source, target)
        sources.update({str(f.relative_to(ROOT)): sha(f) for f in project.rglob('*.rvn') if not {'bin', 'obj'}.intersection(f.parts)})
p = lib / 'build-evidence.json'
evidence = json.loads(p.read_text())
evidence['sourceRevision'] = 'logging-reload-sha256:' + hashlib.sha256(json.dumps(sources, sort_keys=True).encode()).hexdigest()
evidence['loggingReload'] = dict(sources=sources, compilerSha256=sha(output / 'sdk/tools/rvnc/rvnc.dll'))
p.write_text(json.dumps(evidence, indent=2) + '\n')
for directory, name in ((lib, 'bundle.json'), (output, 'manifest.json')):
    p = directory / name
    data = json.loads(p.read_text())
    data['files'] = {str(f.relative_to(directory)): sha(f) for f in directory.rglob('*') if f.is_file() and f != p}
    p.write_text(json.dumps(data, indent=2) + '\n')
print(output)
